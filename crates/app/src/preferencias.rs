//! Ventana Editar → Preferencias…: tema, calidad del modo realista, guardado automático,
//! datos que se recuerdan para los proyectos nuevos, y accesos al perfil de taller y a los
//! atajos.
//!
//! La ventana trabaja sobre una copia de los valores ([`Valores`]); la app compara y aplica
//! lo que cambió.

use egui::RichText;

use crate::cadenas as t;
use crate::tema::{Paleta, Tema};

/// Límites del intervalo de guardado automático, en minutos.
pub const MINUTOS_MIN: u32 = 1;
pub const MINUTOS_MAX: u32 = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Valores {
    pub tema: Tema,
    pub calidad: render::Calidad,
    pub minutos_autoguardado: u32,
    /// `GARLOPA_AUTOGUARDADO` fija el intervalo: no se puede cambiar desde acá.
    pub autoguardado_fijo: bool,
    pub autor: String,
    pub escuela: String,
    pub profesor: String,
    /// Avisar al abrir si hay una versión nueva.
    pub buscar_actualizaciones: bool,
}

/// Botones que abren otra cosa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pedido {
    PerfilTaller,
    Atajos,
    LimpiarRecientes,
}

/// Muestra la ventana. Devuelve si sigue abierta y lo que se pidió.
pub fn mostrar(
    ctx: &egui::Context,
    v: &mut Valores,
    paleta: &Paleta,
    hay_recientes: bool,
) -> (bool, Vec<Pedido>) {
    let mut abierta = true;
    let mut cerrar = false;
    let mut pedidos = Vec::new();
    egui::Window::new(t::PREF_TITULO)
        .open(&mut abierta)
        .collapsible(false)
        .resizable(false)
        .default_width(440.0)
        .show(ctx, |ui| {
            seccion(ui, t::PREF_APARIENCIA);
            egui::Grid::new("pref_apariencia")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(t::VER_TEMA);
                    egui::ComboBox::from_id_salt("pref_tema")
                        .selected_text(v.tema.nombre())
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            for tema in Tema::TODOS {
                                ui.selectable_value(&mut v.tema, tema, tema.nombre());
                            }
                        });
                    ui.end_row();
                    ui.label(t::VER_CALIDAD)
                        .on_hover_text(t::PREF_CALIDAD_AYUDA);
                    ui.horizontal(|ui| {
                        for (calidad, texto) in [
                            (render::Calidad::Baja, t::CALIDAD_BAJA),
                            (render::Calidad::Media, t::CALIDAD_MEDIA),
                            (render::Calidad::Alta, t::CALIDAD_ALTA),
                        ] {
                            ui.radio_value(&mut v.calidad, calidad, texto);
                        }
                    });
                    ui.end_row();
                });

            seccion(ui, t::PREF_GUARDADO);
            ui.horizontal(|ui| {
                ui.label(t::PREF_AUTOGUARDADO);
                ui.add_enabled(
                    !v.autoguardado_fijo,
                    egui::DragValue::new(&mut v.minutos_autoguardado)
                        .range(MINUTOS_MIN..=MINUTOS_MAX)
                        .suffix(t::PREF_MINUTOS),
                )
                .on_hover_text(t::PREF_AUTOGUARDADO_AYUDA);
            });
            if ui
                .add_enabled(hay_recientes, egui::Button::new(t::PREF_LIMPIAR_RECIENTES))
                .clicked()
            {
                pedidos.push(Pedido::LimpiarRecientes);
            }

            seccion(ui, t::PREF_RECORDADOS);
            ui.label(
                RichText::new(t::PREF_RECORDADOS_AYUDA)
                    .small()
                    .color(paleta.texto_tenue),
            );
            egui::Grid::new("pref_recordados")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for (rotulo, valor) in [
                        (t::DATOS_AUTOR, &mut v.autor),
                        (t::DATOS_ESCUELA, &mut v.escuela),
                        (t::PREF_PROFESOR, &mut v.profesor),
                    ] {
                        ui.label(rotulo);
                        ui.add(egui::TextEdit::singleline(valor).desired_width(260.0));
                        ui.end_row();
                    }
                });

            seccion(ui, t::PREF_OTRAS);
            ui.checkbox(
                &mut v.buscar_actualizaciones,
                t::PREF_BUSCAR_ACTUALIZACIONES,
            )
            .on_hover_text(t::PREF_BUSCAR_ACTUALIZACIONES_AYUDA);
            ui.horizontal(|ui| {
                if ui.button(t::MENU_PERFIL_TALLER).clicked() {
                    pedidos.push(Pedido::PerfilTaller);
                }
                if ui.button(t::EDITAR_ATAJOS).clicked() {
                    pedidos.push(Pedido::Atajos);
                }
            });
            ui.add_space(8.0);
            if ui.button(t::BOTON_CERRAR).clicked() {
                cerrar = true;
            }
        });
    (abierta && !cerrar, pedidos)
}

fn seccion(ui: &mut egui::Ui, titulo: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(titulo).strong());
    ui.separator();
}
