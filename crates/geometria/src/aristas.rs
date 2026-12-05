//! Aristas que se dibujan de una malla: donde dos caras forman un ángulo de verdad (más
//! que [`ANGULO_MINIMO_GRADOS`]) y los bordes sueltos. Las diagonales de la triangulación
//! y las facetas de los agujeros no se dibujan; el borde de los agujeros, sí.

use std::collections::HashMap;

use glam::DVec3;

use crate::malla::Malla;

/// Ángulo mínimo entre dos caras para dibujar la arista que comparten.
pub const ANGULO_MINIMO_GRADOS: f64 = 25.0;

/// Arista sin orientar: sus dos vértices soldados, el menor primero.
type ClaveArista = ([i64; 3], [i64; 3]);

/// Soldadura de vértices para encontrar aristas compartidas: 1e-6 mm.
const ESCALA: f64 = 1e6;

pub fn aristas_visibles(malla: &Malla) -> Vec<(DVec3, DVec3)> {
    let coseno_minimo = ANGULO_MINIMO_GRADOS.to_radians().cos();
    let clave = |p: [f64; 3]| p.map(|v| (v * ESCALA).round() as i64);
    // Arista (sin orientar) → normales de los triángulos que la usan y sus extremos.
    let mut por_arista: HashMap<ClaveArista, (Vec<DVec3>, DVec3, DVec3)> = HashMap::new();
    for t in &malla.triangulos {
        let Some(v) = t
            .iter()
            .map(|&i| malla.vertices.get(i as usize).copied())
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let p = [DVec3::from(v[0]), DVec3::from(v[1]), DVec3::from(v[2])];
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.length_squared() == 0.0 {
            continue;
        }
        let n = n.normalize();
        for i in 0..3 {
            let (a, b) = (p[i], p[(i + 1) % 3]);
            let (ka, kb) = (clave(a.to_array()), clave(b.to_array()));
            if ka == kb {
                continue;
            }
            let (k, a, b) = if ka < kb {
                ((ka, kb), a, b)
            } else {
                ((kb, ka), b, a)
            };
            por_arista
                .entry(k)
                .or_insert_with(|| (Vec::new(), a, b))
                .0
                .push(n);
        }
    }
    let mut v: Vec<(DVec3, DVec3)> = por_arista
        .into_values()
        .filter(|(normales, _, _)| match normales.as_slice() {
            [n1, n2] => n1.dot(*n2) < coseno_minimo,
            // Borde suelto o arista rara: mejor dibujarla.
            _ => true,
        })
        .map(|(_, a, b)| (a, b))
        .collect();
    // Orden estable, para que dos llamadas den lo mismo.
    v.sort_by(|x, y| {
        x.0.to_array()
            .partial_cmp(&y.0.to_array())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    v
}

#[cfg(test)]
mod tests {
    use nucleo::Medidas;
    use nucleo::union::Operacion;

    use super::*;
    use crate::csg::pieza_con_cortes;

    #[test]
    fn una_caja_tiene_12_aristas_sin_diagonales() {
        let m = pieza_con_cortes(
            &Medidas {
                largo: 600.0,
                ancho: 400.0,
                espesor: 18.0,
            },
            &[],
        );
        assert_eq!(aristas_visibles(&m).len(), 12);
    }

    #[test]
    fn un_agujero_suma_su_borde_y_su_fondo_pero_no_sus_facetas() {
        // Agujero ciego de 16 lados: 16 aristas en la boca y 16 en el fondo. Las 16 que
        // bajan por la pared forman 22,5° entre caras vecinas y no se dibujan.
        let m = pieza_con_cortes(
            &Medidas {
                largo: 100.0,
                ancho: 100.0,
                espesor: 18.0,
            },
            &[Operacion::Agujero {
                boca: DVec3::new(50.0, 50.0, 18.0),
                eje: -DVec3::Z,
                diametro: 8.0,
                profundidad: 10.0,
            }],
        );
        assert_eq!(aristas_visibles(&m).len(), 12 + 16 + 16);
    }
}
