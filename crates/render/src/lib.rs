//! Renderer 3D de Garlopa sobre wgpu: modo técnico (liviano) y, más adelante, modo realista.

pub mod camara;
pub mod escena;
pub mod renderer;

pub use camara::{Camara, Proyeccion, Vista};
pub use escena::{ColoresPieza, Escena, EstiloVisor, Figura, Veta};
pub use renderer::{Calidad, ModoVisor, RendererVisor, Seccion};
