//! Referencias importadas (ESPECIFICACION 10): una malla de un OBJ o STL que se ve en el
//! visor para calcar encima. No es editable ni cuenta para nada más: no tiene material,
//! no entra en el despiece, los planos ni la simulación.
//!
//! La malla es grande y no cambia: se comparte con `Arc` (copiar el proyecto, para
//! deshacer o para un hilo, no la copia) y no va en `proyecto.json`; el archivo la guarda
//! aparte, en `referencias/`.

use std::sync::Arc;

use glam::DVec3;
use serde::{Deserialize, Serialize};

/// Los triángulos de una referencia, en mm, con la esquina mínima de su caja en el
/// origen (la posición va en [`Referencia::origen`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MallaReferencia {
    pub triangulos: Vec<[[f32; 3]; 3]>,
    /// Los vértices sin repetir, para los snaps.
    pub vertices: Vec<[f32; 3]>,
    /// Largo, ancho y alto de la caja (mm).
    pub medidas: [f64; 3],
}

impl MallaReferencia {
    /// Arma la malla: la pasa a mm (`escala`), la gira si el archivo tiene Y hacia arriba
    /// (Y pasa a Z y Z a −Y, como al importar en SketchUp), y la lleva al origen.
    /// `None` si no tiene triángulos.
    pub fn nueva(triangulos: &[[[f64; 3]; 3]], escala: f64, y_arriba: bool) -> Option<Self> {
        let llevar = |v: [f64; 3]| {
            let p = DVec3::from_array(v) * escala;
            if y_arriba {
                DVec3::new(p.x, -p.z, p.y)
            } else {
                p
            }
        };
        let puntos: Vec<[DVec3; 3]> = triangulos
            .iter()
            .map(|t| t.map(llevar))
            .filter(|t| t.iter().all(|p| p.is_finite()))
            .collect();
        let primero = puntos.first()?[0];
        let (min, max) = puntos
            .iter()
            .flatten()
            .fold((primero, primero), |(a, b), p| (a.min(*p), b.max(*p)));
        let a_f32 = |p: DVec3| (p - min).as_vec3().to_array();
        let triangulos: Vec<[[f32; 3]; 3]> = puntos.iter().map(|t| t.map(a_f32)).collect();
        let mut vertices: Vec<[f32; 3]> = triangulos.iter().flatten().copied().collect();
        vertices.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        vertices.dedup();
        Some(Self {
            triangulos,
            vertices,
            medidas: (max - min).to_array(),
        })
    }
}

/// Una referencia puesta en el proyecto.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Referencia {
    /// El nombre del archivo de donde vino.
    pub nombre: String,
    /// Dónde está la esquina mínima de su caja (mm).
    pub origen: DVec3,
    #[serde(default = "verdadero")]
    pub visible: bool,
    #[serde(skip)]
    pub malla: Arc<MallaReferencia>,
}

fn verdadero() -> bool {
    true
}

/// Dos referencias son iguales si tienen los mismos datos y la misma malla (la misma en
/// memoria: comparar los triángulos sería lento, y una malla no cambia nunca).
impl PartialEq for Referencia {
    fn eq(&self, otra: &Self) -> bool {
        self.nombre == otra.nombre
            && self.origen == otra.origen
            && self.visible == otra.visible
            && Arc::ptr_eq(&self.malla, &otra.malla)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Comando, Proyecto};

    /// Un triángulo en metros con Y hacia arriba, de (1, 0, 0) a (2, 3, −1): en mm y con
    /// Z hacia arriba sus puntos son (1000, 0, 0), (2000, 1000, 3000)… La caja va de
    /// (1000, 0, 0) a (2000, 1000, 3000): medidas 1000 × 1000 × 3000, y el primer vértice
    /// queda en (0, 0, 0).
    #[test]
    fn escala_gira_y_lleva_al_origen() {
        let t = [[1.0, 0.0, 0.0], [2.0, 3.0, -1.0], [1.5, 1.0, 0.0]];
        let m = MallaReferencia::nueva(&[t], 1000.0, true).unwrap_or_else(|| panic!("malla"));
        assert_eq!(m.medidas, [1000.0, 1000.0, 3000.0]);
        assert_eq!(m.triangulos[0][0], [0.0, 0.0, 0.0]);
        assert_eq!(m.triangulos[0][1], [1000.0, 1000.0, 3000.0]);
        assert_eq!(m.vertices.len(), 3);
        assert!(MallaReferencia::nueva(&[], 1.0, false).is_none());
    }

    /// Agregar una referencia es un comando y se deshace.
    #[test]
    fn agregar_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let t = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let r = Referencia {
            nombre: "silla.stl".into(),
            origen: DVec3::ZERO,
            visible: true,
            malla: Arc::new(
                MallaReferencia::nueva(&[t], 1.0, false).unwrap_or_else(|| panic!("malla")),
            ),
        };
        let inversa = Comando::CambiarReferencias(vec![r])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.referencias.len(), 1);
        inversa.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert!(p.referencias.is_empty());
    }
}
