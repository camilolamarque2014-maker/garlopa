//! Ventana principal: menús, barra de herramientas, barra de estado y paneles acoplables.

use egui::{Button, RichText};
use egui_dock::{DockArea, DockState, NodeIndex, TabViewer};

use crate::cadenas as t;
use crate::captura::Captura;
use crate::tema::{self, Paleta, Tema};

/// Clave con la que se guarda el tema elegido entre sesiones.
const CLAVE_TEMA: &str = "tema";

/// Las pestañas que se pueden acomodar con egui_dock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pestana {
    Visor,
    Propiedades,
    Arbol,
    Materiales,
}

pub struct AppGarlopa {
    tema: Tema,
    paleta: Paleta,
    dock: DockState<Pestana>,
    mostrar_acerca_de: bool,
    /// Solo para desarrollo: ver `captura.rs`.
    captura: Option<Captura>,
}

impl AppGarlopa {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // `GARLOPA_TEMA` (oscuro / claro_sketchup) fuerza un tema sin tocar la preferencia
        // guardada; sirve para probar y capturar los dos temas.
        let tema = std::env::var("GARLOPA_TEMA")
            .ok()
            .or_else(|| cc.storage.and_then(|s| s.get_string(CLAVE_TEMA)))
            .and_then(|clave| Tema::desde_clave(&clave))
            .unwrap_or_default();
        let paleta = tema.paleta();
        tema::aplicar(&cc.egui_ctx, &paleta);
        Self {
            tema,
            paleta,
            dock: disposicion_inicial(),
            mostrar_acerca_de: false,
            captura: Captura::desde_entorno(),
        }
    }

    fn cambiar_tema(&mut self, ctx: &egui::Context, tema: Tema) {
        self.tema = tema;
        self.paleta = tema.paleta();
        tema::aplicar(ctx, &self.paleta);
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t::MENU_ARCHIVO, |ui| {
                item_deshabilitado(ui, t::ARCHIVO_NUEVO, t::ATAJO_NUEVO);
                item_deshabilitado(ui, t::ARCHIVO_ABRIR, t::ATAJO_ABRIR);
                item_deshabilitado(ui, t::ARCHIVO_GUARDAR, t::ATAJO_GUARDAR);
                item_deshabilitado(ui, t::ARCHIVO_GUARDAR_COMO, "");
                ui.separator();
                if ui.button(t::ARCHIVO_SALIR).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(t::MENU_EDITAR, |ui| {
                item_deshabilitado(ui, t::EDITAR_DESHACER, t::ATAJO_DESHACER);
                item_deshabilitado(ui, t::EDITAR_REHACER, t::ATAJO_REHACER);
            });
            ui.menu_button(t::MENU_VER, |ui| {
                ui.menu_button(t::VER_TEMA, |ui| {
                    for tema in Tema::TODOS {
                        if ui.radio(self.tema == tema, tema.nombre()).clicked() {
                            let ctx = ui.ctx().clone();
                            self.cambiar_tema(&ctx, tema);
                        }
                    }
                });
                ui.separator();
                item_deshabilitado(ui, t::VER_PROXIMAMENTE, "");
            });
            ui.menu_button(t::MENU_AYUDA, |ui| {
                if ui.button(t::AYUDA_ACERCA_DE).clicked() {
                    self.mostrar_acerca_de = true;
                }
            });
        });
    }

    fn barra_herramientas(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(32.0);
            ui.label(RichText::new(t::HERRAMIENTAS_VACIO).color(self.paleta.texto_tenue));
        });
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(t::ESTADO_HERRAMIENTA);
            ui.strong(t::HERRAMIENTA_NINGUNA);
            ui.separator();
            ui.label(t::ESTADO_INSTRUCCION_INICIAL);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Caja de medidas (como el VCB de SketchUp). Se activa en la Fase 1.
                let mut vacio = String::new();
                ui.add_enabled(
                    false,
                    egui::TextEdit::singleline(&mut vacio).desired_width(140.0),
                );
                ui.label(t::ESTADO_MEDIDAS);
            });
        });
    }

    fn ventana_acerca_de(&mut self, ctx: &egui::Context) {
        let mut abierta = self.mostrar_acerca_de;
        let mut cerrar = false;
        egui::Window::new(t::AYUDA_ACERCA_DE)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading(t::NOMBRE_APP);
                ui.label(format!(
                    "{} {}",
                    t::ACERCA_DE_VERSION,
                    env!("CARGO_PKG_VERSION")
                ));
                ui.add_space(6.0);
                ui.label(t::ACERCA_DE_DESCRIPCION);
                ui.add_space(6.0);
                if ui.button(t::BOTON_CERRAR).clicked() {
                    cerrar = true;
                }
            });
        self.mostrar_acerca_de = abierta && !cerrar;
    }
}

impl eframe::App for AppGarlopa {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::Panel::top("menu").show(ui, |ui| self.menu(ui));
        egui::Panel::top("herramientas").show(ui, |ui| self.barra_herramientas(ui));
        egui::Panel::bottom("estado").show(ui, |ui| self.barra_estado(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let estilo = self.paleta.estilo_dock(ui.style());
                let mut visor = VisorDePestanas {
                    paleta: &self.paleta,
                };
                DockArea::new(&mut self.dock)
                    .style(estilo)
                    .show_close_buttons(false)
                    .show_leaf_close_all_buttons(false)
                    .show_leaf_collapse_buttons(false)
                    .show_inside(ui, &mut visor);
            });

        if self.mostrar_acerca_de {
            self.ventana_acerca_de(&ctx);
        }
        if let Some(captura) = &mut self.captura {
            captura.cuadro(&ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.captura.is_some() || std::env::var_os("GARLOPA_TEMA").is_some() {
            // Ejecución de prueba: no pisar las preferencias del usuario.
            return;
        }
        storage.set_string(CLAVE_TEMA, self.tema.clave().to_owned());
    }
}

/// Visor 3D al centro y, a la derecha, Propiedades, Árbol y Materiales como pestañas.
fn disposicion_inicial() -> DockState<Pestana> {
    let mut dock = DockState::new(vec![Pestana::Visor]);
    dock.main_surface_mut().split_right(
        NodeIndex::root(),
        0.76,
        vec![Pestana::Propiedades, Pestana::Arbol, Pestana::Materiales],
    );
    dock
}

fn item_deshabilitado(ui: &mut egui::Ui, texto: &str, atajo: &str) {
    ui.add_enabled(false, Button::new(texto).shortcut_text(atajo));
}

/// Dibuja el contenido de cada pestaña.
struct VisorDePestanas<'a> {
    paleta: &'a Paleta,
}

impl TabViewer for VisorDePestanas<'_> {
    type Tab = Pestana;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        egui::Id::unique(("pestana", *tab))
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        match tab {
            Pestana::Visor => t::PESTANA_VISOR,
            Pestana::Propiedades => t::PESTANA_PROPIEDADES,
            Pestana::Arbol => t::PESTANA_ARBOL,
            Pestana::Materiales => t::PESTANA_MATERIALES,
        }
        .into()
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        match tab {
            Pestana::Visor => {
                // En la entrega 2 acá va el render 3D con wgpu.
                let rect = ui.available_rect_before_wrap();
                ui.painter().rect_filled(rect, 0.0, self.paleta.fondo_visor);
                ui.allocate_rect(rect, egui::Sense::click_and_drag());
            }
            Pestana::Propiedades => texto_vacio(ui, self.paleta, t::PROPIEDADES_VACIO),
            Pestana::Arbol => texto_vacio(ui, self.paleta, t::ARBOL_VACIO),
            Pestana::Materiales => texto_vacio(ui, self.paleta, t::MATERIALES_VACIO),
        }
    }

    fn is_closeable(&self, _tab: &Self::Tab) -> bool {
        // Mientras no haya un menú para volver a abrirlas, ninguna pestaña se cierra.
        false
    }

    fn allowed_in_windows(&self, tab: &mut Self::Tab) -> bool {
        // El visor siempre queda en la ventana principal.
        *tab != Pestana::Visor
    }

    fn clear_background(&self, tab: &Self::Tab) -> bool {
        *tab != Pestana::Visor
    }

    fn scroll_bars(&self, tab: &Self::Tab) -> [bool; 2] {
        if *tab == Pestana::Visor {
            [false, false]
        } else {
            [false, true]
        }
    }
}

fn texto_vacio(ui: &mut egui::Ui, paleta: &Paleta, texto: &str) {
    egui::Frame::new()
        .inner_margin(tema::MARGEN_PANEL)
        .show(ui, |ui| {
            ui.label(RichText::new(texto).color(paleta.texto_tenue));
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_disposicion_inicial_tiene_las_cuatro_pestanas() {
        let dock = disposicion_inicial();
        let pestanas: Vec<Pestana> = dock.iter_all_tabs().map(|(_, tab)| *tab).collect();
        for p in [
            Pestana::Visor,
            Pestana::Propiedades,
            Pestana::Arbol,
            Pestana::Materiales,
        ] {
            assert!(pestanas.contains(&p), "falta la pestaña {p:?}");
        }
    }
}
