//! Cómo se tocan dos piezas: qué caras se apoyan una contra otra, el rectángulo de
//! contacto y qué tipo de unión es (especificación 4.1).
//!
//! Trabaja con las cajas orientadas de las piezas. Las dos caras tienen que estar
//! enfrentadas, en el mismo plano (con una tolerancia) y con los bordes paralelos o
//! perpendiculares; piezas giradas en ángulos raros no se detectan (por ahora).

use glam::DVec3;
use nucleo::{IdPieza, Pieza};

use crate::pieza::{Cara, esquinas_de_cara, normal};

/// Distancia máxima entre dos caras para considerarlas apoyadas (mm).
pub const TOLERANCIA_MM: f64 = 0.5;
/// Lado mínimo del rectángulo de contacto (mm): menos que esto es tocarse por una arista.
const LADO_MINIMO_MM: f64 = 1.0;
/// Tolerancia de paralelismo (coseno).
const PARALELO: f64 = 1e-6;
/// Luz máxima entre dos caras enfrentadas para considerarlas un contacto «con luz»
/// (correderas, puertas interiores). Criterio del proyecto: la luz de una corredera es
/// de 12,7 a 13,5 mm; más de 30 ya no es una unión.
pub const LUZ_MAXIMA_MM: f64 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoContacto {
    /// Cara grande contra cara grande (dos placas apoyadas).
    CaraCara,
    /// El canto de una pieza contra la cara de otra, lejos de sus bordes (un estante
    /// entre dos laterales).
    ATopeT,
    /// El canto de una pieza contra la cara de otra, al ras de un borde (un techo sobre
    /// un lateral: esquina en L).
    ATopeL,
    /// Canto contra canto.
    CantoCanto,
    /// Una pieza está metida en la otra, lejos de sus bordes, con todo su espesor
    /// adentro: un fondo en su ranura, un estante en su canaleta.
    Encastrada,
    /// Como `Encastrada`, pero al ras de un borde de la pieza que recibe: un rebaje.
    EncastradaAlBorde,
    /// Una pieza atraviesa la otra de lado a lado, con todo su espesor adentro: una
    /// espiga pasante.
    Pasante,
    /// Caras enfrentadas y paralelas, separadas por una luz (`Contacto::luz`): el costado
    /// de un cajón y el lateral, el canto de una puerta interior y el lateral.
    ConLuz,
    /// Dos piezas del mismo espesor, al mismo nivel, que se cruzan en la punta de las dos.
    CruzadaEsquina,
    /// Como `CruzadaEsquina`, pero la base sigue de largo y la otra termina en ella.
    CruzadaT,
    /// Como `CruzadaEsquina`, pero las dos siguen de largo.
    CruzadaCruz,
    /// Esquina de caja: dos tablas con los espesores perpendiculares, cada una con la
    /// punta metida en la otra hasta su cara de afuera, del mismo alto en el cruce (colas
    /// de milano, dedos, inglete de caja). El cruce es una columna: `largo` es su alto
    /// (`u`), `ancho` el espesor de la entrante (`v`) y `profundidad` el de la base.
    EsquinaCaja,
}

impl TipoContacto {
    pub fn es_a_tope(self) -> bool {
        matches!(self, TipoContacto::ATopeT | TipoContacto::ATopeL)
    }

    pub fn es_encastre(self) -> bool {
        matches!(
            self,
            TipoContacto::Encastrada | TipoContacto::EncastradaAlBorde
        )
    }

    pub fn es_cruzada(self) -> bool {
        matches!(
            self,
            TipoContacto::CruzadaEsquina | TipoContacto::CruzadaT | TipoContacto::CruzadaCruz
        )
    }
}

/// Un contacto entre dos piezas.
#[derive(Clone, Debug, PartialEq)]
pub struct Contacto {
    pub tipo: TipoContacto,
    /// La pieza que recibe: la que pone la cara grande en un contacto a tope.
    pub base: IdPieza,
    pub cara_base: Cara,
    /// La pieza que apoya su canto en un contacto a tope.
    pub entrante: IdPieza,
    pub cara_entrante: Cara,
    /// Rectángulo de contacto en el modelo: una esquina y dos ejes unitarios, `u` a lo
    /// largo del lado más largo y `v` a lo ancho.
    pub origen: DVec3,
    pub u: DVec3,
    pub v: DVec3,
    pub largo: f64,
    pub ancho: f64,
    /// Normal de la cara de la base, hacia afuera: apunta hacia la entrante.
    pub normal: DVec3,
    /// En un encastre, cuánto entra la entrante en la base desde esa cara (la
    /// profundidad de la ranura o del rebaje; en uno pasante, toda la base). En dos piezas
    /// cruzadas, el espesor del cruce: la caja del cruce va del rectángulo hacia
    /// `-normal`. 0 en los demás contactos.
    pub profundidad: f64,
    /// En un contacto con luz, la distancia entre las dos caras. 0 en los demás.
    pub luz: f64,
}

impl Contacto {
    /// Un punto del rectángulo: a `a` mm a lo largo y `b` mm a lo ancho del origen.
    pub fn punto(&self, a: f64, b: f64) -> DVec3 {
        self.origen + self.u * a + self.v * b
    }

    pub fn area(&self) -> f64 {
        self.largo * self.ancho
    }
}

/// El contacto entre dos piezas: la primera lectura de [`contactos`].
pub fn contacto(a: &Pieza, b: &Pieza) -> Option<Contacto> {
    contactos(a, b).into_iter().next()
}

/// Las formas en que se puede leer cómo se tocan dos piezas, de la más probable a la
/// menos. Casi siempre hay una sola; hay más cuando la geometría no alcanza para
/// decidir: una espiga pasante del mismo espesor que el montante se ve igual que una
/// media madera en T, y la unión elegida dice cuál es.
///
/// - Dos piezas cruzadas al mismo nivel (media madera).
/// - Una metida en la otra: encastre (ranura, rebaje, espiga ciega) o pasante.
/// - Si no, apoyadas: gana el contacto a tope y, entre iguales, el de más área.
/// - Si no se tocan, caras enfrentadas con luz: gana la menor luz.
pub fn contactos(a: &Pieza, b: &Pieza) -> Vec<Contacto> {
    let mut lista = Vec::new();
    lista.extend(cruzadas(a, b).or_else(|| cruzadas(b, a)));
    // Una esquina de caja se ve desde una de las dos tablas (la que la cubre a todo su
    // alto); si no, el primer encastre que haya.
    let (ab, ba) = (encastre(a, b), encastre(b, a));
    let esquina = |c: &Option<Contacto>| {
        c.as_ref()
            .is_some_and(|c| c.tipo == TipoContacto::EsquinaCaja)
    };
    lista.extend(if esquina(&ba) && !esquina(&ab) {
        ba.or(ab)
    } else {
        ab.or(ba)
    });
    if !lista.is_empty() {
        return lista;
    }
    let mut mejor: Option<Contacto> = None;
    for ca in Cara::TODAS {
        for cb in Cara::TODAS {
            let Some(c) = contacto_de_caras(a, ca, b, cb, false) else {
                continue;
            };
            let gana = mejor
                .as_ref()
                .is_none_or(|m| (c.tipo.es_a_tope(), c.area()) > (m.tipo.es_a_tope(), m.area()));
            if gana {
                mejor = Some(c);
            }
        }
    }
    if mejor.is_none() {
        for ca in Cara::TODAS {
            for cb in Cara::TODAS {
                let Some(c) = contacto_de_caras(a, ca, b, cb, true) else {
                    continue;
                };
                let gana = mejor
                    .as_ref()
                    .is_none_or(|m| (c.luz, -c.area()) < (m.luz, -m.area()));
                if gana {
                    mejor = Some(c);
                }
            }
        }
    }
    lista.extend(mejor);
    lista
}

/// Las caras grandes son las perpendiculares al espesor.
fn es_cara_grande(p: &Pieza, c: Cara) -> bool {
    // En una pieza de sección cuadrada (una pata de 45 × 45) las cuatro caras largas son
    // grandes: la que mira al costado mide lo mismo que la perpendicular al espesor.
    c.eje == 2 || p.medidas.como_vector()[c.eje] <= p.medidas.espesor + TOLERANCIA_MM
}

/// Dos caras enfrentadas: apoyadas o, con `con_luz`, separadas por una luz de hasta
/// [`LUZ_MAXIMA_MM`] (la base, entonces, tiene que poner una cara grande).
fn contacto_de_caras(a: &Pieza, ca: Cara, b: &Pieza, cb: Cara, con_luz: bool) -> Option<Contacto> {
    // En un contacto a tope, la base es la de la cara grande; con luz y dos caras
    // grandes, la más grande (el lateral, no el costado del cajón).
    let area = |p: &Pieza, c: Cara| {
        let [q0, q1, _, q3] = esquinas_de_cara(p, c);
        (q1 - q0).length() * (q3 - q0).length()
    };
    let al_reves = if es_cara_grande(a, ca) != es_cara_grande(b, cb) {
        es_cara_grande(b, cb)
    } else {
        con_luz && area(b, cb) > area(a, ca)
    };
    let (base, cara_base, entrante, cara_entrante) = if al_reves {
        (b, cb, a, ca)
    } else {
        (a, ca, b, cb)
    };
    if con_luz && !es_cara_grande(base, cara_base) {
        return None;
    }
    let n = normal(base, cara_base);
    let n_entrante = normal(entrante, cara_entrante);
    if n.dot(n_entrante) > -1.0 + PARALELO {
        return None;
    }
    // Ejes de la cara de la base: esquina 0 y los bordes hacia la 1 y la 3.
    let [p0, p1, _, p3] = esquinas_de_cara(base, cara_base);
    let (eu, ev) = (p1 - p0, p3 - p0);
    let (w, h) = (eu.length(), ev.length());
    let (eu, ev) = (eu / w, ev / h);

    let esquinas_e = esquinas_de_cara(entrante, cara_entrante);
    let separacion = (esquinas_e[0] - p0).dot(n);
    let luz = if con_luz {
        if separacion <= TOLERANCIA_MM || separacion > LUZ_MAXIMA_MM {
            return None;
        }
        separacion
    } else {
        if separacion.abs() > TOLERANCIA_MM {
            return None;
        }
        0.0
    };
    // Los bordes de la otra cara tienen que seguir los ejes de la base.
    for borde in [esquinas_e[1] - esquinas_e[0], esquinas_e[3] - esquinas_e[0]] {
        let d = borde.normalize().dot(eu).abs();
        if d > PARALELO && d < 1.0 - PARALELO {
            return None;
        }
    }
    // Rectángulo de la otra cara en los ejes de la base, recortado a la base.
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in esquinas_e {
        let (x, y) = ((p - p0).dot(eu), (p - p0).dot(ev));
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    let (x0, x1, y0, y1) = (x0.max(0.0), x1.min(w), y0.max(0.0), y1.min(h));
    if x1 - x0 < LADO_MINIMO_MM || y1 - y0 < LADO_MINIMO_MM {
        return None;
    }

    let tipo = match (
        es_cara_grande(base, cara_base),
        es_cara_grande(entrante, cara_entrante),
    ) {
        _ if con_luz => TipoContacto::ConLuz,
        (true, true) => TipoContacto::CaraCara,
        (false, false) => TipoContacto::CantoCanto,
        _ => {
            // En L si el lado largo del contacto queda al ras de un borde de la base.
            let al_ras = if x1 - x0 >= y1 - y0 {
                y0 < TOLERANCIA_MM || y1 > h - TOLERANCIA_MM
            } else {
                x0 < TOLERANCIA_MM || x1 > w - TOLERANCIA_MM
            };
            if al_ras {
                TipoContacto::ATopeL
            } else {
                TipoContacto::ATopeT
            }
        }
    };
    let origen = p0 + eu * x0 + ev * y0;
    let (u, v, largo, ancho) = if x1 - x0 >= y1 - y0 {
        (eu, ev, x1 - x0, y1 - y0)
    } else {
        (ev, eu, y1 - y0, x1 - x0)
    };
    Some(Contacto {
        tipo,
        base: base.id,
        cara_base,
        entrante: entrante.id,
        cara_entrante,
        origen,
        u,
        v,
        largo,
        ancho,
        normal: n,
        profundidad: 0.0,
        luz,
    })
}

/// `entrante` metida en `base` con todo su espesor adentro, y entrando por una sola cara
/// de la base sin atravesarla. Las dos piezas tienen que tener los ejes paralelos.
fn encastre(base: &Pieza, entrante: &Pieza) -> Option<Contacto> {
    let t = &base.transformacion;
    // Caja de la entrante en coordenadas de la base, y lo que se superpone.
    let (emin, emax, eje_espesor) = caja_en(base, entrante)?;
    let m = base.medidas.como_vector();
    let (omin, omax) = (emin.max(DVec3::ZERO), emax.min(m));
    let o = omax - omin;
    if o.min_element() <= TOLERANCIA_MM {
        return None;
    }
    // Todo el espesor de la entrante adentro.
    let k = eje_espesor;
    if o[k] < entrante.medidas.espesor - TOLERANCIA_MM {
        return None;
    }
    // La cara por la que entra: la entrante sobresale de ese lado, y no llega a la cara de
    // enfrente (no atraviesa). Si sobresale por más de una, la que más. Si solo sobresale
    // en una dirección en la que atraviesa la base, es pasante.
    let mut entrada: Option<(usize, bool, f64)> = None;
    let mut pasante: Option<(usize, bool, f64)> = None;
    for j in (0..3).filter(|&j| j != k) {
        let atraviesa = omin[j] <= TOLERANCIA_MM && omax[j] >= m[j] - TOLERANCIA_MM;
        let mejor = if atraviesa {
            &mut pasante
        } else {
            &mut entrada
        };
        for (positiva, sobra) in [(true, emax[j] - m[j]), (false, -emin[j])] {
            if sobra > TOLERANCIA_MM && mejor.is_none_or(|(_, _, s)| sobra > s) {
                *mejor = Some((j, positiva, sobra));
            }
        }
    }
    let es_pasante = entrada.is_none();
    let (j, positiva, _) = entrada.or(pasante)?;
    let l = 3 - j - k;
    let al_borde = omin[k] <= TOLERANCIA_MM || omax[k] >= m[k] - TOLERANCIA_MM;
    // Una pasante al borde que cubre todo el alto de la base es la esquina de una caja
    // (una espiga pasante al ras de la cara de una pata no cubre todo el largo de la pata).
    let todo_el_alto = o[l] >= m[l] - TOLERANCIA_MM;
    // Y la otra tabla atraviesa la base saliendo de un solo lado (hacia su cuerpo): su
    // punta queda al ras de la cara de afuera.
    let salidas = [emax[j] - m[j], -emin[j]]
        .into_iter()
        .filter(|&sobra| sobra > TOLERANCIA_MM)
        .count();
    let eje = |i: usize| t.rotacion * DVec3::from(unitario(i));
    let mut origen = omin;
    origen[j] = if positiva { m[j] } else { 0.0 };
    let normal = if positiva { eje(j) } else { -eje(j) };
    Some(Contacto {
        tipo: if es_pasante && al_borde && todo_el_alto && salidas == 1 {
            TipoContacto::EsquinaCaja
        } else if es_pasante {
            TipoContacto::Pasante
        } else if al_borde {
            TipoContacto::EncastradaAlBorde
        } else {
            TipoContacto::Encastrada
        },
        base: base.id,
        cara_base: Cara { eje: j, positiva },
        entrante: entrante.id,
        // La cara de la entrante que queda en el fondo de la ranura.
        cara_entrante: Cara {
            eje: indice_mayor(
                (t.rotacion.inverse() * entrante.transformacion.rotacion)
                    .inverse()
                    .mul_vec3(DVec3::from(unitario(j)))
                    .abs(),
            ),
            positiva: false,
        },
        origen: t.aplicar(origen),
        u: eje(l),
        v: eje(k),
        largo: o[l],
        ancho: o[k],
        normal,
        profundidad: o[j],
        luz: 0.0,
    })
}

/// Caja de `otra` en las coordenadas de `pieza`, si tienen los ejes paralelos; también
/// en qué eje de `pieza` cae el espesor de `otra`.
fn caja_en(pieza: &Pieza, otra: &Pieza) -> Option<(DVec3, DVec3, usize)> {
    let t = &pieza.transformacion;
    let giro = t.rotacion.inverse() * otra.transformacion.rotacion;
    let mut eje_espesor = 0;
    for (i, e) in [giro * DVec3::X, giro * DVec3::Y, giro * DVec3::Z]
        .into_iter()
        .enumerate()
    {
        let a = e.abs();
        let k = indice_mayor(a);
        if a[k] < 1.0 - PARALELO {
            return None;
        }
        if i == 2 {
            eje_espesor = k;
        }
    }
    let (mut min, mut max) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for p in otra.esquinas() {
        let l = t.invertir(p);
        min = min.min(l);
        max = max.max(l);
    }
    Some((min, max, eje_espesor))
}

/// Dos piezas del mismo espesor, al mismo nivel, que se cruzan: cada una atraviesa a la
/// otra de lado a lado en su ancho (como en una media madera). `a` es la base; en una T
/// tiene que ser la que sigue de largo (si no, `None`: se prueba en el otro orden).
fn cruzadas(a: &Pieza, b: &Pieza) -> Option<Contacto> {
    let (emin, emax, k) = caja_en(a, b)?;
    // Los dos espesores en el eje del espesor de `a`, y los dos enteros en el cruce.
    if k != 2 {
        return None;
    }
    let m = a.medidas.como_vector();
    let (omin, omax) = (emin.max(DVec3::ZERO), emax.min(m));
    let o = omax - omin;
    if o.min_element() <= TOLERANCIA_MM
        || o.z < a.medidas.espesor - TOLERANCIA_MM
        || o.z < b.medidas.espesor - TOLERANCIA_MM
    {
        return None;
    }
    let tam_b = emax - emin;
    let cubre_a = |i: usize| o[i] >= m[i] - TOLERANCIA_MM;
    let cubre_b = |i: usize| o[i] >= tam_b[i] - TOLERANCIA_MM;
    // `i`: el eje en que el cruce cubre todo el ancho de `a` (y `b` sigue de largo).
    let i = (0..2).find(|&i| cubre_a(i) && !cubre_b(i) && cubre_b(1 - i) && !cubre_a(1 - i))?;
    let j = 1 - i;
    // `a` sigue de largo si sobresale del cruce a los dos lados en su largo (`j`); `b`,
    // en el suyo (`i`).
    let sigue_a = omin[j] > TOLERANCIA_MM && omax[j] < m[j] - TOLERANCIA_MM;
    let sigue_b = emin[i] < omin[i] - TOLERANCIA_MM && emax[i] > omax[i] + TOLERANCIA_MM;
    let tipo = match (sigue_a, sigue_b) {
        (true, true) => TipoContacto::CruzadaCruz,
        (true, false) => TipoContacto::CruzadaT,
        (false, true) => return None,
        (false, false) => TipoContacto::CruzadaEsquina,
    };
    let t = &a.transformacion;
    let eje = |e: usize| t.rotacion * DVec3::from(unitario(e));
    let (u, v) = if o[i] >= o[j] { (i, j) } else { (j, i) };
    let mut origen = omin;
    origen.z = omax.z;
    Some(Contacto {
        tipo,
        base: a.id,
        cara_base: Cara {
            eje: 2,
            positiva: true,
        },
        entrante: b.id,
        cara_entrante: Cara {
            eje: 2,
            positiva: false,
        },
        origen: t.aplicar(origen),
        u: eje(u),
        v: eje(v),
        largo: o[u],
        ancho: o[v],
        normal: eje(2),
        profundidad: o.z,
        luz: 0.0,
    })
}

fn indice_mayor(v: DVec3) -> usize {
    if v.x >= v.y && v.x >= v.z {
        0
    } else if v.y >= v.z {
        1
    } else {
        2
    }
}

fn unitario(i: usize) -> [f64; 3] {
    let mut e = [0.0; 3];
    e[i] = 1.0;
    e
}

#[cfg(test)]
pub(crate) mod tests {
    use glam::DQuat;
    use nucleo::IdMaterial;

    use super::*;

    pub(crate) fn caja(id: u64, origen: [f64; 3], tam: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            DVec3::from(origen),
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            IdMaterial::from("melamina"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    #[test]
    fn esquina_de_caja_y_espiga_al_ras_de_la_pata() {
        // Costado de 18 × 300 × 90 (espesor en X) y frente de 400 × 18 × 90 (espesor en
        // Y), las dos puntas en la esquina (0, 0): columna de 90 de alto, 18 × 18.
        let costado = caja(1, [0.0, 0.0, 0.0], [18.0, 300.0, 90.0]);
        let frente = caja(2, [0.0, 0.0, 0.0], [400.0, 18.0, 90.0]);
        for (a, b) in [(&costado, &frente), (&frente, &costado)] {
            let c = contacto(a, b).unwrap_or_else(|| panic!("se tocan"));
            assert_eq!(c.tipo, TipoContacto::EsquinaCaja);
            assert!((c.largo - 90.0).abs() < 1e-9);
            assert!((c.ancho - 18.0).abs() < 1e-9 && (c.profundidad - 18.0).abs() < 1e-9);
        }
        // Si el frente es más alto, la esquina se lee desde el costado (que la cubre a
        // todo su alto).
        let alto = caja(2, [0.0, 0.0, -10.0], [400.0, 18.0, 110.0]);
        let c = contacto(&alto, &costado).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!((c.tipo, c.base), (TipoContacto::EsquinaCaja, IdPieza(1)));
        // Un travesaño que atraviesa una pata de 45 × 45 al ras de su cara es una espiga
        // pasante, no una esquina.
        let pata = caja(1, [0.0, 0.0, 0.0], [45.0, 45.0, 700.0]);
        let travesano = caja(2, [0.0, 23.0, 300.0], [600.0, 22.0, 80.0]);
        let c = contacto(&pata, &travesano).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!(c.tipo, TipoContacto::Pasante);
    }

    /// Lateral de 18 × 400 × 700 parado en el origen (su cara grande mira a ±X).
    pub(crate) fn lateral() -> Pieza {
        caja(1, [0.0, 0.0, 0.0], [18.0, 400.0, 700.0])
    }

    #[test]
    fn estante_entre_laterales_es_a_tope_en_t() {
        // Estante de 564 × 400 × 18 a 300 mm del piso, apoyado en la cara del lateral.
        let estante = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let c = contacto(&lateral(), &estante).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!(c.tipo, TipoContacto::ATopeT);
        assert_eq!((c.base, c.entrante), (IdPieza(1), IdPieza(2)));
        // El contacto es el canto del estante: 400 de largo (en Y) por 18 (en Z).
        assert!((c.largo - 400.0).abs() < 1e-9 && (c.ancho - 18.0).abs() < 1e-9);
        assert!(c.u.dot(DVec3::Y).abs() > 0.999);
        assert!((c.normal - DVec3::X).length() < 1e-9);
        assert!((c.origen.x - 18.0).abs() < 1e-9 && (c.origen.z - 300.0).abs() < 1e-9);
        // Da lo mismo en el otro orden.
        let c2 = contacto(&estante, &lateral()).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!((c2.base, c2.tipo), (IdPieza(1), TipoContacto::ATopeT));
    }

    #[test]
    fn techo_sobre_lateral_es_a_tope_en_l() {
        // El techo apoya su cara de abajo sobre el canto de arriba del lateral, al ras.
        let techo = caja(3, [0.0, 0.0, 700.0], [600.0, 400.0, 18.0]);
        let c = contacto(&lateral(), &techo).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!(c.tipo, TipoContacto::ATopeL);
        assert_eq!((c.base, c.entrante), (IdPieza(3), IdPieza(1)));
        assert!((c.normal + DVec3::Z).length() < 1e-9);
        assert!((c.area() - 18.0 * 400.0).abs() < 1e-6);
    }

    #[test]
    fn faldon_contra_pata_cuadrada_es_a_tope() {
        // Pata de 45 × 45 × 700 y faldón de 500 × 22 × 200 con la punta contra una cara de
        // la pata: sea cual sea el eje que la pata tomó como espesor, es a tope.
        let pata = caja(1, [0.0, 0.0, 0.0], [45.0, 45.0, 700.0]);
        for (origen, tam) in [
            ([45.0, 0.0, 400.0], [500.0, 22.0, 200.0]),
            ([0.0, 45.0, 400.0], [22.0, 500.0, 200.0]),
        ] {
            let faldon = caja(2, origen, tam);
            let c = contacto(&pata, &faldon).unwrap_or_else(|| panic!("se tocan"));
            assert!(c.tipo.es_a_tope(), "{:?}", c.tipo);
            assert_eq!(c.base, IdPieza(1));
        }
    }

    #[test]
    fn dos_placas_apoyadas_cara_contra_cara() {
        let a = caja(1, [0.0, 0.0, 0.0], [600.0, 400.0, 18.0]);
        let b = caja(2, [100.0, 50.0, 18.0], [300.0, 200.0, 18.0]);
        let c = contacto(&a, &b).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!(c.tipo, TipoContacto::CaraCara);
        assert!((c.area() - 300.0 * 200.0).abs() < 1e-6);
    }

    #[test]
    fn fondo_metido_en_el_lateral_es_ranura() {
        // Fondo de 3 mm parado detrás (plano XZ), a 10 mm del borde de atrás del lateral
        // (y = 400) y metido 8 mm en él (de x = 10 a 18).
        let fondo = caja(4, [10.0, 387.0, 0.0], [580.0, 3.0, 700.0]);
        let c = contacto(&lateral(), &fondo).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!(c.tipo, TipoContacto::Encastrada);
        assert_eq!((c.base, c.entrante), (IdPieza(1), IdPieza(4)));
        // Entra por la cara de adentro del lateral (x = 18, normal +X), 8 mm.
        assert!((c.normal - DVec3::X).length() < 1e-9);
        assert!((c.profundidad - 8.0).abs() < 1e-9);
        // La canaleta: 700 de largo (en Z) por 3 de ancho (en Y).
        assert!((c.largo - 700.0).abs() < 1e-9 && (c.ancho - 3.0).abs() < 1e-9);
        assert!(c.u.dot(DVec3::Z).abs() > 0.999 && c.v.dot(DVec3::Y).abs() > 0.999);
        assert!((c.origen - DVec3::new(18.0, 387.0, 0.0)).length() < 1e-9);
        // En el otro orden da lo mismo.
        let c2 = contacto(&fondo, &lateral()).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!((c2.base, c2.tipo), (IdPieza(1), TipoContacto::Encastrada));
    }

    #[test]
    fn fondo_al_ras_de_atras_es_rebaje() {
        let fondo = caja(4, [12.0, 397.0, 0.0], [576.0, 3.0, 700.0]);
        let c = contacto(&lateral(), &fondo).unwrap_or_else(|| panic!("se tocan"));
        assert_eq!(c.tipo, TipoContacto::EncastradaAlBorde);
        assert!((c.profundidad - 6.0).abs() < 1e-9);
        // Si atraviesa el lateral entero ya no es ni ranura ni rebaje.
        let pasante = caja(4, [-5.0, 397.0, 0.0], [600.0, 3.0, 700.0]);
        assert!(contacto(&lateral(), &pasante).is_none_or(|c| !c.tipo.es_encastre()));
    }

    #[test]
    fn costado_de_cajon_con_luz() {
        // Costado de cajón de 380 × 12 × 150 (parado, cara grande a ±X) a 12,7 mm de la
        // cara de adentro del lateral (x = 18): de x = 30,7 a 42,7.
        let costado = caja(5, [30.7, 3.0, 100.0], [12.0, 380.0, 150.0]);
        let c = contacto(&costado, &lateral()).unwrap_or_else(|| panic!("con luz"));
        assert_eq!(c.tipo, TipoContacto::ConLuz);
        // La base es el lateral (la cara más grande), la normal va hacia el cajón.
        assert_eq!((c.base, c.entrante), (IdPieza(1), IdPieza(5)));
        assert!((c.normal - DVec3::X).length() < 1e-9);
        assert!((c.luz - 12.7).abs() < 1e-9);
        assert!((c.largo - 380.0).abs() < 1e-9 && (c.ancho - 150.0).abs() < 1e-9);
        // A más de 30 mm ya no es un contacto.
        let lejos = caja(5, [48.1, 3.0, 100.0], [12.0, 380.0, 150.0]);
        assert!(contacto(&lejos, &lateral()).is_none());
    }

    #[test]
    fn espiga_que_atraviesa_es_pasante() {
        // Montante de 22 × 45 × 700 (largo en Z, ancho en Y). Travesaño de 22 de espesor
        // (en X) por 70 de ancho (en Z) que entra por el canto de y = 0 y sale por el de
        // y = 45, más fino que el montante: 16 de espesor, centrado (x de 3 a 19).
        let montante = caja(1, [0.0, 0.0, 0.0], [22.0, 45.0, 700.0]);
        let travesano = caja(2, [3.0, -400.0, 300.0], [16.0, 445.0, 70.0]);
        let c = contacto(&montante, &travesano).unwrap_or_else(|| panic!("pasante"));
        assert_eq!(c.tipo, TipoContacto::Pasante);
        assert_eq!((c.base, c.entrante), (IdPieza(1), IdPieza(2)));
        // Entra por y = 0 (normal −Y) y la atraviesa entera: 45.
        assert!((c.normal + DVec3::Y).length() < 1e-9);
        assert!((c.profundidad - 45.0).abs() < 1e-9);
        assert!((c.largo - 70.0).abs() < 1e-9 && (c.ancho - 16.0).abs() < 1e-9);
        // Si no llega al otro canto, es ciega.
        let ciega = caja(2, [3.0, -400.0, 300.0], [16.0, 430.0, 70.0]);
        let c = contacto(&montante, &ciega).unwrap_or_else(|| panic!("ciega"));
        assert_eq!(c.tipo, TipoContacto::Encastrada);
        assert!((c.profundidad - 30.0).abs() < 1e-9);
    }

    #[test]
    fn listones_cruzados_a_media_madera() {
        // Dos listones de 22 de espesor, al mismo nivel (z de 0 a 22): uno de 600 × 45 en
        // X y otro de 45 × 600 en Y.
        let a = caja(1, [0.0, 0.0, 0.0], [600.0, 45.0, 22.0]);
        let tipo = |b: &Pieza| contacto(&a, b).map(|c| c.tipo);
        // Cruzados por el medio: cruz.
        let cruz = caja(2, [300.0, -300.0, 0.0], [45.0, 600.0, 22.0]);
        assert_eq!(tipo(&cruz), Some(TipoContacto::CruzadaCruz));
        // El segundo termina en el canto de afuera del primero: T, con base el que sigue.
        let t = caja(2, [300.0, 0.0, 0.0], [45.0, 600.0, 22.0]);
        let c = contacto(&t, &a).unwrap_or_else(|| panic!("T"));
        assert_eq!((c.tipo, c.base), (TipoContacto::CruzadaT, IdPieza(1)));
        // El cruce: 45 × 45, 22 de hondo, con la normal hacia +Z y el origen arriba.
        assert!((c.largo - 45.0).abs() < 1e-9 && (c.ancho - 45.0).abs() < 1e-9);
        assert!((c.profundidad - 22.0).abs() < 1e-9 && (c.normal - DVec3::Z).length() < 1e-9);
        assert!((c.origen - DVec3::new(300.0, 0.0, 22.0)).length() < 1e-9);
        // La misma geometría se puede leer como una espiga pasante.
        let todas: Vec<_> = contactos(&a, &t).iter().map(|c| c.tipo).collect();
        assert_eq!(todas, [TipoContacto::CruzadaT, TipoContacto::Pasante]);
        // En la punta de los dos: esquina.
        let esquina = caja(2, [0.0, 0.0, 0.0], [45.0, 600.0, 22.0]);
        assert_eq!(tipo(&esquina), Some(TipoContacto::CruzadaEsquina));
    }

    #[test]
    fn separadas_o_giradas_no_se_tocan() {
        let lejos = caja(2, [50.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        assert!(contacto(&lateral(), &lejos).is_none());
        // Con 1 mm de luz es un contacto con luz (como una puerta interior).
        let luz = caja(2, [19.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let c = contacto(&lateral(), &luz).unwrap_or_else(|| panic!("con luz"));
        assert_eq!(c.tipo, TipoContacto::ConLuz);
        assert!((c.luz - 1.0).abs() < 1e-9);
        // Dentro de la tolerancia de medio milímetro, sí.
        let casi = caja(2, [18.3, 0.0, 300.0], [564.0, 400.0, 18.0]);
        assert!(contacto(&lateral(), &casi).is_some());
        // Girada 30° alrededor de X: el canto ya no queda paralelo a la cara.
        let mut girada = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        girada.transformacion.rotacion = DQuat::from_rotation_x(0.5);
        assert!(contacto(&lateral(), &girada).is_none());
    }
}
