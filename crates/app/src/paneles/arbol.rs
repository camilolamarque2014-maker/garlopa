//! Panel Árbol de piezas (outliner): grupos y componentes con sus piezas, y las piezas
//! sueltas. Clic selecciona (Ctrl suma), el ojo oculta o muestra, doble clic renombra.

use egui::{Key, RichText, TextEdit};
use nucleo::{IdGrupo, IdPieza, Pieza};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::{con_margen, texto_vacio};
use crate::tema::Paleta;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Objeto {
    Pieza(IdPieza),
    Grupo(IdGrupo),
}

/// Lo que se está renombrando y el texto escrito.
#[derive(Default)]
pub struct Estado {
    renombrando: Option<(Objeto, String)>,
    pedir_foco: bool,
}

/// Lo que pidió el usuario en este cuadro (se aplica al final, fuera de los préstamos).
enum Accion {
    Seleccionar(Vec<IdPieza>, bool),
    SeleccionarPieza(IdPieza, bool),
    Visibilidad(Vec<IdPieza>, bool),
    EditarGrupo(IdPieza),
    EmpezarRenombre(Objeto, String),
    Renombrar(Objeto, String),
}

pub fn ui(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    if doc.proyecto.piezas.is_empty() {
        texto_vacio(ui, paleta, t::ARBOL_VACIO);
        return;
    }
    let ctrl = ui.input(|i| i.modifiers.command || i.modifiers.shift);
    let mut acciones = Vec::new();
    con_margen(ui, |ui| {
        ui.label(
            RichText::new(t::ARBOL_AYUDA)
                .small()
                .color(paleta.texto_tenue),
        );
        ui.add_space(4.0);
        let doc_ro: &Documento = doc;
        for g in doc_ro.proyecto.grupos.values() {
            let id_ui = ui.make_persistent_id(("arbol_grupo", g.id));
            let todas_sel = g.piezas.iter().all(|id| doc_ro.esta_seleccionada(*id));
            let ocultas = g
                .piezas
                .iter()
                .filter_map(|id| doc_ro.proyecto.pieza(*id))
                .all(|p| p.oculta);
            egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id_ui,
                false,
            )
            .show_header(ui, |ui| {
                if boton_ojo(ui, paleta, !ocultas).clicked() {
                    acciones.push(Accion::Visibilidad(g.piezas.clone(), !ocultas));
                }
                let icono = if g.componente.is_some() {
                    t::ICONO_COMPONENTE
                } else {
                    t::ICONO_GRUPO
                };
                let objeto = Objeto::Grupo(g.id);
                if !campo_renombre(ui, estado, objeto, &mut acciones) {
                    let texto = format!(
                        "{icono} {}  ({} {})",
                        g.nombre,
                        g.piezas.len(),
                        t::ARBOL_PIEZAS
                    );
                    let r = ui.selectable_label(todas_sel, tenue_si(texto, ocultas, paleta));
                    if r.double_clicked() {
                        acciones.push(Accion::EmpezarRenombre(objeto, g.nombre.clone()));
                    } else if r.clicked() {
                        acciones.push(Accion::Seleccionar(g.piezas.clone(), ctrl));
                    }
                    r.context_menu(|ui| {
                        if ui.button(t::ARBOL_EDITAR_GRUPO).clicked()
                            && let Some(primera) = g.piezas.first()
                        {
                            acciones.push(Accion::EditarGrupo(*primera));
                            ui.close();
                        }
                    });
                }
            })
            .body(|ui| {
                for id in &g.piezas {
                    if let Some(p) = doc_ro.proyecto.pieza(*id) {
                        fila_pieza(ui, doc_ro, paleta, estado, p, ctrl, &mut acciones);
                    }
                }
            });
        }
        for p in doc_ro
            .proyecto
            .piezas
            .values()
            .filter(|p| doc_ro.proyecto.grupo_de(p.id).is_none())
        {
            fila_pieza(ui, doc_ro, paleta, estado, p, ctrl, &mut acciones);
        }
    });

    for a in acciones {
        match a {
            Accion::Seleccionar(ids, agregar) => doc.seleccionar(ids, agregar),
            Accion::SeleccionarPieza(id, agregar) => {
                // Una pieza de un grupo cerrado: se entra al grupo para elegirla sola.
                if doc.proyecto.grupo_de(id).is_some()
                    && doc.grupo_abierto().is_none_or(|g| !g.contiene(id))
                {
                    doc.cerrar_grupo();
                    doc.abrir_grupo_de(id);
                } else if doc.grupo_abierto().is_some_and(|g| !g.contiene(id)) {
                    doc.cerrar_grupo();
                }
                if agregar {
                    doc.alternar_seleccion(id);
                } else {
                    doc.seleccionar([id], false);
                }
            }
            Accion::Visibilidad(ids, oculta) => {
                doc.cambiar_visibilidad(ids, oculta);
            }
            Accion::EditarGrupo(id) => {
                doc.cerrar_grupo();
                doc.abrir_grupo_de(id);
            }
            Accion::EmpezarRenombre(objeto, texto) => {
                estado.renombrando = Some((objeto, texto));
                estado.pedir_foco = true;
            }
            Accion::Renombrar(objeto, nombre) => match objeto {
                Objeto::Pieza(id) => {
                    if let Some(p) = doc.proyecto.pieza(id).cloned()
                        && p.nombre != nombre
                    {
                        doc.editar_piezas(vec![Pieza { nombre, ..p }], t::ACCION_RENOMBRAR);
                    }
                }
                Objeto::Grupo(id) => {
                    if doc
                        .proyecto
                        .grupos
                        .get(&id)
                        .is_some_and(|g| g.nombre != nombre)
                    {
                        doc.renombrar_grupo(id, nombre);
                    }
                }
            },
        }
    }
}

fn fila_pieza(
    ui: &mut egui::Ui,
    doc: &Documento,
    paleta: &Paleta,
    estado: &mut Estado,
    p: &Pieza,
    ctrl: bool,
    acciones: &mut Vec<Accion>,
) {
    ui.horizontal(|ui| {
        if boton_ojo(ui, paleta, !p.oculta).clicked() {
            acciones.push(Accion::Visibilidad(vec![p.id], !p.oculta));
        }
        let objeto = Objeto::Pieza(p.id);
        if campo_renombre(ui, estado, objeto, acciones) {
            return;
        }
        let nombre = if p.nombre.is_empty() {
            t::SIN_NOMBRE
        } else {
            &p.nombre
        };
        let r = ui.selectable_label(
            doc.esta_seleccionada(p.id),
            tenue_si(nombre.to_owned(), !doc.proyecto.se_ve(p), paleta),
        );
        if r.double_clicked() {
            acciones.push(Accion::EmpezarRenombre(objeto, p.nombre.clone()));
        } else if r.clicked() && doc.proyecto.se_ve(p) {
            acciones.push(Accion::SeleccionarPieza(p.id, ctrl));
        }
        if p.bloqueada {
            ui.label(RichText::new(t::ICONO_BLOQUEADA).color(paleta.texto_tenue))
                .on_hover_text(t::ARBOL_BLOQUEADA);
        }
    });
}

/// Si `objeto` se está renombrando, muestra el campo de texto y devuelve `true`.
fn campo_renombre(
    ui: &mut egui::Ui,
    estado: &mut Estado,
    objeto: Objeto,
    acciones: &mut Vec<Accion>,
) -> bool {
    let Some((o, texto)) = &mut estado.renombrando else {
        return false;
    };
    if *o != objeto {
        return false;
    }
    let r = ui.add(TextEdit::singleline(texto).desired_width(160.0));
    if estado.pedir_foco {
        r.request_focus();
        estado.pedir_foco = false;
    } else if r.lost_focus() {
        if !ui.input(|i| i.key_pressed(Key::Escape)) {
            acciones.push(Accion::Renombrar(objeto, texto.trim().to_owned()));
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

fn tenue_si(texto: String, tenue: bool, paleta: &Paleta) -> RichText {
    if tenue {
        RichText::new(texto).color(paleta.texto_tenue).italics()
    } else {
        RichText::new(texto)
    }
}
