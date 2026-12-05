//! Geometría de una pieza (caja orientada): caras, aristas y ejes de cada cara.
//!
//! Los cortes de ensambles (Fase 2) se aplicarán sobre esto con CSG.

use glam::DVec3;
use nucleo::Pieza;

/// Una cara de la caja de la pieza: el eje local perpendicular (0 = largo, 1 = ancho,
/// 2 = espesor) y si es la del lado positivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cara {
    pub eje: usize,
    pub positiva: bool,
}

impl Cara {
    pub const TODAS: [Cara; 6] = [
        Cara {
            eje: 0,
            positiva: false,
        },
        Cara {
            eje: 0,
            positiva: true,
        },
        Cara {
            eje: 1,
            positiva: false,
        },
        Cara {
            eje: 1,
            positiva: true,
        },
        Cara {
            eje: 2,
            positiva: false,
        },
        Cara {
            eje: 2,
            positiva: true,
        },
    ];

    /// Índices de esquina (ver [`Pieza::esquinas`]) en sentido antihorario visto desde
    /// afuera.
    fn esquinas(self) -> [usize; 4] {
        match (self.eje, self.positiva) {
            (0, false) => [0, 4, 6, 2],
            (0, true) => [1, 3, 7, 5],
            (1, false) => [0, 1, 5, 4],
            (1, true) => [2, 6, 7, 3],
            (2, false) => [0, 2, 3, 1],
            _ => [4, 5, 7, 6],
        }
    }
}

/// Los ejes locales de la pieza expresados en el modelo (largo, ancho, espesor).
pub fn ejes_locales(pieza: &Pieza) -> [DVec3; 3] {
    let r = pieza.transformacion.rotacion;
    [r * DVec3::X, r * DVec3::Y, r * DVec3::Z]
}

/// Normal hacia afuera de una cara, en el modelo.
pub fn normal(pieza: &Pieza, cara: Cara) -> DVec3 {
    let e = ejes_locales(pieza)[cara.eje];
    if cara.positiva { e } else { -e }
}

/// Las 4 esquinas de una cara, en el modelo, antihorario visto desde afuera.
pub fn esquinas_de_cara(pieza: &Pieza, cara: Cara) -> [DVec3; 4] {
    let e = pieza.esquinas();
    cara.esquinas().map(|i| e[i])
}

/// Ejes para dibujar sobre una cara: `[u, v, n]`, con `n` la normal hacia afuera y
/// `u`, `v` sobre la cara, de mano derecha (u × v = n). `u` es el eje local más largo de
/// la cara, así lo que se dibuja sigue la pieza.
pub fn ejes_de_cara(pieza: &Pieza, cara: Cara) -> [DVec3; 3] {
    let ejes = ejes_locales(pieza);
    let n = normal(pieza, cara);
    let u = ejes[if cara.eje == 0 { 1 } else { 0 }];
    let v = n.cross(u);
    [u, v, n]
}

/// Las 12 aristas de la pieza, en el modelo.
pub fn aristas(pieza: &Pieza) -> [(DVec3, DVec3); 12] {
    const PARES: [(usize, usize); 12] = [
        (0, 1),
        (2, 3),
        (4, 5),
        (6, 7),
        (0, 2),
        (1, 3),
        (4, 6),
        (5, 7),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    let e = pieza.esquinas();
    PARES.map(|(a, b)| (e[a], e[b]))
}

#[cfg(test)]
mod tests {
    use glam::DQuat;
    use nucleo::{IdMaterial, IdPieza};

    use super::*;

    pub(crate) fn tabla_rotada() -> Pieza {
        let mut p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(100.0, 200.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        p.transformacion.rotacion = DQuat::from_rotation_z(0.5) * DQuat::from_rotation_x(0.3);
        p
    }

    #[test]
    fn las_caras_miran_hacia_afuera() {
        let p = tabla_rotada();
        let (min, max) = p.caja_envolvente();
        let centro = (min + max) * 0.5;
        for cara in Cara::TODAS {
            let [a, b, c, _] = esquinas_de_cara(&p, cara);
            let n_geo = (b - a).cross(c - a).normalize();
            let n = normal(&p, cara);
            assert!(n_geo.dot(n) > 0.999, "{cara:?}");
            // La cara está del lado de su normal respecto del centro de la pieza.
            assert!((a - centro).dot(n) > 0.0, "{cara:?}");
        }
    }

    #[test]
    fn los_ejes_de_cara_son_de_mano_derecha() {
        let p = tabla_rotada();
        for cara in Cara::TODAS {
            let [u, v, n] = ejes_de_cara(&p, cara);
            assert!((u.cross(v) - n).length() < 1e-9, "{cara:?}");
            assert!(u.dot(n).abs() < 1e-9 && v.dot(n).abs() < 1e-9);
        }
    }

    #[test]
    fn las_aristas_miden_lo_que_la_pieza() {
        let p = tabla_rotada();
        let mut largos: Vec<f64> = aristas(&p)
            .iter()
            .map(|(a, b)| (*b - *a).length())
            .collect();
        largos.sort_by(f64::total_cmp);
        for (i, esperado) in [18.0, 400.0, 600.0].iter().enumerate() {
            for l in &largos[i * 4..i * 4 + 4] {
                assert!((l - esperado).abs() < 1e-9);
            }
        }
    }
}
