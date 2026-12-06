//! Los mecanizados de una pieza repartidos por cara, en 2D: lo que se dibuja en la lámina
//! de cada pieza y en su DXF.
//!
//! Cada cara se dibuja como en una lámina en método E (ISO-E) cuyo frente es la cara A
//! (la de arriba, `z` = espesor, vista desde arriba, con el largo a la derecha):
//!
//! ```text
//!            Canto L1
//! Canto A2   Cara A     Canto A1   Cara B
//!            Canto L2
//! ```
//!
//! En método E, la vista desde un lado va del lado opuesto, y el borde de cada vista que
//! queda contra la cara A es el de atrás (el más lejos de quien mira la cara A). Por eso
//! los cantos tienen la coordenada del espesor dada vuelta según dónde van. Los ids
//! (`L1`, `L2`, `A1`, `A2`) son los de los tapacantos: el canto largo 1 es el de `y` = 0
//! y el ancho 1, el de `x` = 0.

use glam::{DVec2, DVec3};
use nucleo::Medidas;
use nucleo::union::Operacion;

/// Tolerancia para decidir si un corte llega a una cara, en mm.
const TOLERANCIA: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cara {
    /// La cara de arriba (`z` = espesor).
    A,
    /// La de abajo (`z` = 0), vista desde abajo.
    B,
    /// El canto largo de `y` = 0.
    Largo1,
    /// El canto largo de `y` = ancho.
    Largo2,
    /// El canto corto de `x` = 0.
    Ancho1,
    /// El canto corto de `x` = largo.
    Ancho2,
}

impl Cara {
    /// En el orden en que se prefieren cuando un corte se puede leer desde dos caras.
    pub const TODAS: [Cara; 6] = [
        Cara::A,
        Cara::B,
        Cara::Largo1,
        Cara::Largo2,
        Cara::Ancho1,
        Cara::Ancho2,
    ];

    /// Id corto (para capas de DXF y referencias): A, B, L1, L2, A1, A2.
    pub fn id(self) -> &'static str {
        match self {
            Cara::A => "A",
            Cara::B => "B",
            Cara::Largo1 => "L1",
            Cara::Largo2 => "L2",
            Cara::Ancho1 => "A1",
            Cara::Ancho2 => "A2",
        }
    }

    pub fn es_canto(self) -> bool {
        !matches!(self, Cara::A | Cara::B)
    }

    /// La normal hacia afuera, en los ejes de la pieza.
    pub fn normal(self) -> DVec3 {
        match self {
            Cara::A => DVec3::Z,
            Cara::B => DVec3::NEG_Z,
            Cara::Largo1 => DVec3::NEG_Y,
            Cara::Largo2 => DVec3::Y,
            Cara::Ancho1 => DVec3::NEG_X,
            Cara::Ancho2 => DVec3::X,
        }
    }

    /// Tamaño del dibujo de la cara (ancho y alto).
    pub fn tamano(self, m: &Medidas) -> DVec2 {
        match self {
            Cara::A | Cara::B => DVec2::new(m.largo, m.ancho),
            Cara::Largo1 | Cara::Largo2 => DVec2::new(m.largo, m.espesor),
            Cara::Ancho1 | Cara::Ancho2 => DVec2::new(m.espesor, m.ancho),
        }
    }

    /// Un punto de la pieza en el dibujo de esta cara.
    pub fn proyectar(self, m: &Medidas, p: DVec3) -> DVec2 {
        match self {
            Cara::A => DVec2::new(p.x, p.y),
            Cara::B => DVec2::new(m.largo - p.x, p.y),
            Cara::Largo1 => DVec2::new(p.x, p.z),
            Cara::Largo2 => DVec2::new(p.x, m.espesor - p.z),
            Cara::Ancho1 => DVec2::new(p.z, p.y),
            Cara::Ancho2 => DVec2::new(m.espesor - p.z, p.y),
        }
    }

    /// Qué tan adentro de la pieza está un punto, medido desde esta cara.
    pub fn hondo(self, m: &Medidas, p: DVec3) -> f64 {
        match self {
            Cara::A => m.espesor - p.z,
            Cara::B => p.z,
            Cara::Largo1 => p.y,
            Cara::Largo2 => m.ancho - p.y,
            Cara::Ancho1 => p.x,
            Cara::Ancho2 => m.largo - p.x,
        }
    }

    /// El grueso de la pieza mirada desde esta cara (para saber si algo es pasante).
    pub fn grueso(self, m: &Medidas) -> f64 {
        match self {
            Cara::A | Cara::B => m.espesor,
            Cara::Largo1 | Cara::Largo2 => m.ancho,
            Cara::Ancho1 | Cara::Ancho2 => m.largo,
        }
    }
}

/// Un mecanizado dibujado en una cara (coordenadas del dibujo de la cara, en mm).
#[derive(Clone, Debug, PartialEq)]
pub enum Forma {
    Agujero {
        centro: DVec2,
        diametro: f64,
        profundidad: f64,
        pasante: bool,
    },
    Avellanado {
        centro: DVec2,
        diametro: f64,
    },
    /// Ranura, rebaje o caja: el rectángulo que se ve desde la cara.
    Rectangulo {
        min: DVec2,
        max: DVec2,
        profundidad: f64,
        pasante: bool,
    },
    /// Un corte inclinado (cola de milano, inglete): el contorno que se ve desde la cara.
    Poligono {
        puntos: Vec<DVec2>,
        profundidad: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MecanizadoCara {
    pub cara: Cara,
    pub forma: Forma,
}

/// Reparte las operaciones de una pieza por cara.
///
/// - Un agujero o un avellanado va en la cara por la que entra la mecha.
/// - Un corte (caja o prisma) va, de las caras a las que llega, en la que queda menos
///   hondo: una ranura a lo largo de la cara A llega también a los dos cantos cortos, pero
///   desde ellos tiene el largo entero; un rebaje se lee desde la cara.
pub fn por_cara(m: &Medidas, operaciones: &[Operacion]) -> Vec<MecanizadoCara> {
    let mut r = Vec::new();
    for op in operaciones {
        match op {
            Operacion::Agujero {
                boca,
                eje,
                diametro,
                profundidad,
            } => {
                let cara = cara_de_entrada(*eje);
                r.push(MecanizadoCara {
                    cara,
                    forma: Forma::Agujero {
                        centro: cara.proyectar(m, *boca),
                        diametro: *diametro,
                        profundidad: *profundidad,
                        pasante: *profundidad >= cara.grueso(m) - TOLERANCIA,
                    },
                });
            }
            Operacion::Avellanado {
                boca,
                eje,
                diametro,
                ..
            } => {
                let cara = cara_de_entrada(*eje);
                r.push(MecanizadoCara {
                    cara,
                    forma: Forma::Avellanado {
                        centro: cara.proyectar(m, *boca),
                        diametro: *diametro,
                    },
                });
            }
            Operacion::Caja { min, max } => {
                let puntos = esquinas(*min, *max);
                if let Some((cara, hondo)) = cara_del_corte(m, &puntos) {
                    let (a, b) = caja_2d(puntos.iter().map(|p| cara.proyectar(m, *p)));
                    r.push(MecanizadoCara {
                        cara,
                        forma: Forma::Rectangulo {
                            min: a,
                            max: b,
                            profundidad: hondo,
                            pasante: hondo >= cara.grueso(m) - TOLERANCIA,
                        },
                    });
                }
            }
            Operacion::Prisma { cara: base, hondo } => {
                let puntos: Vec<DVec3> = base
                    .iter()
                    .copied()
                    .chain(base.iter().map(|p| *p + *hondo))
                    .collect();
                if let Some((cara, profundidad)) = cara_del_corte(m, &puntos) {
                    let planos: Vec<DVec2> = puntos.iter().map(|p| cara.proyectar(m, *p)).collect();
                    r.push(MecanizadoCara {
                        cara,
                        forma: Forma::Poligono {
                            puntos: envolvente(planos),
                            profundidad,
                        },
                    });
                }
            }
        }
    }
    r
}

/// Las operaciones de la pieza dada vuelta (media vuelta alrededor de su eje Y): la cara
/// B pasa a ser la A y los cantos cortos A1 y A2 se cambian; los largos quedan.
pub fn voltear(m: &Medidas, operaciones: &[Operacion]) -> Vec<Operacion> {
    let p = |q: DVec3| DVec3::new(m.largo - q.x, q.y, m.espesor - q.z);
    let v = |d: DVec3| DVec3::new(-d.x, d.y, -d.z);
    operaciones
        .iter()
        .map(|op| match op {
            Operacion::Agujero {
                boca,
                eje,
                diametro,
                profundidad,
            } => Operacion::Agujero {
                boca: p(*boca),
                eje: v(*eje),
                diametro: *diametro,
                profundidad: *profundidad,
            },
            Operacion::Avellanado {
                boca,
                eje,
                diametro,
                diametro_fondo,
            } => Operacion::Avellanado {
                boca: p(*boca),
                eje: v(*eje),
                diametro: *diametro,
                diametro_fondo: *diametro_fondo,
            },
            Operacion::Caja { min, max } => {
                let (a, b) = (p(*min), p(*max));
                Operacion::Caja {
                    min: a.min(b),
                    max: a.max(b),
                }
            }
            Operacion::Prisma { cara, hondo } => Operacion::Prisma {
                cara: cara.map(p),
                hondo: v(*hondo),
            },
        })
        .collect()
}

/// Los mecanizados por cara con la cara principal como A: si la cara B tiene más
/// mecanizados que la A, la pieza se dibuja dada vuelta (ver [`voltear`]), así la lámina
/// muestra de frente la cara que se trabaja. Devuelve también si se dio vuelta.
pub fn con_la_principal_arriba(
    m: &Medidas,
    operaciones: &[Operacion],
) -> (Vec<MecanizadoCara>, bool) {
    let r = por_cara(m, operaciones);
    let en = |c: Cara| r.iter().filter(|x| x.cara == c).count();
    if en(Cara::B) > en(Cara::A) {
        (por_cara(m, &voltear(m, operaciones)), true)
    } else {
        (r, false)
    }
}

/// La cara por la que entra una mecha que avanza hacia `eje`.
fn cara_de_entrada(eje: DVec3) -> Cara {
    Cara::TODAS
        .into_iter()
        .max_by(|a, b| {
            (-eje)
                .dot(a.normal())
                .total_cmp(&(-eje).dot(b.normal()))
                // A igual, la primera de la lista (max_by se queda con la última).
                .then(b.cmp(a))
        })
        .unwrap_or(Cara::A)
}

/// La cara desde la que se lee un corte y cuánto entra desde ella. `None` si el corte no
/// llega a ninguna cara (no debería pasar: es un corte que se saca entero).
fn cara_del_corte(m: &Medidas, puntos: &[DVec3]) -> Option<(Cara, f64)> {
    let mut mejor: Option<(Cara, f64)> = None;
    for cara in Cara::TODAS {
        let hondos = puntos.iter().map(|p| cara.hondo(m, *p));
        let (desde, hasta) = hondos.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), h| {
            (a.min(h), b.max(h))
        });
        if desde > TOLERANCIA {
            continue; // no llega a esta cara
        }
        let hondo = hasta.min(cara.grueso(m));
        if mejor.is_none_or(|(_, h)| hondo < h - TOLERANCIA) {
            mejor = Some((cara, hondo));
        }
    }
    mejor
}

fn esquinas(min: DVec3, max: DVec3) -> [DVec3; 8] {
    let mut r = [min; 8];
    for (i, p) in r.iter_mut().enumerate() {
        *p = DVec3::new(
            if i & 1 == 0 { min.x } else { max.x },
            if i & 2 == 0 { min.y } else { max.y },
            if i & 4 == 0 { min.z } else { max.z },
        );
    }
    r
}

fn caja_2d(puntos: impl Iterator<Item = DVec2>) -> (DVec2, DVec2) {
    puntos.fold(
        (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    )
}

/// La envolvente convexa (cadena monótona), en sentido contrario a las agujas del reloj.
fn envolvente(mut p: Vec<DVec2>) -> Vec<DVec2> {
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    p.dedup_by(|a, b| a.distance(*b) < 1e-9);
    if p.len() < 3 {
        return p;
    }
    let giro = |o: DVec2, a: DVec2, b: DVec2| (a - o).perp_dot(b - o);
    let mut abajo: Vec<DVec2> = Vec::new();
    for &q in &p {
        while abajo.len() >= 2 && giro(abajo[abajo.len() - 2], abajo[abajo.len() - 1], q) <= 0.0 {
            abajo.pop();
        }
        abajo.push(q);
    }
    let mut arriba: Vec<DVec2> = Vec::new();
    for &q in p.iter().rev() {
        while arriba.len() >= 2
            && giro(arriba[arriba.len() - 2], arriba[arriba.len() - 1], q) <= 0.0
        {
            arriba.pop();
        }
        arriba.push(q);
    }
    abajo.pop();
    arriba.pop();
    abajo.extend(arriba);
    abajo
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un lateral de 700 × 400 × 18.
    const M: Medidas = Medidas {
        largo: 700.0,
        ancho: 400.0,
        espesor: 18.0,
    };

    fn una(op: Operacion) -> MecanizadoCara {
        let r = por_cara(&M, &[op]);
        assert_eq!(r.len(), 1);
        r[0].clone()
    }

    #[test]
    fn agujeros_en_las_caras_y_en_un_canto() {
        // Desde arriba: en la cara A, en el mismo lugar.
        let a = una(Operacion::Agujero {
            boca: DVec3::new(100.0, 50.0, 18.0),
            eje: DVec3::NEG_Z,
            diametro: 8.0,
            profundidad: 12.0,
        });
        assert_eq!(a.cara, Cara::A);
        assert!(
            matches!(a.forma, Forma::Agujero { centro, pasante: false, .. }
            if centro == DVec2::new(100.0, 50.0))
        );
        // Desde abajo: en la cara B, vista desde abajo (el largo, al revés): 700 − 30.
        let b = una(Operacion::Agujero {
            boca: DVec3::new(30.0, 40.0, 0.0),
            eje: DVec3::Z,
            diametro: 5.0,
            profundidad: 18.0,
        });
        assert_eq!(b.cara, Cara::B);
        assert!(
            matches!(b.forma, Forma::Agujero { centro, pasante: true, .. }
            if centro == DVec2::new(670.0, 40.0))
        );
        // En el canto corto de x = 0, al medio del espesor: el canto A1 va a la derecha de
        // la cara A, con el espesor a lo ancho (z) y el ancho de la pieza para arriba (y).
        let c = una(Operacion::Agujero {
            boca: DVec3::new(0.0, 200.0, 9.0),
            eje: DVec3::X,
            diametro: 8.0,
            profundidad: 30.0,
        });
        assert_eq!(c.cara, Cara::Ancho1);
        assert!(matches!(c.forma, Forma::Agujero { centro, .. }
            if centro == DVec2::new(9.0, 200.0)));
    }

    #[test]
    fn una_ranura_y_un_rebaje_se_leen_desde_la_cara() {
        // Ranura de 3 × 8 de punta a punta: llega a la cara A (8 de hondo) y a los dos
        // cantos cortos (700 de hondo). Va en la A.
        let r = una(Operacion::Caja {
            min: DVec3::new(0.0, 100.0, 10.0),
            max: DVec3::new(700.0, 103.0, 18.0),
        });
        assert_eq!(r.cara, Cara::A);
        assert_eq!(
            r.forma,
            Forma::Rectangulo {
                min: DVec2::new(0.0, 100.0),
                max: DVec2::new(700.0, 103.0),
                profundidad: 8.0,
                pasante: false,
            }
        );
        // Rebaje de 10 × 8 en el canto largo 1: desde la cara A entra 8, desde el canto
        // 10. Va en la A.
        let r = una(Operacion::Caja {
            min: DVec3::new(0.0, 0.0, 10.0),
            max: DVec3::new(700.0, 10.0, 18.0),
        });
        assert_eq!(r.cara, Cara::A);
        assert!(matches!(r.forma, Forma::Rectangulo { profundidad, .. } if profundidad == 8.0));
        // Una caja en el canto corto (para una espiga): 40 de hondo desde el canto A2.
        let r = una(Operacion::Caja {
            min: DVec3::new(660.0, 150.0, 4.0),
            max: DVec3::new(700.0, 250.0, 14.0),
        });
        assert_eq!(r.cara, Cara::Ancho2);
        assert!(
            matches!(r.forma, Forma::Rectangulo { profundidad, min, max, .. }
            if profundidad == 40.0
                && min == DVec2::new(4.0, 150.0)
                && max == DVec2::new(14.0, 250.0))
        );
    }

    #[test]
    fn un_corte_inclinado_da_su_contorno() {
        // Inglete: un triángulo de 18 × 18 en el canto A1, de lado a lado del ancho.
        let r = una(Operacion::Prisma {
            cara: [
                DVec3::new(0.0, 0.0, 0.0),
                DVec3::new(18.0, 0.0, 0.0),
                DVec3::new(0.0, 0.0, 18.0),
                DVec3::new(0.0, 0.0, 18.0),
            ],
            hondo: DVec3::new(0.0, 400.0, 0.0),
        });
        // Toca la cara A (en la arista de arriba; 18 de hondo), la B (18), los cantos L1 y
        // L2 (400) y el A1 (18): empatan A, B y A1, y gana la que va primero (A).
        assert_eq!(r.cara, Cara::A);
        assert!(matches!(&r.forma, Forma::Poligono { puntos, profundidad }
            if puntos.len() == 4 && *profundidad == 18.0));
    }

    #[test]
    fn la_cara_con_mas_trabajo_queda_arriba() {
        // Dos agujeros desde abajo y uno en el canto A1: dada vuelta, los dos de abajo
        // quedan en la cara A, en el mismo lugar en que se veían desde abajo, y el del
        // canto A1 pasa al A2.
        let ops = [
            Operacion::Agujero {
                boca: DVec3::new(30.0, 40.0, 0.0),
                eje: DVec3::Z,
                diametro: 5.0,
                profundidad: 8.0,
            },
            Operacion::Agujero {
                boca: DVec3::new(100.0, 40.0, 0.0),
                eje: DVec3::Z,
                diametro: 5.0,
                profundidad: 8.0,
            },
            Operacion::Agujero {
                boca: DVec3::new(0.0, 200.0, 9.0),
                eje: DVec3::X,
                diametro: 8.0,
                profundidad: 30.0,
            },
        ];
        let antes = por_cara(&M, &ops);
        let (r, volteada) = con_la_principal_arriba(&M, &ops);
        assert!(volteada);
        assert_eq!(r.iter().filter(|x| x.cara == Cara::A).count(), 2);
        for (a, d) in antes.iter().zip(&r).take(2) {
            let (Forma::Agujero { centro: ca, .. }, Forma::Agujero { centro: cd, .. }) =
                (&a.forma, &d.forma)
            else {
                panic!("tienen que ser agujeros");
            };
            assert_eq!(a.cara, Cara::B);
            assert_eq!(ca, cd);
        }
        assert_eq!(r[2].cara, Cara::Ancho2);
    }

    #[test]
    fn los_cantos_tienen_su_tamano() {
        assert_eq!(Cara::Largo1.tamano(&M), DVec2::new(700.0, 18.0));
        assert_eq!(Cara::Ancho2.tamano(&M), DVec2::new(18.0, 400.0));
        // El canto L2 va debajo de la cara A: su borde de arriba es la cara B.
        assert_eq!(
            Cara::Largo2.proyectar(&M, DVec3::new(10.0, 400.0, 0.0)),
            DVec2::new(10.0, 18.0)
        );
    }
}
