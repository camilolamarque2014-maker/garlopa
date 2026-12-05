//! Malla de triángulos indexada, en milímetros, y mediciones sobre ella.

use std::collections::HashMap;

/// Tolerancia para soldar vértices al revisar si la malla está cerrada: 1e-6 mm.
const ESCALA_SOLDADURA: f64 = 1e6;

/// Malla de triángulos. Los triángulos van en sentido antihorario vistos desde afuera.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Malla {
    pub vertices: Vec<[f64; 3]>,
    pub triangulos: Vec<[u32; 3]>,
}

impl Malla {
    fn triangulo(&self, t: &[u32; 3]) -> Option<[[f64; 3]; 3]> {
        let v = |i: u32| self.vertices.get(i as usize).copied();
        Some([v(t[0])?, v(t[1])?, v(t[2])?])
    }

    /// Volumen encerrado, en mm³, por el teorema de la divergencia: la suma de los
    /// volúmenes con signo de los tetraedros que forma cada triángulo con el origen.
    /// Solo tiene sentido si la malla está cerrada.
    pub fn volumen(&self) -> f64 {
        self.triangulos
            .iter()
            .filter_map(|t| self.triangulo(t))
            .map(|[a, b, c]| {
                // a · (b × c) / 6
                (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]))
                    / 6.0
            })
            .sum()
    }

    /// Cantidad de aristas que impiden que la malla sea cerrada (0 = cerrada).
    ///
    /// Una malla está cerrada (es *manifold*) si, soldando los vértices que coinciden,
    /// cada arista la usan exactamente dos triángulos, una vez en cada sentido.
    pub fn aristas_abiertas(&self) -> usize {
        let clave = |p: [f64; 3]| p.map(|v| (v * ESCALA_SOLDADURA).round() as i64);
        let mut aristas: HashMap<([i64; 3], [i64; 3]), u32> = HashMap::new();
        for tri in self.triangulos.iter().filter_map(|t| self.triangulo(t)) {
            for i in 0..3 {
                let (a, b) = (clave(tri[i]), clave(tri[(i + 1) % 3]));
                if a != b {
                    *aristas.entry((a, b)).or_default() += 1;
                }
            }
        }
        aristas
            .iter()
            .filter(|((a, b), n)| **n != 1 || aristas.get(&(*b, *a)) != Some(&1))
            .count()
    }

    pub fn esta_cerrada(&self) -> bool {
        !self.triangulos.is_empty() && self.aristas_abiertas() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tetraedro con vértices en el origen y en (a,0,0), (0,a,0), (0,0,a).
    fn tetraedro(a: f64) -> Malla {
        Malla {
            vertices: vec![[0.0, 0.0, 0.0], [a, 0.0, 0.0], [0.0, a, 0.0], [0.0, 0.0, a]],
            // Antihorario visto desde afuera de cada cara.
            triangulos: vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
        }
    }

    #[test]
    fn volumen_de_un_tetraedro_resuelto_a_mano() {
        // V = a³ / 6. Con a = 30 mm: 27000 / 6 = 4500 mm³.
        let v = tetraedro(30.0).volumen();
        assert!((v - 4500.0).abs() < 1e-9, "{v}");
    }

    #[test]
    fn el_volumen_no_depende_de_donde_esta_la_pieza() {
        let mut m = tetraedro(30.0);
        for p in &mut m.vertices {
            p[0] += 1000.0;
            p[2] -= 250.0;
        }
        assert!((m.volumen() - 4500.0).abs() < 1e-6);
    }

    #[test]
    fn un_tetraedro_esta_cerrado_y_sin_una_cara_no() {
        let mut m = tetraedro(30.0);
        assert!(m.esta_cerrada());
        m.triangulos.pop();
        // Faltan los tres lados del triángulo (1,2,3): 3 aristas sin su pareja.
        assert_eq!(m.aristas_abiertas(), 3);
        assert!(!m.esta_cerrada());
    }

    #[test]
    fn una_cara_dada_vuelta_abre_la_malla() {
        let mut m = tetraedro(30.0);
        m.triangulos[3] = [1, 3, 2];
        assert!(!m.esta_cerrada());
    }
}
