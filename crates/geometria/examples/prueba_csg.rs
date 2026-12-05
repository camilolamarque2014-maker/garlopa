//! Medición del CSG con Manifold (prueba de la Fase 0; números en docs/DECISIONES.md).
//!
//! ```text
//! cargo run --release -p geometria --example prueba_csg
//! ```
//!
//! Lateral de placard de 600 × 400 × 18: 64 agujeros de sistema 32 (Ø5 × 12), 4 cazoletas
//! (Ø35 × 13) y una ranura de 6 × 8. Se resta de a una herramienta y también uniéndolas
//! antes, y se revisa volumen, malla cerrada y tiempo.

use std::time::Instant;

use geometria::csg::{Manifold, a_malla, area_poligono_inscripto, caja, cilindro_z, unir};

const SEGMENTOS: u32 = 48;
const REPETICIONES: usize = 5;

fn herramientas() -> Vec<Manifold> {
    let mut h = vec![caja([-1.0, 380.0, 10.0], [602.0, 6.0, 9.0])];
    for y in [37.0, 400.0 - 37.0] {
        for i in 0..32 {
            let x = 60.0 + 15.0 * f64::from(i);
            h.push(cilindro_z([x, y, 6.0], 2.5, 13.0, SEGMENTOS));
        }
    }
    for x in [80.0, 200.0, 400.0, 520.0] {
        h.push(cilindro_z([x, 200.0, 5.0], 17.5, 14.0, SEGMENTOS));
    }
    h
}

fn medir(nombre: &str, calcular: impl Fn() -> Manifold, esperado: f64) {
    // Manifold calcula las operaciones recién cuando se pide la malla: el tiempo la incluye.
    let mut mejor = f64::MAX;
    let mut malla = a_malla(&calcular());
    for _ in 0..REPETICIONES {
        let inicio = Instant::now();
        malla = a_malla(&calcular());
        mejor = mejor.min(inicio.elapsed().as_secs_f64() * 1000.0);
    }
    let volumen = malla.volumen();
    println!("{nombre}");
    println!(
        "  volumen: {volumen:.1} mm³ (esperado {esperado:.1}, error {:+.6} %)",
        (volumen - esperado) / esperado * 100.0
    );
    println!(
        "  triángulos: {}  cerrada: {}",
        malla.triangulos.len(),
        if malla.esta_cerrada() { "sí" } else { "NO" }
    );
    println!("  tiempo (mejor de {REPETICIONES}): {mejor:.2} ms\n");
}

fn main() {
    let placa = caja([0.0, 0.0, 0.0], [600.0, 400.0, 18.0]);
    let herramientas = herramientas();
    let esperado = 600.0 * 400.0 * 18.0
        - 600.0 * 6.0 * 8.0
        - 4.0 * area_poligono_inscripto(17.5, SEGMENTOS) * 13.0
        - 64.0 * area_poligono_inscripto(2.5, SEGMENTOS) * 12.0;

    println!(
        "{} herramientas, cilindros de {SEGMENTOS} lados\n",
        herramientas.len()
    );
    medir(
        "Restando de a una",
        || {
            herramientas
                .iter()
                .fold(placa.clone(), |cuerpo, h| cuerpo.difference(h))
        },
        esperado,
    );
    medir(
        "Uniendo las herramientas y restando una vez",
        || placa.difference(&unir(&herramientas)),
        esperado,
    );
}
