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
    /// profundidad de la ranura o del rebaje). 0 en los demás contactos.
    pub profundidad: f64,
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

/// Busca el contacto entre dos piezas. Si una está metida en la otra, es un encastre. Si
/// no, y se tocan por más de un par de caras, gana el contacto a tope y, entre iguales, el
/// de más área.
pub fn contacto(a: &Pieza, b: &Pieza) -> Option<Contacto> {
    if let Some(c) = encastre(a, b).or_else(|| encastre(b, a)) {
        return Some(c);
    }
    let mut mejor: Option<Contacto> = None;
    for ca in Cara::TODAS {
        for cb in Cara::TODAS {
            let Some(c) = contacto_de_caras(a, ca, b, cb) else {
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
    mejor
}

/// Las caras grandes son las perpendiculares al espesor.
fn es_cara_grande(c: Cara) -> bool {
    c.eje == 2
}

fn contacto_de_caras(a: &Pieza, ca: Cara, b: &Pieza, cb: Cara) -> Option<Contacto> {
    // En un contacto a tope, la base es la de la cara grande.
    let (base, cara_base, entrante, cara_entrante) = if !es_cara_grande(ca) && es_cara_grande(cb) {
        (b, cb, a, ca)
    } else {
        (a, ca, b, cb)
    };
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
    if (esquinas_e[0] - p0).dot(n).abs() > TOLERANCIA_MM {
        return None;
    }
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

    let tipo = match (es_cara_grande(cara_base), es_cara_grande(cara_entrante)) {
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
    })
}

/// `entrante` metida en `base` con todo su espesor adentro, y entrando por una sola cara
/// de la base sin atravesarla. Las dos piezas tienen que tener los ejes paralelos.
fn encastre(base: &Pieza, entrante: &Pieza) -> Option<Contacto> {
    let t = &base.transformacion;
    // Ejes de la entrante vistos desde la base: tienen que coincidir con alguno.
    let giro = t.rotacion.inverse() * entrante.transformacion.rotacion;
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
    // Caja de la entrante en coordenadas de la base, y lo que se superpone.
    let (mut emin, mut emax) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for p in entrante.esquinas() {
        let l = t.invertir(p);
        emin = emin.min(l);
        emax = emax.max(l);
    }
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
    // enfrente (no atraviesa). Si sobresale por más de una, la que más.
    let mut entrada: Option<(usize, bool, f64)> = None;
    for j in (0..3).filter(|&j| j != k) {
        let atraviesa = omin[j] <= TOLERANCIA_MM && omax[j] >= m[j] - TOLERANCIA_MM;
        if atraviesa {
            continue;
        }
        for (positiva, sobra) in [(true, emax[j] - m[j]), (false, -emin[j])] {
            if sobra > TOLERANCIA_MM && entrada.is_none_or(|(_, _, s)| sobra > s) {
                entrada = Some((j, positiva, sobra));
            }
        }
    }
    let (j, positiva, _) = entrada?;
    let l = 3 - j - k;
    let al_borde = omin[k] <= TOLERANCIA_MM || omax[k] >= m[k] - TOLERANCIA_MM;
    let eje = |i: usize| t.rotacion * DVec3::from(unitario(i));
    let mut origen = omin;
    origen[j] = if positiva { m[j] } else { 0.0 };
    let normal = if positiva { eje(j) } else { -eje(j) };
    Some(Contacto {
        tipo: if al_borde {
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
    fn separadas_o_giradas_no_se_tocan() {
        let lejos = caja(2, [19.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        assert!(contacto(&lateral(), &lejos).is_none());
        // Dentro de la tolerancia de medio milímetro, sí.
        let casi = caja(2, [18.3, 0.0, 300.0], [564.0, 400.0, 18.0]);
        assert!(contacto(&lateral(), &casi).is_some());
        // Girada 30° alrededor de X: el canto ya no queda paralelo a la cara.
        let mut girada = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        girada.transformacion.rotacion = DQuat::from_rotation_x(0.5);
        assert!(contacto(&lateral(), &girada).is_none());
    }
}
