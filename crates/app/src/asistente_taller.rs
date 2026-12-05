//! Asistente del perfil de taller (especificación, sección 1): las herramientas que tiene
//! el usuario, con casillas agrupadas, en uno o más perfiles con nombre. Aparece la primera
//! vez que se abre la app y después desde Herramientas → Perfil de taller.

use egui::RichText;
use nucleo::herrajes::DatosHerrajes;
use nucleo::taller::{PerfilTaller, Taller};

use crate::cadenas as t;
use crate::tema::Paleta;

/// Columnas de casillas de cada grupo.
const COLUMNAS: usize = 3;

pub struct AsistenteTaller {
    /// Lo que se está editando; se aplica solo con Guardar.
    borrador: Taller,
    primer_uso: bool,
}

pub enum Resultado {
    Sigue,
    Guardar(Taller),
    Cerrar,
}

impl AsistenteTaller {
    pub fn new(actual: &Taller, primer_uso: bool) -> Self {
        let mut borrador = actual.clone();
        if borrador.perfiles.is_empty() {
            borrador.agregar(perfil_vacio(t::TALLER_NOMBRE_INICIAL));
        }
        if borrador.activo().is_none() {
            borrador.activo = 0;
        }
        Self {
            borrador,
            primer_uso,
        }
    }

    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        datos: &DatosHerrajes,
        paleta: &Paleta,
    ) -> Resultado {
        let mut resultado = Resultado::Sigue;
        let respuesta = egui::Modal::new(egui::Id::unique("asistente_taller")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.heading(t::TALLER_TITULO);
            let intro = if self.primer_uso {
                t::TALLER_INTRO_PRIMER_USO
            } else {
                t::TALLER_INTRO
            };
            ui.label(RichText::new(intro).color(paleta.texto_tenue));
            ui.add_space(6.0);
            self.perfiles(ui);
            ui.add_space(6.0);
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.55)
                .show(ui, |ui| self.casillas(ui, datos));
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(t::TALLER_GUARDAR).clicked() {
                    resultado = Resultado::Guardar(self.borrador.clone());
                }
                let cerrar = if self.primer_uso {
                    t::TALLER_MAS_TARDE
                } else {
                    t::BOTON_CANCELAR
                };
                if ui.button(cerrar).clicked() {
                    resultado = Resultado::Cerrar;
                }
            });
        });
        if matches!(resultado, Resultado::Sigue) && respuesta.should_close() {
            resultado = Resultado::Cerrar;
        }
        resultado
    }

    /// Elegir, renombrar, agregar y sacar perfiles.
    fn perfiles(&mut self, ui: &mut egui::Ui) {
        let b = &mut self.borrador;
        ui.horizontal(|ui| {
            ui.label(t::TALLER_PERFIL);
            let actual = b.activo().map_or("", |p| p.nombre.as_str()).to_owned();
            egui::ComboBox::from_id_salt("perfil_taller")
                .selected_text(actual)
                .width(180.0)
                .show_ui(ui, |ui| {
                    for (i, p) in b.perfiles.iter().enumerate() {
                        ui.selectable_value(&mut b.activo, i, &p.nombre);
                    }
                });
            if ui.button(t::TALLER_NUEVO_PERFIL).clicked() {
                let nombre = format!("{} {}", t::TALLER_NOMBRE_NUEVO, b.perfiles.len() + 1);
                b.agregar(perfil_vacio(&nombre));
            }
            if ui
                .add_enabled(
                    b.perfiles.len() > 1,
                    egui::Button::new(t::TALLER_BORRAR_PERFIL),
                )
                .clicked()
            {
                b.sacar_activo();
            }
        });
        if let Some(p) = b.activo_mut() {
            ui.horizontal(|ui| {
                ui.label(t::TALLER_NOMBRE);
                ui.add(egui::TextEdit::singleline(&mut p.nombre).desired_width(240.0));
            });
        }
    }

    fn casillas(&mut self, ui: &mut egui::Ui, datos: &DatosHerrajes) {
        let Some(perfil) = self.borrador.activo_mut() else {
            return;
        };
        if datos.grupos_herramientas.is_empty() {
            ui.label(t::TALLER_SIN_DATOS);
        }
        for grupo in &datos.grupos_herramientas {
            ui.add_space(4.0);
            ui.label(RichText::new(&grupo.nombre).strong());
            egui::Grid::new(("grupo_taller", &grupo.id))
                .num_columns(COLUMNAS)
                .spacing([16.0, 4.0])
                .min_col_width(160.0)
                .show(ui, |ui| {
                    for (i, h) in grupo.herramientas.iter().enumerate() {
                        let mut tiene = perfil.herramientas.contains(&h.id);
                        if ui.checkbox(&mut tiene, &h.nombre).changed() {
                            if tiene {
                                perfil.herramientas.insert(h.id.clone());
                            } else {
                                perfil.herramientas.remove(&h.id);
                            }
                        }
                        if (i + 1) % COLUMNAS == 0 {
                            ui.end_row();
                        }
                    }
                });
        }
    }
}

fn perfil_vacio(nombre: &str) -> PerfilTaller {
    PerfilTaller {
        nombre: nombre.to_owned(),
        herramientas: Default::default(),
    }
}
