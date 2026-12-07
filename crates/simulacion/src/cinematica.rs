//! Cinemática de puertas y cajones (especificación 6.3): qué se mueve y cómo, según el
//! herraje.
//!
//! - **Cajones:** el costado de cada corredera (la entrante del contacto con luz), más todo
//!   lo unido a él por uniones fijas. Sale hacia afuera lo que mide la corredera
//!   (extracción total); la dirección es la del herraje, la misma que usa la geometría
//!   para saber dónde está el frente. Un cajón con dos correderas es un solo móvil.
//! - **Puertas:** giran alrededor de un eje vertical en el canto de las bisagras, sobre la
//!   cara de afuera, hacia afuera del mueble (lejos del lateral), hasta la apertura de la
//!   bisagra (90° si la unión no la tiene). Las rebatibles (eje no vertical) no se mueven.
//! - **Trabado:** si un cajón o una puerta está unido con uniones fijas a una pieza del
//!   cuerpo (la que lleva una corredera o una bisagra), no se mueve.
//!
//! La apertura de cada móvil es una fracción de 0 (cerrado) a 1 (todo lo que da el
//! herraje). No cambia el modelo: es para mirar, para los choques y para el vuelco.

use std::collections::{BTreeSet, HashSet, VecDeque};

use geometria::contacto::TipoContacto;
use geometria::uniones::calcular_en;
use glam::DVec3;
use nucleo::pieza::Movimiento;
use nucleo::union::{Parametros, TipoHerraje, TipoUnion};
use nucleo::{IdPieza, IdUnion, Pieza, Proyecto};

/// Apertura de las puertas cuando la bisagra no dice la suya (6.2).
pub const APERTURA_SIN_DATO: f64 = std::f64::consts::FRAC_PI_2;
/// Coseno mínimo entre el eje de las bisagras y la vertical para que la puerta gire.
const EJE_VERTICAL: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tipo {
    /// Sale `recorrido` mm hacia `afuera`.
    Cajon { recorrido: f64 },
    /// Gira alrededor de `eje` (vertical, unitario) por `pivote`, hasta `apertura`
    /// radianes; `signo` dice para qué lado (+1 o −1, regla de la mano derecha).
    Puerta {
        pivote: DVec3,
        eje: DVec3,
        apertura: f64,
        signo: f64,
    },
}

/// Un cajón o una puerta.
#[derive(Clone, Debug, PartialEq)]
pub struct Movil {
    /// La unión (corredera o bisagras) que lo define: sirve de nombre estable.
    pub union: IdUnion,
    /// Las piezas que se mueven juntas (ordenadas).
    pub piezas: Vec<IdPieza>,
    /// La pieza del cuerpo donde va el herraje (el lateral).
    pub cuerpo: IdPieza,
    /// Hacia dónde sale (horizontal y unitario).
    pub afuera: DVec3,
    pub tipo: Tipo,
}

impl Movil {
    pub fn es_cajon(&self) -> bool {
        matches!(self.tipo, Tipo::Cajon { .. })
    }

    /// El movimiento con la apertura `f` (0 cerrado, 1 todo lo que da).
    pub fn movimiento(&self, f: f64) -> Movimiento {
        let f = f.clamp(0.0, 1.0);
        match self.tipo {
            Tipo::Cajon { recorrido } => Movimiento::traslacion(self.afuera * recorrido * f),
            Tipo::Puerta {
                pivote,
                eje,
                apertura,
                signo,
            } => Movimiento::rotacion(pivote, eje, signo * apertura * f),
        }
    }

    /// El movimiento de una puerta girada `angulo` radianes (el cajón, todo afuera).
    pub fn girada(&self, angulo: f64) -> Movimiento {
        match self.tipo {
            Tipo::Cajon { .. } => self.movimiento(1.0),
            Tipo::Puerta {
                pivote, eje, signo, ..
            } => Movimiento::rotacion(pivote, eje, signo * angulo),
        }
    }

    /// Todo el recorrido: mm de un cajón o radianes de una puerta.
    pub fn recorrido(&self) -> f64 {
        match self.tipo {
            Tipo::Cajon { recorrido } => recorrido,
            Tipo::Puerta { apertura, .. } => apertura,
        }
    }
}

/// Los móviles del proyecto y lo que no se pudo mover.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moviles {
    pub moviles: Vec<Movil>,
    /// Puertas con bisagras de eje no vertical: no se mueven.
    pub no_verticales: usize,
    /// Cajones o puertas unidos con uniones fijas al cuerpo: no se mueven.
    pub trabados: usize,
}

/// Busca los cajones (con su corredera) y las puertas (con sus bisagras).
pub fn moviles(proyecto: &Proyecto) -> Moviles {
    // Cada movimiento posible: (unión, lo que se mueve, el cuerpo, hacia afuera, tipo).
    let mut candidatos: Vec<(IdUnion, IdPieza, IdPieza, DVec3, Tipo)> = Vec::new();
    let mut no_verticales = 0;
    for u in proyecto.uniones.values() {
        match u.parametros {
            Parametros::Correderas { largo, .. } => {
                let r = calcular_en(u, proyecto);
                let (Some(c), Some(h)) = (r.contacto.as_ref(), r.herrajes.first()) else {
                    continue;
                };
                if !matches!(h.tipo, TipoHerraje::Corredera { .. }) {
                    continue;
                }
                // `eje` apunta hacia atrás del cajón.
                candidatos.push((
                    u.id,
                    c.entrante,
                    c.base,
                    -h.eje,
                    Tipo::Cajon { recorrido: largo },
                ));
            }
            Parametros::Bisagras { apertura, .. } => {
                let r = calcular_en(u, proyecto);
                let Some(c) = r.contacto.as_ref() else {
                    continue;
                };
                let (puerta, lateral) = if c.tipo == TipoContacto::ConLuz {
                    (c.entrante, c.base)
                } else {
                    (c.base, c.entrante)
                };
                let (Some(pp), Some(pl)) = (proyecto.pieza(puerta), proyecto.pieza(lateral)) else {
                    continue;
                };
                if c.u.z.abs() < EJE_VERTICAL {
                    no_verticales += 1;
                    continue;
                }
                let apertura = apertura.unwrap_or(APERTURA_SIN_DATO);
                match giro_de_puerta(pp, pl, c.u, apertura) {
                    Some((tipo, afuera)) => candidatos.push((u.id, puerta, lateral, afuera, tipo)),
                    None => no_verticales += 1,
                }
            }
            _ => {}
        }
    }
    let cuerpo: HashSet<IdPieza> = candidatos.iter().map(|c| c.2).collect();
    let mut hechos: HashSet<Vec<IdPieza>> = HashSet::new();
    let mut trabados = 0;
    let mut v = Vec::new();
    for (union, inicio, base, afuera, tipo) in candidatos {
        let Some(piezas) = grupo(proyecto, inicio, &cuerpo) else {
            trabados += 1;
            continue;
        };
        if !hechos.insert(piezas.clone()) {
            continue;
        }
        v.push(Movil {
            union,
            piezas,
            cuerpo: base,
            afuera,
            tipo,
        });
    }
    Moviles {
        moviles: v,
        no_verticales,
        trabados,
    }
}

/// Las piezas que se mueven juntas con `inicio`: las unidas por uniones fijas (no
/// bisagras ni correderas). `None` si llega a una pieza del cuerpo del mueble.
fn grupo(proyecto: &Proyecto, inicio: IdPieza, cuerpo: &HashSet<IdPieza>) -> Option<Vec<IdPieza>> {
    let mut vistos = BTreeSet::from([inicio]);
    let mut cola = VecDeque::from([inicio]);
    while let Some(id) = cola.pop_front() {
        for u in proyecto.uniones_de(id) {
            if matches!(u.tipo(), TipoUnion::Bisagras | TipoUnion::Correderas) {
                continue;
            }
            let Some(otra) = u.otra(id) else {
                continue;
            };
            if cuerpo.contains(&otra) {
                return None;
            }
            if vistos.insert(otra) {
                cola.push_back(otra);
            }
        }
    }
    Some(vistos.into_iter().collect())
}

/// El giro de una puerta: alrededor de un eje vertical en el canto de las bisagras (el
/// del lado del lateral), sobre la cara de afuera, hacia afuera del mueble. Devuelve el
/// tipo y hacia dónde queda afuera.
pub fn giro_de_puerta(
    puerta: &Pieza,
    lateral: &Pieza,
    eje_bisagras: DVec3,
    apertura: f64,
) -> Option<(Tipo, DVec3)> {
    let centro = |p: &Pieza| p.transformacion.aplicar(p.medidas.como_vector() * 0.5);
    let (cp, cl) = (centro(puerta), centro(lateral));
    let eje = DVec3::new(0.0, 0.0, eje_bisagras.z.signum());
    // Afuera: la normal de la cara grande de la puerta que mira lejos del lateral.
    let afuera = (puerta.transformacion.rotacion * DVec3::Z)
        .with_z(0.0)
        .normalize_or_zero();
    if afuera == DVec3::ZERO {
        return None;
    }
    let afuera = if afuera.dot(cp - cl) < 0.0 {
        -afuera
    } else {
        afuera
    };
    // A lo ancho de la puerta, hacia el lado de las bisagras (donde está el lateral).
    let mut hacia = eje.cross(afuera).normalize_or_zero();
    if hacia.dot(cl - cp) < 0.0 {
        hacia = -hacia;
    }
    let esquinas = puerta.esquinas();
    let max = |d: DVec3| {
        esquinas
            .iter()
            .map(|e| e.dot(d))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    // El pivote: el canto de las bisagras, en la cara de afuera.
    let pivote = hacia * max(hacia) + afuera * max(afuera) + DVec3::Z * cp.z;
    // El sentido que lleva la puerta (que está hacia −hacia del pivote) afuera.
    let prueba = Movimiento::rotacion(pivote, eje, std::f64::consts::FRAC_PI_2);
    let signo = if (prueba.rotacion * -hacia).dot(afuera) > 0.0 {
        1.0
    } else {
        -1.0
    };
    Some((
        Tipo::Puerta {
            pivote,
            eje,
            apertura,
            signo,
        },
        afuera,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::{IdMaterial, Union};

    fn pieza(id: u64, origen: [f64; 3], tam: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            DVec3::from(origen),
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            IdMaterial::from("x"),
        )
        .unwrap_or_else(|| panic!("pieza {id} inválida"))
    }

    #[test]
    fn la_puerta_gira_hacia_afuera_sobre_el_canto_de_las_bisagras() {
        // Lateral en x 0..18; puerta de 300 × 18 × 600 delante (y −18..0), con las bisagras
        // del lado del lateral. El pivote es la esquina de afuera de ese canto (0, −18).
        // - Abierta a 90°, la punta libre (300, −18) termina en (0, −318).
        // - A la mitad de 110° (55°), la punta está a 300 mm del pivote, girada 55° hacia
        //   afuera: (300 · cos 55°, −18 − 300 · sen 55°) = (172,07, −263,74).
        let lateral = pieza(1, [0.0, 0.0, 0.0], [18.0, 400.0, 600.0]);
        let puerta = pieza(2, [0.0, -18.0, 0.0], [300.0, 18.0, 600.0]);
        let (tipo, afuera) = giro_de_puerta(&puerta, &lateral, DVec3::Z, 110f64.to_radians())
            .unwrap_or_else(|| panic!("no abrió"));
        assert!(afuera.distance(DVec3::NEG_Y) < 1e-9);
        let m = Movil {
            union: IdUnion(1),
            piezas: vec![IdPieza(2)],
            cuerpo: IdPieza(1),
            afuera,
            tipo,
        };
        let punta = DVec3::new(300.0, -18.0, 300.0);
        let a_90 = m.girada(std::f64::consts::FRAC_PI_2).aplicar_punto(punta);
        assert!(
            a_90.distance(DVec3::new(0.0, -318.0, 300.0)) < 1e-9,
            "{a_90}"
        );
        let medio = m.movimiento(0.5).aplicar_punto(punta);
        let (s, c) = 55f64.to_radians().sin_cos();
        assert!(
            medio.distance(DVec3::new(300.0 * c, -18.0 - 300.0 * s, 300.0)) < 1e-9,
            "{medio}"
        );
        assert!((m.recorrido() - 110f64.to_radians()).abs() < 1e-12);
    }

    #[test]
    fn el_cajon_sale_lo_que_da_la_corredera() {
        // Lateral de 18 × 400 × 600; costado de 18 × 380 × 150 a 12,7 mm, con corredera de
        // 350 mm y un frente encolado. Cerrado (0) no se mueve; a 0,4 sale 140 mm hacia −Y.
        let mut p = Proyecto::nuevo();
        for x in [
            pieza(1, [0.0, 0.0, 0.0], [18.0, 400.0, 600.0]),
            pieza(2, [30.7, 0.0, 400.0], [18.0, 380.0, 150.0]),
            pieza(3, [0.0, -18.0, 380.0], [400.0, 18.0, 200.0]),
        ] {
            p.piezas.insert(x.id, x);
        }
        for u in [
            Union {
                id: IdUnion(1),
                piezas: [IdPieza(1), IdPieza(2)],
                parametros: Parametros::Correderas {
                    largo: 350.0,
                    alto: 45.0,
                    retroceso: 3.2,
                    diametro: 4.0,
                    profundidad: 10.0,
                    retiro_primer: 37.0,
                    paso: 32.0,
                },
                posiciones: None,
            },
            Union {
                id: IdUnion(2),
                piezas: [IdPieza(3), IdPieza(2)],
                parametros: Parametros::Encolado,
                posiciones: None,
            },
        ] {
            p.uniones.insert(u.id, u);
        }
        let m = moviles(&p);
        assert_eq!((m.no_verticales, m.trabados), (0, 0));
        let [cajon] = m.moviles.as_slice() else {
            panic!("{m:?}");
        };
        assert_eq!(cajon.piezas, vec![IdPieza(2), IdPieza(3)]);
        assert_eq!(cajon.cuerpo, IdPieza(1));
        assert!(cajon.movimiento(0.0).es_nulo());
        let t = cajon.movimiento(0.4).traslacion;
        assert!(t.distance(DVec3::new(0.0, -140.0, 0.0)) < 1e-9, "{t}");
        // Más allá de 1 no sale más que la corredera.
        let t = cajon.movimiento(3.0).traslacion;
        assert!(t.distance(DVec3::new(0.0, -350.0, 0.0)) < 1e-9);

        // Si el frente queda encolado al lateral, el cajón está trabado.
        p.uniones.insert(
            IdUnion(3),
            Union {
                id: IdUnion(3),
                piezas: [IdPieza(3), IdPieza(1)],
                parametros: Parametros::Encolado,
                posiciones: None,
            },
        );
        let m = moviles(&p);
        assert!(m.moviles.is_empty());
        assert_eq!(m.trabados, 1);
    }
}
