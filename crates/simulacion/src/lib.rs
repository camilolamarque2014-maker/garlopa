//! Simulación de Garlopa: flexión, vuelco, resistencia de uniones, cinemática y
//! colisiones. Corre en un hilo aparte y sus resultados son orientativos.
//!
//! Lógica pura, sin dependencias gráficas. Cada cálculo tiene al menos un test con un caso
//! resuelto a mano y comentado.

pub mod animacion;
pub mod choques;
pub mod cinematica;
pub mod flexion;
pub mod uniones;
pub mod viga;
pub mod vuelco;
