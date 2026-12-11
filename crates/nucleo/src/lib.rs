//! Modelo de datos de Garlopa: proyecto, piezas, materiales, unidades y comandos
//! (deshacer/rehacer).
//!
//! Lógica pura, sin dependencias gráficas. Unidades internas: milímetros (`f64`), ángulos
//! en radianes. Todo cambio al proyecto pasa por un [`Comando`].

pub mod biblioteca;
pub mod carga;
pub mod comando;
pub mod comercial;
pub mod compras;
pub mod cota;
pub mod datos_simulacion;
pub mod despiece;
pub mod dibujo;
pub mod grupo;
pub mod habitacion;
pub mod herrajes;
pub mod historial;
pub mod instrucciones;
pub mod insumos;
pub mod material;
pub mod medida;
pub mod optimizador;
pub mod pieza;
pub mod plantillas;
pub mod proyecto;
pub mod referencia;
pub mod taller;
pub mod tirador;
pub mod union;

pub use carga::{Anclaje, Carga, IdAnclaje, IdCarga, TipoCarga};
pub use comando::{Comando, ErrorModelo};
pub use cota::{Ancla, Cota, Guia, IdCota, IdGuia};
pub use grupo::{Grupo, IdComponente, IdGrupo};
pub use habitacion::Habitacion;
pub use historial::Historial;
pub use material::{Catalogo, IdMaterial, Material};
pub use pieza::{IdEtiqueta, IdPieza, Medidas, Movimiento, Pieza, Transformacion};
pub use proyecto::{Etiqueta, Proyecto};
pub use tirador::{IdTirador, TipoTirador, Tirador};
pub use union::{IdUnion, Union};
