//! Arma la escena del visor (render) a partir del modelo (nucleo + geometria).

use egui::Color32;
use geometria::pieza::{Cara, aristas, esquinas_de_cara, normal};
use nucleo::Pieza;
use render::Escena;
use render::escena::Color;

use crate::documento::Documento;
use crate::tema::Paleta;

/// Cuánto se tiñen las caras de una pieza seleccionada con el color de selección.
const TINTE_SELECCION: f32 = 0.35;

/// Todas las piezas visibles, con su color de material y la selección resaltada.
pub fn escena_del_proyecto(doc: &Documento, paleta: &Paleta) -> Escena {
    let mut e = Escena::default();
    let seleccion = color(paleta.seleccion_visor);
    for p in doc.proyecto.piezas_visibles() {
        let base = srgb(doc.color_de_pieza(p));
        let (cara, arista) = if doc.esta_seleccionada(p.id) {
            (mezclar(base, seleccion, TINTE_SELECCION), seleccion)
        } else {
            (base, color(paleta.aristas))
        };
        agregar_pieza(&mut e, p, cara, arista);
    }
    e
}

pub fn agregar_pieza(e: &mut Escena, p: &Pieza, color_cara: Color, color_arista: Color) {
    for cara in Cara::TODAS {
        let esquinas = esquinas_de_cara(p, cara).map(|v| v.as_vec3());
        e.agregar_cuadrilatero(esquinas, normal(p, cara).as_vec3(), color_cara);
    }
    for (a, b) in aristas(p) {
        e.agregar_linea(a.as_vec3(), b.as_vec3(), color_arista);
    }
}

pub fn color(c: Color32) -> Color {
    c.to_normalized_gamma_f32()
}

pub fn srgb(c: [u8; 3]) -> Color {
    color(Color32::from_rgb(c[0], c[1], c[2]))
}

fn mezclar(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mezclar_va_de_un_color_al_otro() {
        let a = [0.0, 0.0, 0.0, 1.0];
        let b = [1.0, 0.5, 0.0, 1.0];
        assert_eq!(mezclar(a, b, 0.0), a);
        assert_eq!(mezclar(a, b, 1.0), b);
        assert_eq!(mezclar(a, b, 0.5), [0.5, 0.25, 0.0, 1.0]);
    }
}
