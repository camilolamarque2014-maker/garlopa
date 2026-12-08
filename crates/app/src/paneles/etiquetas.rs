//! Panel Etiquetas (capas, como en SketchUp o AutoCAD): crearlas, renombrarlas (doble
//! clic), prenderlas y apagarlas con el ojo, y ponérselas a las piezas seleccionadas.

use egui::{Key, RichText, TextEdit};
use nucleo::IdEtiqueta;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::con_margen;
use crate::tema::Paleta;

/// La etiqueta que se está renombrando y el texto escrito.
#[derive(Default)]
pub struct Estado {
    renombrando: Option<(IdEtiqueta, String)>,
    pedir_foco: bool,
}

/// Lo que pidió el usuario en este cuadro (se aplica al final, fuera de los préstamos).
enum Accion {
    Nueva,
    Visible(IdEtiqueta, bool),
    EmpezarRenombre(IdEtiqueta, String),
    Renombrar(IdEtiqueta, String),
    Asignar(Option<IdEtiqueta>),
    Seleccionar(Option<IdEtiqueta>),
    Borrar(IdEtiqueta),
    TodasVisibles,
}

pub fn ui(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    let mut acciones = Vec::new();
    con_margen(ui, |ui| {
        ui.label(
            RichText::new(t::ETIQUETAS_AYUDA)
                .small()
                .color(paleta.texto_tenue),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button(t::ETIQUETAS_NUEVA).clicked() {
                acciones.push(Accion::Nueva);
            }
            let hay_apagadas = doc.proyecto.etiquetas.values().any(|e| !e.visible);
            if ui
                .add_enabled(hay_apagadas, egui::Button::new(t::ETIQUETAS_TODAS))
                .clicked()
            {
                acciones.push(Accion::TodasVisibles);
            }
        });
        ui.add_space(6.0);
        let hay_seleccion = !doc.seleccion().is_empty();

        egui::Grid::new("etiquetas")
            .num_columns(4)
            .spacing([6.0, 4.0])
            .striped(true)
            .show(ui, |ui| {
                // «Sin etiqueta»: no se apaga ni se renombra, pero sirve para sacarles la
                // etiqueta a las piezas seleccionadas.
                ui.label("");
                let sueltas = doc
                    .proyecto
                    .piezas
                    .values()
                    .filter(|p| doc.etiqueta_de(p).is_none())
                    .count();
                fila_nombre(
                    ui,
                    paleta,
                    t::PROP_SIN_ETIQUETA,
                    sueltas,
                    false,
                    None,
                    &mut acciones,
                );
                botones(ui, hay_seleccion, None, &mut acciones);
                ui.end_row();

                for e in doc.proyecto.etiquetas.values() {
                    if boton_ojo(ui, paleta, e.visible).clicked() {
                        acciones.push(Accion::Visible(e.id, !e.visible));
                    }
                    let cuantas = doc.proyecto.piezas_con_etiqueta(e.id).count();
                    if !campo_renombre(ui, estado, e.id, &mut acciones) {
                        fila_nombre(
                            ui,
                            paleta,
                            &e.nombre,
                            cuantas,
                            !e.visible,
                            Some(e.id),
                            &mut acciones,
                        );
                    }
                    botones(ui, hay_seleccion, Some(e.id), &mut acciones);
                    if ui
                        .small_button(t::ETIQUETAS_BORRAR)
                        .on_hover_text(t::ETIQUETAS_BORRAR_AYUDA)
                        .clicked()
                    {
                        acciones.push(Accion::Borrar(e.id));
                    }
                    ui.end_row();
                }
            });
        if doc.proyecto.etiquetas.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(t::ETIQUETAS_VACIO).color(paleta.texto_tenue));
        }
    });

    for a in acciones {
        match a {
            Accion::Nueva => {
                if let Some(id) = doc.crear_etiqueta() {
                    // Para que el nombre se escriba enseguida.
                    let nombre = doc.proyecto.etiquetas[&id].nombre.clone();
                    estado.renombrando = Some((id, nombre));
                    estado.pedir_foco = true;
                }
            }
            Accion::Visible(id, v) => doc.poner_etiqueta_visible(id, v),
            Accion::EmpezarRenombre(id, nombre) => {
                estado.renombrando = Some((id, nombre));
                estado.pedir_foco = true;
            }
            Accion::Renombrar(id, nombre) => doc.renombrar_etiqueta(id, &nombre),
            Accion::Asignar(e) => {
                let ids: Vec<_> = doc.seleccion().iter().copied().collect();
                doc.poner_etiqueta(&ids, e);
            }
            Accion::Seleccionar(e) => {
                let ids: Vec<_> = doc
                    .proyecto
                    .piezas_visibles()
                    .filter(|p| doc.etiqueta_de(p).map(|x| x.id) == e)
                    .map(|p| p.id)
                    .collect();
                doc.seleccionar(ids, false);
            }
            Accion::Borrar(id) => doc.borrar_etiqueta(id),
            Accion::TodasVisibles => {
                let apagadas: Vec<_> = doc
                    .proyecto
                    .etiquetas
                    .values()
                    .filter(|e| !e.visible)
                    .map(|e| e.id)
                    .collect();
                for id in apagadas {
                    doc.poner_etiqueta_visible(id, true);
                }
            }
        }
    }
}

/// El nombre con la cantidad de piezas. Doble clic renombra (si es una etiqueta).
fn fila_nombre(
    ui: &mut egui::Ui,
    paleta: &Paleta,
    nombre: &str,
    cuantas: usize,
    apagada: bool,
    id: Option<IdEtiqueta>,
    acciones: &mut Vec<Accion>,
) {
    let texto = format!("{nombre}  ({cuantas})");
    let texto = if apagada {
        RichText::new(texto).color(paleta.texto_tenue).italics()
    } else {
        RichText::new(texto)
    };
    let r = ui.add(egui::Label::new(texto).sense(egui::Sense::click()));
    if let Some(id) = id {
        let r = r.on_hover_text(t::ETIQUETAS_RENOMBRAR_AYUDA);
        if r.double_clicked() {
            acciones.push(Accion::EmpezarRenombre(id, nombre.to_owned()));
        }
    }
}

/// «Poner» (a la selección) y «Elegir» (sus piezas).
fn botones(
    ui: &mut egui::Ui,
    hay_seleccion: bool,
    id: Option<IdEtiqueta>,
    acciones: &mut Vec<Accion>,
) {
    ui.horizontal(|ui| {
        if ui
            .add_enabled(hay_seleccion, egui::Button::new(t::ETIQUETAS_PONER).small())
            .on_hover_text(t::ETIQUETAS_PONER_AYUDA)
            .on_disabled_hover_text(t::ETIQUETAS_PONER_AYUDA)
            .clicked()
        {
            acciones.push(Accion::Asignar(id));
        }
        if ui
            .small_button(t::ETIQUETAS_ELEGIR)
            .on_hover_text(t::ETIQUETAS_ELEGIR_AYUDA)
            .clicked()
        {
            acciones.push(Accion::Seleccionar(id));
        }
    });
}

/// Si la etiqueta se está renombrando, muestra el campo de texto y devuelve `true`.
fn campo_renombre(
    ui: &mut egui::Ui,
    estado: &mut Estado,
    id: IdEtiqueta,
    acciones: &mut Vec<Accion>,
) -> bool {
    let Some((e, texto)) = &mut estado.renombrando else {
        return false;
    };
    if *e != id {
        return false;
    }
    let r = ui.add(TextEdit::singleline(texto).desired_width(140.0));
    if estado.pedir_foco {
        r.request_focus();
        estado.pedir_foco = false;
    } else if r.lost_focus() {
        if !ui.input(|i| i.key_pressed(Key::Escape)) {
            acciones.push(Accion::Renombrar(id, texto.trim().to_owned()));
        }
        estado.renombrando = None;
    }
    true
}

fn boton_ojo(ui: &mut egui::Ui, paleta: &Paleta, visible: bool) -> egui::Response {
    let color = if visible {
        paleta.texto
    } else {
        paleta.texto_tenue.gamma_multiply(0.5)
    };
    let ayuda = if visible {
        t::ARBOL_OCULTAR
    } else {
        t::ARBOL_MOSTRAR
    };
    ui.add(egui::Button::new(RichText::new(t::ICONO_VISIBLE).color(color)).frame(false))
        .on_hover_text(ayuda)
}
