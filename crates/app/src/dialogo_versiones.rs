//! Ventana Archivo → Historial de versiones…: guardar una versión con un comentario y
//! ver o restaurar las guardadas (ESPECIFICACION 9).

use egui::{Button, RichText};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

#[derive(Default)]
pub struct DialogoVersiones {
    comentario: String,
    /// La versión que se pidió restaurar y espera la confirmación.
    a_restaurar: Option<u32>,
}

/// Lo que pasó en la ventana este cuadro.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    Sigue,
    Cerrada,
    /// Se guardó una versión: hay que guardar el archivo.
    Guardar,
    /// Se restauró una versión: el modelo cambió entero.
    Restaurada,
}

impl DialogoVersiones {
    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        doc: &mut Documento,
        paleta: &Paleta,
    ) -> Resultado {
        let mut abierta = true;
        let mut resultado = Resultado::Sigue;
        egui::Window::new(t::VERSIONES_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(t::VERSIONES_AYUDA).color(paleta.texto_tenue));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.comentario)
                            .hint_text(t::VERSIONES_PISTA)
                            .desired_width(280.0),
                    );
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button(t::VERSIONES_GUARDAR).clicked() || enter {
                        match doc.guardar_version(&self.comentario) {
                            Ok(()) => {
                                self.comentario.clear();
                                resultado = Resultado::Guardar;
                            }
                            Err(e) => doc.avisar_error(format!("{} ({e})", t::ERROR_VERSION)),
                        }
                    }
                });
                ui.add_space(6.0);
                ui.separator();
                if doc.versiones.lista.is_empty() {
                    ui.label(RichText::new(t::VERSIONES_VACIO).color(paleta.texto_tenue));
                    return;
                }
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .show(ui, |ui| {
                        egui::Grid::new("versiones")
                            .num_columns(4)
                            .striped(true)
                            .spacing([10.0, 4.0])
                            .show(ui, |ui| {
                                // La más nueva arriba.
                                for v in doc.versiones.lista.iter().rev() {
                                    ui.label(format!("{}", v.numero));
                                    ui.label(crate::dialogo_datos::fecha_legible(&v.fecha));
                                    if v.automatica {
                                        ui.label(
                                            RichText::new(t::VERSION_AUTOMATICA)
                                                .color(paleta.texto_tenue),
                                        );
                                    } else {
                                        ui.label(&v.comentario);
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(t::version_piezas(v.piezas))
                                                .small()
                                                .color(paleta.texto_tenue),
                                        );
                                        if ui
                                            .add(Button::new(t::VERSIONES_RESTAURAR).small())
                                            .clicked()
                                        {
                                            self.a_restaurar = Some(v.numero);
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                    });
                if let Some(n) = self.a_restaurar {
                    ui.separator();
                    ui.label(RichText::new(t::version_confirmar(n)).color(paleta.aviso));
                    ui.horizontal(|ui| {
                        if ui.button(t::VERSIONES_RESTAURAR).clicked() {
                            self.a_restaurar = None;
                            match doc.restaurar_version(n) {
                                Ok(()) => {
                                    doc.avisar_exito(t::version_restaurada(n));
                                    resultado = Resultado::Restaurada;
                                }
                                Err(e) => doc.avisar_error(format!("{} ({e})", t::ERROR_VERSION)),
                            }
                        }
                        if ui.button(t::BOTON_CANCELAR).clicked() {
                            self.a_restaurar = None;
                        }
                    });
                }
            });
        if !abierta {
            Resultado::Cerrada
        } else {
            resultado
        }
    }
}
