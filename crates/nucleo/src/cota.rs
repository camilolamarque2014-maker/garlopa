//! Cotas y guías: anotaciones del modelo que no son piezas.
//!
//! - Una [`Cota`] es una cota lineal alineada entre dos puntos, corrida un vector
//!   `desplazamiento` del segmento medido. Cada punta puede estar anclada a una pieza (en
//!   los ejes de la pieza): así la cota sigue a la pieza cuando se mueve o se rota.
//! - Una [`Guia`] es una recta infinita que deja la Cinta métrica, para ubicar cosas. Los
//!   snaps la toman en cuenta.

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::pieza::IdPieza;
use crate::proyecto::Proyecto;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdCota(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdGuia(pub u64);

/// Una punta de una cota.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ancla {
    /// Un punto fijo del modelo.
    Libre(DVec3),
    /// Un punto de una pieza, en los ejes de la pieza.
    EnPieza { pieza: IdPieza, local: DVec3 },
}

impl Ancla {
    /// Dónde está ahora, en el modelo. `None` si la pieza ya no existe.
    pub fn punto(&self, proyecto: &Proyecto) -> Option<DVec3> {
        match *self {
            Ancla::Libre(p) => Some(p),
            Ancla::EnPieza { pieza, local } => proyecto
                .pieza(pieza)
                .map(|p| p.transformacion.aplicar(local)),
        }
    }

    pub fn pieza(&self) -> Option<IdPieza> {
        match self {
            Ancla::Libre(_) => None,
            Ancla::EnPieza { pieza, .. } => Some(*pieza),
        }
    }

    fn es_finita(&self) -> bool {
        match self {
            Ancla::Libre(p) | Ancla::EnPieza { local: p, .. } => p.is_finite(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cota {
    pub id: IdCota,
    pub a: Ancla,
    pub b: Ancla,
    /// Cuánto se corre la línea de cota del segmento medido (en el modelo, perpendicular
    /// al segmento).
    pub desplazamiento: DVec3,
}

/// Dónde se dibuja una cota: las puntas medidas, las de la línea de cota y la medida.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometriaCota {
    pub a: DVec3,
    pub b: DVec3,
    /// La línea de cota: `a` y `b` corridos el desplazamiento.
    pub linea: (DVec3, DVec3),
    /// La medida, en mm.
    pub medida: f64,
}

impl Cota {
    /// Dónde está ahora. `None` si alguna de sus piezas ya no existe.
    pub fn geometria(&self, proyecto: &Proyecto) -> Option<GeometriaCota> {
        let a = self.a.punto(proyecto)?;
        let b = self.b.punto(proyecto)?;
        Some(geometria(a, b, self.desplazamiento))
    }

    /// Las piezas a las que está anclada.
    pub fn piezas(&self) -> impl Iterator<Item = IdPieza> {
        self.a.pieza().into_iter().chain(self.b.pieza())
    }

    pub fn es_valida(&self) -> bool {
        self.a.es_finita() && self.b.es_finita() && self.desplazamiento.is_finite()
    }
}

/// La geometría de una cota entre `a` y `b` corrida `desplazamiento` (también para la
/// vista previa de la herramienta, antes de que la cota exista).
pub fn geometria(a: DVec3, b: DVec3, desplazamiento: DVec3) -> GeometriaCota {
    GeometriaCota {
        a,
        b,
        linea: (a + desplazamiento, b + desplazamiento),
        medida: a.distance(b),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guia {
    pub id: IdGuia,
    /// Un punto por donde pasa.
    pub punto: DVec3,
    /// Su dirección (de largo 1).
    pub direccion: DVec3,
}

impl Guia {
    /// Una guía por `punto` con la dirección dada (se normaliza). `None` si la dirección es
    /// nula o algo no es finito.
    pub fn nueva(id: IdGuia, punto: DVec3, direccion: DVec3) -> Option<Guia> {
        let direccion = direccion.try_normalize()?;
        punto.is_finite().then_some(Guia {
            id,
            punto,
            direccion,
        })
    }

    pub fn es_valida(&self) -> bool {
        self.punto.is_finite()
            && self.direccion.is_finite()
            && (self.direccion.length() - 1.0).abs() < 1e-6
    }

    /// Distancia de un punto a la guía.
    pub fn distancia(&self, p: DVec3) -> f64 {
        let v = p - self.punto;
        (v - self.direccion * v.dot(self.direccion)).length()
    }
}

/// La parte de `v` perpendicular a la dirección `d` (de largo 1).
pub fn perpendicular(v: DVec3, d: DVec3) -> DVec3 {
    v - d * v.dot(d)
}

#[cfg(test)]
mod tests {
    use glam::DQuat;

    use super::*;
    use crate::material::IdMaterial;
    use crate::pieza::Pieza;

    #[test]
    fn la_cota_anclada_sigue_a_la_pieza() {
        // Una tabla de 600 × 400 × 18 en el origen; la cota mide su largo, de la esquina
        // (0, 0, 0) a la (600, 0, 0), corrida 50 mm hacia -Y.
        let mut pr = Proyecto::nuevo();
        let id = pr.reservar_id();
        let p = Pieza::desde_caja(
            id,
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        pr.piezas.insert(id, p);
        let cota = Cota {
            id: IdCota(1),
            a: Ancla::EnPieza {
                pieza: id,
                local: DVec3::ZERO,
            },
            b: Ancla::EnPieza {
                pieza: id,
                local: DVec3::new(600.0, 0.0, 0.0),
            },
            desplazamiento: DVec3::new(0.0, -50.0, 0.0),
        };
        let g = cota.geometria(&pr).unwrap_or_else(|| panic!("existe"));
        assert_eq!(g.medida, 600.0);
        assert_eq!(g.linea.0, DVec3::new(0.0, -50.0, 0.0));

        // La tabla se corre 100 en X y gira 90° alrededor de Z: la punta b, que estaba en
        // (600, 0, 0) de la pieza, queda en (100, 600, 0). La medida no cambia.
        if let Some(p) = pr.piezas.get_mut(&id) {
            p.transformacion.posicion = DVec3::new(100.0, 0.0, 0.0);
            p.transformacion.rotacion = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2);
        }
        let g = cota.geometria(&pr).unwrap_or_else(|| panic!("existe"));
        assert!((g.b - DVec3::new(100.0, 600.0, 0.0)).length() < 1e-9);
        assert!((g.medida - 600.0).abs() < 1e-9);

        // Sin la pieza, no hay dónde dibujarla.
        pr.piezas.clear();
        assert_eq!(cota.geometria(&pr), None);
    }

    #[test]
    fn distancia_a_una_guia() {
        // Guía horizontal a 340 mm del piso, a lo largo de X: un punto en el piso está a 340.
        let g = Guia::nueva(
            IdGuia(1),
            DVec3::new(0.0, 0.0, 340.0),
            DVec3::new(2.0, 0.0, 0.0),
        )
        .unwrap_or_else(|| panic!("dirección válida"));
        assert_eq!(g.direccion, DVec3::X);
        assert!((g.distancia(DVec3::new(500.0, 0.0, 0.0)) - 340.0).abs() < 1e-12);
        assert!(Guia::nueva(IdGuia(2), DVec3::ZERO, DVec3::ZERO).is_none());
    }
}
