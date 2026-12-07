//! Corre la simulación en un hilo aparte (especificación 6): cuando cambia el modelo, espera
//! a que se quede quieto un rato (debounce) y calcula. Una a la vez; si el modelo cambió
//! mientras calculaba, el resultado viejo se tira y se vuelve a calcular.
//!
//! Calcula la flexión de las piezas cargadas y el vuelco del mueble con los escenarios
//! elegidos en el panel. La «clave» de un resultado junta el estado del modelo y los
//! escenarios: cambiar cualquiera de los dos lo recalcula.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use std::hash::{Hash, Hasher};

use nucleo::{IdMaterial, Material};
use simulacion::flexion::{Propiedades, ResultadoPieza, flexion};
use simulacion::vuelco::{self, DatosVuelco};

use crate::documento::Documento;

/// Cuánto tiene que quedarse quieto el modelo antes de calcular.
const QUIETO: Duration = Duration::from_millis(300);
/// Cada cuánto se mira si terminó el hilo.
const ESPERA_HILO: Duration = Duration::from_millis(50);

/// Lo que da una corrida.
#[derive(Clone, Debug, PartialEq)]
pub struct Resultados {
    pub flexion: Vec<ResultadoPieza>,
    pub vuelco: Result<vuelco::Resultado, vuelco::SinCalcular>,
    /// El barrido de choques al abrir (cada puerta y cajón solo, el resto cerrado).
    pub choques: Vec<simulacion::choques::Choque>,
}

#[derive(Default)]
pub struct Simulador {
    /// El último resultado y de qué clave es.
    resultado: Option<(u64, Resultados)>,
    /// El cálculo en curso y de qué clave es.
    calculo: Option<(u64, Receiver<Resultados>)>,
    /// La última clave que se vio y desde cuándo.
    visto: Option<(u64, Instant)>,
}

/// El estado del modelo junto con los escenarios de vuelco.
fn clave(doc: &Documento) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    doc.modelo().hash(&mut h);
    let e = doc.escenarios_vuelco;
    (e.abiertos, e.carga_cajon, e.fuerza_arriba, e.cargas_uso).hash(&mut h);
    h.finish()
}

impl Simulador {
    /// El último resultado de flexión (puede ser de un modelo un poco anterior mientras
    /// calcula).
    pub fn resultados(&self) -> &[ResultadoPieza] {
        self.resultado
            .as_ref()
            .map_or(&[], |(_, r)| r.flexion.as_slice())
    }

    /// El último resultado de vuelco.
    pub fn vuelco(&self) -> Option<&Result<vuelco::Resultado, vuelco::SinCalcular>> {
        self.resultado.as_ref().map(|(_, r)| &r.vuelco)
    }

    /// El último barrido de choques.
    pub fn choques(&self) -> Option<&[simulacion::choques::Choque]> {
        self.resultado.as_ref().map(|(_, r)| r.choques.as_slice())
    }

    /// De qué clave (modelo y escenarios) es el último resultado.
    pub fn modelo_resultado(&self) -> Option<u64> {
        self.resultado.as_ref().map(|(m, _)| *m)
    }

    /// Si el resultado que se muestra no es del modelo y los escenarios de ahora.
    pub fn calculando(&self, doc: &Documento) -> bool {
        let k = clave(doc);
        self.resultado.as_ref().is_none_or(|(m, _)| *m != k)
    }

    /// Llamar en cada cuadro: recibe lo que terminó y lanza lo que haga falta.
    pub fn actualizar(&mut self, ctx: &egui::Context, doc: &Documento) {
        let modelo = clave(doc);
        if let Some((m, rx)) = &self.calculo {
            match rx.try_recv() {
                Ok(r) => {
                    self.resultado = Some((*m, r));
                    self.calculo = None;
                }
                Err(TryRecvError::Disconnected) => self.calculo = None,
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(ESPERA_HILO);
                    return;
                }
            }
        }
        if self.resultado.as_ref().is_some_and(|(m, _)| *m == modelo) {
            return;
        }
        // Sin piezas no hay nada que calcular: el resultado vacío es inmediato.
        if doc.proyecto.piezas.is_empty() {
            self.resultado = Some((
                modelo,
                Resultados {
                    flexion: Vec::new(),
                    vuelco: Err(vuelco::SinCalcular::SinPiezas),
                    choques: Vec::new(),
                },
            ));
            return;
        }
        let ahora = Instant::now();
        match self.visto {
            Some((m, desde)) if m == modelo => {
                let falta = QUIETO.saturating_sub(ahora - desde);
                if !falta.is_zero() {
                    ctx.request_repaint_after(falta);
                    return;
                }
            }
            _ => {
                self.visto = Some((modelo, ahora));
                ctx.request_repaint_after(QUIETO);
                return;
            }
        }
        self.lanzar(doc, modelo);
        ctx.request_repaint_after(ESPERA_HILO);
    }

    fn lanzar(&mut self, doc: &Documento, modelo: u64) {
        let proyecto = doc.proyecto.clone();
        let materiales = propiedades(doc);
        let datos = datos_vuelco(doc);
        let escenarios = doc.escenarios_vuelco;
        let (tx, rx) = mpsc::channel();
        let hilo = std::thread::Builder::new()
            .name("simulacion".into())
            .spawn(move || {
                let inicio = Instant::now();
                let flexion = flexion(&proyecto, &materiales);
                let medio = inicio.elapsed();
                let vuelco = vuelco::vuelco(&proyecto, &datos, escenarios);
                let tercio = inicio.elapsed();
                let moviles = simulacion::cinematica::moviles(&proyecto);
                let choques = simulacion::choques::barrido(&proyecto, &moviles);
                log::info!(
                    "flexión de {} piezas cargadas en {medio:?}; vuelco en {:?}; choques de {} \
                     móviles en {:?}",
                    flexion.len(),
                    tercio - medio,
                    moviles.moviles.len(),
                    inicio.elapsed() - tercio
                );
                tx.send(Resultados {
                    flexion,
                    vuelco,
                    choques,
                })
                .ok();
            });
        match hilo {
            Ok(_) => self.calculo = Some((modelo, rx)),
            Err(e) => log::error!("no se pudo lanzar la simulación: {e}"),
        }
    }
}

/// Lo que la simulación necesita de cada material de las piezas cargadas.
pub fn propiedades(doc: &Documento) -> HashMap<IdMaterial, Propiedades> {
    let mut v = HashMap::new();
    for c in doc.proyecto.cargas.values() {
        let Some(p) = doc.proyecto.pieza(c.pieza) else {
            continue;
        };
        if v.contains_key(&p.material) {
            continue;
        }
        let Some(m) = doc.material(&p.material) else {
            continue;
        };
        v.insert(p.material.clone(), de_material(doc, m));
    }
    v
}

/// Lo que el vuelco necesita: la densidad de cada material del proyecto y los datos de los
/// ensayos (con fuente; `None` si faltan).
pub fn datos_vuelco(doc: &Documento) -> DatosVuelco {
    let mut densidades = HashMap::new();
    for p in doc.proyecto.piezas.values() {
        if densidades.contains_key(&p.material) {
            continue;
        }
        if let Some(d) = doc.material(&p.material).and_then(|m| m.densidad()) {
            densidades.insert(p.material.clone(), d);
        }
    }
    let v = &doc.datos_simulacion.vuelco;
    DatosVuelco {
        densidades,
        carga_cajon_kg: v.carga_cajon_kg.valor_o_centro(),
        fuerza_n: v.fuerza_horizontal_n.valor_o_centro(),
        altura_minima_mm: v.altura_minima_mueble_mm.valor_o_centro(),
    }
}

fn de_material(doc: &Documento, m: &Material) -> Propiedades {
    let fluencia = doc.datos_simulacion.fluencia.de(m).valor_o_centro();
    match m {
        Material::Madera(x) => Propiedades {
            moe: x.moe_mpa.valor_o_centro(),
            mor: x.mor_mpa.valor_o_centro(),
            densidad: x.densidad_kg_m3.valor_o_centro(),
            fluencia,
            sin_veta: false,
            // El espesor cepillado más chico que se saca de cada espesor comercial (del
            // lado seguro).
            espesores: doc
                .catalogo
                .comerciales()
                .espesores
                .iter()
                .map(|e| e.cepillado_mm_min)
                .collect(),
        },
        Material::Tablero(x) => Propiedades {
            moe: x.moe_mpa.valor_o_centro(),
            mor: x.mor_mpa.valor_o_centro(),
            densidad: x.densidad_kg_m3.valor_o_centro(),
            fluencia,
            sin_veta: x.sin_veta,
            espesores: x.espesores_mm.clone(),
        },
    }
}
