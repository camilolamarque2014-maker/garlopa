//! La simulación en el visor 3D (especificación 6): las piezas cargadas, partidas en tramos
//! a lo largo de la luz, bajadas por la flecha (exagerada) y pintadas con el mapa de
//! colores de la tensión.
//!
//! La deformación se dibuja sobre la caja de la pieza (sin los agujeros): alcanza para ver
//! la forma, y son unos pocos cientos de triángulos por pieza. Las piezas originales no se
//! dibujan mientras tanto.

use std::collections::BTreeSet;

use glam::{DVec3, Vec3};
use nucleo::{IdPieza, Pieza};
use render::Escena;
use simulacion::flexion::{Calculo, ResultadoPieza, SEGURIDAD_AMARILLA, SEGURIDAD_VERDE};

use crate::escena_modelo::srgb;
use crate::paneles::simulacion::color_semaforo;
use crate::tema::Paleta;

/// La flecha más grande se dibuja como esta parte de su luz (exageración automática).
const FLECHA_A_LA_VISTA: f64 = 0.05;
pub const EXAGERACION_MINIMA: f64 = 1.0;
pub const EXAGERACION_MAXIMA: f64 = 100.0;

/// Colores del mapa de tensión (σ / MOR): azul sin tensión, verde, amarillo en el factor
/// de seguridad 3 y rojo desde el factor 2 (los límites del semáforo, 6.1).
const AZUL: [u8; 3] = [60, 110, 220];
const VERDE: [u8; 3] = [70, 180, 90];
const AMARILLO: [u8; 3] = [235, 200, 60];
const ROJO: [u8; 3] = [220, 60, 50];

/// Las paradas del mapa: (σ / MOR, color).
pub fn paradas() -> [(f64, [u8; 3]); 4] {
    [
        (0.0, AZUL),
        (0.5 / SEGURIDAD_VERDE, VERDE),
        (1.0 / SEGURIDAD_VERDE, AMARILLO),
        (1.0 / SEGURIDAD_AMARILLA, ROJO),
    ]
}

/// El color del mapa para una tensión relativa (σ / MOR).
pub fn color_tension(r: f64) -> [u8; 3] {
    let p = paradas();
    if r.is_nan() || r <= p[0].0 {
        return p[0].1;
    }
    for w in p.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if r <= b {
            let t = ((r - a) / (b - a)).clamp(0.0, 1.0);
            let mezcla = |i: usize| {
                (f64::from(ca[i]) + (f64::from(cb[i]) - f64::from(ca[i])) * t).round() as u8
            };
            return [mezcla(0), mezcla(1), mezcla(2)];
        }
    }
    p[p.len() - 1].1
}

/// La exageración que deja la flecha más grande en el 5 % de su luz (entre ×1 y ×100).
pub fn exageracion_automatica(resultados: &[ResultadoPieza]) -> f64 {
    resultados
        .iter()
        .filter_map(|r| r.resultado.as_ref().ok())
        .filter(|c| c.flecha > 1e-9)
        .map(|c| FLECHA_A_LA_VISTA * c.luz / c.flecha)
        .fold(f64::INFINITY, f64::min)
        .clamp(EXAGERACION_MINIMA, EXAGERACION_MAXIMA)
}

/// Lo que el visor dibuja en lugar de las piezas cargadas.
pub struct EscenaSimulacion {
    /// Cambia cuando cambia lo que hay que dibujar.
    pub clave: (u64, u64),
    pub ocultas: BTreeSet<IdPieza>,
    pub escena: Escena,
}

pub fn armar(
    piezas: &[(&Pieza, &Calculo)],
    exageracion: f64,
    paleta: &Paleta,
    seleccion: &BTreeSet<IdPieza>,
    clave: (u64, u64),
) -> EscenaSimulacion {
    let mut escena = Escena::default();
    let mut ocultas = BTreeSet::new();
    for (p, c) in piezas {
        let arista = crate::escena_modelo::color(if seleccion.contains(&p.id) {
            paleta.seleccion_visor
        } else {
            paleta.aristas
        });
        agregar(&mut escena, p, c, exageracion, paleta, arista);
        ocultas.insert(p.id);
    }
    EscenaSimulacion {
        clave,
        ocultas,
        escena,
    }
}

fn agregar(
    e: &mut Escena,
    p: &Pieza,
    c: &Calculo,
    exageracion: f64,
    paleta: &Paleta,
    arista: render::escena::Color,
) {
    let curva = &c.curva;
    let n = curva.xs.len();
    if n < 2 || curva.flecha.len() != n {
        return;
    }
    let m = p.medidas.como_vector();
    let k = if curva.eje == DVec3::X { 0 } else { 1 };
    let o = 1 - k;
    let tr = &p.transformacion;
    // Un punto de la pieza deformada: `x` a lo largo de la luz, `y` a lo ancho, `z` en el
    // espesor (en los ejes de la pieza); baja (en el modelo) la flecha en `x`.
    let punto = |i: usize, y: f64, z: f64| -> Vec3 {
        let mut local = DVec3::ZERO;
        local[k] = curva.xs[i];
        local[o] = y;
        local[2] = z;
        (tr.aplicar(local) - DVec3::Z * curva.flecha[i] * exageracion).as_vec3()
    };
    let color_tramo = |i: usize| {
        let rgb = if curva.tension.len() == n {
            color_tension((curva.tension[i] + curva.tension[i + 1]) * 0.5)
        } else {
            let c32 = color_semaforo(c.semaforo, paleta);
            [c32.r(), c32.g(), c32.b()]
        };
        srgb(rgb)
    };
    let (ancho, espesor) = (m[o], m.z);
    for i in 0..n - 1 {
        let color = color_tramo(i);
        // El centro del tramo, para que cada cara mire hacia afuera.
        let centro =
            (punto(i, ancho * 0.5, espesor * 0.5) + punto(i + 1, ancho * 0.5, espesor * 0.5)) * 0.5;
        let mut caras = vec![
            // Arriba y abajo.
            [
                punto(i, 0.0, espesor),
                punto(i + 1, 0.0, espesor),
                punto(i + 1, ancho, espesor),
                punto(i, ancho, espesor),
            ],
            [
                punto(i, 0.0, 0.0),
                punto(i + 1, 0.0, 0.0),
                punto(i + 1, ancho, 0.0),
                punto(i, ancho, 0.0),
            ],
            // Los dos cantos a lo largo de la luz.
            [
                punto(i, 0.0, 0.0),
                punto(i + 1, 0.0, 0.0),
                punto(i + 1, 0.0, espesor),
                punto(i, 0.0, espesor),
            ],
            [
                punto(i, ancho, 0.0),
                punto(i + 1, ancho, 0.0),
                punto(i + 1, ancho, espesor),
                punto(i, ancho, espesor),
            ],
        ];
        // Las puntas.
        for j in [0, n - 1] {
            if j == i || j == i + 1 {
                caras.push([
                    punto(j, 0.0, 0.0),
                    punto(j, ancho, 0.0),
                    punto(j, ancho, espesor),
                    punto(j, 0.0, espesor),
                ]);
            }
        }
        for q in caras {
            cuadrilatero(e, q, centro, color);
        }
        // Las aristas largas.
        for (y, z) in [(0.0, 0.0), (ancho, 0.0), (0.0, espesor), (ancho, espesor)] {
            e.agregar_linea(punto(i, y, z), punto(i + 1, y, z), arista);
        }
    }
    for j in [0, n - 1] {
        let esquinas = [
            punto(j, 0.0, 0.0),
            punto(j, ancho, 0.0),
            punto(j, ancho, espesor),
            punto(j, 0.0, espesor),
        ];
        for a in 0..4 {
            e.agregar_linea(esquinas[a], esquinas[(a + 1) % 4], arista);
        }
    }
}

/// Un cuadrilátero que mira hacia afuera (lejos de `centro`).
fn cuadrilatero(e: &mut Escena, mut q: [Vec3; 4], centro: Vec3, color: render::escena::Color) {
    let medio = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    if (q[1] - q[0]).cross(q[2] - q[0]).dot(medio - centro) < 0.0 {
        q.reverse();
    }
    e.agregar_triangulo([q[0], q[1], q[2]], color);
    e.agregar_triangulo([q[0], q[2], q[3]], color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_mapa_va_de_azul_a_rojo_con_los_limites_del_semaforo() {
        assert_eq!(color_tension(0.0), AZUL);
        assert_eq!(color_tension(1.0 / 3.0), AMARILLO);
        assert_eq!(color_tension(0.5), ROJO);
        assert_eq!(color_tension(2.0), ROJO);
        assert_eq!(color_tension(f64::NAN), AZUL);
    }
}
