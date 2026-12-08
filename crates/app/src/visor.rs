//! Pestaña del visor 3D: maneja el mouse (cámara estilo SketchUp y herramientas), le pide
//! el cuadro al renderer y lo muestra como una imagen dentro de la interfaz.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Color32, CursorIcon, PointerButton, Pos2, Rect, Sense};
use geometria::cache::CacheMallas;
use geometria::picking::Rayo;
use glam::Vec2;
use nucleo::{IdPieza, IdUnion};
use render::{Camara, ColoresPieza, Escena, EstiloVisor, ModoVisor, RendererVisor, Seccion, Vista};

use crate::arrastre::ArrastreContinuo;
use crate::cadenas as t;
use crate::documento::Documento;
use crate::editor_union::EditorUnion;
use crate::escena_modelo::{self, GeometriaModelo, color};
use crate::escena_simulacion::EscenaSimulacion;
use crate::herramientas::{EntradaVisor, Herramienta, Proyector, TeclaEje};
use crate::tema::Paleta;

/// Radianes que gira la cámara por cada punto que se mueve el mouse al orbitar.
const SENSIBILIDAD_ORBITA: f32 = 0.006;
/// Cuánto acerca la rueda: factor = e^(-desplazamiento × esto).
const SENSIBILIDAD_ZOOM: f32 = 0.0025;
/// Al encuadrar, cuánto se agranda la caja para que no quede pegada a los bordes.
const MARGEN_ENCUADRE: f32 = 1.15;

/// Cada cuánto se rearma la escena mientras el hilo de CSG sigue entregando piezas.
const REARMAR_MIENTRAS_CORTA: Duration = Duration::from_millis(250);

/// De qué depende la geometría del modelo (ver [`escena_modelo::geometria_del_proyecto`]).
#[derive(Clone, Debug, PartialEq, Eq)]
struct ClaveGeometria {
    modelo: u64,
    reemplazadas: BTreeSet<IdPieza>,
    tiradores_rojos: BTreeSet<nucleo::IdTirador>,
    previa: Option<IdUnion>,
    sin_herrajes: BTreeSet<IdUnion>,
    flechas_veta: bool,
}

/// Acciones de cámara que vienen de menús, botones o atajos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccionCamara {
    Vista(Vista),
    AlternarProyeccion,
    ZoomATodo,
    ZoomASeleccion,
}

/// Datos para el panel de rendimiento (F12).
#[derive(Clone, Debug, Default)]
pub struct InfoVisor {
    pub placa: String,
    pub backend: String,
    pub tamano_px: [u32; 2],
    pub muestras: u32,
    /// Tiempo de CPU del último render 3D, en milisegundos.
    pub ms_render: f32,
    /// Tiempo de CPU en rearmar la geometría la última vez que cambió el modelo.
    pub ms_escena: f32,
    /// Tiempo de CPU en rearmar los colores y lo que se mueve (con cada cambio de
    /// selección, de lo resaltado o de la herramienta).
    pub ms_colores: f32,
    /// Tiempo del último corte CSG de una pieza (en el hilo aparte).
    pub ms_csg: f32,
    pub piezas: usize,
    pub triangulos: usize,
}

pub struct Visor {
    camara: Camara,
    estilo: EstiloVisor,
    renderer: Option<RendererVisor>,
    textura: Option<egui::TextureId>,
    /// Geometría del modelo ya armada, y de qué estado del modelo salió.
    geometria: GeometriaModelo,
    clave_geometria: Option<ClaveGeometria>,
    geometria_pendiente: bool,
    /// Colores de las piezas y lo que se mueve con el mouse, y de qué versión del
    /// documento (incluye la selección) y de la herramienta salieron.
    colores: Vec<ColoresPieza>,
    moviles: Escena,
    rayos_x_escena: bool,
    version_escena: Option<(u64, (u8, u64), bool)>,
    /// Mallas cortadas de las piezas con uniones.
    cache: CacheMallas,
    /// Ubicar a mano los elementos de la unión que se edita.
    editor: EditorUnion,
    /// Llegaron mallas cortadas que todavía no están en la escena.
    mallas_nuevas: bool,
    /// Cuándo se armó la escena por última vez.
    armada: Instant,
    rayos_x: bool,
    colores_pendientes: bool,
    /// Versión de la vista previa de la herramienta que está en el renderer.
    version_previa: Option<(u8, u64)>,
    previa: Escena,
    previa_pendiente: bool,
    estilo_pendiente: bool,
    redibujar: bool,
    aspecto: f32,
    info: InfoVisor,
    /// Dónde quedó el visor en el último cuadro (para ubicar el panel de rendimiento).
    rect: Option<Rect>,
    /// Orbitar y desplazar sin que el mouse se trabe en el borde.
    arrastre: ArrastreContinuo,
    /// Las piezas cargadas deformadas y con el mapa de colores («Ver simulación»).
    simulacion: Option<EscenaSimulacion>,
    /// La animación del vuelco: el cuadro y todas las piezas en su lugar de ese cuadro.
    vuelco: Option<(usize, Vec<nucleo::Pieza>)>,
    /// Técnico o realista, calidad y solo aristas.
    modo: ModoVisor,
    modo_pendiente: bool,
    /// Flechas con la dirección de la veta sobre las piezas.
    flechas_veta: bool,
    /// El plano de sección: lo de un lado no se dibuja ni se puede señalar.
    seccion: Option<Seccion>,
}

impl Visor {
    pub fn new(paleta: &Paleta) -> Self {
        Self {
            camara: Camara::default(),
            estilo: estilo_desde(paleta),
            renderer: None,
            textura: None,
            geometria: GeometriaModelo::default(),
            clave_geometria: None,
            geometria_pendiente: true,
            colores: Vec::new(),
            moviles: Escena::default(),
            rayos_x_escena: false,
            version_escena: None,
            cache: CacheMallas::new(),
            editor: EditorUnion::default(),
            mallas_nuevas: false,
            armada: Instant::now(),
            rayos_x: false,
            colores_pendientes: true,
            version_previa: None,
            previa: Escena::default(),
            previa_pendiente: false,
            estilo_pendiente: true,
            redibujar: true,
            aspecto: 16.0 / 9.0,
            info: InfoVisor::default(),
            rect: None,
            arrastre: ArrastreContinuo::default(),
            simulacion: None,
            vuelco: None,
            modo: ModoVisor::default(),
            modo_pendiente: true,
            flechas_veta: false,
            seccion: None,
        }
    }

    /// Pone (o saca) el plano de sección.
    pub fn poner_seccion(&mut self, seccion: Option<Seccion>) {
        if seccion != self.seccion {
            self.seccion = seccion;
            self.redibujar = true;
        }
    }

    pub fn modo(&self) -> ModoVisor {
        self.modo
    }

    pub fn poner_modo(&mut self, modo: ModoVisor) {
        if modo != self.modo {
            self.modo = modo;
            self.modo_pendiente = true;
            self.redibujar = true;
        }
    }

    pub fn flechas_veta(&self) -> bool {
        self.flechas_veta
    }

    pub fn alternar_flechas_veta(&mut self) {
        self.flechas_veta = !self.flechas_veta;
        self.version_escena = None;
        self.redibujar = true;
    }

    /// El cuadro de la animación del vuelco que se está mostrando.
    pub fn cuadro_vuelco(&self) -> Option<usize> {
        self.vuelco.as_ref().map(|v| v.0)
    }

    /// Pone (o saca) un cuadro de la animación del vuelco: las piezas se dibujan en su
    /// lugar de ese cuadro, en lugar del suyo.
    pub fn poner_vuelco(&mut self, v: Option<(usize, Vec<nucleo::Pieza>)>) {
        if self.cuadro_vuelco() != v.as_ref().map(|v| v.0) {
            self.vuelco = v;
            self.version_escena = None;
        }
    }

    /// Pone (o saca) la simulación en el visor: se dibuja en lugar de las piezas cargadas.
    pub fn poner_simulacion(&mut self, s: Option<EscenaSimulacion>) {
        self.simulacion = s;
        self.version_escena = None;
    }

    /// De qué resultado y exageración es la simulación que se ve.
    pub fn clave_simulacion(&self) -> Option<(u64, u64)> {
        self.simulacion.as_ref().map(|s| s.clave)
    }

    pub fn camara(&self) -> &Camara {
        &self.camara
    }

    pub fn info(&self) -> &InfoVisor {
        &self.info
    }

    pub fn rect(&self) -> Option<Rect> {
        self.rect
    }

    pub fn editor(&mut self) -> &mut EditorUnion {
        &mut self.editor
    }

    pub fn editor_ref(&self) -> &EditorUnion {
        &self.editor
    }

    pub fn rayos_x(&self) -> bool {
        self.rayos_x
    }

    pub fn alternar_rayos_x(&mut self) {
        self.rayos_x = !self.rayos_x;
    }

    /// Se llama al cambiar de tema.
    pub fn poner_paleta(&mut self, paleta: &Paleta) {
        self.estilo = estilo_desde(paleta);
        self.estilo_pendiente = true;
        self.version_escena = None;
        self.version_previa = None;
        self.redibujar = true;
    }

    pub fn aplicar(&mut self, accion: AccionCamara, doc: &Documento) {
        match accion {
            AccionCamara::Vista(vista) => self.camara.poner_vista(vista),
            AccionCamara::AlternarProyeccion => self.camara.alternar_proyeccion(),
            AccionCamara::ZoomATodo => {
                if let Some(caja) = doc.proyecto.caja_envolvente() {
                    self.encuadrar(caja);
                }
            }
            AccionCamara::ZoomASeleccion => {
                if let Some(caja) = doc.proyecto.caja_de_piezas(doc.seleccion()) {
                    self.encuadrar(caja);
                }
            }
        }
        self.redibujar = true;
    }

    fn encuadrar(&mut self, (min, max): (glam::DVec3, glam::DVec3)) {
        let (min, max) = (min.as_vec3(), max.as_vec3());
        let centro = (min + max) * 0.5;
        let medio = (max - min) * 0.5 * MARGEN_ENCUADRE;
        self.camara
            .encuadrar(centro - medio, centro + medio, self.aspecto);
    }

    /// Dibuja el visor ocupando todo el espacio disponible.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        paleta: &Paleta,
        doc: &mut Documento,
        herramienta: &mut Herramienta,
    ) {
        let rect = ui.available_rect_before_wrap();
        let respuesta = ui.allocate_rect(rect, Sense::click_and_drag());
        self.rect = Some(rect);
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }
        self.aspecto = rect.width() / rect.height();
        self.manejar_camara(ui, &respuesta, rect);
        let proyector = Proyector::new(self.camara.matriz_vista_proyeccion(self.aspecto), rect);
        self.manejar_herramienta(ui, &respuesta, rect, proyector, doc, herramienta);

        // Si el hilo de CSG terminó alguna pieza, hay que rearmar la escena.
        // Mientras sigan llegando (al abrir un proyecto grande), se rearma cada tanto y no
        // con cada pieza: rearmar todo cuesta varios milisegundos.
        if self.cache.recibir() {
            self.mallas_nuevas = true;
            self.info.ms_csg = self.cache.ultima_duracion().as_secs_f32() * 1000.0;
        }
        if self.mallas_nuevas
            && (!self.cache.trabajando() || self.armada.elapsed() >= REARMAR_MIENTRAS_CORTA)
        {
            self.mallas_nuevas = false;
            self.clave_geometria = None;
            self.version_escena = None;
        }
        // ¿Cambió el modelo, la selección, lo resaltado, la vista previa o los rayos X?
        let clave_escena = (doc.version(), herramienta.clave_escena(), self.rayos_x);
        if self.version_escena != Some(clave_escena) {
            let mut ajustes = herramienta.ajustes_escena(doc);
            // Los cajones y puertas abiertos se dibujan movidos (si la herramienta no los
            // está moviendo ya).
            // Con la animación del vuelco, todo el mueble va en su lugar del cuadro.
            let abiertas = match &self.vuelco {
                Some((_, piezas)) => piezas.clone(),
                None => doc.piezas_abiertas(),
            };
            for p in abiertas {
                if ajustes.reemplazadas.insert(p.id) {
                    ajustes.abiertas.push(p);
                }
            }
            // Lo que choca con lo abierto, en rojo.
            let chocando = if self.vuelco.is_some() {
                &BTreeSet::new()
            } else {
                doc.chocando()
            };
            for c in chocando {
                match c {
                    simulacion::choques::Cosa::Pieza(id) => {
                        ajustes.rojas.insert(*id);
                    }
                    simulacion::choques::Cosa::Tirador(id) => {
                        ajustes.tiradores_rojos.insert(*id);
                    }
                    // La pared no se pinta: se ve la puerta o el cajón en rojo.
                    simulacion::choques::Cosa::Habitacion(_) => {}
                }
            }
            if let Some(s) = &self.simulacion {
                ajustes.reemplazadas.extend(s.ocultas.iter().copied());
            }
            // La geometría se rearma solo si cambió el modelo, qué piezas se están moviendo
            // o qué unión se ve como vista previa. Elegir o resaltar cambia solo los colores.
            let sin_herrajes = self
                .simulacion
                .as_ref()
                .map(|s| s.uniones_coloreadas.clone())
                .unwrap_or_default();
            let clave_geometria = ClaveGeometria {
                modelo: doc.modelo(),
                reemplazadas: ajustes.reemplazadas.clone(),
                tiradores_rojos: ajustes.tiradores_rojos.clone(),
                previa: doc.previa_union().map(|u| u.id),
                sin_herrajes: sin_herrajes.clone(),
                flechas_veta: self.flechas_veta,
            };
            if self.clave_geometria.as_ref() != Some(&clave_geometria) {
                let inicio = Instant::now();
                self.geometria = escena_modelo::geometria_del_proyecto(
                    doc,
                    &ajustes.reemplazadas,
                    &ajustes.tiradores_rojos,
                    &sin_herrajes,
                    self.flechas_veta,
                    escena_modelo::color(paleta.acento),
                    &mut self.cache,
                );
                self.info.ms_escena = inicio.elapsed().as_secs_f32() * 1000.0;
                self.armada = Instant::now();
                self.clave_geometria = Some(clave_geometria);
                self.geometria_pendiente = true;
            }
            let inicio = Instant::now();
            let transparente = self.simulacion.as_ref().is_some_and(|s| s.transparente);
            let rayos_x = escena_modelo::con_rayos_x(doc, self.rayos_x || transparente);
            self.colores = escena_modelo::colores_del_proyecto(
                doc,
                paleta,
                &self.geometria,
                &ajustes,
                rayos_x,
            );
            self.moviles = escena_modelo::moviles(
                doc,
                paleta,
                &self.geometria,
                &ajustes,
                rayos_x,
                &mut self.cache,
            );
            if let Some(s) = &self.simulacion {
                self.moviles.extender(&s.escena);
            }
            self.rayos_x_escena = rayos_x;
            self.info.ms_colores = inicio.elapsed().as_secs_f32() * 1000.0;
            let escena = &self.geometria.escena;
            self.info.piezas = doc.proyecto.piezas.len();
            self.info.triangulos = (escena.caras.len()
                + escena.herrajes.len()
                + self.moviles.caras.len()
                + self.moviles.herrajes.len())
                / 3;
            self.version_escena = Some(clave_escena);
            self.colores_pendientes = true;
            self.redibujar = true;
        }
        let clave_previa = herramienta.clave_vista_previa();
        if self.version_previa != Some(clave_previa) {
            self.previa = herramienta.vista_previa(doc, paleta);
            self.version_previa = Some(clave_previa);
            self.previa_pendiente = true;
            self.redibujar = true;
        }

        // Mientras el hilo corta piezas, mirar de nuevo en el próximo cuadro.
        if self.cache.trabajando() {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }

        let Some(estado) = frame.wgpu_render_state() else {
            mensaje_centrado(ui, rect, paleta, t::ERROR_VISOR_SIN_GPU);
            return;
        };

        let renderer = self.renderer.get_or_insert_with(|| {
            let info = estado.adapter.get_info();
            self.info.placa = info.name;
            self.info.backend = format!("{:?}", info.backend);
            RendererVisor::new(&estado.device, &estado.adapter, self.estilo)
        });
        self.info.muestras = renderer.muestras();
        if self.estilo_pendiente {
            renderer.poner_estilo(&estado.device, self.estilo);
            self.estilo_pendiente = false;
        }
        if self.modo_pendiente {
            renderer.poner_modo(&estado.device, self.modo);
            self.modo_pendiente = false;
        }
        if self.geometria_pendiente {
            renderer.poner_escena(&estado.device, &self.geometria.escena);
            self.geometria_pendiente = false;
        }
        if self.colores_pendientes {
            renderer.poner_colores(&estado.device, &estado.queue, &self.colores);
            renderer.poner_moviles(&estado.device, &self.moviles);
            renderer.poner_rayos_x(self.rayos_x_escena);
            self.colores_pendientes = false;
        }
        renderer.poner_seccion(self.seccion);
        if self.previa_pendiente {
            renderer.poner_temporal(&estado.device, &self.previa);
            self.previa_pendiente = false;
        }

        let ppp = ui.ctx().pixels_per_point();
        let tamano = [
            (rect.width() * ppp).round().max(1.0) as u32,
            (rect.height() * ppp).round().max(1.0) as u32,
        ];
        if self.redibujar || tamano != self.info.tamano_px || self.textura.is_none() {
            let inicio = Instant::now();
            let recreadas =
                renderer.renderizar(&estado.device, &estado.queue, tamano, &self.camara);
            self.info.ms_render = inicio.elapsed().as_secs_f32() * 1000.0;
            self.info.tamano_px = tamano;
            self.redibujar = false;

            if (recreadas || self.textura.is_none())
                && let Some(vista) = renderer.vista()
            {
                let mut egui_renderer = estado.renderer.write();
                match self.textura {
                    Some(id) => egui_renderer.update_egui_texture_from_wgpu_texture(
                        &estado.device,
                        vista,
                        wgpu::FilterMode::Nearest,
                        id,
                    ),
                    None => {
                        self.textura = Some(egui_renderer.register_native_texture(
                            &estado.device,
                            vista,
                            wgpu::FilterMode::Nearest,
                        ));
                    }
                }
            }
        }

        if let Some(id) = self.textura {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            ui.painter().image(id, rect, uv, Color32::WHITE);
        }
        let painter = ui.painter_at(rect);
        crate::anotaciones::dibujar(&painter, paleta, &proyector, doc);
        let cargas: Vec<_> = doc
            .proyecto
            .cargas
            .values()
            .filter_map(|c| {
                let p = doc.proyecto.pieza(c.pieza)?;
                doc.proyecto.se_ve(p).then_some((c, p))
            })
            .collect();
        crate::dibujo_cargas::dibujar(&painter, paleta, &proyector, &cargas);
        herramienta.dibujar_encima(&painter, paleta, &proyector);
        self.editor
            .dibujar_encima(&painter, paleta, &proyector, doc);
    }

    /// Rayo del modelo que pasa por un punto de la pantalla.
    fn rayo(&self, p: Pos2, rect: Rect) -> Rayo {
        let ndc = Vec2::new(
            (p.x - rect.left()) / rect.width() * 2.0 - 1.0,
            1.0 - (p.y - rect.top()) / rect.height() * 2.0,
        );
        let (origen, direccion) = self.camara.rayo(ndc, self.aspecto);
        let rayo = Rayo::nuevo(origen.as_dvec3(), direccion.as_dvec3());
        match self.seccion {
            Some(s) => rayo_cortado(rayo, s),
            None => rayo,
        }
    }

    fn manejar_herramienta(
        &mut self,
        ui: &egui::Ui,
        respuesta: &egui::Response,
        rect: Rect,
        proyector: Proyector,
        doc: &mut Documento,
        herramienta: &mut Herramienta,
    ) {
        let (ctrl, shift, origen_presion) = ui.input(|i| {
            (
                i.modifiers.command,
                i.modifiers.shift,
                i.pointer.press_origin(),
            )
        });
        // Flechas: bloqueo de eje (no mientras se escribe en un campo de texto).
        let tecla_eje = if ui.ctx().text_edit_focused() {
            None
        } else {
            ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowRight) {
                    Some(TeclaEje::Eje(0))
                } else if i.key_pressed(egui::Key::ArrowLeft) {
                    Some(TeclaEje::Eje(1))
                } else if i.key_pressed(egui::Key::ArrowUp) {
                    Some(TeclaEje::Eje(2))
                } else if i.key_pressed(egui::Key::ArrowDown) {
                    Some(TeclaEje::Libre)
                } else {
                    None
                }
            })
        };
        let puntero = respuesta.hover_pos().or_else(|| {
            // Durante un arrastre el puntero puede salir del visor: se sigue usando.
            respuesta
                .dragged_by(PointerButton::Primary)
                .then(|| ui.input(|i| i.pointer.latest_pos()))
                .flatten()
        });
        let inicio_arrastre = respuesta
            .drag_started_by(PointerButton::Primary)
            .then_some(origen_presion)
            .flatten();
        let entrada = EntradaVisor {
            rayo: puntero.map(|p| self.rayo(p, rect)),
            puntero,
            clic: respuesta.clicked_by(PointerButton::Primary),
            inicio_arrastre,
            rayo_inicio_arrastre: inicio_arrastre.map(|p| self.rayo(p, rect)),
            arrastrando: respuesta.dragged_by(PointerButton::Primary),
            fin_arrastre: respuesta.drag_stopped_by(PointerButton::Primary),
            ctrl,
            shift,
            doble_clic: respuesta.double_clicked_by(PointerButton::Primary),
            tecla_eje,
            proyector,
            mallas: Arc::clone(&self.geometria.mallas),
        };
        // Si se está editando una unión, el editor tiene prioridad sobre sus elementos.
        let usado = self.editor.manejar(&entrada, doc);
        if !usado {
            herramienta.manejar(&entrada, doc);
        }
        if respuesta.hovered() && !self.arrastre.activo() {
            let cursor = if self.editor.ofrece_algo() {
                CursorIcon::Grab
            } else {
                herramienta.cursor()
            };
            ui.ctx().set_cursor_icon(cursor);
        }
    }

    fn manejar_camara(&mut self, ui: &egui::Ui, respuesta: &egui::Response, rect: Rect) {
        let shift = ui.input(|i| i.modifiers.shift);

        // Botón del medio: orbitar. Shift + botón del medio: desplazar (como SketchUp).
        // El arrastre es continuo: el mouse no se traba al llegar al borde.
        if respuesta.dragged_by(PointerButton::Middle) {
            let delta = self.arrastre.actualizar(ui.ctx(), rect);
            // El puntero no se ve mientras se orbita o se desplaza: no distrae y no se nota
            // cuando da la vuelta al borde.
            ui.ctx().set_cursor_icon(CursorIcon::None);
            if shift {
                self.camara
                    .desplazar(Vec2::new(delta.x, delta.y), rect.height());
            } else {
                let pivote = self.camara.pivote;
                self.camara.orbitar(
                    -delta.x * SENSIBILIDAD_ORBITA,
                    delta.y * SENSIBILIDAD_ORBITA,
                    pivote,
                );
            }
            if delta != egui::Vec2::ZERO {
                self.redibujar = true;
            }
        } else if self.arrastre.activo() {
            self.arrastre.terminar(ui.ctx());
        }

        // Rueda: zoom hacia el cursor. También gesto de pellizco / Ctrl + rueda.
        if respuesta.hovered() {
            let (desplazamiento, zoom) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let mut factor = (-desplazamiento * SENSIBILIDAD_ZOOM).exp();
            if zoom > 0.0 {
                factor /= zoom;
            }
            if (factor - 1.0).abs() > 1e-6 {
                let cursor = respuesta.hover_pos().unwrap_or(rect.center());
                let ndc = Vec2::new(
                    (cursor.x - rect.left()) / rect.width() * 2.0 - 1.0,
                    1.0 - (cursor.y - rect.top()) / rect.height() * 2.0,
                );
                self.camara.zoom_hacia(factor, ndc, self.aspecto);
                self.redibujar = true;
            }
        }
    }
}

fn mensaje_centrado(ui: &egui::Ui, rect: Rect, paleta: &Paleta, texto: &str) {
    ui.painter().rect_filled(rect, 0.0, paleta.fondo_visor);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        egui::FontId::proportional(14.0),
        paleta.texto_tenue,
    );
}

fn estilo_desde(p: &Paleta) -> EstiloVisor {
    EstiloVisor {
        fondo: color(p.fondo_visor),
        grilla_menor: color(p.grilla_menor),
        grilla_mayor: color(p.grilla_mayor),
        eje_x: color(p.eje_x),
        eje_y: color(p.eje_y),
        eje_z: color(p.eje_z),
    }
}

/// Con el plano de sección, el rayo empieza donde cruza el plano: lo que quedó del lado que
/// no se dibuja no se puede señalar. Si mira para el lado sacado, no toca nada.
fn rayo_cortado(rayo: Rayo, s: Seccion) -> Rayo {
    let n = s.normal.as_dvec3();
    let d = f64::from(s.distancia);
    let lado = n.dot(rayo.origen) - d;
    if lado <= 0.0 {
        // El ojo está del lado que se ve.
        return rayo;
    }
    let acerca = n.dot(rayo.direccion);
    if acerca >= -1e-9 {
        // Se aleja del plano: todo lo que mira está sacado.
        return Rayo::nuevo(rayo.origen + rayo.direccion * 1e12, rayo.direccion);
    }
    let t = lado / -acerca;
    Rayo::nuevo(rayo.punto(t), rayo.direccion)
}
