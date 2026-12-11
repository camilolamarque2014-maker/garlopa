//! Ventana Archivo → Referencias (OBJ, STL)…: importar mallas para calcar
//! (ESPECIFICACION 10) y mostrarlas, ocultarlas, moverlas o quitarlas. Todo cambio es un
//! comando: se deshace con Ctrl+Z.

use std::path::Path;
use std::sync::Arc;

use egui::{DragValue, RichText};
use exportar::importar::{self, Triangulo};
use glam::DVec3;
use nucleo::Comando;
use nucleo::referencia::{MallaReferencia, Referencia};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

/// En qué unidades está el archivo (OBJ y STL no lo dicen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unidad {
    Mm,
    Cm,
    M,
    Pulgada,
}

impl Unidad {
    const TODAS: [Unidad; 4] = [Unidad::Mm, Unidad::Cm, Unidad::M, Unidad::Pulgada];

    /// Cuántos mm es una unidad.
    pub fn mm(self) -> f64 {
        match self {
            Unidad::Mm => 1.0,
            Unidad::Cm => 10.0,
            Unidad::M => 1000.0,
            Unidad::Pulgada => 25.4,
        }
    }

    fn nombre(self) -> &'static str {
        match self {
            Unidad::Mm => t::UNIDAD_ARCHIVO_MM,
            Unidad::Cm => t::UNIDAD_ARCHIVO_CM,
            Unidad::M => t::UNIDAD_ARCHIVO_M,
            Unidad::Pulgada => t::UNIDAD_ARCHIVO_PULGADA,
        }
    }

    /// La más probable para un objeto de este tamaño (el lado mayor, en las unidades del
    /// archivo): un mueble mide de decenas de cm a pocos metros. Menos de 10 → metros
    /// (un mueble de 10 mm no existe); si no, mm, lo común en STL.
    pub fn adivinar(lado_mayor: f64) -> Self {
        if lado_mayor < 10.0 {
            Unidad::M
        } else {
            Unidad::Mm
        }
    }
}

/// Un archivo leído que espera que se confirmen las unidades.
struct Pendiente {
    nombre: String,
    triangulos: Vec<Triangulo>,
    unidad: Unidad,
    y_arriba: bool,
}

#[derive(Default)]
pub struct VentanaReferencias {
    pendiente: Option<Pendiente>,
    /// La posición que se está escribiendo (referencia y origen), hasta soltar.
    borrador: Option<(usize, DVec3)>,
}

impl VentanaReferencias {
    /// Pide un archivo y lo lee. Un error queda avisado en el documento.
    pub fn elegir_archivo(&mut self, frame: &eframe::Frame, doc: &mut Documento) {
        let ruta = rfd::FileDialog::new()
            .set_title(t::REFERENCIAS_TITULO_IMPORTAR)
            .add_filter(t::REFERENCIAS_FILTRO, &["obj", "OBJ", "stl", "STL"])
            .set_parent(frame)
            .pick_file();
        if let Some(ruta) = ruta {
            self.leer(&ruta, doc);
        }
    }

    fn leer(&mut self, ruta: &Path, doc: &mut Documento) {
        let nombre = ruta
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let extension = ruta
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();
        let leido = std::fs::read(ruta)
            .map_err(|e| e.to_string())
            .and_then(|b| importar::leer(&extension, &b).map_err(|e| e.to_string()));
        match leido {
            Ok(triangulos) => {
                let lado = lado_mayor(&triangulos);
                self.pendiente = Some(Pendiente {
                    // Los OBJ suelen venir con Y hacia arriba (Blender, SketchUp,
                    // Fusion); los STL, con Z (impresión 3D).
                    y_arriba: extension.eq_ignore_ascii_case("obj"),
                    nombre,
                    triangulos,

                    unidad: Unidad::adivinar(lado),
                });
            }
            Err(e) => doc.avisar_error(t::error_importar(&nombre, &e)),
        }
    }

    /// Muestra la ventana. Devuelve `false` cuando se cierra.
    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: &mut Documento,
        paleta: &Paleta,
    ) -> bool {
        let mut abierta = true;
        egui::Window::new(t::REFERENCIAS_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(t::REFERENCIAS_AYUDA).color(paleta.texto_tenue));
                ui.add_space(6.0);
                if self.pendiente.is_some() {
                    self.confirmar(ui, doc, paleta);
                } else if ui.button(t::REFERENCIAS_IMPORTAR).clicked() {
                    self.elegir_archivo(frame, doc);
                }
                ui.separator();
                self.lista(ui, doc, paleta);
            });
        abierta
    }

    /// Unidades y orientación del archivo leído, con la medida que va a quedar.
    fn confirmar(&mut self, ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta) {
        let Some(p) = &mut self.pendiente else {
            return;
        };
        ui.strong(&p.nombre);
        ui.label(t::referencia_triangulos(p.triangulos.len()));
        ui.horizontal(|ui| {
            ui.label(t::REFERENCIAS_UNIDADES);
            for u in Unidad::TODAS {
                ui.radio_value(&mut p.unidad, u, u.nombre());
            }
        });
        ui.checkbox(&mut p.y_arriba, t::REFERENCIAS_Y_ARRIBA)
            .on_hover_text(t::REFERENCIAS_Y_ARRIBA_AYUDA);
        let malla = MallaReferencia::nueva(&p.triangulos, p.unidad.mm(), p.y_arriba);
        if let Some(m) = &malla {
            ui.label(RichText::new(t::referencia_medidas(m.medidas)).color(paleta.texto_tenue));
        }
        let mut listo = false;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(malla.is_some(), egui::Button::new(t::REFERENCIAS_AGREGAR))
                .clicked()
                && let Some(m) = malla
            {
                let mut lista = doc.proyecto.referencias.clone();
                lista.push(Referencia {
                    nombre: p.nombre.clone(),
                    origen: doc.lugar_para_mueble(),
                    visible: true,
                    malla: Arc::new(m),
                });
                if doc.ejecutar(Comando::CambiarReferencias(lista), t::ACCION_REFERENCIA) {
                    doc.avisar_exito(t::referencia_agregada(&p.nombre));
                }
                listo = true;
            }
            if ui.button(t::BOTON_CANCELAR).clicked() {
                listo = true;
            }
        });
        if listo {
            self.pendiente = None;
        }
    }

    /// Las referencias del proyecto: ver u ocultar, posición y quitar.
    fn lista(&mut self, ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta) {
        let lista = doc.proyecto.referencias.clone();
        if lista.is_empty() {
            ui.label(RichText::new(t::REFERENCIAS_VACIO).color(paleta.texto_tenue));
            return;
        }
        let mut nueva: Option<Vec<Referencia>> = None;
        for (i, r) in lista.iter().enumerate() {
            ui.horizontal(|ui| {
                let mut visible = r.visible;
                if ui
                    .checkbox(&mut visible, "")
                    .on_hover_text(t::REFERENCIAS_VER)
                    .changed()
                {
                    let mut l = lista.clone();
                    l[i].visible = visible;
                    nueva = Some(l);
                }
                ui.strong(&r.nombre);
                ui.label(
                    RichText::new(t::referencia_medidas(r.malla.medidas))
                        .small()
                        .color(paleta.texto_tenue),
                );
            });
            ui.horizontal(|ui| {
                ui.label(t::REFERENCIAS_POSICION);
                let mut o = match self.borrador {
                    Some((j, o)) if j == i => o,
                    _ => r.origen,
                };
                // Mientras se arrastra o se escribe, solo cambia el borrador; al soltar
                // o salir del cuadro, un solo comando (un solo Ctrl+Z).
                let (mut cambio, mut soltar) = (false, false);
                for (eje, valor) in ["X", "Y", "Z"]
                    .into_iter()
                    .zip([&mut o.x, &mut o.y, &mut o.z])
                {
                    ui.label(eje);
                    let resp = ui.add(DragValue::new(valor).speed(5.0).suffix(" mm"));
                    cambio |= resp.changed();
                    soltar |= resp.drag_stopped() || resp.lost_focus();
                }
                if cambio {
                    self.borrador = Some((i, o));
                }
                if soltar {
                    if o != r.origen {
                        let mut l = lista.clone();
                        l[i].origen = o;
                        nueva = Some(l);
                    }
                    self.borrador = None;
                }
                if ui.button(t::REFERENCIAS_QUITAR).clicked() {
                    let mut l = lista.clone();
                    l.remove(i);
                    nueva = Some(l);
                    self.borrador = None;
                }
            });
            ui.add_space(4.0);
        }
        if let Some(l) = nueva {
            doc.ejecutar(Comando::CambiarReferencias(l), t::ACCION_REFERENCIA);
        }
    }
}

/// El lado mayor de la caja de los triángulos.
fn lado_mayor(triangulos: &[Triangulo]) -> f64 {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for v in triangulos.iter().flatten() {
        for k in 0..3 {
            min[k] = min[k].min(v[k]);
            max[k] = max[k].max(v[k]);
        }
    }
    (0..3).map(|k| max[k] - min[k]).fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adivina_las_unidades() {
        // Una silla de 0,9 m de alto en metros; la misma en mm.
        assert_eq!(Unidad::adivinar(0.9), Unidad::M);
        assert_eq!(Unidad::adivinar(900.0), Unidad::Mm);
        let t = [[0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [0.0, 0.0, 0.9]];
        assert_eq!(lado_mayor(&[t]), 0.9);
    }
}
