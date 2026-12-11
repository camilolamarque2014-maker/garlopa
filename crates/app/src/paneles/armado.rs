//! Panel Armado (ESPECIFICACION 7.6): los pasos de las instrucciones de armado. Cada paso
//! lleva las piezas que se agregan y un texto; los herrajes salen solos de las uniones que
//! se completan en el paso. Todo cambio es un comando (se deshace), y el texto se guarda
//! al salir del cuadro.

use egui::{Button, RichText, TextEdit};
use nucleo::instrucciones::{self, Paso};
use nucleo::{Comando, IdPieza};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::con_margen;
use crate::tema::Paleta;

#[derive(Default)]
pub struct Estado {
    /// El paso que se está mirando.
    elegido: Option<usize>,
    /// El texto que se está escribiendo, del paso `elegido`.
    texto: String,
    /// De qué paso es `texto` (para recargarlo si cambia el paso o se deshace).
    texto_de: Option<(usize, String)>,
    /// Se tocó «Exportar PDF…»: la app lo atiende después de dibujar los paneles.
    pub pedir_pdf: bool,
}

/// Lo que pidió el usuario en este cuadro.
enum Accion {
    Nuevo,
    Elegir(usize),
    Agregar(usize),
    Quitar(usize),
    Subir(usize),
    Bajar(usize),
    Borrar(usize),
    Texto(usize, String),
    ElegirSinPaso,
}

pub fn ui(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    let pasos = doc.proyecto.instrucciones.clone();
    if estado.elegido.is_some_and(|i| i >= pasos.len()) {
        estado.elegido = pasos.len().checked_sub(1);
    }
    // El texto escrito se recarga si cambió el paso elegido o su texto en el modelo
    // (deshacer, por ejemplo).
    if let Some(i) = estado.elegido {
        let en_modelo = pasos[i].texto.clone();
        if estado.texto_de.as_ref() != Some(&(i, en_modelo.clone())) {
            estado.texto = en_modelo.clone();
            estado.texto_de = Some((i, en_modelo));
        }
    }
    let hay_seleccion = !doc.seleccion().is_empty();
    let mut acciones = Vec::new();
    con_margen(ui, |ui| {
        ui.label(
            RichText::new(t::ARMADO_AYUDA)
                .small()
                .color(paleta.texto_tenue),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(hay_seleccion, Button::new(t::ARMADO_NUEVO))
                .on_hover_text(t::ARMADO_NUEVO_AYUDA)
                .on_disabled_hover_text(t::ARMADO_SIN_SELECCION)
                .clicked()
            {
                acciones.push(Accion::Nuevo);
            }
            if ui
                .add_enabled(!pasos.is_empty(), Button::new(t::ARMADO_EXPORTAR))
                .clicked()
            {
                estado.pedir_pdf = true;
            }
        });
        let sueltas = instrucciones::sin_paso(&doc.proyecto, &pasos).len();
        if !pasos.is_empty() && sueltas > 0 {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t::armado_sin_paso(sueltas)).color(paleta.aviso));
                if ui.small_button(t::ARMADO_ELEGIR_SUELTAS).clicked() {
                    acciones.push(Accion::ElegirSinPaso);
                }
            });
        }
        ui.add_space(6.0);
        if pasos.is_empty() {
            ui.label(RichText::new(t::ARMADO_VACIO).color(paleta.texto_tenue));
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("pasos_armado")
            .max_height(180.0)
            .show(ui, |ui| {
                for (i, p) in pasos.iter().enumerate() {
                    let n = instrucciones::piezas_del_paso(&doc.proyecto, &pasos, i).len();
                    let resumen = t::armado_resumen(i + 1, n, p.texto.lines().next().unwrap_or(""));
                    if ui
                        .selectable_label(estado.elegido == Some(i), resumen)
                        .clicked()
                    {
                        acciones.push(Accion::Elegir(i));
                    }
                }
            });
        let Some(i) = estado.elegido else {
            return;
        };
        ui.separator();
        ui.strong(t::armado_titulo_paso(i + 1, pasos.len()));
        let r = ui.add(
            TextEdit::multiline(&mut estado.texto)
                .hint_text(t::ARMADO_TEXTO_PISTA)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        if r.lost_focus() && estado.texto != pasos[i].texto {
            acciones.push(Accion::Texto(i, estado.texto.clone()));
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(hay_seleccion, Button::new(t::ARMADO_AGREGAR))
                .on_hover_text(t::ARMADO_AGREGAR_AYUDA)
                .clicked()
            {
                acciones.push(Accion::Agregar(i));
            }
            if ui
                .add_enabled(hay_seleccion, Button::new(t::ARMADO_QUITAR))
                .clicked()
            {
                acciones.push(Accion::Quitar(i));
            }
            if ui
                .add_enabled(i > 0, Button::new("⬆"))
                .on_hover_text(t::ARMADO_SUBIR)
                .clicked()
            {
                acciones.push(Accion::Subir(i));
            }
            if ui
                .add_enabled(i + 1 < pasos.len(), Button::new("⬇"))
                .on_hover_text(t::ARMADO_BAJAR)
                .clicked()
            {
                acciones.push(Accion::Bajar(i));
            }
            if ui.button(t::ARMADO_BORRAR).clicked() {
                acciones.push(Accion::Borrar(i));
            }
        });
        ui.add_space(4.0);
        let ids = instrucciones::piezas_del_paso(&doc.proyecto, &pasos, i);
        ui.label(RichText::new(t::ARMADO_PIEZAS).strong());
        if ids.is_empty() {
            ui.label(RichText::new(t::ARMADO_SIN_PIEZAS).color(paleta.texto_tenue));
        }
        for id in &ids {
            if let Some(p) = doc.proyecto.pieza(*id) {
                ui.label(format!("· {}", p.nombre));
            }
        }
        let uniones = instrucciones::uniones_del_paso(&doc.proyecto, &pasos, i);
        if !uniones.is_empty() {
            ui.label(RichText::new(t::ARMADO_UNIONES).strong());
            for u in uniones {
                ui.label(format!("· {}", texto_union(doc, u)));
            }
        }
    });
    for a in acciones {
        aplicar(doc, estado, &pasos, a);
    }
}

/// «4 tarugos 8 × 30: Lateral izquierdo con Piso».
pub fn texto_union(doc: &Documento, u: &nucleo::Union) -> String {
    let nombre = |id: IdPieza| {
        doc.proyecto
            .pieza(id)
            .map_or_else(String::new, |p| p.nombre.clone())
    };
    t::armado_union(
        &crate::paneles::uniones::descripcion_union(u),
        &nombre(u.piezas[0]),
        &nombre(u.piezas[1]),
    )
}

fn aplicar(doc: &mut Documento, estado: &mut Estado, pasos: &[Paso], a: Accion) {
    let elegidas: Vec<IdPieza> = doc.seleccion().iter().copied().collect();
    // Saca las piezas elegidas de todos los pasos.
    let sin_elegidas = |pasos: &[Paso]| -> Vec<Paso> {
        pasos
            .iter()
            .map(|p| Paso {
                piezas: p
                    .piezas
                    .iter()
                    .copied()
                    .filter(|id| !elegidas.contains(id))
                    .collect(),
                ..p.clone()
            })
            .collect()
    };
    let mut nuevos = pasos.to_vec();
    let mut elegir = estado.elegido;
    match a {
        Accion::Elegir(i) => {
            estado.elegido = Some(i);
            let ids = instrucciones::piezas_del_paso(&doc.proyecto, pasos, i);
            doc.seleccionar(ids, false);
            return;
        }
        Accion::ElegirSinPaso => {
            let ids = instrucciones::sin_paso(&doc.proyecto, pasos);
            doc.seleccionar(ids, false);
            return;
        }
        Accion::Nuevo => {
            nuevos = sin_elegidas(pasos);
            let i = estado.elegido.map_or(nuevos.len(), |i| i + 1);
            nuevos.insert(
                i,
                Paso {
                    texto: String::new(),
                    piezas: elegidas.clone(),
                },
            );
            elegir = Some(i);
        }
        Accion::Agregar(i) => {
            nuevos = sin_elegidas(pasos);
            if let Some(p) = nuevos.get_mut(i) {
                p.piezas.extend(elegidas.iter().copied());
            }
        }
        Accion::Quitar(i) => {
            if let Some(p) = nuevos.get_mut(i) {
                p.piezas.retain(|id| !elegidas.contains(id));
            }
        }
        Accion::Subir(i) if i > 0 => {
            nuevos.swap(i, i - 1);
            elegir = Some(i - 1);
        }
        Accion::Bajar(i) if i + 1 < nuevos.len() => {
            nuevos.swap(i, i + 1);
            elegir = Some(i + 1);
        }
        Accion::Borrar(i) if i < nuevos.len() => {
            nuevos.remove(i);
            elegir = if nuevos.is_empty() {
                None
            } else {
                Some(i.min(nuevos.len() - 1))
            };
        }
        Accion::Texto(i, texto) => {
            if let Some(p) = nuevos.get_mut(i) {
                p.texto = texto;
            }
        }
        Accion::Subir(_) | Accion::Bajar(_) | Accion::Borrar(_) => return,
    }
    if nuevos != pasos && doc.ejecutar(Comando::CambiarInstrucciones(nuevos), t::ACCION_ARMADO) {
        estado.elegido = elegir;
        estado.texto_de = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::Catalogo;

    /// Con dos piezas: «paso nuevo» con la primera elegida, otro con la segunda, subir el
    /// segundo, escribir un texto, y deshacer: cada cosa es un paso de deshacer.
    #[test]
    fn armar_pasos_desde_el_panel() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        let mut ids = Vec::new();
        for x in [0.0, 500.0] {
            let id = doc.proyecto.reservar_id();
            let p = nucleo::Pieza::desde_caja(
                id,
                glam::DVec3::new(x, 0.0, 0.0),
                [glam::DVec3::X, glam::DVec3::Y, glam::DVec3::Z],
                [400.0, 300.0, 18.0],
                nucleo::IdMaterial::from("melamina"),
            )
            .unwrap_or_else(|| panic!("medidas válidas"));
            assert!(doc.ejecutar(Comando::CrearPiezas(vec![p]), "crear"));
            ids.push(id);
        }
        let mut estado = Estado::default();
        doc.seleccionar(vec![ids[0]], false);
        aplicar(&mut doc, &mut estado, &[], Accion::Nuevo);
        doc.seleccionar(vec![ids[1]], false);
        let pasos = doc.proyecto.instrucciones.clone();
        aplicar(&mut doc, &mut estado, &pasos, Accion::Nuevo);
        assert_eq!(doc.proyecto.instrucciones.len(), 2);
        assert_eq!(doc.proyecto.instrucciones[1].piezas, vec![ids[1]]);
        let pasos = doc.proyecto.instrucciones.clone();
        aplicar(&mut doc, &mut estado, &pasos, Accion::Subir(1));
        assert_eq!(doc.proyecto.instrucciones[0].piezas, vec![ids[1]]);
        assert_eq!(estado.elegido, Some(0));
        let pasos = doc.proyecto.instrucciones.clone();
        aplicar(
            &mut doc,
            &mut estado,
            &pasos,
            Accion::Texto(0, "Hola".into()),
        );
        assert_eq!(doc.proyecto.instrucciones[0].texto, "Hola");
        // Agregar al paso 1 la pieza que estaba en el 2: se muda, no se repite.
        doc.seleccionar(vec![ids[0]], false);
        let pasos = doc.proyecto.instrucciones.clone();
        aplicar(&mut doc, &mut estado, &pasos, Accion::Agregar(0));
        assert_eq!(
            doc.proyecto.instrucciones[0].piezas,
            ids_en(&[ids[1], ids[0]])
        );
        assert!(doc.proyecto.instrucciones[1].piezas.is_empty());
        for _ in 0..5 {
            doc.deshacer();
        }
        assert!(doc.proyecto.instrucciones.is_empty());
    }

    fn ids_en(ids: &[IdPieza]) -> Vec<IdPieza> {
        ids.to_vec()
    }
}
