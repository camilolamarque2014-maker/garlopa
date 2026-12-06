//! Las cargas de la simulación, dibujadas encima del visor con el pintor de egui: flechas
//! hacia abajo sobre la cara de arriba de la pieza y el peso al lado.
//!
//! El largo de las flechas va en puntos de la pantalla (no en mm), así se leen igual de
//! cerca y de lejos.

use egui::{Align2, Color32, FontId, Painter, Pos2, Stroke, Vec2};
use glam::DVec3;
use nucleo::Pieza;
use nucleo::carga::{Carga, TipoCarga};

use crate::cadenas as t;
use crate::herramientas::Proyector;
use crate::tema::Paleta;

/// Largo de cada flecha (puntos).
const LARGO: f32 = 34.0;
/// Punta de la flecha (puntos).
const PUNTA: f32 = 7.0;
const MEDIO_ANCHO_PUNTA: f32 = 3.5;
/// Separación aproximada entre flechas de una carga repartida (mm del modelo).
const PASO_MM: f64 = 150.0;
const MAXIMO_POR_LADO: usize = 6;

pub fn dibujar(
    painter: &Painter,
    paleta: &Paleta,
    proyector: &Proyector,
    cargas: &[(&Carga, &Pieza)],
) {
    for (c, p) in cargas {
        dibujar_carga(painter, paleta.carga, proyector, c, p);
    }
}

fn dibujar_carga(painter: &Painter, color: Color32, proyector: &Proyector, c: &Carga, p: &Pieza) {
    let tr = &p.transformacion;
    let m = p.medidas.como_vector();
    // La cara de arriba: la de z = espesor si la pieza no está dada vuelta.
    let z = if (tr.rotacion * DVec3::Z).z >= 0.0 {
        m.z
    } else {
        0.0
    };
    let puntas: Vec<DVec3> = match c.tipo {
        TipoCarga::Puntual { local, .. } => vec![tr.aplicar(DVec3::new(local.x, local.y, z))],
        TipoCarga::Distribuida { .. } => {
            let cuantas = |l: f64| ((l / PASO_MM).round() as usize).clamp(1, MAXIMO_POR_LADO);
            let (nx, ny) = (cuantas(m.x), cuantas(m.y));
            let mut v = Vec::with_capacity(nx * ny);
            for i in 0..nx {
                for j in 0..ny {
                    let x = m.x * (i as f64 + 0.5) / nx as f64;
                    let y = m.y * (j as f64 + 0.5) / ny as f64;
                    v.push(tr.aplicar(DVec3::new(x, y, z)));
                }
            }
            v
        }
    };
    let trazo = Stroke::new(if puntas.len() == 1 { 2.2 } else { 1.5 }, color);
    let mut colas = Vec::with_capacity(puntas.len());
    for punta in puntas {
        let (Some(a), Some(arriba)) = (
            proyector.a_pantalla(punta),
            proyector.a_pantalla(punta + DVec3::Z * 100.0),
        ) else {
            continue;
        };
        // Hacia arriba en la pantalla; si se mira desde arriba, un poco inclinada.
        let d = (arriba - a).normalized();
        let d = if d.length() < 0.5 || d.y > -0.2 {
            Vec2::new(0.35, -0.94).normalized()
        } else {
            d
        };
        let cola = a + d * LARGO;
        flecha(painter, cola, a, trazo);
        colas.push(cola);
    }
    if colas.is_empty() {
        return;
    }
    let arriba = colas
        .iter()
        .copied()
        .fold(colas[0], |m, p| if p.y < m.y { p } else { m });
    painter.text(
        arriba + Vec2::new(4.0, -4.0),
        Align2::LEFT_BOTTOM,
        t::carga_en_visor(c.kg()),
        FontId::proportional(13.0),
        color,
    );
}

fn flecha(painter: &Painter, desde: Pos2, hasta: Pos2, trazo: Stroke) {
    let d = (hasta - desde).normalized();
    let n = Vec2::new(-d.y, d.x);
    let base = hasta - d * PUNTA;
    painter.line_segment([desde, base], trazo);
    painter.add(egui::Shape::convex_polygon(
        vec![
            hasta,
            base + n * MEDIO_ANCHO_PUNTA,
            base - n * MEDIO_ANCHO_PUNTA,
        ],
        trazo.color,
        Stroke::NONE,
    ));
}
