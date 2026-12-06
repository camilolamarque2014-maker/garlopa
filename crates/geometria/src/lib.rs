//! Geometría de Garlopa: mallas de piezas, CSG de ensambles (con caché por pieza),
//! aristas para dibujar, picking y snaps.
//!
//! El motor de CSG es Manifold (crate `manifold3d`); ver docs/DECISIONES.md.

pub mod aristas;
pub mod cache;
pub mod caras;
pub mod contacto;
pub mod csg;
pub mod herrajes;
pub mod malla;
pub mod mecanizados;
pub mod picking;
pub mod pieza;
pub mod snaps;
pub mod uniones;
pub mod validaciones;
pub mod vistas;

pub use malla::Malla;
