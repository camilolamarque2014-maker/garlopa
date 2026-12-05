//! Pestaña del visor 3D: maneja el mouse (cámara estilo SketchUp), le pide el cuadro al
//! renderer y lo muestra como una imagen dentro de la interfaz.

use std::time::Instant;

use egui::{Color32, CursorIcon, PointerButton, Pos2, Rect, Sense};
use glam::Vec2;
use render::{Camara, Escena, EstiloVisor, RendererVisor, Vista};

use crate::arrastre::ArrastreContinuo;
use crate::cadenas as t;
use crate::tema::Paleta;

/// Lado del cubo de prueba de la Fase 0, en mm.
const LADO_CUBO_PRUEBA: f32 = 500.0;
/// Radianes que gira la cámara por cada punto que se mueve el mouse al orbitar.
const SENSIBILIDAD_ORBITA: f32 = 0.006;
/// Cuánto acerca la rueda: factor = e^(-desplazamiento × esto).
const SENSIBILIDAD_ZOOM: f32 = 0.0025;

/// Acciones de cámara que vienen de menús, botones o atajos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccionCamara {
    Vista(Vista),
    AlternarProyeccion,
    ZoomATodo,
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
}

pub struct Visor {
    camara: Camara,
    escena: Escena,
    estilo: EstiloVisor,
    renderer: Option<RendererVisor>,
    textura: Option<egui::TextureId>,
    escena_pendiente: bool,
    estilo_pendiente: bool,
    redibujar: bool,
    aspecto: f32,
    info: InfoVisor,
    /// Dónde quedó el visor en el último cuadro (para ubicar el panel de rendimiento).
    rect: Option<Rect>,
    /// Orbitar y desplazar sin que el mouse se trabe en el borde.
    arrastre: ArrastreContinuo,
}

impl Visor {
    pub fn new(paleta: &Paleta) -> Self {
        Self {
            camara: Camara::default(),
            escena: escena_de_prueba(paleta),
            estilo: estilo_desde(paleta),
            renderer: None,
            textura: None,
            escena_pendiente: true,
            estilo_pendiente: true,
            redibujar: true,
            aspecto: 16.0 / 9.0,
            info: InfoVisor::default(),
            rect: None,
            arrastre: ArrastreContinuo::default(),
        }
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

    /// Se llama al cambiar de tema.
    pub fn poner_paleta(&mut self, paleta: &Paleta) {
        self.estilo = estilo_desde(paleta);
        self.escena = escena_de_prueba(paleta);
        self.estilo_pendiente = true;
        self.escena_pendiente = true;
        self.redibujar = true;
    }

    pub fn aplicar(&mut self, accion: AccionCamara) {
        match accion {
            AccionCamara::Vista(vista) => self.camara.poner_vista(vista),
            AccionCamara::AlternarProyeccion => self.camara.alternar_proyeccion(),
            AccionCamara::ZoomATodo => {
                if let Some((min, max)) = self.escena.caja {
                    self.camara.encuadrar(min, max, self.aspecto);
                }
            }
        }
        self.redibujar = true;
    }

    /// Dibuja el visor ocupando todo el espacio disponible.
    pub fn ui(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, paleta: &Paleta) {
        let rect = ui.available_rect_before_wrap();
        let respuesta = ui.allocate_rect(rect, Sense::click_and_drag());
        self.rect = Some(rect);
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }
        self.aspecto = rect.width() / rect.height();
        self.manejar_mouse(ui, &respuesta, rect);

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
        if self.escena_pendiente {
            renderer.poner_escena(&estado.device, &self.escena);
            self.escena_pendiente = false;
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
    }

    fn manejar_mouse(&mut self, ui: &egui::Ui, respuesta: &egui::Response, rect: Rect) {
        let shift = ui.input(|i| i.modifiers.shift);

        // Botón del medio: orbitar. Shift + botón del medio: desplazar (como SketchUp).
        // El arrastre es continuo: el mouse no se traba al llegar al borde.
        if respuesta.dragged_by(PointerButton::Middle) {
            let delta = self.arrastre.actualizar(ui.ctx(), rect);
            if shift {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                self.camara
                    .desplazar(Vec2::new(delta.x, delta.y), rect.height());
            } else {
                ui.ctx().set_cursor_icon(CursorIcon::AllScroll);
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

fn color(c: Color32) -> [f32; 4] {
    c.to_normalized_gamma_f32()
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

fn escena_de_prueba(p: &Paleta) -> Escena {
    Escena::cubo_de_prueba(LADO_CUBO_PRUEBA, color(p.cara_prueba), color(p.aristas))
}
