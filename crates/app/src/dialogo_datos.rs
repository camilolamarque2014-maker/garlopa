//! Diálogo Archivo → Datos del proyecto…: autor y escuela, que viajan en el manifiesto del
//! archivo `.garlopa`.

use egui::RichText;

use crate::cadenas as t;
use crate::dialogo_planos::Recordado;
use crate::documento::Documento;
use crate::tema::Paleta;

pub struct DialogoDatos {
    autor: String,
    escuela: String,
}

impl DialogoDatos {
    /// Con los datos del proyecto; si están vacíos, con los de la última vez.
    pub fn nuevo(doc: &Documento, recordado: &Recordado) -> Self {
        let o = |propio: &str, otro: &str| {
            if propio.trim().is_empty() {
                otro.to_owned()
            } else {
                propio.to_owned()
            }
        };
        Self {
            autor: o(&doc.manifiesto.autor, &recordado.autor),
            escuela: o(&doc.manifiesto.escuela, &recordado.escuela),
        }
    }

    /// Muestra el diálogo. Devuelve `false` cuando se cierra.
    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        doc: &mut Documento,
        recordado: &mut Recordado,
        paleta: &Paleta,
    ) -> bool {
        let mut abierta = true;
        let mut cerrar = false;
        egui::Window::new(t::DATOS_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(t::DATOS_AYUDA).color(paleta.texto_tenue));
                ui.add_space(6.0);
                egui::Grid::new("datos_proyecto")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(t::DATOS_AUTOR);
                        ui.add(egui::TextEdit::singleline(&mut self.autor).desired_width(260.0));
                        ui.end_row();
                        ui.label(t::DATOS_ESCUELA);
                        ui.add(egui::TextEdit::singleline(&mut self.escuela).desired_width(260.0));
                        ui.end_row();
                    });
                if !doc.manifiesto.creado.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "{} {}   {} {}",
                            t::DATOS_CREADO,
                            fecha_legible(&doc.manifiesto.creado),
                            t::DATOS_MODIFICADO,
                            fecha_legible(&doc.manifiesto.modificado)
                        ))
                        .small()
                        .color(paleta.texto_tenue),
                    );
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t::BOTON_ACEPTAR).clicked() {
                        doc.cambiar_datos(&self.autor, &self.escuela);
                        // Para el próximo proyecto.
                        if !self.autor.trim().is_empty() {
                            recordado.autor = self.autor.trim().to_owned();
                        }
                        if !self.escuela.trim().is_empty() {
                            recordado.escuela = self.escuela.trim().to_owned();
                        }
                        cerrar = true;
                    }
                    if ui.button(t::BOTON_CANCELAR).clicked() {
                        cerrar = true;
                    }
                });
            });
        abierta && !cerrar
    }
}

/// `2026-12-05T14:03:00Z` → `2026-12-05 14:03 UTC`. Si no tiene esa forma, tal cual.
pub(crate) fn fecha_legible(iso: &str) -> String {
    match (iso.get(..10), iso.get(11..16)) {
        (Some(dia), Some(hora)) if iso.ends_with('Z') => format!("{dia} {hora} UTC"),
        _ => iso.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_fecha_se_muestra_sin_la_t() {
        assert_eq!(
            fecha_legible("2026-12-05T14:03:00Z"),
            "2026-12-05 14:03 UTC"
        );
        assert_eq!(fecha_legible("ayer"), "ayer");
    }
}
