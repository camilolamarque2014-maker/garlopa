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
use simulacion::uniones::DatosUniones;
use simulacion::vuelco::{self, DatosVuelco};

/// Hasta cuántas bisagras por puerta se buscan en la tabla del fabricante.
const MAX_BISAGRAS: u32 = 12;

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
    /// La resistencia de cada unión.
    pub uniones: Vec<simulacion::uniones::ResultadoUnion>,
    /// La animación del vuelco, si vuelca.
    pub animacion: Option<simulacion::animacion::Animacion>,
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

    /// La última resistencia de las uniones.
    pub fn uniones(&self) -> &[simulacion::uniones::ResultadoUnion] {
        self.resultado
            .as_ref()
            .map_or(&[], |(_, r)| r.uniones.as_slice())
    }

    /// La animación del último vuelco (solo si vuelca).
    pub fn animacion(&self) -> Option<&simulacion::animacion::Animacion> {
        self.resultado
            .as_ref()
            .and_then(|(_, r)| r.animacion.as_ref())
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
                    uniones: Vec::new(),
                    animacion: None,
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
        let datos_uniones = datos_uniones(doc, &datos);
        let escenarios = doc.escenarios_vuelco;
        let (tx, rx) = mpsc::channel();
        let hilo = std::thread::Builder::new()
            .name("simulacion".into())
            .spawn(move || {
                tx.send(calcular(
                    &proyecto,
                    &materiales,
                    &datos,
                    &datos_uniones,
                    escenarios,
                ))
                .ok();
            });
        match hilo {
            Ok(_) => self.calculo = Some((modelo, rx)),
            Err(e) => log::error!("no se pudo lanzar la simulación: {e}"),
        }
    }

    /// Calcula ya, en este hilo (para los tests).
    #[cfg(test)]
    pub fn calculado(doc: &Documento) -> Self {
        let datos = datos_vuelco(doc);
        let r = calcular(
            &doc.proyecto,
            &propiedades(doc),
            &datos,
            &datos_uniones(doc, &datos),
            doc.escenarios_vuelco,
        );
        Self {
            resultado: Some((clave(doc), r)),
            ..Self::default()
        }
    }
}

/// Una corrida entera: flexión, vuelco (con su animación si vuelca), choques y uniones.
fn calcular(
    proyecto: &nucleo::Proyecto,
    materiales: &HashMap<IdMaterial, Propiedades>,
    datos: &DatosVuelco,
    datos_uniones: &DatosUniones,
    escenarios: vuelco::Escenarios,
) -> Resultados {
    let inicio = Instant::now();
    let flexion = flexion(proyecto, materiales);
    let medio = inicio.elapsed();
    let vuelco = vuelco::vuelco(proyecto, datos, escenarios);
    let animacion = match &vuelco {
        Ok(r) if r.estado == vuelco::Estado::Vuelca => Some(simulacion::animacion::animar(
            proyecto, datos, escenarios, r,
        )),
        _ => None,
    };
    let tercio = inicio.elapsed();
    let moviles = simulacion::cinematica::moviles(proyecto);
    let choques = simulacion::choques::barrido(proyecto, &moviles);
    let uniones = simulacion::uniones::uniones(proyecto, &flexion, &moviles, datos_uniones);
    log::info!(
        "flexión de {} piezas cargadas en {medio:?}; vuelco y su animación en {:?}; choques y \
         uniones de {} móviles en {:?}",
        flexion.len(),
        tercio - medio,
        moviles.moviles.len(),
        inicio.elapsed() - tercio
    );
    Resultados {
        flexion,
        vuelco,
        choques,
        uniones,
        animacion,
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

/// Lo que la resistencia de las uniones necesita: las densidades (las mismas del vuelco)
/// y las cargas declaradas de los herrajes (con fuente; `None` si faltan).
pub fn datos_uniones(doc: &Documento, vuelco: &DatosVuelco) -> DatosUniones {
    use nucleo::datos_simulacion::{Esfuerzo, Por};
    DatosUniones {
        densidades: vuelco.densidades.clone(),
        soporte_n: doc
            .datos_simulacion
            .capacidad("soporte_estante", Esfuerzo::Corte, Por::Elemento)
            .and_then(|c| c.valor_n.valor_o_centro()),
        correderas_par_kg: doc.herrajes.carga_correderas_kg(),
        bisagras_kg: (1..=MAX_BISAGRAS)
            .filter_map(|n| Some((n, doc.herrajes.peso_max_puerta_kg(n)?)))
            .collect(),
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
