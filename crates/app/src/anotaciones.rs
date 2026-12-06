//! Dibujo de las cotas y las guías encima del visor (con el pintor de egui, así el texto
//! queda siempre mirando a la pantalla), y elegirlas con el mouse.

use egui::{Align2, Color32, FontId, Painter, Pos2, Stroke, Vec2, vec2};
use glam::DVec3;
use nucleo::cota::GeometriaCota;

use crate::documento::{Anotacion, Documento};
use crate::herramientas::{Proyector, mm};
use crate::tema::Paleta;

/// Largo con que se dibuja una guía para cada lado de su punto (mm): "infinita" para
/// cualquier mueble.
const LARGO_GUIA: f64 = 1.0e6;
/// Distancia en la pantalla (puntos) para elegir una cota o una guía con el mouse.
const TOLERANCIA: f32 = 6.0;
/// Flechas de la cota, en puntos de la pantalla.
const LARGO_FLECHA: f32 = 10.0;
const MEDIO_ANCHO_FLECHA: f32 = 3.5;
/// Cuánto pasan las líneas auxiliares de la línea de cota.
const PASO_AUXILIAR: f32 = 4.0;

/// Dibuja todas las cotas y guías del proyecto.
pub fn dibujar(painter: &Painter, paleta: &Paleta, proyector: &Proyector, doc: &Documento) {
    let elegida = doc.anotacion();
    for g in doc.proyecto.guias.values() {
        let color = if elegida == Some(Anotacion::Guia(g.id)) {
            paleta.seleccion_visor
        } else {
            paleta.guia
        };
        dibujar_guia(painter, proyector, g.punto, g.direccion, color);
    }
    for c in doc.proyecto.cotas.values() {
        let Some(geo) = c.geometria(&doc.proyecto) else {
            continue;
        };
        let elegida = elegida == Some(Anotacion::Cota(c.id));
        dibujar_cota(painter, paleta, proyector, &geo, elegida);
    }
}

/// Una guía: recta punteada que cruza el visor.
pub fn dibujar_guia(
    painter: &Painter,
    proyector: &Proyector,
    punto: DVec3,
    direccion: DVec3,
    color: Color32,
) {
    if let Some((a, b)) = proyector.tramo(
        punto - direccion * LARGO_GUIA,
        punto + direccion * LARGO_GUIA,
    ) {
        painter.extend(egui::Shape::dashed_line(
            &[a, b],
            Stroke::new(1.2, color),
            6.0,
            4.0,
        ));
    }
}

/// Una cota: líneas auxiliares, línea de cota con flechas y la medida en el medio.
pub fn dibujar_cota(
    painter: &Painter,
    paleta: &Paleta,
    proyector: &Proyector,
    g: &GeometriaCota,
    elegida: bool,
) {
    let (color, ancho) = if elegida {
        (paleta.seleccion_visor, 2.0)
    } else {
        (paleta.cota, 1.2)
    };
    let trazo = Stroke::new(ancho, color);
    let Some((l0, l1)) = proyector.tramo(g.linea.0, g.linea.1) else {
        return;
    };
    // Líneas auxiliares: de cada punta medida hasta un poco más allá de la línea de cota.
    for (punta, extremo) in [(g.a, g.linea.0), (g.b, g.linea.1)] {
        if punta.distance(extremo) < 1e-9 {
            continue;
        }
        if let Some((p, q)) = proyector.tramo(punta, extremo) {
            let d = (q - p).normalized();
            painter.line_segment(
                [p + d * 2.0, q + d * PASO_AUXILIAR],
                Stroke::new(1.0, color),
            );
        }
    }
    painter.line_segment([l0, l1], trazo);
    let largo = (l1 - l0).length();
    if largo > 1e-3 {
        let d = (l1 - l0) / largo;
        // Con la cota muy corta en la pantalla, las flechas van por fuera.
        let afuera = largo < 2.5 * LARGO_FLECHA;
        flecha(painter, l0, if afuera { d } else { -d }, color);
        flecha(painter, l1, if afuera { -d } else { d }, color);
    }
    let medio = l0 + (l1 - l0) * 0.5;
    rotulo_medida(painter, paleta, medio, &mm(g.medida), color);
}

/// Flecha con la punta en `punta`, apuntando hacia `d`.
fn flecha(painter: &Painter, punta: Pos2, d: Vec2, color: Color32) {
    let n = vec2(-d.y, d.x);
    let base = punta - d * LARGO_FLECHA;
    painter.add(egui::Shape::convex_polygon(
        vec![
            punta,
            base + n * MEDIO_ANCHO_FLECHA,
            base - n * MEDIO_ANCHO_FLECHA,
        ],
        color,
        Stroke::NONE,
    ));
}

/// La medida sobre un fondo del color del visor, para que se lea encima de las piezas.
fn rotulo_medida(painter: &Painter, paleta: &Paleta, pos: Pos2, texto: &str, color: Color32) {
    let galley = painter.layout_no_wrap(texto.to_owned(), FontId::proportional(13.0), color);
    let rect = Align2::CENTER_CENTER
        .anchor_size(pos, galley.size())
        .expand2(vec2(4.0, 1.0));
    painter.rect_filled(rect, 2.0, paleta.fondo_visor.gamma_multiply(0.85));
    painter.galley(rect.min + vec2(4.0, 1.0), galley, color);
}

/// La cota o guía bajo el puntero, si hay alguna a menos de la tolerancia. Las cotas
/// ganan sobre las guías (son más chicas y más difíciles de agarrar).
pub fn bajo_puntero(proyector: &Proyector, puntero: Pos2, doc: &Documento) -> Option<Anotacion> {
    let cota = doc
        .proyecto
        .cotas
        .values()
        .filter_map(|c| {
            let g = c.geometria(&doc.proyecto)?;
            let (a, b) = proyector.tramo(g.linea.0, g.linea.1)?;
            let medio = a + (b - a) * 0.5;
            // La línea de cota o el texto del medio.
            let d = distancia_a_tramo(puntero, a, b).min((puntero - medio).length() - 8.0);
            (d <= TOLERANCIA).then_some((d, c.id))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0));
    if let Some((_, id)) = cota {
        return Some(Anotacion::Cota(id));
    }
    doc.proyecto
        .guias
        .values()
        .filter_map(|g| {
            let (a, b) = proyector.tramo(
                g.punto - g.direccion * LARGO_GUIA,
                g.punto + g.direccion * LARGO_GUIA,
            )?;
            let d = distancia_a_tramo(puntero, a, b);
            (d <= TOLERANCIA).then_some((d, g.id))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, id)| Anotacion::Guia(id))
}

fn distancia_a_tramo(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let largo2 = ab.length_sq();
    if largo2 < 1e-9 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / largo2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distancia_de_un_punto_a_un_tramo() {
        let (a, b) = (Pos2::new(0.0, 0.0), Pos2::new(100.0, 0.0));
        assert_eq!(distancia_a_tramo(Pos2::new(50.0, 4.0), a, b), 4.0);
        // Pasado el extremo, la distancia es a la punta.
        assert_eq!(distancia_a_tramo(Pos2::new(103.0, 4.0), a, b), 5.0);
    }
}
