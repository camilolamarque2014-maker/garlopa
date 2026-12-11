//! Exportación de Garlopa: PDF, DXF, STL, OBJ, CSV y el formato de proyecto `.garlopa`.
//!
//! Se completa en las Fases 1 (formato de proyecto) y 3 (planos y despiece).

pub mod archivo;
pub mod blender;
pub mod cortes;
pub mod csv;
pub mod dxf;
pub mod entrega;
pub mod historial;
pub mod importar;
pub mod informe;
pub mod instrucciones;
pub mod lamina;
mod lamina_pieza;
pub mod mallas;
pub mod pdf;
pub mod planos;
