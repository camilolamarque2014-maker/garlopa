//! Corre la simulación en un hilo aparte (especificación 6): cuando cambia el modelo, espera
//! a que se quede quieto un rato (debounce) y calcula. Una a la vez; si el modelo cambió
//! mientras calculaba, el resultado viejo se tira y se vuelve a calcular.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use nucleo::{IdMaterial, Material};
use simulacion::flexion::{Propiedades, ResultadoPieza, flexion};

use crate::documento::Documento;

/// Cuánto tiene que quedarse quieto el modelo antes de calcular.
const QUIETO: Duration = Duration::from_millis(300);
/// Cada cuánto se mira si terminó el hilo.
const ESPERA_HILO: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct Simulador {
    /// El último resultado y de qué estado del modelo es.
    resultado: Option<(u64, Vec<ResultadoPieza>)>,
    /// El cálculo en curso y de qué estado del modelo es.
    calculo: Option<(u64, Receiver<Vec<ResultadoPieza>>)>,
    /// El último estado del modelo que se vio y desde cuándo.
    visto: Option<(u64, Instant)>,
}

impl Simulador {
    /// El último resultado (puede ser de un modelo un poco anterior mientras calcula).
    pub fn resultados(&self) -> &[ResultadoPieza] {
        self.resultado.as_ref().map_or(&[], |(_, r)| r.as_slice())
    }

    /// De qué estado del modelo es el último resultado.
    pub fn modelo_resultado(&self) -> Option<u64> {
        self.resultado.as_ref().map(|(m, _)| *m)
    }

    /// Si el resultado que se muestra no es del modelo de ahora.
    pub fn calculando(&self, doc: &Documento) -> bool {
        self.resultado
            .as_ref()
            .is_none_or(|(m, _)| *m != doc.modelo())
    }

    /// Llamar en cada cuadro: recibe lo que terminó y lanza lo que haga falta.
    pub fn actualizar(&mut self, ctx: &egui::Context, doc: &Documento) {
        let modelo = doc.modelo();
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
        // Sin cargas no hay nada que calcular: el resultado vacío es inmediato.
        if doc.proyecto.cargas.is_empty() {
            self.resultado = Some((modelo, Vec::new()));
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
        let (tx, rx) = mpsc::channel();
        let hilo = std::thread::Builder::new()
            .name("simulacion".into())
            .spawn(move || {
                let inicio = Instant::now();
                let r = flexion(&proyecto, &materiales);
                log::info!(
                    "flexión de {} piezas cargadas en {:?}",
                    r.len(),
                    inicio.elapsed()
                );
                tx.send(r).ok();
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
