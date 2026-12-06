//! Pestaña Despiece: la lista de corte y la lista de compras del proyecto, con las
//! opciones (sobremedidas, hoja de sierra) y la exportación a CSV y PDF.

use std::path::PathBuf;

use egui::{RichText, Ui};
use exportar::informe::{Informe, Seccion};
use nucleo::Comando;
use nucleo::despiece::OpcionesDespiece;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::informe_despiece::{self, SECCIONES_DESPIECE};
use crate::paneles::con_margen;
use crate::tema::Paleta;

/// Ancho máximo de la columna de mecanizados en la pestaña, en puntos.
const ANCHO_COLUMNA_LARGA: f32 = 420.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Vista {
    #[default]
    Despiece,
    Compras,
}

#[derive(Default)]
pub struct Estado {
    vista: Vista,
    /// El informe calculado y la revisión del modelo con que se calculó.
    calculado: Option<(u64, Informe)>,
    mostrar_opciones: bool,
}

impl Estado {
    /// Muestra la lista de compras (`true`) o el despiece.
    pub fn ver_compras(&mut self, compras: bool) {
        self.vista = if compras {
            Vista::Compras
        } else {
            Vista::Despiece
        };
    }
}

pub fn ui(
    ui: &mut Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    estado: &mut Estado,
    frame: &eframe::Frame,
) {
    let revision = doc.revision();
    if estado
        .calculado
        .as_ref()
        .is_none_or(|(r, _)| *r != revision)
    {
        let (d, c) = informe_despiece::calcular(doc);
        estado.calculado = Some((revision, informe_despiece::informe(doc, &d, &c)));
    }
    con_margen(ui, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut estado.vista, Vista::Despiece, t::DESPIECE_VER_DESPIECE);
            ui.selectable_value(&mut estado.vista, Vista::Compras, t::DESPIECE_VER_COMPRAS);
            ui.separator();
            ui.toggle_value(&mut estado.mostrar_opciones, t::DESPIECE_OPCIONES);
            ui.separator();
            if ui.button(t::DESPIECE_EXPORTAR_CSV).clicked()
                && let Some((_, informe)) = &estado.calculado
            {
                exportar_csv(doc, informe, frame);
            }
            if ui.button(t::DESPIECE_EXPORTAR_PDF).clicked()
                && let Some((_, informe)) = &estado.calculado
            {
                exportar_pdf(doc, informe, frame);
            }
        });
        if estado.mostrar_opciones {
            ui.add_space(4.0);
            opciones(ui, doc, paleta);
        }
        ui.add_space(6.0);
        let Some((_, informe)) = &estado.calculado else {
            return;
        };
        if doc.proyecto.piezas.is_empty() {
            ui.label(RichText::new(t::DESPIECE_VACIO).color(paleta.texto_tenue));
            return;
        }
        let secciones: Vec<&Seccion> = match estado.vista {
            Vista::Despiece => informe.secciones.iter().take(SECCIONES_DESPIECE).collect(),
            Vista::Compras => informe.secciones.iter().skip(SECCIONES_DESPIECE).collect(),
        };
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (i, s) in secciones.into_iter().enumerate() {
                    tabla(ui, paleta, s, i);
                    ui.add_space(12.0);
                }
            });
    });
}

fn tabla(ui: &mut Ui, paleta: &Paleta, s: &Seccion, n: usize) {
    ui.label(RichText::new(&s.titulo).strong().size(15.0));
    egui::Grid::new(("tabla_despiece", n))
        .striped(true)
        .spacing([14.0, 4.0])
        .show(ui, |ui| {
            for c in &s.columnas {
                ui.label(RichText::new(&c.titulo).strong());
            }
            ui.end_row();
            for fila in &s.filas {
                for (i, c) in s.columnas.iter().enumerate() {
                    let texto = fila.get(i).map_or("", String::as_str);
                    if c.peso >= 4.0 {
                        // La columna larga (mecanizados) se parte en renglones.
                        ui.scope(|ui| {
                            ui.set_max_width(ANCHO_COLUMNA_LARGA);
                            ui.add(egui::Label::new(texto).wrap());
                        });
                    } else {
                        ui.label(texto);
                    }
                }
                ui.end_row();
            }
        });
    for nota in &s.notas {
        ui.label(RichText::new(nota).small().color(paleta.texto_tenue));
    }
}

/// Un valor de las opciones: el propio del proyecto o el de los datos, con un botón para
/// volver al de los datos.
fn campo(
    ui: &mut Ui,
    paleta: &Paleta,
    etiqueta: &str,
    propio: &mut Option<f64>,
    de_los_datos: Option<f64>,
) -> bool {
    let mut cambio = false;
    ui.label(etiqueta);
    let mut v = propio.or(de_los_datos).unwrap_or(0.0);
    let r = ui.add(
        egui::DragValue::new(&mut v)
            .range(0.0..=500.0)
            .speed(0.5)
            .max_decimals(1)
            .suffix(" mm"),
    );
    // Se aplica al soltar o al terminar de escribir, no en cada cuadro del arrastre.
    if r.changed() && !r.dragged() || r.drag_stopped() {
        *propio = Some(v);
        cambio = true;
    }
    if propio.is_some() {
        if ui
            .small_button(t::DESPIECE_USAR_DATO)
            .on_hover_text(t::DESPIECE_USAR_DATO_AYUDA)
            .clicked()
        {
            *propio = None;
            cambio = true;
        }
    } else {
        let texto = match de_los_datos {
            Some(_) => t::DESPIECE_DE_LOS_DATOS,
            None => t::DESPIECE_SIN_DATO,
        };
        ui.label(RichText::new(texto).small().color(paleta.texto_tenue));
    }
    ui.end_row();
    cambio
}

fn opciones(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta) {
    let mut o: OpcionesDespiece = doc.proyecto.opciones_despiece.clone();
    let i = &doc.insumos;
    let datos = (
        i.sobremedidas_macizo.largo_mm.valor_o_centro(),
        i.sobremedidas_macizo.ancho_mm.valor_o_centro(),
        i.hoja_de_sierra_mm.placa.valor_o_centro(),
        i.hoja_de_sierra_mm.macizo.valor_o_centro(),
    );
    let mut cambio = false;
    egui::Grid::new("opciones_despiece")
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            cambio |= campo(
                ui,
                paleta,
                t::OPCION_SOBREMEDIDA_LARGO,
                &mut o.sobremedida_largo_mm,
                datos.0,
            );
            cambio |= campo(
                ui,
                paleta,
                t::OPCION_SOBREMEDIDA_ANCHO,
                &mut o.sobremedida_ancho_mm,
                datos.1,
            );
            cambio |= campo(
                ui,
                paleta,
                t::OPCION_HOJA_PLACA,
                &mut o.hoja_placa_mm,
                datos.2,
            );
            cambio |= campo(
                ui,
                paleta,
                t::OPCION_HOJA_MACIZO,
                &mut o.hoja_macizo_mm,
                datos.3,
            );
        });
    cambio |= ui
        .checkbox(&mut o.descontar_tapacanto, t::OPCION_DESCONTAR_TAPACANTO)
        .on_hover_text(t::OPCION_DESCONTAR_TAPACANTO_AYUDA)
        .changed();
    if cambio && o != doc.proyecto.opciones_despiece {
        doc.ejecutar(
            Comando::CambiarOpcionesDespiece(o),
            t::ACCION_OPCIONES_DESPIECE,
        );
    }
}

/// Diálogo «Guardar como» para una exportación, con la extensión agregada si falta. El
/// archivo se propone como «proyecto - nombre.extensión» al lado del proyecto.
pub fn dialogo_guardar(
    doc: &Documento,
    frame: &eframe::Frame,
    titulo: &str,
    nombre: &str,
    filtro: &str,
    extension: &str,
) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new()
        .set_title(titulo)
        .add_filter(filtro, &[extension])
        .set_file_name(format!("{} - {nombre}.{extension}", doc.nombre_visible()))
        .set_can_create_directories(true)
        .set_parent(frame);
    if let Some(dir) = doc.ruta().and_then(std::path::Path::parent) {
        d = d.set_directory(dir);
    }
    d.save_file().map(|ruta| {
        if ruta
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(extension))
        {
            ruta
        } else {
            let mut s = ruta.into_os_string();
            s.push(".");
            s.push(extension);
            PathBuf::from(s)
        }
    })
}

fn escribir(doc: &mut Documento, ruta: &std::path::Path, bytes: &[u8]) {
    match std::fs::write(ruta, bytes) {
        Ok(()) => doc.avisar(t::exportado_en(&ruta.display().to_string())),
        Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_EXPORTAR)),
    }
}

fn exportar_csv(doc: &mut Documento, informe: &Informe, frame: &eframe::Frame) {
    if let Some(ruta) = dialogo_guardar(
        doc,
        frame,
        t::DESPIECE_TITULO_EXPORTAR,
        t::DESPIECE_ARCHIVO,
        t::FILTRO_CSV,
        "csv",
    ) {
        let bytes = exportar::csv::informe_a_csv(informe);
        escribir(doc, &ruta, &bytes);
    }
}

fn exportar_pdf(doc: &mut Documento, informe: &Informe, frame: &eframe::Frame) {
    if let Some(ruta) = dialogo_guardar(
        doc,
        frame,
        t::DESPIECE_TITULO_EXPORTAR,
        t::DESPIECE_ARCHIVO,
        t::FILTRO_PDF,
        "pdf",
    ) {
        match exportar::pdf::informe_a_pdf(informe) {
            Ok(bytes) => escribir(doc, &ruta, &bytes),
            Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_EXPORTAR)),
        }
    }
}
