//! Cargas y anclajes: lo que la simulación necesita además de las piezas (especificación
//! 6.1 y 6.2).
//!
//! - Una [`Carga`] es un peso sobre una pieza: repartido en toda su cara de arriba o en
//!   un punto (en los ejes de la pieza, así sigue a la pieza cuando se mueve).
//! - Un [`Anclaje`] sujeta el mueble a la pared (antivuelco), en un punto de una pieza.

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::pieza::IdPieza;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdCarga(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdAnclaje(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum TipoCarga {
    /// `kg` repartidos parejo en toda la pieza.
    Distribuida { kg: f64 },
    /// `kg` en un punto de la pieza (en los ejes de la pieza).
    Puntual { kg: f64, local: DVec3 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carga {
    pub id: IdCarga,
    pub pieza: IdPieza,
    pub tipo: TipoCarga,
    /// Queda puesta mucho tiempo (libros en un estante): suma la fluencia.
    #[serde(default)]
    pub sostenida: bool,
    /// Qué es («Libros», «Persona sentada»), para mostrarla.
    #[serde(default)]
    pub nombre: String,
}

impl Carga {
    pub fn kg(&self) -> f64 {
        match self.tipo {
            TipoCarga::Distribuida { kg } | TipoCarga::Puntual { kg, .. } => kg,
        }
    }

    /// Un peso positivo y finito, y un punto finito.
    pub fn es_valida(&self) -> bool {
        let kg = self.kg();
        let punto = match self.tipo {
            TipoCarga::Distribuida { .. } => true,
            TipoCarga::Puntual { local, .. } => local.is_finite(),
        };
        kg.is_finite() && kg > 0.0 && punto
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Anclaje {
    pub id: IdAnclaje,
    pub pieza: IdPieza,
    /// Dónde va, en los ejes de la pieza.
    pub local: DVec3,
}

impl Anclaje {
    pub fn es_valido(&self) -> bool {
        self.local.is_finite()
    }
}
