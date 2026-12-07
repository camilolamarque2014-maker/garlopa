//! Tiradores y manijas (especificación 4.3): van sobre un frente o una puerta.
//!
//! Las medidas se copian del modelo elegido en los datos (`data/herrajes.json`) al
//! crearlo, así el archivo no depende de los datos que tenga instalada la app.
//!
//! En los ejes de la pieza: `centro` es el punto de la cara donde va el tirador (el medio
//! entre los dos agujeros), `normal` apunta hacia afuera de esa cara y `direccion` va a lo
//! largo de la barra (perpendicular a la normal).

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::herrajes::ModeloTirador;
use crate::pieza::{IdPieza, Pieza};

/// Criterio del proyecto (no es un dato de fabricante): en una puerta, el tirador se propone
/// con su centro a esta distancia del canto libre. Se mueve después a mano.
pub const DISTANCIA_CANTO_PUERTA: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdTirador(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoTirador {
    /// Barra apoyada en dos patas, atornillada en dos agujeros.
    #[default]
    Barra,
    /// Pomo de un solo tornillo.
    Pomo,
    /// Perfil que se atornilla a lo largo.
    Perfil,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tirador {
    pub id: IdTirador,
    pub pieza: IdPieza,
    /// Id del modelo en los datos (para mostrar su nombre y su fuente).
    pub modelo: String,
    #[serde(default)]
    pub tipo: TipoTirador,
    /// Entre los centros de los agujeros (0 en un pomo).
    pub entre_agujeros: f64,
    /// Largo total (en un pomo, igual al diámetro).
    pub largo: f64,
    /// Cuánto se separa de la cara (hasta lo más afuera).
    pub sobresale: f64,
    /// Diámetro de la barra o del pomo.
    pub diametro: f64,
    pub centro: DVec3,
    pub normal: DVec3,
    pub direccion: DVec3,
}

/// Los ejes de la pieza que no son la normal de la cara (en orden X, Y, Z).
fn ejes_de_la_cara(normal: DVec3) -> [DVec3; 2] {
    let mut ejes = [DVec3::X, DVec3::Y, DVec3::Z]
        .into_iter()
        .filter(|e| e.dot(normal).abs() < 0.5);
    let a = ejes.next().unwrap_or(DVec3::X);
    let b = ejes.next().unwrap_or(DVec3::Y);
    [a, b]
}

/// Dónde proponer un tirador en `pieza` (centro, normal y dirección en los ejes de la
/// pieza). `afuera` es hacia dónde mira el frente en el modelo (horizontal). En un cajón
/// (`libre` = `None`) va horizontal, al centro de la cara de afuera; en una puerta, `libre`
/// es la dirección horizontal (en el modelo) que va de las bisagras al canto libre, y el
/// tirador va vertical, a media altura y a [`DISTANCIA_CANTO_PUERTA`] de ese canto.
pub fn ubicar(pieza: &Pieza, afuera: DVec3, libre: Option<DVec3>) -> (DVec3, DVec3, DVec3) {
    let r = pieza.transformacion.rotacion;
    let normal = [
        DVec3::X,
        DVec3::NEG_X,
        DVec3::Y,
        DVec3::NEG_Y,
        DVec3::Z,
        DVec3::NEG_Z,
    ]
    .into_iter()
    .max_by(|a, b| (r * *a).dot(afuera).total_cmp(&(r * *b).dot(afuera)))
    .unwrap_or(DVec3::NEG_Z);
    let h = pieza.medidas.como_vector() * 0.5;
    let mut centro = h + normal * h;
    let [a, b] = ejes_de_la_cara(normal);
    let vertical = |e: DVec3| (r * e).z.abs();
    let (horizontal, alto) = if vertical(a) <= vertical(b) {
        (a, b)
    } else {
        (b, a)
    };
    let direccion = match libre {
        None => horizontal,
        Some(libre) => {
            let s = if (r * horizontal).dot(libre) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            let mitad = h.dot(horizontal);
            if mitad > DISTANCIA_CANTO_PUERTA {
                centro += horizontal * s * (mitad - DISTANCIA_CANTO_PUERTA);
            }
            alto
        }
    };
    (centro, normal, direccion)
}

impl Tirador {
    /// Un tirador nuevo con las medidas de `modelo`, en el lugar propuesto por [`ubicar`].
    /// `None` si al modelo le faltan medidas.
    pub fn nuevo(
        id: IdTirador,
        pieza: &Pieza,
        modelo: &ModeloTirador,
        afuera: DVec3,
        libre: Option<DVec3>,
    ) -> Option<Self> {
        let [entre_agujeros, largo, sobresale, diametro] = modelo.medidas()?;
        let (centro, normal, direccion) = ubicar(pieza, afuera, libre);
        Some(Self {
            id,
            pieza: pieza.id,
            modelo: modelo.id.clone(),
            tipo: modelo.tipo,
            entre_agujeros,
            largo,
            sobresale,
            diametro,
            centro,
            normal,
            direccion,
        })
    }

    /// Los dos ejes de la pieza sobre la cara donde va (para moverlo sobre ella).
    pub fn ejes_de_la_cara(&self) -> [DVec3; 2] {
        ejes_de_la_cara(self.normal)
    }

    /// Girado 90° sobre la cara.
    pub fn girado(&self) -> Self {
        let mut t = self.clone();
        t.direccion = self
            .normal
            .cross(self.direccion)
            .normalize_or(self.direccion);
        t
    }

    /// Pasado a la cara opuesta de la pieza (mismo lugar visto de enfrente).
    pub fn en_la_otra_cara(&self, pieza: &Pieza) -> Self {
        let mut t = self.clone();
        let m = pieza.medidas.como_vector();
        let k = self.normal.abs();
        // La coordenada sobre la normal pasa de 0 a la medida o al revés.
        let actual = self.centro.dot(k);
        t.centro = self.centro + k * (m.dot(k) - 2.0 * actual);
        t.normal = -self.normal;
        t
    }

    /// Medidas positivas y finitas (el entre agujeros puede ser 0), y ejes unitarios y
    /// perpendiculares.
    pub fn es_valido(&self) -> bool {
        let medidas = [self.largo, self.sobresale, self.diametro]
            .iter()
            .all(|m| m.is_finite() && *m > 0.0)
            && self.entre_agujeros.is_finite()
            && self.entre_agujeros >= 0.0
            && self.entre_agujeros <= self.largo + 1e-9;
        let unitario = |v: DVec3| v.is_finite() && (v.length() - 1.0).abs() < 1e-6;
        medidas
            && self.centro.is_finite()
            && unitario(self.normal)
            && unitario(self.direccion)
            && self.normal.dot(self.direccion).abs() < 1e-6
    }

    /// La caja que ocupa, en el modelo: centro, tres semiejes (a lo largo, a lo ancho y
    /// hacia afuera). Para los choques y para dibujarlo simple.
    pub fn caja(&self, pieza: &Pieza) -> (DVec3, [DVec3; 3]) {
        let r = pieza.transformacion.rotacion;
        let n = r * self.normal;
        let d = r * self.direccion;
        let w = n.cross(d);
        let centro = pieza.transformacion.aplicar(self.centro) + n * (self.sobresale * 0.5);
        (
            centro,
            [
                d * (self.largo * 0.5),
                w * (self.diametro * 0.5),
                n * (self.sobresale * 0.5),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::IdMaterial;

    fn tirador() -> Tirador {
        Tirador {
            id: IdTirador(1),
            pieza: IdPieza(1),
            modelo: "barra_128".into(),
            tipo: TipoTirador::Barra,
            entre_agujeros: 128.0,
            largo: 148.0,
            sobresale: 35.0,
            diametro: 12.0,
            centro: DVec3::new(300.0, 100.0, 0.0),
            normal: DVec3::NEG_Z,
            direccion: DVec3::X,
        }
    }

    fn frente() -> Pieza {
        // Frente de 600 × 200 × 18 parado en el plano XZ, mirando a −Y.
        Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(0.0, -18.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 18.0, 200.0],
            IdMaterial::from("x"),
        )
        .unwrap_or_else(|| panic!("pieza"))
    }

    #[test]
    fn en_un_cajon_va_horizontal_al_centro_del_frente() {
        let p = frente();
        let (c, n, d) = ubicar(&p, DVec3::NEG_Y, None);
        let r = p.transformacion.rotacion;
        // Centro de la cara de afuera: (300, −18, 100) en el modelo.
        let c = p.transformacion.aplicar(c);
        assert!(c.distance(DVec3::new(300.0, -18.0, 100.0)) < 1e-9, "{c}");
        assert!((r * n).distance(DVec3::NEG_Y) < 1e-9);
        assert!((r * d).z.abs() < 1e-9, "horizontal");
    }

    #[test]
    fn en_una_puerta_va_vertical_cerca_del_canto_libre() {
        // Puerta de 400 de ancho × 700 de alto, con las bisagras a la izquierda (x = 0):
        // el canto libre está en x = 400, así que el tirador va en x = 400 − 50 = 350.
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(0.0, -18.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [400.0, 18.0, 700.0],
            IdMaterial::from("x"),
        )
        .unwrap_or_else(|| panic!("pieza"));
        let (c, _, d) = ubicar(&p, DVec3::NEG_Y, Some(DVec3::X));
        let c = p.transformacion.aplicar(c);
        assert!(c.distance(DVec3::new(350.0, -18.0, 350.0)) < 1e-9, "{c}");
        assert!((p.transformacion.rotacion * d).z.abs() > 0.999, "vertical");
        // Con las bisagras a la derecha, a 50 del canto izquierdo.
        let (c, _, _) = ubicar(&p, DVec3::NEG_Y, Some(DVec3::NEG_X));
        assert!((p.transformacion.aplicar(c).x - 50.0).abs() < 1e-9);
    }

    #[test]
    fn girar_y_cambiar_de_cara() {
        let p = frente();
        let (centro, normal, direccion) = ubicar(&p, DVec3::NEG_Y, None);
        let t = Tirador {
            centro,
            normal,
            direccion,
            ..tirador()
        };
        let g = t.girado();
        assert!(g.es_valido() && g.direccion.dot(t.direccion).abs() < 1e-9);
        let o = t.en_la_otra_cara(&p);
        assert!(o.es_valido());
        let r = p.transformacion.rotacion;
        assert!((r * o.normal).distance(DVec3::Y) < 1e-9);
        let c = p.transformacion.aplicar(o.centro);
        assert!(c.distance(DVec3::new(300.0, 0.0, 100.0)) < 1e-9, "{c}");
    }

    #[test]
    fn validez() {
        assert!(tirador().es_valido());
        let mut t = tirador();
        t.entre_agujeros = 200.0;
        assert!(
            !t.es_valido(),
            "los agujeros no pueden quedar fuera de la barra"
        );
        let mut t = tirador();
        t.direccion = DVec3::Z;
        assert!(!t.es_valido(), "la barra tiene que ir sobre la cara");
    }

    #[test]
    fn la_caja_sale_de_la_cara_hacia_afuera() {
        // Frente de 600 × 200 × 18 parado en el plano XZ (su cara de abajo mira a −Y).
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(0.0, -18.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 18.0, 200.0],
            IdMaterial::from("x"),
        )
        .unwrap_or_else(|| panic!("pieza"));
        // En los ejes de la pieza: X = 600 (a lo largo), Y = 200, Z = 18. Buscamos la cara
        // que mira a −Y en el modelo.
        let r = p.transformacion.rotacion;
        let normal = [DVec3::Z, DVec3::NEG_Z]
            .into_iter()
            .find(|n| (r * *n).dot(DVec3::NEG_Y) > 0.9)
            .unwrap_or_else(|| panic!("cara"));
        let mut t = tirador();
        t.normal = normal;
        t.centro = if normal == DVec3::Z {
            DVec3::new(300.0, 100.0, 18.0)
        } else {
            DVec3::new(300.0, 100.0, 0.0)
        };
        let (c, [a, _, n]) = t.caja(&p);
        assert!(
            c.distance(DVec3::new(300.0, -18.0 - 17.5, 100.0)) < 1e-9,
            "{c}"
        );
        assert!((a.length() - 74.0).abs() < 1e-9);
        assert!(n.normalize().distance(DVec3::NEG_Y) < 1e-9);
    }
}
