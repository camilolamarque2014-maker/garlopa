//! CSG con Manifold: cuerpos simples y conversión a [`Malla`].
//!
//! Por ahora es la base mínima que dejó la prueba de la Fase 0. Los ensambles
//! (cazoletas, ranuras, espigas…) y la caché por pieza llegan en las fases siguientes.

pub use manifold3d::{Manifold, OpType};

use crate::malla::Malla;

/// Caja alineada con los ejes, con su esquina mínima en `origen` (mm).
pub fn caja(origen: [f64; 3], tamano: [f64; 3]) -> Manifold {
    Manifold::cube(tamano[0], tamano[1], tamano[2], false)
        .translate(origen[0], origen[1], origen[2])
}

/// Cilindro vertical (eje Z) con el centro de su base en `base` (mm). Es un prisma de
/// `segmentos` lados inscripto en el círculo.
pub fn cilindro_z(base: [f64; 3], radio: f64, alto: f64, segmentos: u32) -> Manifold {
    let segmentos = i32::try_from(segmentos).unwrap_or(i32::MAX);
    Manifold::cylinder(alto, radio, radio, segmentos, false).translate(base[0], base[1], base[2])
}

/// Une todas las herramientas en un solo cuerpo, en una única operación (más rápido que
/// unirlas de a una).
pub fn unir(cuerpos: &[Manifold]) -> Manifold {
    Manifold::batch_boolean(cuerpos, OpType::Add)
}

/// Pasa el resultado de Manifold a una [`Malla`].
pub fn a_malla(cuerpo: &Manifold) -> Malla {
    let (posiciones, propiedades, indices) = cuerpo.to_mesh_f64();
    let paso = propiedades.max(3);
    let vertices = posiciones
        .chunks_exact(paso)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    let triangulos = indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| t.map(|i| u32::try_from(i).unwrap_or(u32::MAX)))
        .collect();
    Malla {
        vertices,
        triangulos,
    }
}

/// Área del polígono regular de `segmentos` lados inscripto en un círculo de radio `r`:
/// n · r² · sen(2π/n) / 2. Sirve para calcular a mano el volumen de un [`cilindro_z`].
pub fn area_poligono_inscripto(r: f64, segmentos: u32) -> f64 {
    let n = f64::from(segmentos);
    0.5 * n * r * r * (std::f64::consts::TAU / n).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEGMENTOS: u32 = 48;

    fn placa() -> Manifold {
        // Placa de 600 × 400 × 18 mm apoyada en el origen.
        caja([0.0, 0.0, 0.0], [600.0, 400.0, 18.0])
    }

    /// Volumen esperado de la placa con una cazoleta de Ø35 × 13 y una ranura de
    /// 6 × 8 a lo largo de los 600 mm:
    /// - placa: 600 · 400 · 18 = 4 320 000 mm³
    /// - ranura: 600 · 6 · 8 = 28 800 mm³
    /// - cazoleta: área del polígono de 48 lados (r = 17,5) · 13 ≈ 956,13 · 13 ≈ 12 429,7 mm³
    fn esperado_placa_cazoleta_ranura() -> f64 {
        4_320_000.0 - 28_800.0 - area_poligono_inscripto(17.5, SEGMENTOS) * 13.0
    }

    fn revisar(cuerpo: &Manifold, esperado: f64) {
        let malla = a_malla(cuerpo);
        assert!(
            malla.esta_cerrada(),
            "{} aristas abiertas",
            malla.aristas_abiertas()
        );
        let error = (malla.volumen() - esperado).abs() / esperado;
        assert!(
            error < 1e-9,
            "volumen {} esperado {esperado}",
            malla.volumen()
        );
    }

    #[test]
    fn area_del_poligono_tiende_a_la_del_circulo() {
        // Con 6 lados es un hexágono: 6 · r² · sen(60°) / 2 = 3·√3/2 · r².
        let hexagono = area_poligono_inscripto(10.0, 6);
        assert!((hexagono - 1.5 * 3f64.sqrt() * 100.0).abs() < 1e-9);
        let muchos = area_poligono_inscripto(10.0, 10_000);
        assert!((muchos - std::f64::consts::PI * 100.0).abs() < 1e-3);
    }

    #[test]
    fn placa_menos_cazoleta_y_ranura_con_herramientas_que_sobresalen() {
        // Las herramientas pasan 1 mm más allá de las caras: lo recomendable en CSG.
        let ranura = caja([-1.0, 370.0, 10.0], [602.0, 6.0, 9.0]);
        let cazoleta = cilindro_z([100.0, 200.0, 5.0], 17.5, 14.0, SEGMENTOS);
        revisar(
            &placa().difference(&ranura).difference(&cazoleta),
            esperado_placa_cazoleta_ranura(),
        );
    }

    #[test]
    fn placa_menos_cazoleta_y_ranura_al_ras_caras_coplanares() {
        // Herramientas exactamente al ras de las caras de la placa: el caso difícil.
        let ranura = caja([0.0, 370.0, 10.0], [600.0, 6.0, 8.0]);
        let cazoleta = cilindro_z([100.0, 200.0, 5.0], 17.5, 13.0, SEGMENTOS);
        revisar(
            &placa().difference(&ranura).difference(&cazoleta),
            esperado_placa_cazoleta_ranura(),
        );
    }

    #[test]
    fn restar_herramientas_unidas_da_lo_mismo_que_de_a_una() {
        // Dos agujeros de Ø5 × 12 (soporte de estante) y la ranura.
        let herramientas = [
            caja([-1.0, 370.0, 10.0], [602.0, 6.0, 9.0]),
            cilindro_z([60.0, 37.0, 6.0], 2.5, 13.0, SEGMENTOS),
            cilindro_z([92.0, 37.0, 6.0], 2.5, 13.0, SEGMENTOS),
        ];
        let esperado =
            4_320_000.0 - 28_800.0 - 2.0 * area_poligono_inscripto(2.5, SEGMENTOS) * 12.0;
        revisar(&placa().difference(&unir(&herramientas)), esperado);

        let mut de_a_una = placa();
        for h in &herramientas {
            de_a_una = de_a_una.difference(h);
        }
        revisar(&de_a_una, esperado);
    }
}
