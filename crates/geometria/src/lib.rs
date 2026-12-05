//! Geometría de Garlopa: mallas de piezas, CSG de ensambles (con caché por pieza),
//! aristas para dibujar, picking y snaps.
//!
//! El motor de CSG es Manifold (crate `manifold3d`); ver docs/DECISIONES.md.

pub mod csg;
pub mod malla;

pub use malla::Malla;
