//! Flexión de las piezas cargadas (especificación 6.1): cada pieza horizontal con cargas
//! se calcula como una viga ([`crate::viga`]) apoyada en las piezas con las que tiene
//! uniones.
//!
//! - **Apoyos:** una pieza unida que baja más que el medio del espesor de la cargada (un
//!   lateral, una pata, un listón) la sostiene. Se proyecta en los ejes de la cargada: si
//!   cruza casi todo el ancho, es un apoyo en el punto medio de lo que ocupa a lo largo.
//!   Una pieza que corre a lo largo de la luz (un fondo) no cuenta: del lado seguro.
//! - **Luz:** se prueba a lo largo y a lo ancho; si las dos sirven (un tablero apoyado en
//!   los cuatro lados), se toma la que más flecha da (del lado seguro).
//! - **Veta:** la madera maciza se calcula con el MOE y el MOR a lo largo de la veta; si
//!   la luz va contra la veta no hay dato y no se calcula. Los tableros usan su ficha.
//! - **Apoyo:** todos se calculan como apoyo simple. La ranura encolada es semiempotrada
//!   (6.1), pero sin un dato con fuente del grado de empotramiento se toma apoyo simple,
//!   que es lo conservador, y el resultado lo avisa.
//! - **Peso propio:** se suma, como carga sostenida, si se conoce la densidad.
//! - **Fluencia:** la flecha de las cargas sostenidas (y del peso propio) se multiplica
//!   por el factor de fluencia del material, si hay dato.
//!
//! Criterios: flecha ≤ L/600 verde, ≤ L/300 amarillo, más rojo; factor de seguridad sobre
//! el MOR ≥ 3 verde, ≥ 2 amarillo, menos rojo. Gana el peor. En un voladizo, L es el doble
//! del voladizo (la convención usual para comparar con los mismos límites).

use std::collections::HashMap;

use glam::DVec3;
use nucleo::carga::TipoCarga;
use nucleo::pieza::Veta;
use nucleo::union::TipoUnion;
use nucleo::{IdMaterial, IdPieza, IdUnion, Pieza, Proyecto};

use crate::viga::{self, Apoyo, Puntual, Repartida, Solucion, TipoApoyo, Viga};

/// Aceleración de la gravedad para pasar de kg a N (m/s²).
pub const GRAVEDAD: f64 = 9.81;
/// Flecha que no se nota: L/600 (6.1).
pub const FLECHA_VERDE: f64 = 600.0;
/// Flecha que se nota pero se tolera: L/300 (6.1).
pub const FLECHA_AMARILLA: f64 = 300.0;
/// Factor de seguridad sobre el MOR para verde (6.1).
pub const SEGURIDAD_VERDE: f64 = 3.0;
/// Factor de seguridad sobre el MOR para amarillo (6.1).
pub const SEGURIDAD_AMARILLA: f64 = 2.0;
/// Coseno mínimo entre el espesor de la pieza y la vertical para que sea horizontal.
const HORIZONTAL: f64 = 0.98;
/// Parte del ancho que tiene que cruzar una pieza para ser un apoyo a lo largo.
const CRUCE_MINIMO: f64 = 0.5;
/// Dos apoyos más cerca que esto (mm) son el mismo.
const MISMO_APOYO: f64 = 1.0;
/// Una pieza cuyo tope queda hasta esto (mm) por encima de la base de la cargada la
/// sostiene desde abajo (por contacto).
const DEBAJO: f64 = 1.0;

/// Lo que la flexión necesita de un material (de la ficha y de los datos).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Propiedades {
    /// Módulo de elasticidad en flexión (MPa), a lo largo de la veta.
    pub moe: Option<f64>,
    /// Módulo de rotura (MPa), a lo largo de la veta.
    pub mor: Option<f64>,
    /// kg/m³.
    pub densidad: Option<f64>,
    /// Factor de fluencia para cargas sostenidas.
    pub fluencia: Option<f64>,
    /// Tablero sin dirección: vale igual a lo largo y a lo ancho.
    pub sin_veta: bool,
    /// Espesores en que se consigue (mm), para sugerir uno más grueso.
    pub espesores: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Semaforo {
    Verde,
    Amarillo,
    Rojo,
}

impl Semaforo {
    pub fn de_flecha(flecha: f64, luz: f64) -> Semaforo {
        if flecha <= luz / FLECHA_VERDE {
            Semaforo::Verde
        } else if flecha <= luz / FLECHA_AMARILLA {
            Semaforo::Amarillo
        } else {
            Semaforo::Rojo
        }
    }

    pub fn de_seguridad(factor: f64) -> Semaforo {
        if factor >= SEGURIDAD_VERDE {
            Semaforo::Verde
        } else if factor >= SEGURIDAD_AMARILLA {
            Semaforo::Amarillo
        } else {
            Semaforo::Rojo
        }
    }
}

/// Por qué una pieza cargada no se pudo calcular.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SinCalcular {
    /// No está acostada: la flexión de piezas paradas no se calcula.
    NoHorizontal,
    /// No tiene uniones que la sostengan de los dos lados.
    SinApoyos,
    /// El material no tiene MOE.
    SinDatos,
    /// La luz va contra la veta de la madera maciza (no hay MOE en esa dirección).
    ContraLaVeta,
}

/// Algo que conviene saber del resultado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aviso {
    /// Hay cargas sostenidas pero el material no tiene factor de fluencia.
    SinFluencia,
    /// Falta el MOR: no hay factor de seguridad.
    SinMor,
    /// Falta la densidad: no se sumó el peso propio.
    SinPesoPropio,
    /// Una ranura encolada se calculó como apoyo simple.
    RanuraComoApoyoSimple,
}

/// Qué cambio la deja en verde (o mejor que ahora).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sugerencia {
    /// Un espesor comercial mayor (mm).
    Espesor(f64),
    /// Un apoyo más en el medio del tramo más largo.
    ApoyoAlMedio,
}

/// La curva de la pieza, para dibujarla deformada y con el mapa de colores.
#[derive(Clone, Debug, PartialEq)]
pub struct Curva {
    /// El eje de la luz en los ejes de la pieza (`DVec3::X` o `DVec3::Y`).
    pub eje: DVec3,
    /// Posición a lo largo de la luz (mm, en los ejes de la pieza).
    pub xs: Vec<f64>,
    /// Flecha (mm, hacia abajo), a largo plazo si hay cargas sostenidas.
    pub flecha: Vec<f64>,
    /// Tensión de flexión sobre el MOR (0 = nada, 1 = rompe). Vacía si falta el MOR.
    pub tension: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Calculo {
    pub semaforo: Semaforo,
    /// La luz de referencia para el criterio de flecha (mm).
    pub luz: f64,
    /// Flecha máxima (mm), con la fluencia si corresponde.
    pub flecha: f64,
    /// Flecha apenas cargada (mm), sin fluencia.
    pub flecha_inicial: f64,
    /// Si la flecha incluye la fluencia.
    pub con_fluencia: bool,
    pub factor_seguridad: Option<f64>,
    /// Lo que suman las cargas del usuario (kg), sin el peso propio.
    pub carga_kg: f64,
    /// La carga del usuario con la que pasa a rojo (kg).
    pub carga_maxima_kg: Option<f64>,
    pub sugerencias: Vec<Sugerencia>,
    pub avisos: Vec<Aviso>,
    pub curva: Curva,
    /// Las reacciones de los apoyos (para las uniones, en la Fase 5).
    pub reacciones: Vec<viga::Reaccion>,
    /// Qué uniones forman cada apoyo (en la posición `x` de su reacción).
    pub apoyos: Vec<ApoyoUnion>,
}

/// Un apoyo de la viga y las uniones que lo forman.
#[derive(Clone, Debug, PartialEq)]
pub struct ApoyoUnion {
    /// Posición a lo largo de la luz (mm), la misma que la de su reacción.
    pub x: f64,
    pub uniones: Vec<UnionDelApoyo>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnionDelApoyo {
    pub union: IdUnion,
    /// La pieza cargada se apoya en la otra (la otra está debajo, o la sostiene una
    /// ranura): la carga pasa por contacto y la unión casi no trabaja.
    pub por_contacto: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResultadoPieza {
    pub pieza: IdPieza,
    pub resultado: Result<Calculo, SinCalcular>,
}

/// Calcula todas las piezas con cargas (visibles o no: la carga existe igual).
pub fn flexion(
    proyecto: &Proyecto,
    materiales: &HashMap<IdMaterial, Propiedades>,
) -> Vec<ResultadoPieza> {
    let mut cargadas: Vec<IdPieza> = proyecto.cargas.values().map(|c| c.pieza).collect();
    cargadas.sort();
    cargadas.dedup();
    cargadas
        .into_iter()
        .filter_map(|id| {
            let p = proyecto.pieza(id)?;
            let sin = Propiedades::default();
            let m = materiales.get(&p.material).unwrap_or(&sin);
            Some(ResultadoPieza {
                pieza: id,
                resultado: calcular_pieza(proyecto, p, m),
            })
        })
        .collect()
}

/// Un apoyo en los ejes de la pieza: lo que ocupa a lo largo (x) y a lo ancho (y).
#[derive(Clone, Copy, Debug)]
struct Huella {
    min: [f64; 2],
    max: [f64; 2],
    tipo: TipoUnion,
    union: UnionDelApoyo,
}

/// Las piezas unidas que sostienen a `p`, proyectadas en sus ejes.
fn huellas(proyecto: &Proyecto, p: &Pieza) -> Vec<Huella> {
    let centro_z = p.transformacion.aplicar(p.medidas.como_vector() * 0.5).z;
    let base_z = esquinas(p)
        .iter()
        .map(|e| e.z)
        .fold(f64::INFINITY, f64::min);
    proyecto
        .uniones_de(p.id)
        .filter(|u| !matches!(u.tipo(), TipoUnion::Bisagras | TipoUnion::Correderas))
        .filter_map(|u| {
            let otra = u.piezas.iter().find(|id| **id != p.id)?;
            let o = proyecto.pieza(*otra)?;
            let esquinas = esquinas(o);
            // Solo sostiene si baja más que el medio de la cargada.
            let baja = esquinas.iter().map(|e| e.z).fold(f64::INFINITY, f64::min);
            if baja >= centro_z {
                return None;
            }
            let tope = esquinas
                .iter()
                .map(|e| e.z)
                .fold(f64::NEG_INFINITY, f64::max);
            let por_contacto = tope <= base_z + DEBAJO
                || matches!(
                    u.tipo(),
                    TipoUnion::RanuraEstante | TipoUnion::ColaMilanoDeslizante
                );
            let locales: Vec<DVec3> = esquinas
                .iter()
                .map(|e| p.transformacion.invertir(*e))
                .collect();
            let min = |k: usize| locales.iter().map(|v| v[k]).fold(f64::INFINITY, f64::min);
            let max = |k: usize| {
                locales
                    .iter()
                    .map(|v| v[k])
                    .fold(f64::NEG_INFINITY, f64::max)
            };
            Some(Huella {
                min: [min(0), min(1)],
                max: [max(0), max(1)],
                tipo: u.tipo(),
                union: UnionDelApoyo {
                    union: u.id,
                    por_contacto,
                },
            })
        })
        .collect()
}

/// Las 8 esquinas de una pieza, en el modelo.
fn esquinas(p: &Pieza) -> Vec<DVec3> {
    let m = p.medidas.como_vector();
    (0..8)
        .map(|i| {
            let local = DVec3::new(
                if i & 1 == 0 { 0.0 } else { m.x },
                if i & 2 == 0 { 0.0 } else { m.y },
                if i & 4 == 0 { 0.0 } else { m.z },
            );
            p.transformacion.aplicar(local)
        })
        .collect()
}

/// Un apoyo a lo largo de un eje: posición, tipo (del primero) y sus uniones.
type ApoyoEn = (f64, TipoUnion, Vec<UnionDelApoyo>);

/// Los apoyos a lo largo del eje `k` (0: largo, 1: ancho).
fn apoyos_en(huellas: &[Huella], tamano: [f64; 2], k: usize) -> Vec<ApoyoEn> {
    let otro = 1 - k;
    let mut v: Vec<ApoyoEn> = huellas
        .iter()
        .filter_map(|h| {
            let tramo = |i: usize| {
                (
                    h.min[i].clamp(0.0, tamano[i]),
                    h.max[i].clamp(0.0, tamano[i]),
                )
            };
            let (a, b) = tramo(otro);
            // Tiene que cruzar casi todo el ancho...
            if b - a < CRUCE_MINIMO * tamano[otro] {
                return None;
            }
            // ...y no correr a lo largo de la luz.
            let (c, d) = tramo(k);
            if d - c > CRUCE_MINIMO * tamano[k] {
                return None;
            }
            Some(((c + d) * 0.5, h.tipo, vec![h.union]))
        })
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.dedup_by(|a, b| {
        let mismo = (a.0 - b.0).abs() < MISMO_APOYO;
        if mismo {
            b.2.append(&mut a.2);
        }
        mismo
    });
    v
}

/// La luz de referencia: el tramo más largo entre apoyos o el doble del voladizo más largo.
fn luz_de_referencia(apoyos: &[f64], largo: f64) -> f64 {
    let (Some(primero), Some(ultimo)) = (apoyos.first(), apoyos.last()) else {
        return largo;
    };
    let tramos = apoyos.windows(2).map(|w| w[1] - w[0]);
    let voladizos = [2.0 * primero, 2.0 * (largo - ultimo)];
    tramos.chain(voladizos).fold(0.0, f64::max)
}

/// Los datos de un cálculo, para poder repetirlo con otro espesor o con otro apoyo.
#[derive(Clone, Debug)]
struct Caso {
    largo: f64,
    ancho: f64,
    espesor: f64,
    apoyos: Vec<f64>,
    /// (posición o `None` si es repartida en todo el largo, kg, sostenida)
    cargas: Vec<(Option<f64>, f64, bool)>,
    moe: f64,
    mor: Option<f64>,
    densidad: Option<f64>,
    fluencia: Option<f64>,
}

/// Lo que da un caso (sin las sugerencias).
struct Evaluacion {
    semaforo: Semaforo,
    luz: f64,
    flecha: f64,
    flecha_inicial: f64,
    con_fluencia: bool,
    factor_seguridad: Option<f64>,
    carga_maxima_kg: Option<f64>,
    curva_xs: Vec<f64>,
    curva_flecha: Vec<f64>,
    curva_tension: Vec<f64>,
    reacciones: Vec<viga::Reaccion>,
}

impl Caso {
    fn viga(&self, peso_propio: bool, cargas: impl Fn(bool) -> bool) -> Viga {
        let mut repartidas = Vec::new();
        let mut puntuales = Vec::new();
        if peso_propio && let Some(d) = self.densidad {
            let kg = d * self.largo * self.ancho * self.espesor * 1e-9;
            repartidas.push(Repartida {
                desde: 0.0,
                hasta: self.largo,
                q: kg * GRAVEDAD / self.largo,
            });
        }
        for &(x, kg, sostenida) in &self.cargas {
            if !cargas(sostenida) {
                continue;
            }
            match x {
                None => repartidas.push(Repartida {
                    desde: 0.0,
                    hasta: self.largo,
                    q: kg * GRAVEDAD / self.largo,
                }),
                Some(x) => puntuales.push(Puntual {
                    x,
                    p: kg * GRAVEDAD,
                }),
            }
        }
        Viga {
            largo: self.largo,
            ei: self.moe * self.ancho * self.espesor.powi(3) / 12.0,
            apoyos: self
                .apoyos
                .iter()
                .map(|&x| Apoyo {
                    x,
                    tipo: TipoApoyo::Simple,
                })
                .collect(),
            repartidas,
            puntuales,
        }
    }

    fn evaluar(&self) -> Result<Evaluacion, SinCalcular> {
        let resolver = |v: Viga| viga::resolver(&v).map_err(|_| SinCalcular::SinApoyos);
        // Por linealidad se resuelve por partes: el peso propio (sostenido), las cargas
        // sostenidas y las que no.
        let propio = resolver(self.viga(true, |_| false))?;
        let sostenidas = resolver(self.viga(false, |s| s))?;
        let momentaneas = resolver(self.viga(false, |s| !s))?;
        let k = self.fluencia.unwrap_or(1.0);
        let n = propio.xs.len();
        let suma = |f: &dyn Fn(&Solucion, usize) -> f64, kp: f64, ks: f64| -> Vec<f64> {
            (0..n)
                .map(|i| kp * f(&propio, i) + ks * f(&sostenidas, i) + f(&momentaneas, i))
                .collect()
        };
        let flecha_de = |s: &Solucion, i: usize| s.flecha[i];
        let momento_de = |s: &Solucion, i: usize| s.momento[i];
        let inicial = suma(&flecha_de, 1.0, 1.0);
        let largo_plazo = suma(&flecha_de, k, k);
        let momento = suma(&momento_de, 1.0, 1.0);
        let maximo = |v: &[f64]| v.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        let luz = luz_de_referencia(&self.apoyos, self.largo);
        let flecha = maximo(&largo_plazo);
        let modulo = self.ancho * self.espesor * self.espesor / 6.0;
        let tension_max = maximo(&momento) / modulo;
        let factor_seguridad = self.mor.map(|mor| {
            if tension_max > 0.0 {
                mor / tension_max
            } else {
                f64::INFINITY
            }
        });
        let semaforo = Semaforo::de_flecha(flecha, luz)
            .max(factor_seguridad.map_or(Semaforo::Verde, Semaforo::de_seguridad));

        // Carga máxima: el factor s que, multiplicando las cargas del usuario, llega al
        // límite del rojo (L/300 o factor de seguridad 2). Todo es lineal, así que en cada
        // nodo base + s·variable ≤ límite.
        let carga_kg: f64 = self.cargas.iter().map(|c| c.1).sum();
        let base_flecha: Vec<f64> = (0..n).map(|i| k * propio.flecha[i]).collect();
        let var_flecha: Vec<f64> = (0..n)
            .map(|i| k * sostenidas.flecha[i] + momentaneas.flecha[i])
            .collect();
        let var_momento: Vec<f64> = (0..n)
            .map(|i| sostenidas.momento[i] + momentaneas.momento[i])
            .collect();
        let mut s_max = f64::INFINITY;
        let limite = luz / FLECHA_AMARILLA;
        for i in 0..n {
            let (base, var) = (base_flecha[i], var_flecha[i]);
            if var.abs() > 1e-12 {
                let tope = if var > 0.0 { limite } else { -limite };
                s_max = s_max.min((tope - base) / var);
            }
            if let Some(mor) = self.mor {
                let lim = mor * modulo / SEGURIDAD_AMARILLA;
                let (base, var) = (propio.momento[i], var_momento[i]);
                if var.abs() > 1e-12 {
                    let tope = if var > 0.0 { lim } else { -lim };
                    s_max = s_max.min((tope - base) / var);
                }
            }
        }
        let carga_maxima_kg =
            (s_max.is_finite() && carga_kg > 0.0).then(|| (s_max * carga_kg).max(0.0));

        let curva_tension = match self.mor {
            Some(mor) => momento.iter().map(|m| m.abs() / modulo / mor).collect(),
            None => Vec::new(),
        };
        Ok(Evaluacion {
            semaforo,
            luz,
            flecha,
            flecha_inicial: maximo(&inicial),
            con_fluencia: self.fluencia.is_some()
                && (self.densidad.is_some() || self.cargas.iter().any(|c| c.2)),
            factor_seguridad,
            carga_maxima_kg,
            curva_xs: propio.xs.clone(),
            curva_flecha: largo_plazo,
            curva_tension,
            reacciones: {
                // Las reacciones de todo junto (sin fluencia: la fuerza no cambia).
                let mut r = propio.reacciones.clone();
                for (a, (b, c)) in r
                    .iter_mut()
                    .zip(sostenidas.reacciones.iter().zip(&momentaneas.reacciones))
                {
                    a.fuerza += b.fuerza + c.fuerza;
                    a.momento += b.momento + c.momento;
                }
                r
            },
        })
    }
}

fn calcular_pieza(proyecto: &Proyecto, p: &Pieza, m: &Propiedades) -> Result<Calculo, SinCalcular> {
    // Acostada: el espesor (z de la pieza) mira hacia arriba o hacia abajo.
    let arriba = p.transformacion.rotacion * DVec3::Z;
    if arriba.z.abs() < HORIZONTAL {
        return Err(SinCalcular::NoHorizontal);
    }
    let moe = m.moe.ok_or(SinCalcular::SinDatos)?;
    let tamano = [p.medidas.largo, p.medidas.ancho];
    let huellas = huellas(proyecto, p);

    let mut avisos = Vec::new();
    let mut mejor: Option<(usize, Caso, Evaluacion, Vec<ApoyoEn>)> = None;
    let mut contra_la_veta = false;
    for k in [0, 1] {
        let apoyos = apoyos_en(&huellas, tamano, k);
        if apoyos.len() < 2 {
            continue;
        }
        let a_lo_largo_de_la_veta = m.sin_veta
            || matches!(
                (p.veta, k),
                (Veta::Largo, 0) | (Veta::Ancho, 1) | (Veta::SinVeta, _)
            );
        if !a_lo_largo_de_la_veta {
            contra_la_veta = true;
            continue;
        }
        if apoyos.iter().any(|a| a.1 == TipoUnion::RanuraEstante)
            && !avisos.contains(&Aviso::RanuraComoApoyoSimple)
        {
            avisos.push(Aviso::RanuraComoApoyoSimple);
        }
        let cargas = proyecto
            .cargas
            .values()
            .filter(|c| c.pieza == p.id)
            .map(|c| {
                let x = match c.tipo {
                    TipoCarga::Distribuida { .. } => None,
                    TipoCarga::Puntual { local, .. } => Some(local[k].clamp(0.0, tamano[k])),
                };
                (x, c.kg(), c.sostenida)
            })
            .collect();
        let caso = Caso {
            largo: tamano[k],
            ancho: tamano[1 - k],
            espesor: p.medidas.espesor,
            apoyos: apoyos.iter().map(|a| a.0).collect(),
            cargas,
            moe,
            mor: m.mor,
            densidad: m.densidad,
            fluencia: m.fluencia,
        };
        let Ok(e) = caso.evaluar() else {
            continue;
        };
        // Del lado seguro: la dirección que más flecha da.
        if mejor
            .as_ref()
            .is_none_or(|(_, _, b, _)| e.flecha > b.flecha)
        {
            mejor = Some((k, caso, e, apoyos));
        }
    }
    let Some((k, caso, e, apoyos)) = mejor else {
        return Err(if contra_la_veta {
            SinCalcular::ContraLaVeta
        } else {
            SinCalcular::SinApoyos
        });
    };

    if caso.cargas.iter().any(|c| c.2) && m.fluencia.is_none() {
        avisos.push(Aviso::SinFluencia);
    }
    if m.mor.is_none() {
        avisos.push(Aviso::SinMor);
    }
    if m.densidad.is_none() {
        avisos.push(Aviso::SinPesoPropio);
    }

    let mut sugerencias = Vec::new();
    if e.semaforo != Semaforo::Verde {
        // El espesor comercial más chico que la deja en verde.
        let mut espesores: Vec<f64> = m
            .espesores
            .iter()
            .copied()
            .filter(|h| *h > caso.espesor + 1e-9)
            .collect();
        espesores.sort_by(f64::total_cmp);
        if let Some(h) = espesores.into_iter().find(|&h| {
            let mas_grueso = Caso {
                espesor: h,
                ..caso.clone()
            };
            mas_grueso
                .evaluar()
                .is_ok_and(|x| x.semaforo == Semaforo::Verde)
        }) {
            sugerencias.push(Sugerencia::Espesor(h));
        }
        // Un apoyo en el medio del tramo más largo, si mejora.
        let medio = caso
            .apoyos
            .windows(2)
            .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
            .map(|w| (w[0] + w[1]) * 0.5);
        if let Some(x) = medio {
            let mut apoyos = caso.apoyos.clone();
            apoyos.push(x);
            apoyos.sort_by(f64::total_cmp);
            let con_apoyo = Caso {
                apoyos,
                ..caso.clone()
            };
            if con_apoyo.evaluar().is_ok_and(|x| x.semaforo < e.semaforo) {
                sugerencias.push(Sugerencia::ApoyoAlMedio);
            }
        }
    }

    let eje = if k == 0 { DVec3::X } else { DVec3::Y };
    Ok(Calculo {
        semaforo: e.semaforo,
        luz: e.luz,
        flecha: e.flecha,
        flecha_inicial: e.flecha_inicial,
        con_fluencia: e.con_fluencia,
        factor_seguridad: e.factor_seguridad,
        carga_kg: caso.cargas.iter().map(|c| c.1).sum(),
        carga_maxima_kg: e.carga_maxima_kg,
        sugerencias,
        avisos,
        curva: Curva {
            eje,
            xs: e.curva_xs,
            flecha: e.curva_flecha,
            tension: e.curva_tension,
        },
        reacciones: e.reacciones,
        apoyos: apoyos
            .into_iter()
            .map(|(x, _, uniones)| ApoyoUnion { x, uniones })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::carga::{Carga, IdCarga};
    use nucleo::union::{IdUnion, Parametros, Union};

    const MATERIAL: &str = "prueba";

    fn caja(id: u64, origen: DVec3, ejes: [DVec3; 3], tamanos: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            origen,
            ejes,
            tamanos,
            IdMaterial::from(MATERIAL),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    /// Dos laterales de 18 mm (de 250 de fondo y 700 de alto) y un estante de `largo` ×
    /// 250 × `espesor` entre ellos, a 300 mm del piso, unido con tarugos.
    fn mueble(largo: f64, espesor: f64) -> Proyecto {
        let mut p = Proyecto::nuevo();
        let lateral = [DVec3::Y, DVec3::Z, DVec3::X];
        let piezas = [
            caja(1, DVec3::ZERO, lateral, [250.0, 700.0, 18.0]),
            caja(
                2,
                DVec3::new(18.0 + largo, 0.0, 0.0),
                lateral,
                [250.0, 700.0, 18.0],
            ),
            caja(
                3,
                DVec3::new(18.0, 0.0, 300.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [largo, 250.0, espesor],
            ),
        ];
        for pieza in piezas {
            p.piezas.insert(pieza.id, pieza);
        }
        for (i, lateral) in [1, 2].into_iter().enumerate() {
            let u = Union {
                id: IdUnion(i as u64 + 1),
                piezas: [IdPieza(lateral), IdPieza(3)],
                parametros: Parametros::Tarugos {
                    cantidad: 3,
                    diametro: 8.0,
                    largo: 35.0,
                    margen: 32.0,
                    profundidad_base: 12.0,
                    holgura: 1.0,
                },
                posiciones: None,
            };
            p.uniones.insert(u.id, u);
        }
        p
    }

    fn cargar(p: &mut Proyecto, kg: f64, sostenida: bool) {
        let c = Carga {
            id: IdCarga(p.cargas.len() as u64 + 1),
            pieza: IdPieza(3),
            tipo: TipoCarga::Distribuida { kg },
            sostenida,
            nombre: String::new(),
        };
        p.cargas.insert(c.id, c);
    }

    fn materiales(moe: f64, mor: f64, fluencia: Option<f64>) -> HashMap<IdMaterial, Propiedades> {
        HashMap::from([(
            IdMaterial::from(MATERIAL),
            Propiedades {
                moe: Some(moe),
                mor: Some(mor),
                densidad: None,
                fluencia,
                sin_veta: false,
                espesores: vec![15.0, 18.0, 20.0, 25.0, 30.0],
            },
        )])
    }

    fn calculo(p: &Proyecto, m: &HashMap<IdMaterial, Propiedades>) -> Result<Calculo, SinCalcular> {
        let r = flexion(p, m);
        assert_eq!(r.len(), 1);
        r.into_iter()
            .next()
            .map_or(Err(SinCalcular::SinDatos), |r| r.resultado)
    }

    /// El estante de la especificación: 800 × 250 × 20 con 25 kg repartidos, E = 10 000
    /// MPa y MOR = 40 MPa (sin peso propio, para que la cuenta sea la del manual).
    /// - Flecha: 5·q·L⁴/(384·E·I) = 0,981 mm (ver `viga`). L/600 = 1,333 mm: verde.
    /// - Tensión: M/W = 24 525 / (250 × 20² / 6 = 16 667) = 1,4715 MPa; factor de
    ///   seguridad 40 / 1,4715 = 27,2: verde.
    /// - Carga máxima: el rojo empieza en L/300 = 2,667 mm, que se alcanza con
    ///   25 × 2,667 / 0,981 = 67,96 kg (la rotura, con factor 2, recién con 25 × 13,6 kg).
    #[test]
    fn estante_de_la_especificacion_da_verde() {
        let mut p = mueble(800.0, 20.0);
        cargar(&mut p, 25.0, false);
        let c = calculo(&p, &materiales(10_000.0, 40.0, None)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(c.semaforo, Semaforo::Verde);
        assert!((c.luz - 800.0).abs() < 1e-9);
        assert!((c.flecha - 0.981).abs() < 1e-3, "{}", c.flecha);
        assert!(c.factor_seguridad.is_some_and(|f| (f - 27.18).abs() < 0.01));
        let maxima = 25.0 * (800.0 / 300.0) / c.flecha;
        assert!(c.carga_maxima_kg.is_some_and(|k| (k - maxima).abs() < 1e-6));
        assert!((maxima - 67.96).abs() < 0.01);
        assert!(c.sugerencias.is_empty());
        assert_eq!(c.curva.eje, DVec3::X);
        // Las dos reacciones se reparten el peso: 25 × 9,81 / 2 = 122,6 N.
        assert!(
            c.reacciones
                .iter()
                .all(|r| (r.fuerza - 122.625).abs() < 1e-6)
        );
    }

    /// Un estante largo y fino (el criterio de la Fase 4): 1200 × 250 × 15 de melamina
    /// (E = 1600 MPa, MOR = 11 MPa) con 30 kg.
    /// - q = 30 × 9,81 / 1200 = 0,24525 N/mm; I = 250 × 15³ / 12 = 70 312,5 mm⁴.
    /// - Flecha: 5 × 0,24525 × 1200⁴ / (384 × 1600 × 70 312,5) = 58,86 mm. L/300 = 4: rojo.
    /// - Ni con 30 mm queda en verde (flecha 7,36 mm > L/600 = 2). Con un apoyo al medio
    ///   (dos tramos de 600) la flecha baja a ≈ q·600⁴/(185·E·I) = 1,53 mm: amarillo
    ///   (L/600 = 1 mm, L/300 = 2 mm). Se sugiere el apoyo.
    #[test]
    fn estante_largo_y_fino_da_rojo_y_sugiere_un_apoyo() {
        let mut p = mueble(1200.0, 15.0);
        cargar(&mut p, 30.0, false);
        let c = calculo(&p, &materiales(1600.0, 11.0, None)).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(c.semaforo, Semaforo::Rojo);
        assert!((c.flecha - 58.86).abs() < 0.01, "{}", c.flecha);
        assert_eq!(c.sugerencias, vec![Sugerencia::ApoyoAlMedio]);
    }

    /// Con fluencia 2 y la carga sostenida, la flecha se duplica: 2 × 0,981 = 1,962 mm,
    /// que pasa L/600 (1,333): amarillo. La inicial sigue siendo 0,981.
    #[test]
    fn la_fluencia_multiplica_la_flecha_sostenida() {
        let mut p = mueble(800.0, 20.0);
        cargar(&mut p, 25.0, true);
        let c =
            calculo(&p, &materiales(10_000.0, 40.0, Some(2.0))).unwrap_or_else(|e| panic!("{e:?}"));
        assert!((c.flecha - 1.962).abs() < 2e-3);
        assert!((c.flecha_inicial - 0.981).abs() < 1e-3);
        assert!(c.con_fluencia);
        assert_eq!(c.semaforo, Semaforo::Amarillo);
        // El espesor de 25 mm la deja en verde: 1,962 × (20/25)³ = 1,005 mm < 1,333.
        assert_eq!(c.sugerencias.first(), Some(&Sugerencia::Espesor(25.0)));

        // Sin el dato de fluencia, no se multiplica y se avisa.
        let c = calculo(&p, &materiales(10_000.0, 40.0, None)).unwrap_or_else(|e| panic!("{e:?}"));
        assert!((c.flecha - 0.981).abs() < 1e-3);
        assert!(c.avisos.contains(&Aviso::SinFluencia));
    }

    /// Un fondo unido al estante corre a lo largo de la luz: no es un apoyo y la flecha no
    /// cambia (del lado seguro).
    #[test]
    fn el_fondo_no_cuenta_como_apoyo() {
        let mut p = mueble(800.0, 20.0);
        cargar(&mut p, 25.0, false);
        let fondo = caja(
            4,
            DVec3::new(18.0, 250.0, 0.0),
            [DVec3::X, DVec3::Z, DVec3::NEG_Y],
            [800.0, 700.0, 3.0],
        );
        p.piezas.insert(fondo.id, fondo);
        let u = Union {
            id: IdUnion(9),
            piezas: [IdPieza(3), IdPieza(4)],
            parametros: Parametros::Tarugos {
                cantidad: 3,
                diametro: 8.0,
                largo: 35.0,
                margen: 32.0,
                profundidad_base: 12.0,
                holgura: 1.0,
            },
            posiciones: None,
        };
        p.uniones.insert(u.id, u);
        let c = calculo(&p, &materiales(10_000.0, 40.0, None)).unwrap_or_else(|e| panic!("{e:?}"));
        assert!((c.flecha - 0.981).abs() < 1e-3);
    }

    #[test]
    fn contra_la_veta_no_se_calcula() {
        let mut p = mueble(800.0, 20.0);
        cargar(&mut p, 25.0, false);
        if let Some(e) = p.piezas.get_mut(&IdPieza(3)) {
            e.veta = Veta::Ancho;
        }
        assert_eq!(
            calculo(&p, &materiales(10_000.0, 40.0, None)),
            Err(SinCalcular::ContraLaVeta)
        );
        // Un tablero sin veta sí.
        let mut m = materiales(10_000.0, 40.0, None);
        if let Some(x) = m.get_mut(&IdMaterial::from(MATERIAL)) {
            x.sin_veta = true;
        }
        assert!(calculo(&p, &m).is_ok());
    }

    /// Un estante suelto, sin uniones, no se puede calcular.
    #[test]
    fn sin_uniones_no_hay_apoyos() {
        let mut p = mueble(800.0, 20.0);
        p.uniones.clear();
        cargar(&mut p, 25.0, false);
        assert_eq!(
            calculo(&p, &materiales(10_000.0, 40.0, None)),
            Err(SinCalcular::SinApoyos)
        );
    }
}
