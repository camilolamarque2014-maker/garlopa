//! Renderer del visor: modo técnico (liviano) y modo realista (veta, sol y sombra).
//!
//! Dibuja en una textura propia (con su buffer de profundidad y MSAA si la placa lo permite),
//! que después la interfaz muestra como una imagen. Así el 3D no depende del render pass de
//! egui (ver docs/DECISIONES.md).

use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use glam::camera::rh::{proj::directx, view::look_to_mat4};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt as _;

use crate::camara::Camara;
use crate::escena::{self, ColoresPieza, Escena, EstiloVisor, VerticeCara, VerticeLinea};

/// Formato que exige egui-wgpu para las texturas propias que se muestran en la interfaz.
pub const FORMATO_COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const FORMATO_PROFUNDIDAD: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;
const FORMATO_SOMBRAS: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Hacia dónde está el sol del modo realista (fijo en el mundo): adelante a la izquierda y
/// arriba, mirando desde la vista isométrica, para que el frente del mueble quede iluminado.
const SOL: Vec3 = Vec3::new(-0.35, -0.8, 1.1);
const MUESTRAS_DESEADAS: u32 = 4;
/// Texeles por fila de la tabla de colores (tiene que coincidir con el sombreador). Con 1024
/// entra en cualquier placa: el mínimo garantizado es 2048.
const ANCHO_TABLA: u32 = 1024;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globales {
    vista_proyeccion: [[f32; 4]; 4],
    sombra_vp: [[f32; 4]; 4],
    luz: [f32; 4],
    grilla: [f32; 4],
    ojo: [f32; 4],
    sol: [f32; 4],
    modo: [f32; 4],
    piso: [f32; 4],
    seccion: [f32; 4],
    color_seccion: [f32; 4],
}

/// Color (sRGB) del interior de las piezas cortadas por el plano de sección: un rojo
/// ladrillo apagado, que se distingue de las maderas y de la selección.
const COLOR_SECCION: [f32; 4] = [0.72, 0.30, 0.22, 1.0];

/// Un plano de sección: se deja de dibujar lo que cumple `normal · p > distancia`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seccion {
    pub normal: Vec3,
    pub distancia: f32,
}

/// Calidad gráfica del modo realista (ESPECIFICACION 10): cambia las sombras.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Calidad {
    /// Sin sombras: lo más liviano.
    Baja,
    /// Sombras con un mapa de 1024 × 1024, de bordes duros.
    #[default]
    Media,
    /// Mapa de 2048 × 2048 y bordes suavizados.
    Alta,
}

impl Calidad {
    fn lado_sombras(self) -> Option<u32> {
        match self {
            Calidad::Baja => None,
            Calidad::Media => Some(1024),
            Calidad::Alta => Some(2048),
        }
    }
}

/// Cómo se dibuja el modelo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModoVisor {
    /// Veta, sol y sombra en lugar de colores planos.
    pub realista: bool,
    pub calidad: Calidad,
    /// Solo las aristas de las piezas, sin caras.
    pub solo_aristas: bool,
}

/// Un buffer de vértices con su cantidad.
struct Malla {
    buffer: wgpu::Buffer,
    vertices: u32,
}

impl Malla {
    fn nueva<T: Pod>(device: &wgpu::Device, etiqueta: &str, vertices: &[T]) -> Option<Self> {
        if vertices.is_empty() {
            return None;
        }
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(etiqueta),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Some(Self {
            buffer,
            vertices: u32::try_from(vertices.len()).unwrap_or(u32::MAX),
        })
    }

    fn dibujar(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.draw(0..self.vertices, 0..1);
    }
}

/// Lo que se dibuja de una escena: caras, aristas y herrajes.
#[derive(Default)]
struct Capa {
    caras: Option<Malla>,
    aristas: Option<Malla>,
    herrajes: Option<Malla>,
    caja: Option<(Vec3, Vec3)>,
}

impl Capa {
    fn nueva(device: &wgpu::Device, etiqueta: &str, escena: &Escena) -> Self {
        Self {
            caras: Malla::nueva(device, &format!("{etiqueta}_caras"), &escena.caras),
            aristas: Malla::nueva(device, &format!("{etiqueta}_aristas"), &escena.aristas),
            herrajes: Malla::nueva(device, &format!("{etiqueta}_herrajes"), &escena.herrajes),
            caja: escena.caja,
        }
    }
}

/// El mapa de sombras (profundidad vista desde el sol).
struct MapaSombras {
    lado: u32,
    vista: wgpu::TextureView,
}

impl MapaSombras {
    fn nuevo(device: &wgpu::Device, lado: u32) -> Self {
        let textura = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("garlopa_mapa_sombras"),
            size: wgpu::Extent3d {
                width: lado,
                height: lado,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMATO_SOMBRAS,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Self {
            lado,
            vista: textura.create_view(&wgpu::TextureViewDescriptor::default()),
        }
    }
}

/// Del mundo al mapa de sombras: una proyección ortográfica desde el sol que abarca la
/// esfera que envuelve la caja.
fn matriz_sombras(caja: (Vec3, Vec3)) -> Mat4 {
    let (min, max) = caja;
    let centro = (min + max) * 0.5;
    let radio = ((max - min).length() * 0.5).max(100.0);
    let sol = SOL.normalize();
    let ojo = centro + sol * radio * 2.0;
    let vista = look_to_mat4(ojo, -sol, Vec3::Z);
    let proyeccion = directx::orthographic(-radio, radio, -radio, radio, radio * 0.5, radio * 3.5);
    proyeccion * vista
}

/// Un cuadrado en el piso (z = 0) alrededor de la caja, para recibir la sombra.
fn piso_para(caja: (Vec3, Vec3)) -> ([VerticeLinea; 6], [f32; 4]) {
    let (min, max) = caja;
    let centro = (min + max) * 0.5;
    let radio = ((max - min).length() * 0.5).max(100.0);
    let lado = radio * 2.5;
    let v = |x: f32, y: f32| VerticeLinea {
        posicion: [centro.x + x * lado, centro.y + y * lado, 0.0],
        color: [0.0, 0.0, 0.0, 1.0],
        pieza: escena::SIN_PIEZA,
    };
    (
        [
            v(-1.0, -1.0),
            v(1.0, -1.0),
            v(1.0, 1.0),
            v(-1.0, -1.0),
            v(1.0, 1.0),
            v(-1.0, 1.0),
        ],
        [centro.x, centro.y, radio * 1.2, lado],
    )
}

fn unir_cajas(a: Option<(Vec3, Vec3)>, b: Option<(Vec3, Vec3)>) -> Option<(Vec3, Vec3)> {
    match (a, b) {
        (Some((a0, a1)), Some((b0, b1))) => Some((a0.min(b0), a1.max(b1))),
        (a, None) => a,
        (None, b) => b,
    }
}

/// La tabla de colores de las piezas: una textura de [`ANCHO_TABLA`] texeles de ancho, con
/// dos por pieza (cara y arista). Crece de a filas cuando no alcanza.
struct TablaColores {
    textura: wgpu::Texture,
    filas: u32,
}

impl TablaColores {
    fn nueva(device: &wgpu::Device, filas: u32) -> Self {
        let textura = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("garlopa_tabla_colores"),
            size: wgpu::Extent3d {
                width: ANCHO_TABLA,
                height: filas,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Self { textura, filas }
    }
}

/// Filas de la tabla para `piezas` entradas (la entrada 0 queda libre: es "sin pieza").
fn filas_para(piezas: usize) -> u32 {
    let texeles = (piezas as u64 + 1) * 2;
    u32::try_from(texeles.div_ceil(u64::from(ANCHO_TABLA)))
        .unwrap_or(u32::MAX)
        .max(1)
}

/// Los bytes de la tabla, fila por fila: la entrada `i` de `colores` es la pieza `i + 1`.
fn bytes_tabla(colores: &[ColoresPieza], filas: u32) -> Vec<u8> {
    let a_byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut bytes = vec![0; filas as usize * ANCHO_TABLA as usize * 4];
    for (i, c) in colores.iter().enumerate() {
        for (k, color) in [c.cara, c.arista].into_iter().enumerate() {
            let texel = (i + 1) * 2 + k;
            if let Some(destino) = bytes.get_mut(texel * 4..texel * 4 + 4) {
                for (d, v) in destino.iter_mut().zip(color) {
                    *d = a_byte(v);
                }
            }
        }
    }
    bytes
}

/// Texturas donde se dibuja, para un tamaño dado.
struct Objetivos {
    tamano: [u32; 2],
    color_msaa: Option<wgpu::TextureView>,
    _resuelta: wgpu::Texture,
    vista_resuelta: wgpu::TextureView,
    profundidad: wgpu::TextureView,
}

pub struct RendererVisor {
    muestras: u32,
    pipeline_caras: wgpu::RenderPipeline,
    /// Caras de las piezas en rayos X: con transparencia y sin escribir profundidad.
    pipeline_caras_transparentes: wgpu::RenderPipeline,
    pipeline_aristas: wgpu::RenderPipeline,
    pipeline_ejes: wgpu::RenderPipeline,
    pipeline_grilla: wgpu::RenderPipeline,
    /// El piso transparente que recibe la sombra (modo realista).
    pipeline_piso: wgpu::RenderPipeline,
    /// Con el plano de sección: caras sin descartar las de atrás (el interior se ve
    /// rayado), caras en rayos X y aristas, que no dibujan lo que queda del otro lado.
    pipeline_caras_cortadas: wgpu::RenderPipeline,
    pipeline_caras_transparentes_cortadas: wgpu::RenderPipeline,
    pipeline_aristas_cortadas: wgpu::RenderPipeline,
    seccion: Option<Seccion>,
    /// Solo profundidad, desde el sol.
    pipeline_sombras: wgpu::RenderPipeline,
    /// El grupo del pase de sombras: solo los uniformes (el mapa no puede estar a la vez
    /// como destino y como textura).
    grupo_sombras: wgpu::BindGroup,
    muestreo_sombras: wgpu::Sampler,
    sombras: MapaSombras,
    piso: Option<(Malla, [f32; 4])>,
    caja_piso: Option<(Vec3, Vec3)>,
    modo: ModoVisor,
    uniformes: wgpu::Buffer,
    disposicion_grupo: wgpu::BindGroupLayout,
    grupo: wgpu::BindGroup,
    tabla: TablaColores,
    /// El modelo: sus piezas toman el color de la tabla.
    modelo: Capa,
    /// Lo que cambia mientras se mueve el mouse (piezas que se arrastran, herrajes de la
    /// unión en vista previa), con sus propios colores.
    moviles: Capa,
    rayos_x: bool,
    /// Lo que se está dibujando y todavía no es parte del modelo (vista previa).
    temporal_caras: Option<Malla>,
    temporal_aristas: Option<Malla>,
    grilla: Option<Malla>,
    ejes: Option<Malla>,
    estilo: EstiloVisor,
    objetivos: Option<Objetivos>,
}

impl RendererVisor {
    pub fn new(device: &wgpu::Device, adapter: &wgpu::Adapter, estilo: EstiloVisor) -> Self {
        let muestras = muestras_soportadas(adapter);

        let modulo = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("garlopa_sombreador_tecnico"),
            source: wgpu::ShaderSource::Wgsl(include_str!("sombreador.wgsl").into()),
        });

        let disposicion_grupo = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("garlopa_globales"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(size_of::<Globales>() as u64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let disposicion_grupo_sombras =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("garlopa_globales_sombras"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(size_of::<Globales>() as u64),
                    },
                    count: None,
                }],
            });
        let uniformes = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("garlopa_globales"),
            size: size_of::<Globales>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tabla = TablaColores::nueva(device, 1);
        let muestreo_sombras = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("garlopa_muestreo_sombras"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        // Hasta que haga falta uno de verdad, un mapa de 1 × 1.
        let sombras = MapaSombras::nuevo(device, 1);
        let grupo = crear_grupo(
            device,
            &disposicion_grupo,
            &uniformes,
            &tabla,
            &sombras,
            &muestreo_sombras,
        );
        let grupo_sombras = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("garlopa_globales_sombras"),
            layout: &disposicion_grupo_sombras,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniformes.as_entire_binding(),
            }],
        });
        let disposicion = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("garlopa_tecnico"),
            bind_group_layouts: &[Some(&disposicion_grupo)],
            immediate_size: 0,
        });

        let fabrica = FabricaPipelines {
            device,
            disposicion: &disposicion,
            modulo: &modulo,
            muestras,
        };
        let atributos_cara = wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x3,
            2 => Float32x4,
            3 => Uint32,
            4 => Float32x3,
            5 => Uint32,
            6 => Uint32
        ];
        let atributos_linea = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Uint32];
        let capa_cara = wgpu::VertexBufferLayout {
            array_stride: size_of::<VerticeCara>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &atributos_cara,
        };
        let capa_linea = wgpu::VertexBufferLayout {
            array_stride: size_of::<VerticeLinea>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &atributos_linea,
        };

        let pipeline_caras = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_caras",
            vs: "vs_cara",
            fs: "fs_cara",
            capa: capa_cara.clone(),
            topologia: wgpu::PrimitiveTopology::TriangleList,
            descartar_traseras: true,
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::Less,
            // Empuja las caras un poco hacia atrás para que las aristas se vean siempre.
            sesgo: wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 1.5,
                clamp: 0.0,
            },
            mezcla: None,
        });
        // Rayos X: las piezas al final, transparentes, sin tapar herrajes ni aristas de atrás.
        let pipeline_caras_transparentes = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_caras_transparentes",
            vs: "vs_cara",
            fs: "fs_cara",
            capa: capa_cara.clone(),
            topologia: wgpu::PrimitiveTopology::TriangleList,
            descartar_traseras: true,
            escribe_profundidad: false,
            comparacion: wgpu::CompareFunction::Less,
            sesgo: wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 1.5,
                clamp: 0.0,
            },
            mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
        });
        let pipeline_aristas = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_aristas",
            vs: "vs_linea",
            fs: "fs_linea",
            capa: capa_linea.clone(),
            topologia: wgpu::PrimitiveTopology::LineList,
            descartar_traseras: false,
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::LessEqual,
            sesgo: wgpu::DepthBiasState::default(),
            mezcla: None,
        });
        let pipeline_caras_cortadas = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_caras_cortadas",
            vs: "vs_cara",
            fs: "fs_cara_cortada",
            capa: capa_cara.clone(),
            topologia: wgpu::PrimitiveTopology::TriangleList,
            descartar_traseras: false,
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::Less,
            sesgo: wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 1.5,
                clamp: 0.0,
            },
            mezcla: None,
        });
        let pipeline_caras_transparentes_cortadas = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_caras_transparentes_cortadas",
            vs: "vs_cara",
            fs: "fs_cara_cortada",
            capa: capa_cara.clone(),
            topologia: wgpu::PrimitiveTopology::TriangleList,
            descartar_traseras: true,
            escribe_profundidad: false,
            comparacion: wgpu::CompareFunction::Less,
            sesgo: wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 1.5,
                clamp: 0.0,
            },
            mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
        });
        let pipeline_aristas_cortadas = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_aristas_cortadas",
            vs: "vs_linea",
            fs: "fs_linea_cortada",
            capa: capa_linea.clone(),
            topologia: wgpu::PrimitiveTopology::LineList,
            descartar_traseras: false,
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::LessEqual,
            sesgo: wgpu::DepthBiasState::default(),
            mezcla: None,
        });
        // Como las aristas, pero con mezcla: el lado negativo de cada eje es tenue.
        let pipeline_ejes = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_ejes",
            vs: "vs_linea",
            fs: "fs_linea",
            capa: capa_linea.clone(),
            topologia: wgpu::PrimitiveTopology::LineList,
            descartar_traseras: false,
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::LessEqual,
            sesgo: wgpu::DepthBiasState::default(),
            mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
        });
        // La grilla va última, sin escribir profundidad: no tapa a los ejes ni a las piezas.
        let pipeline_piso = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_piso",
            vs: "vs_linea",
            fs: "fs_piso",
            capa: capa_linea.clone(),
            topologia: wgpu::PrimitiveTopology::TriangleList,
            descartar_traseras: false,
            escribe_profundidad: false,
            comparacion: wgpu::CompareFunction::LessEqual,
            sesgo: wgpu::DepthBiasState::default(),
            mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
        });
        let pipeline_sombras = crear_pipeline_sombras(
            device,
            &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("garlopa_sombras"),
                bind_group_layouts: &[Some(&disposicion_grupo_sombras)],
                immediate_size: 0,
            }),
            &modulo,
            capa_cara,
        );
        let pipeline_grilla = fabrica.crear(&ConfigPipeline {
            etiqueta: "garlopa_grilla",
            vs: "vs_linea",
            fs: "fs_grilla",
            capa: capa_linea,
            topologia: wgpu::PrimitiveTopology::LineList,
            descartar_traseras: false,
            escribe_profundidad: false,
            comparacion: wgpu::CompareFunction::Less,
            sesgo: wgpu::DepthBiasState::default(),
            mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
        });

        let mut renderer = Self {
            muestras,
            pipeline_caras,
            pipeline_caras_transparentes,
            pipeline_aristas,
            pipeline_ejes,
            pipeline_grilla,
            pipeline_piso,
            pipeline_caras_cortadas,
            pipeline_caras_transparentes_cortadas,
            pipeline_aristas_cortadas,
            seccion: None,
            pipeline_sombras,
            grupo_sombras,
            muestreo_sombras,
            sombras,
            piso: None,
            caja_piso: None,
            modo: ModoVisor::default(),
            uniformes,
            disposicion_grupo,
            grupo,
            tabla,
            modelo: Capa::default(),
            moviles: Capa::default(),
            rayos_x: false,
            temporal_caras: None,
            temporal_aristas: None,
            grilla: None,
            ejes: None,
            estilo,
            objetivos: None,
        };
        renderer.poner_estilo(device, estilo);
        renderer
    }

    /// Muestras de antialiasing en uso (1 = sin MSAA).
    pub fn muestras(&self) -> u32 {
        self.muestras
    }

    /// La geometría del modelo. Sus piezas toman el color de [`Self::poner_colores`].
    pub fn poner_escena(&mut self, device: &wgpu::Device, escena: &Escena) {
        self.modelo = Capa::nueva(device, "garlopa_modelo", escena);
    }

    /// Lo que se mueve con el mouse, dibujado como parte del modelo (también en rayos X).
    pub fn poner_moviles(&mut self, device: &wgpu::Device, escena: &Escena) {
        self.moviles = Capa::nueva(device, "garlopa_moviles", escena);
    }

    /// Los colores de las piezas: la entrada `i` es la de los vértices con pieza `i + 1`.
    pub fn poner_colores(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        colores: &[ColoresPieza],
    ) {
        let filas = filas_para(colores.len());
        if filas > self.tabla.filas {
            // Crece con margen, para no recrearla con cada pieza nueva.
            self.tabla = TablaColores::nueva(device, filas.saturating_mul(2));
            self.rehacer_grupo(device);
        }
        let bytes = bytes_tabla(colores, filas);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.tabla.textura,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ANCHO_TABLA * 4),
                rows_per_image: Some(filas),
            },
            wgpu::Extent3d {
                width: ANCHO_TABLA,
                height: filas,
                depth_or_array_layers: 1,
            },
        );
    }

    fn rehacer_grupo(&mut self, device: &wgpu::Device) {
        self.grupo = crear_grupo(
            device,
            &self.disposicion_grupo,
            &self.uniformes,
            &self.tabla,
            &self.sombras,
            &self.muestreo_sombras,
        );
    }

    /// Técnico o realista, calidad y solo aristas.
    pub fn poner_modo(&mut self, device: &wgpu::Device, modo: ModoVisor) {
        self.modo = modo;
        let lado = if modo.realista {
            modo.calidad.lado_sombras()
        } else {
            None
        };
        if let Some(lado) = lado
            && lado != self.sombras.lado
        {
            self.sombras = MapaSombras::nuevo(device, lado);
            self.rehacer_grupo(device);
        }
    }

    /// Si este cuadro lleva sombras: modo realista, calidad media o alta, y sin rayos X
    /// (las piezas transparentes no tienen que tapar el sol).
    fn con_sombras(&self) -> bool {
        self.modo.realista
            && !self.rayos_x
            && !self.modo.solo_aristas
            && self.modo.calidad.lado_sombras() == Some(self.sombras.lado)
    }

    /// El plano de sección (o ninguno).
    pub fn poner_seccion(&mut self, seccion: Option<Seccion>) {
        self.seccion = seccion;
    }

    /// Rayos X: las caras de las piezas al final, transparentes (su opacidad viene en los
    /// colores).
    pub fn poner_rayos_x(&mut self, rayos_x: bool) {
        self.rayos_x = rayos_x;
    }

    /// Geometría provisoria (por ejemplo, la pieza que se está dibujando). Se reemplaza
    /// entera en cada llamada; con una escena vacía desaparece.
    pub fn poner_temporal(&mut self, device: &wgpu::Device, escena: &Escena) {
        self.temporal_caras = Malla::nueva(device, "garlopa_temporal_caras", &escena.caras);
        self.temporal_aristas = Malla::nueva(device, "garlopa_temporal_aristas", &escena.aristas);
    }

    pub fn poner_estilo(&mut self, device: &wgpu::Device, estilo: EstiloVisor) {
        self.estilo = estilo;
        self.grilla = Malla::nueva(device, "garlopa_grilla", &escena::lineas_grilla(&estilo));
        self.ejes = Malla::nueva(device, "garlopa_ejes", &escena::lineas_ejes(&estilo));
    }

    /// La textura con el último cuadro dibujado (formato [`FORMATO_COLOR`]).
    pub fn vista(&self) -> Option<&wgpu::TextureView> {
        self.objetivos.as_ref().map(|o| &o.vista_resuelta)
    }

    /// Dibuja la escena. Devuelve `true` si se tuvieron que crear texturas nuevas (por
    /// ejemplo, porque cambió el tamaño): en ese caso hay que volver a registrar
    /// [`Self::vista`] en la interfaz.
    pub fn renderizar(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tamano: [u32; 2],
        camara: &Camara,
    ) -> bool {
        let tamano = [tamano[0].max(1), tamano[1].max(1)];
        let recreadas = self.objetivos.as_ref().is_none_or(|o| o.tamano != tamano);
        if recreadas {
            self.objetivos = Some(crear_objetivos(device, tamano, self.muestras));
        }
        let Some(objetivos) = &self.objetivos else {
            return recreadas;
        };

        let aspecto = tamano[0] as f32 / tamano[1] as f32;
        let base = camara.base();
        let luz = (-base.adelante + base.arriba * 0.5 + base.derecha * 0.35).normalize();
        let inicio_desvanecido = (camara.distancia * 1.5).max(2_000.0);
        let fin_desvanecido = (inicio_desvanecido * 2.5).min(escena::MEDIO_LADO_GRILLA);
        let caja = unir_cajas(self.modelo.caja, self.moviles.caja);
        let sombras = self.con_sombras() && caja.is_some();
        if self.modo.realista && caja != self.caja_piso {
            self.caja_piso = caja;
            self.piso = caja.and_then(|c| {
                let (vertices, datos) = piso_para(c);
                Malla::nueva(device, "garlopa_piso", &vertices).map(|m| (m, datos))
            });
        }
        let ojo = camara.ojo();
        let sol = SOL.normalize();
        let globales = Globales {
            vista_proyeccion: camara.matriz_vista_proyeccion(aspecto).to_cols_array_2d(),
            sombra_vp: caja
                .map(matriz_sombras)
                .unwrap_or(Mat4::IDENTITY)
                .to_cols_array_2d(),
            luz: [luz.x, luz.y, luz.z, 0.0],
            grilla: [
                camara.pivote.x,
                camara.pivote.y,
                inicio_desvanecido.min(fin_desvanecido * 0.8),
                fin_desvanecido,
            ],
            ojo: [ojo.x, ojo.y, ojo.z, 0.0],
            sol: [sol.x, sol.y, sol.z, 0.0],
            modo: [
                if self.modo.realista { 1.0 } else { 0.0 },
                if sombras { 1.0 } else { 0.0 },
                1.0 / self.sombras.lado as f32,
                if self.modo.calidad == Calidad::Alta {
                    1.0
                } else {
                    0.0
                },
            ],
            piso: self.piso.as_ref().map_or([0.0; 4], |(_, d)| *d),
            seccion: self.seccion.map_or([0.0, 0.0, 0.0, 1.0], |s| {
                [s.normal.x, s.normal.y, s.normal.z, s.distancia]
            }),
            color_seccion: COLOR_SECCION,
        };
        queue.write_buffer(&self.uniformes, 0, bytemuck::bytes_of(&globales));

        let [r, g, b, a] = self.estilo.fondo.map(f64::from);
        let (vista_color, resolver_en) = match &objetivos.color_msaa {
            Some(msaa) => (msaa, Some(&objetivos.vista_resuelta)),
            None => (&objetivos.vista_resuelta, None),
        };

        let mut codificador = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("garlopa_visor"),
        });
        if sombras {
            let mut pass = codificador.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("garlopa_sombras"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.sombras.vista,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline_sombras);
            pass.set_bind_group(0, &self.grupo_sombras, &[]);
            for malla in [
                &self.modelo.caras,
                &self.moviles.caras,
                &self.modelo.herrajes,
                &self.moviles.herrajes,
            ]
            .into_iter()
            .flatten()
            {
                malla.dibujar(&mut pass);
            }
        }
        {
            let mut pass = codificador.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("garlopa_visor"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: vista_color,
                    depth_slice: None,
                    resolve_target: resolver_en,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &objetivos.profundidad,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.grupo, &[]);
            // Orden normal: caras y herrajes, ejes, aristas (con LessEqual les ganan a los
            // ejes donde coinciden, como en SketchUp) y la grilla al final, sin escribir
            // profundidad. En rayos X las caras de las piezas pasan al final, transparentes:
            // los herrajes y las aristas de atrás se ven a través.
            let cortado = self.seccion.is_some();
            let pipeline_piezas = match (self.rayos_x, cortado) {
                (true, false) => &self.pipeline_caras_transparentes,
                (true, true) => &self.pipeline_caras_transparentes_cortadas,
                (false, false) => &self.pipeline_caras,
                (false, true) => &self.pipeline_caras_cortadas,
            };
            // Los herrajes y las aristas del modelo también se cortan; la vista previa, los
            // ejes y la grilla no.
            let (pipeline_herrajes, pipeline_aristas_modelo) = if cortado {
                (
                    &self.pipeline_caras_cortadas,
                    &self.pipeline_aristas_cortadas,
                )
            } else {
                (&self.pipeline_caras, &self.pipeline_aristas)
            };
            let sin_caras: Option<Malla> = None;
            let (caras_modelo, caras_moviles) = if self.modo.solo_aristas {
                (&sin_caras, &sin_caras)
            } else {
                (&self.modelo.caras, &self.moviles.caras)
            };
            let piezas = [
                (pipeline_piezas, caras_modelo),
                (pipeline_piezas, caras_moviles),
            ];
            let (antes, despues): (&[_], &[_]) = if self.rayos_x {
                (&[], &piezas)
            } else {
                (&piezas, &[])
            };
            for (pipeline, malla) in antes
                .iter()
                .chain(&[
                    (pipeline_herrajes, &self.modelo.herrajes),
                    (pipeline_herrajes, &self.moviles.herrajes),
                    (&self.pipeline_caras, &self.temporal_caras),
                    (&self.pipeline_ejes, &self.ejes),
                    (pipeline_aristas_modelo, &self.modelo.aristas),
                    (pipeline_aristas_modelo, &self.moviles.aristas),
                    (&self.pipeline_aristas, &self.temporal_aristas),
                ])
                .chain(despues)
                .chain(&[(&self.pipeline_grilla, &self.grilla)])
            {
                if let Some(malla) = malla {
                    pass.set_pipeline(pipeline);
                    malla.dibujar(&mut pass);
                }
            }
            // La sombra en el piso, encima de la grilla.
            if sombras && let Some((malla, _)) = &self.piso {
                pass.set_pipeline(&self.pipeline_piso);
                malla.dibujar(&mut pass);
            }
        }
        queue.submit([codificador.finish()]);
        recreadas
    }
}

fn crear_grupo(
    device: &wgpu::Device,
    disposicion: &wgpu::BindGroupLayout,
    uniformes: &wgpu::Buffer,
    tabla: &TablaColores,
    sombras: &MapaSombras,
    muestreo_sombras: &wgpu::Sampler,
) -> wgpu::BindGroup {
    let vista_tabla = tabla
        .textura
        .create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("garlopa_globales"),
        layout: disposicion,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniformes.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&vista_tabla),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&sombras.vista),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(muestreo_sombras),
            },
        ],
    })
}

/// El pase de sombras: solo profundidad, sin MSAA, con sesgo para que las caras no se
/// hagan sombra a sí mismas.
fn crear_pipeline_sombras(
    device: &wgpu::Device,
    disposicion: &wgpu::PipelineLayout,
    modulo: &wgpu::ShaderModule,
    capa: wgpu::VertexBufferLayout<'_>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("garlopa_sombras"),
        layout: Some(disposicion),
        vertex: wgpu::VertexState {
            module: modulo,
            entry_point: Some("vs_sombra"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(capa)],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: FORMATO_SOMBRAS,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 2.0,
                clamp: 0.0,
            },
        }),
        multisample: wgpu::MultisampleState::default(),
        // Sin color: solo descarta lo que saca el plano de sección.
        fragment: Some(wgpu::FragmentState {
            module: modulo,
            entry_point: Some("fs_sombra"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// 4x MSAA si la placa lo soporta para color y profundidad; si no, sin antialiasing.
fn muestras_soportadas(adapter: &wgpu::Adapter) -> u32 {
    let soporta = |formato| {
        adapter
            .get_texture_format_features(formato)
            .flags
            .sample_count_supported(MUESTRAS_DESEADAS)
    };
    if soporta(FORMATO_COLOR) && soporta(FORMATO_PROFUNDIDAD) {
        MUESTRAS_DESEADAS
    } else {
        log::warn!("La placa no soporta MSAA x{MUESTRAS_DESEADAS}: el visor va sin antialiasing.");
        1
    }
}

fn crear_objetivos(device: &wgpu::Device, tamano: [u32; 2], muestras: u32) -> Objetivos {
    let extension = wgpu::Extent3d {
        width: tamano[0],
        height: tamano[1],
        depth_or_array_layers: 1,
    };
    let textura = |etiqueta, formato, muestras, uso| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(etiqueta),
            size: extension,
            mip_level_count: 1,
            sample_count: muestras,
            dimension: wgpu::TextureDimension::D2,
            format: formato,
            usage: uso,
            view_formats: &[],
        })
    };
    let vista = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());

    let resuelta = textura(
        "garlopa_visor_color",
        FORMATO_COLOR,
        1,
        wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
    );
    let color_msaa = (muestras > 1).then(|| {
        vista(&textura(
            "garlopa_visor_color_msaa",
            FORMATO_COLOR,
            muestras,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        ))
    });
    let profundidad = vista(&textura(
        "garlopa_visor_profundidad",
        FORMATO_PROFUNDIDAD,
        muestras,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    ));
    Objetivos {
        tamano,
        color_msaa,
        vista_resuelta: vista(&resuelta),
        _resuelta: resuelta,
        profundidad,
    }
}

struct FabricaPipelines<'a> {
    device: &'a wgpu::Device,
    disposicion: &'a wgpu::PipelineLayout,
    modulo: &'a wgpu::ShaderModule,
    muestras: u32,
}

struct ConfigPipeline<'a> {
    etiqueta: &'a str,
    vs: &'a str,
    fs: &'a str,
    capa: wgpu::VertexBufferLayout<'a>,
    topologia: wgpu::PrimitiveTopology,
    descartar_traseras: bool,
    escribe_profundidad: bool,
    comparacion: wgpu::CompareFunction,
    sesgo: wgpu::DepthBiasState,
    mezcla: Option<wgpu::BlendState>,
}

impl FabricaPipelines<'_> {
    fn crear(&self, c: &ConfigPipeline<'_>) -> wgpu::RenderPipeline {
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(c.etiqueta),
                layout: Some(self.disposicion),
                vertex: wgpu::VertexState {
                    module: self.modulo,
                    entry_point: Some(c.vs),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[Some(c.capa.clone())],
                },
                primitive: wgpu::PrimitiveState {
                    topology: c.topologia,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: c.descartar_traseras.then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: FORMATO_PROFUNDIDAD,
                    depth_write_enabled: Some(c.escribe_profundidad),
                    depth_compare: Some(c.comparacion),
                    stencil: wgpu::StencilState::default(),
                    bias: c.sesgo,
                }),
                multisample: wgpu::MultisampleState {
                    count: self.muestras,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: self.modulo,
                    entry_point: Some(c.fs),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: FORMATO_COLOR,
                        blend: c.mezcla,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_tabla_crece_de_a_filas() {
        // 511 piezas + la entrada libre = 1024 texeles: una fila justa.
        assert_eq!(filas_para(0), 1);
        assert_eq!(filas_para(511), 1);
        assert_eq!(filas_para(512), 2);
    }

    #[test]
    fn cada_pieza_ocupa_dos_texeles_desde_la_entrada_1() {
        let colores = [ColoresPieza {
            cara: [1.0, 0.0, 0.0, 0.25],
            arista: [0.0, 0.0, 1.0, 1.0],
        }];
        let b = bytes_tabla(&colores, 1);
        assert_eq!(b.len(), ANCHO_TABLA as usize * 4);
        // Texeles 0 y 1 (sin pieza) vacíos; 2 la cara y 3 la arista de la pieza 1.
        assert_eq!(&b[0..8], &[0; 8]);
        assert_eq!(&b[8..12], &[255, 0, 0, 64]);
        assert_eq!(&b[12..16], &[0, 0, 255, 255]);
    }
}
