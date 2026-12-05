//! Renderer del visor en modo técnico.
//!
//! Dibuja en una textura propia (con su buffer de profundidad y MSAA si la placa lo permite),
//! que después la interfaz muestra como una imagen. Así el 3D no depende del render pass de
//! egui (ver docs/DECISIONES.md).

use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt as _;

use crate::camara::Camara;
use crate::escena::{self, Escena, EstiloVisor, VerticeCara, VerticeLinea};

/// Formato que exige egui-wgpu para las texturas propias que se muestran en la interfaz.
pub const FORMATO_COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const FORMATO_PROFUNDIDAD: wgpu::TextureFormat = wgpu::TextureFormat::Depth24Plus;
const MUESTRAS_DESEADAS: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globales {
    vista_proyeccion: [[f32; 4]; 4],
    luz: [f32; 4],
    grilla: [f32; 4],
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
    uniformes: wgpu::Buffer,
    grupo: wgpu::BindGroup,
    caras: Option<Malla>,
    aristas: Option<Malla>,
    herrajes: Option<Malla>,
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
        let grupo = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("garlopa_globales"),
            layout: &disposicion_grupo,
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
        let atributos_cara =
            wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4];
        let atributos_linea = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];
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
            capa: capa_cara,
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
            uniformes,
            grupo,
            caras: None,
            aristas: None,
            herrajes: None,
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

    pub fn poner_escena(&mut self, device: &wgpu::Device, escena: &Escena) {
        self.caras = Malla::nueva(device, "garlopa_caras", &escena.caras);
        self.aristas = Malla::nueva(device, "garlopa_aristas", &escena.aristas);
        self.herrajes = Malla::nueva(device, "garlopa_herrajes", &escena.herrajes);
        self.rayos_x = escena.rayos_x;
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
        let globales = Globales {
            vista_proyeccion: camara.matriz_vista_proyeccion(aspecto).to_cols_array_2d(),
            luz: [luz.x, luz.y, luz.z, 0.0],
            grilla: [
                camara.pivote.x,
                camara.pivote.y,
                inicio_desvanecido.min(fin_desvanecido * 0.8),
                fin_desvanecido,
            ],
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
            let (caras_opacas, caras_transparentes) = if self.rayos_x {
                (&None, &self.caras)
            } else {
                (&self.caras, &None)
            };
            for (pipeline, malla) in [
                (&self.pipeline_caras, caras_opacas),
                (&self.pipeline_caras, &self.herrajes),
                (&self.pipeline_caras, &self.temporal_caras),
                (&self.pipeline_ejes, &self.ejes),
                (&self.pipeline_aristas, &self.aristas),
                (&self.pipeline_aristas, &self.temporal_aristas),
                (&self.pipeline_caras_transparentes, caras_transparentes),
                (&self.pipeline_grilla, &self.grilla),
            ] {
                if let Some(malla) = malla {
                    pass.set_pipeline(pipeline);
                    malla.dibujar(&mut pass);
                }
            }
        }
        queue.submit([codificador.finish()]);
        recreadas
    }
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
