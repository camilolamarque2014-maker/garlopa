//! Panel Simulación: el aviso de resultados orientativos, el preset de la herramienta
//! Cargas, y por cada pieza cargada su semáforo, los números, la explicación y sus cargas
//! (para cambiar el peso, marcarlas sostenidas o borrarlas). Abajo, el vuelco del mueble
//! con los escenarios elegibles y el botón para anclarlo a la pared.

use std::collections::{BTreeSet, HashMap};

use egui::{Color32, RichText, Ui};
use glam::DVec3;
use nucleo::carga::{Anclaje, Carga, IdCarga, TipoCarga};
use nucleo::habitacion::Parte;
use nucleo::{Comando, IdPieza};
use simulacion::flexion::{Calculo, ResultadoPieza, Semaforo};
use simulacion::uniones::{Estado as EstadoUnion, Origen, ResultadoUnion};
use simulacion::vuelco::{self, Escenarios};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::con_margen;
use crate::simulador::Simulador;
use crate::tema::Paleta;

/// Lo que se está escribiendo en el peso de cada carga (se aplica al soltar).
#[derive(Default)]
pub struct Estado {
    edicion: HashMap<IdCarga, f64>,
    /// La selección del cuadro anterior: al elegir una pieza en el visor, su fila se trae
    /// a la vista una sola vez.
    seleccion_vista: BTreeSet<IdPieza>,
}

pub fn color_semaforo(s: Semaforo, paleta: &Paleta) -> Color32 {
    match s {
        Semaforo::Verde => paleta.bien,
        Semaforo::Amarillo => paleta.aviso,
        Semaforo::Rojo => paleta.error,
    }
}

pub fn ui(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado, sim: &Simulador) {
    con_margen(ui, |ui| {
        aviso_orientativo(ui, paleta);
        ui.add_space(8.0);
        ui.label(RichText::new(t::SIMULACION_FLEXION).heading());
        preset(ui, doc, paleta);
        ui.separator();
        flexion(ui, doc, paleta, estado, sim);
        ui.add_space(8.0);
        ui.label(RichText::new(t::RESISTENCIA_TITULO).heading())
            .on_hover_text(t::RESISTENCIA_AYUDA);
        seccion_uniones(ui, doc, paleta, sim);
        ui.add_space(8.0);
        ui.label(RichText::new(t::VUELCO_TITULO).heading());
        seccion_vuelco(ui, doc, paleta, sim);
        ui.add_space(8.0);
        ui.label(RichText::new(t::CHOQUES_TITULO).heading())
            .on_hover_text(t::CHOQUES_AYUDA);
        seccion_choques(ui, doc, paleta, sim);
    });
}

/// La resistencia de las uniones que sostienen algo: primero las que no aguantan.
fn seccion_uniones(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta, sim: &Simulador) {
    if doc.proyecto.uniones.is_empty() {
        ui.label(RichText::new(t::RESISTENCIA_SIN_UNIONES).color(paleta.texto_tenue));
        return;
    }
    if sim.calculando(doc) {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(t::SIMULACION_CALCULANDO).color(paleta.texto_tenue));
        });
    }
    let mut lista: Vec<ResultadoUnion> = sim
        .uniones()
        .iter()
        .filter(|r| r.estado != EstadoUnion::SinCarga)
        .cloned()
        .collect();
    let sin_carga = sim.uniones().len() - lista.len();
    if lista.is_empty() {
        ui.label(RichText::new(t::RESISTENCIA_NINGUNA).color(paleta.texto_tenue));
        return;
    }
    lista.sort_by_key(|r| (orden(r), r.union));
    for r in &lista {
        fila_union(ui, doc, paleta, r, true);
    }
    if sin_carga > 0 {
        ui.label(RichText::new(t::resistencia_sin_carga(sin_carga)).color(paleta.texto_tenue));
    }
}

/// Primero lo que no aguanta, después lo que no se pudo calcular y al final lo que anda.
fn orden(r: &ResultadoUnion) -> u8 {
    match r.estado {
        EstadoUnion::Calculada {
            semaforo: Semaforo::Rojo,
            ..
        } => 0,
        EstadoUnion::Calculada {
            semaforo: Semaforo::Amarillo,
            ..
        } => 1,
        EstadoUnion::SinPeso => 2,
        EstadoUnion::SinDato => 3,
        EstadoUnion::Calculada { .. } => 4,
        EstadoUnion::PorContacto => 5,
        EstadoUnion::SinCarga => 6,
    }
}

/// Una unión con su semáforo y lo que sostiene. `con_titulo` agrega el nombre de la unión
/// y de sus piezas, con el botón para seleccionarlas (en el panel de la unión ya se ven).
pub fn fila_union(
    ui: &mut Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    r: &ResultadoUnion,
    con_titulo: bool,
) {
    let Some(texto) = texto_resistencia(doc, r) else {
        return;
    };
    let Some(piezas) = doc.proyecto.uniones.get(&r.union).map(|u| u.piezas) else {
        return;
    };
    let color = r
        .semaforo()
        .map_or(paleta.texto_tenue, |s| color_semaforo(s, paleta));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("●").color(color));
        if con_titulo {
            let nombre = |id: IdPieza| {
                doc.proyecto
                    .pieza(id)
                    .map(|p| p.nombre.clone())
                    .unwrap_or_default()
            };
            ui.label(t::resistencia_titulo(
                crate::paneles::uniones::nombre_union(r.tipo),
                &nombre(piezas[0]),
                &nombre(piezas[1]),
            ));
            if ui
                .small_button(t::RESISTENCIA_VER)
                .on_hover_text(t::RESISTENCIA_VER_AYUDA)
                .clicked()
            {
                doc.seleccionar(piezas, false);
            }
        } else {
            let l = ui.label(RichText::new(&texto).color(paleta.texto_tenue));
            if matches!(r.estado, EstadoUnion::Calculada { .. }) {
                l.on_hover_text(t::RESISTENCIA_DECLARADA_AYUDA);
            }
        }
    });
    if con_titulo {
        let l = ui.label(RichText::new(texto).color(paleta.texto_tenue));
        if matches!(r.estado, EstadoUnion::Calculada { .. }) {
            l.on_hover_text(t::RESISTENCIA_DECLARADA_AYUDA);
        }
    }
}

/// Lo que se dice de una unión (`None` si no sostiene nada).
pub fn texto_resistencia(doc: &Documento, r: &ResultadoUnion) -> Option<String> {
    let de = || {
        r.origenes
            .iter()
            .map(|o| nombre_origen(doc, *o))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some(match r.estado {
        EstadoUnion::SinCarga => return None,
        EstadoUnion::PorContacto => t::RESISTENCIA_POR_CONTACTO.to_owned(),
        EstadoUnion::SinDato => format!(
            "{} {}",
            t::resistencia_sostiene(r.fuerza_n, &de()),
            t::RESISTENCIA_SIN_DATO
        ),
        EstadoUnion::SinPeso => t::resistencia_sin_peso(&de()),
        EstadoUnion::Calculada {
            capacidad_n, uso, ..
        } => format!(
            "{} {}",
            t::resistencia_sostiene(r.fuerza_n, &de()),
            t::resistencia_aguanta(capacidad_n, uso)
        ),
    })
}

fn nombre_origen(doc: &Documento, o: Origen) -> String {
    match o {
        Origen::Pieza(id) => doc
            .proyecto
            .pieza(id)
            .map(|p| p.nombre.clone())
            .unwrap_or_default(),
        Origen::Cajon(u) | Origen::Puerta(u) => doc
            .moviles()
            .moviles
            .iter()
            .find(|m| m.union == u)
            .map(|m| doc.nombre_movil(m))
            .unwrap_or_default(),
    }
}

/// La lista del barrido de choques, con un botón para ver cada uno.
fn seccion_choques(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta, sim: &Simulador) {
    if doc.moviles().moviles.is_empty() {
        ui.label(RichText::new(t::CHOQUES_SIN_MOVILES).color(paleta.texto_tenue));
        return;
    }
    if sim.calculando(doc) {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(t::SIMULACION_CALCULANDO).color(paleta.texto_tenue));
        });
    }
    let Some(choques) = sim.choques() else {
        return;
    };
    if choques.is_empty() {
        ui.label(RichText::new(t::CHOQUES_NINGUNO).color(paleta.bien));
        return;
    }
    let choques = choques.to_vec();
    for c in &choques {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("●").color(paleta.error));
            ui.label(doc.mensaje_choque(c));
            if ui
                .small_button(t::CHOQUES_VER)
                .on_hover_text(t::CHOQUES_VER_AYUDA)
                .clicked()
            {
                doc.cerrar_todo();
                doc.abrir(c.movil, c.fraccion);
            }
        });
    }
}

fn flexion(
    ui: &mut Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    estado: &mut Estado,
    sim: &Simulador,
) {
    {
        // Las piezas con cargas, en el orden del proyecto.
        let mut piezas: Vec<IdPieza> = doc.proyecto.cargas.values().map(|c| c.pieza).collect();
        piezas.sort();
        piezas.dedup();
        if piezas.is_empty() {
            ui.label(RichText::new(t::SIMULACION_SIN_CARGAS).color(paleta.texto_tenue));
            return;
        }
        if sim.calculando(doc) {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(t::SIMULACION_CALCULANDO).color(paleta.texto_tenue));
            });
        }
        let resultados: HashMap<IdPieza, &ResultadoPieza> =
            sim.resultados().iter().map(|r| (r.pieza, r)).collect();
        for id in piezas {
            let elegida = doc.esta_seleccionada(id);
            let recien = elegida && !estado.seleccion_vista.contains(&id);
            let r = egui::Frame::new()
                .fill(if elegida {
                    paleta.seleccion
                } else {
                    Color32::TRANSPARENT
                })
                .inner_margin(4.0)
                .corner_radius(4.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    pieza(ui, doc, paleta, estado, id, resultados.get(&id).copied());
                })
                .response;
            if recien {
                r.scroll_to_me(Some(egui::Align::TOP));
            }
            ui.separator();
        }
        estado.seleccion_vista = doc.seleccion().clone();
    }
}

fn seccion_vuelco(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta, sim: &Simulador) {
    // Los escenarios: ninguno marcado es el mueble vacío.
    let e = &mut doc.escenarios_vuelco;
    ui.checkbox(&mut e.abiertos, t::VUELCO_ABIERTOS)
        .on_hover_text(t::VUELCO_ABIERTOS_AYUDA);
    ui.checkbox(&mut e.carga_cajon, t::VUELCO_CARGA_CAJON)
        .on_hover_text(t::VUELCO_CARGA_CAJON_AYUDA);
    ui.checkbox(&mut e.fuerza_arriba, t::VUELCO_FUERZA)
        .on_hover_text(t::VUELCO_FUERZA_AYUDA);
    ui.checkbox(&mut e.cargas_uso, t::VUELCO_CARGAS_USO)
        .on_hover_text(t::VUELCO_CARGAS_USO_AYUDA);
    if *e == Escenarios::default() {
        ui.label(
            RichText::new(t::VUELCO_VACIO)
                .color(paleta.texto_tenue)
                .small(),
        );
    }
    ui.add_space(4.0);
    if sim.calculando(doc) {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(t::SIMULACION_CALCULANDO).color(paleta.texto_tenue));
        });
    }
    let r = match sim.vuelco() {
        Some(Ok(r)) => r.clone(),
        Some(Err(motivo)) => {
            ui.label(RichText::new(t::vuelco_sin_calcular(*motivo)).color(paleta.texto_tenue));
            return;
        }
        None => return,
    };
    let (color, texto) = match r.estado {
        vuelco::Estado::NoVuelca => (paleta.bien, t::VUELCO_NO_VUELCA),
        vuelco::Estado::Vuelca => (paleta.error, t::VUELCO_VUELCA),
        vuelco::Estado::Anclado => (paleta.bien, t::VUELCO_ANCLADO),
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new("●").color(color).size(18.0));
        ui.label(RichText::new(texto).color(color).strong());
    });
    egui::Grid::new("numeros_vuelco")
        .num_columns(2)
        .spacing([10.0, 3.0])
        .show(ui, |ui| {
            ui.label(RichText::new(t::VUELCO_MASA).color(paleta.texto_tenue));
            ui.label(t::kg(r.masa_kg));
            ui.end_row();
            ui.label(RichText::new(t::VUELCO_MARGEN).color(paleta.texto_tenue));
            ui.label(t::margen_vuelco(r.margen));
            ui.end_row();
            ui.label(RichText::new(t::VUELCO_FUERZA_QUE_VUELCA).color(paleta.texto_tenue));
            ui.label(t::fuerza_vuelco(r.fuerza_vuelco_n, r.altura_fuerza));
            ui.end_row();
            ui.label(RichText::new(t::VUELCO_ANGULO).color(paleta.texto_tenue));
            ui.label(t::grados(r.angulo_critico));
            ui.end_row();
        });
    ui.add_space(4.0);
    ui.label(t::explicacion_vuelco(&r, doc.escenarios_vuelco));
    for a in &r.avisos {
        ui.label(
            RichText::new(t::aviso_vuelco(*a))
                .color(paleta.texto_tenue)
                .small(),
        );
    }
    ui.add_space(4.0);
    match r.estado {
        vuelco::Estado::Vuelca => {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(t::VUELCO_AGREGAR_ANCLAJE)
                    .on_hover_text(t::VUELCO_AGREGAR_ANCLAJE_AYUDA)
                    .clicked()
                {
                    agregar_anclaje(doc);
                }
                let hay = sim.animacion().is_some();
                if doc.reproducir_vuelco.is_some() {
                    if ui.button(t::VUELCO_DETENER).clicked() {
                        doc.reproducir_vuelco = None;
                    }
                } else if ui
                    .add_enabled(hay, egui::Button::new(t::VUELCO_VER_COMO))
                    .on_hover_text(t::VUELCO_VER_COMO_AYUDA)
                    .on_disabled_hover_text(t::SIMULACION_CALCULANDO)
                    .clicked()
                {
                    doc.reproducir_vuelco = Some(std::time::Instant::now());
                }
            });
        }
        vuelco::Estado::Anclado => {
            pared_del_anclaje(ui, doc, paleta);
            if ui.button(t::VUELCO_SACAR_ANCLAJE).clicked() {
                let ids = doc.proyecto.anclajes.keys().copied().collect();
                doc.ejecutar(Comando::BorrarAnclajes(ids), t::ACCION_SACAR_ANCLAJE);
            }
        }
        vuelco::Estado::NoVuelca => {}
    }
}

/// Hasta cuántos mm de la pared se da por bueno un anclaje: deja lugar para el zócalo o un
/// listón separador. Es un criterio de la interfaz para avisar, no un dato técnico.
const ANCLAJE_HASTA_PARED: f64 = 50.0;

/// Con habitación, dice si cada anclaje tiene una pared detrás y a cuánto está.
fn pared_del_anclaje(ui: &mut Ui, doc: &Documento, paleta: &Paleta) {
    let Some(h) = &doc.proyecto.habitacion else {
        return;
    };
    for a in doc.proyecto.anclajes.values() {
        let Some(p) = doc.proyecto.pieza(a.pieza) else {
            continue;
        };
        let punto = p.transformacion.aplicar(a.local);
        let (texto, color) = match h.pared_mas_cercana(punto) {
            None => (t::ANCLAJE_SIN_PARED.to_owned(), paleta.aviso),
            Some((lado, d)) if d > ANCLAJE_HASTA_PARED => (
                t::anclaje_lejos(t::parte_habitacion(Parte::Pared(lado)), d),
                paleta.aviso,
            ),
            Some((lado, _)) => (
                t::anclaje_en(t::parte_habitacion(Parte::Pared(lado))),
                paleta.bien,
            ),
        };
        ui.label(RichText::new(texto).color(color));
    }
}

/// Agrega un anclaje a la pared atrás y arriba del mueble: en el medio del borde de atrás
/// (el frente mira a −Y) de la pieza más alta.
pub fn agregar_anclaje(doc: &mut Documento) -> bool {
    let elegida = doc.proyecto.piezas_visibles().max_by(|a, b| {
        let (ma, mb) = (a.caja_envolvente().1, b.caja_envolvente().1);
        ma.z.total_cmp(&mb.z).then(ma.y.total_cmp(&mb.y))
    });
    let Some((pieza, local)) = elegida.map(|p| {
        let (min, max) = p.caja_envolvente();
        let punto = DVec3::new((min.x + max.x) * 0.5, max.y, max.z);
        (p.id, p.transformacion.invertir(punto))
    }) else {
        return false;
    };
    let anclaje = Anclaje {
        id: doc.proyecto.reservar_id_anclaje(),
        pieza,
        local,
    };
    doc.ejecutar(Comando::CrearAnclajes(vec![anclaje]), t::ACCION_ANCLAR)
}

fn aviso_orientativo(ui: &mut Ui, paleta: &Paleta) {
    egui::Frame::new()
        .fill(paleta.fondo_tenue)
        .stroke(egui::Stroke::new(1.0, paleta.aviso))
        .inner_margin(8.0)
        .corner_radius(4.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(t::SIMULACION_ORIENTATIVA)
                    .color(paleta.aviso)
                    .strong(),
            );
            ui.label(RichText::new(t::SIMULACION_ORIENTATIVA_DETALLE).color(paleta.texto_tenue));
        });
}

fn preset(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta) {
    ui.label(RichText::new(t::SIMULACION_PRESET).strong());
    let presets = doc.datos_simulacion.presets_carga.clone();
    let actual = doc
        .preset_carga
        .as_ref()
        .and_then(|id| presets.iter().find(|p| &p.id == id))
        .map_or(t::SIMULACION_PRESET_A_MANO.to_owned(), |p| p.nombre.clone());
    egui::ComboBox::from_id_salt("preset_carga")
        .selected_text(actual)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut doc.preset_carga, None, t::SIMULACION_PRESET_A_MANO);
            for p in &presets {
                let texto = match p.valor.valor_o_centro() {
                    Some(v) => t::preset_con_valor(&p.nombre, v, p.tipo),
                    None => format!("{} ({})", p.nombre, t::SIN_DATO),
                };
                ui.selectable_value(&mut doc.preset_carga, Some(p.id.clone()), texto);
            }
        });
    if presets.is_empty() {
        ui.label(
            RichText::new(t::SIMULACION_SIN_PRESETS)
                .color(paleta.texto_tenue)
                .small(),
        );
    }
}

fn pieza(
    ui: &mut Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    estado: &mut Estado,
    id: IdPieza,
    resultado: Option<&ResultadoPieza>,
) {
    let Some(p) = doc.proyecto.pieza(id) else {
        return;
    };
    let nombre = if p.nombre.is_empty() {
        t::SIN_NOMBRE.to_owned()
    } else {
        p.nombre.clone()
    };
    let calculo = resultado.map(|r| &r.resultado);
    ui.horizontal(|ui| {
        let (color, texto) = match calculo {
            Some(Ok(c)) => (color_semaforo(c.semaforo, paleta), t::semaforo(c.semaforo)),
            Some(Err(_)) => (paleta.texto_tenue, t::SIMULACION_SIN_CALCULAR),
            None => (paleta.texto_tenue, t::SIMULACION_CALCULANDO),
        };
        ui.label(RichText::new("●").color(color).size(18.0));
        if ui
            .link(RichText::new(&nombre).strong())
            .on_hover_text(t::SIMULACION_ELEGIR_PIEZA)
            .clicked()
        {
            doc.seleccionar([id], false);
        }
        ui.label(RichText::new(texto).color(color));
    });
    match calculo {
        Some(Ok(c)) => numeros(ui, paleta, &nombre, c),
        Some(Err(motivo)) => {
            ui.label(RichText::new(t::sin_calcular(*motivo)).color(paleta.texto_tenue));
        }
        None => {}
    }
    cargas_de(ui, doc, paleta, estado, id);
}

fn numeros(ui: &mut Ui, paleta: &Paleta, nombre: &str, c: &Calculo) {
    egui::Grid::new(("numeros_flexion", nombre))
        .num_columns(2)
        .spacing([10.0, 3.0])
        .show(ui, |ui| {
            ui.label(RichText::new(t::SIMULACION_FLECHA).color(paleta.texto_tenue));
            ui.label(t::flecha(c.flecha, c.luz));
            ui.end_row();
            ui.label(RichText::new(t::SIMULACION_LUZ).color(paleta.texto_tenue));
            ui.label(t::mm_texto(c.luz));
            ui.end_row();
            ui.label(RichText::new(t::SIMULACION_SEGURIDAD).color(paleta.texto_tenue));
            ui.label(
                c.factor_seguridad
                    .map_or(t::SIN_DATO.to_owned(), t::factor_seguridad),
            );
            ui.end_row();
            ui.label(RichText::new(t::SIMULACION_CARGA_MAXIMA).color(paleta.texto_tenue));
            ui.label(c.carga_maxima_kg.map_or(t::SIN_DATO.to_owned(), t::kg));
            ui.end_row();
        });
    ui.add_space(4.0);
    ui.label(t::explicacion_flexion(nombre, c));
    for a in &c.avisos {
        ui.label(
            RichText::new(t::aviso_flexion(*a))
                .color(paleta.texto_tenue)
                .small(),
        );
    }
}

fn cargas_de(ui: &mut Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado, id: IdPieza) {
    let cargas: Vec<Carga> = doc
        .proyecto
        .cargas
        .values()
        .filter(|c| c.pieza == id)
        .cloned()
        .collect();
    let mut cambio: Option<Carga> = None;
    let mut borrar: Option<IdCarga> = None;
    for c in cargas {
        ui.horizontal(|ui| {
            let tipo = match c.tipo {
                TipoCarga::Distribuida { .. } => t::CARGA_REPARTIDA,
                TipoCarga::Puntual { .. } => t::CARGA_PUNTUAL,
            };
            let nombre = if c.nombre.is_empty() {
                t::CARGA
            } else {
                c.nombre.as_str()
            };
            ui.label(RichText::new(format!("{nombre} ({tipo})")).color(paleta.texto_tenue));
            let valor = estado.edicion.entry(c.id).or_insert(c.kg());
            let r = ui.add(
                egui::DragValue::new(valor)
                    .range(0.1..=10_000.0)
                    .speed(0.5)
                    .suffix(" kg")
                    .custom_formatter(|v, _| t::decimal(v, 1))
                    .custom_parser(|s| s.trim().replace(',', ".").parse().ok()),
            );
            // Se aplica al soltar o al salir del campo: un solo paso de deshacer.
            if (r.drag_stopped() || r.lost_focus()) && (*valor - c.kg()).abs() > 1e-9 {
                let mut nueva = c.clone();
                nueva.tipo = match c.tipo {
                    TipoCarga::Distribuida { .. } => TipoCarga::Distribuida { kg: *valor },
                    TipoCarga::Puntual { local, .. } => TipoCarga::Puntual { kg: *valor, local },
                };
                cambio = Some(nueva);
            } else if !r.dragged() && !r.has_focus() {
                // Lo que vino de deshacer o rehacer.
                *valor = c.kg();
            }
            let mut sostenida = c.sostenida;
            if ui
                .checkbox(&mut sostenida, t::CARGA_SOSTENIDA)
                .on_hover_text(t::CARGA_SOSTENIDA_AYUDA)
                .changed()
            {
                let mut nueva = c.clone();
                nueva.sostenida = sostenida;
                cambio = Some(nueva);
            }
            if ui
                .small_button("🗑")
                .on_hover_text(t::CARGA_BORRAR)
                .clicked()
            {
                borrar = Some(c.id);
            }
        });
    }
    if let Some(c) = cambio {
        doc.ejecutar(Comando::ReemplazarCargas(vec![c]), t::ACCION_CAMBIAR_CARGA);
    }
    if let Some(id) = borrar {
        estado.edicion.remove(&id);
        doc.ejecutar(Comando::BorrarCargas(vec![id]), t::ACCION_BORRAR_CARGA);
    }
}
