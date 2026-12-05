//! CSG con Manifold: cuerpos simples, la pieza con sus cortes y conversión a [`Malla`].

use glam::DVec3;
pub use manifold3d::{Manifold, OpType};
use nucleo::Medidas;
use nucleo::union::Operacion;

use crate::malla::Malla;

/// Cuánto sobresale una herramienta de corte por la boca, para no dejar caras coplanares.
const SOBRANTE_MM: f64 = 1.0;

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

/// Lados de un cilindro según su diámetro: los agujeros chicos no necesitan tantos (con
/// cientos de piezas, cada triángulo cuenta). Con 16 lados o más, las facetas forman
/// menos de 25° entre sí y no se dibujan como aristas.
pub fn segmentos_para(diametro: f64) -> u32 {
    if diametro <= 10.0 {
        16
    } else if diametro <= 20.0 {
        24
    } else {
        32
    }
}

/// Cilindro (o cono) cualquiera: arranca en `base`, sigue `eje` (unitario) a lo largo de
/// `alto`, con radio `radio_base` al principio y `radio_fin` al final.
pub fn cilindro(
    base: DVec3,
    eje: DVec3,
    radio_base: f64,
    radio_fin: f64,
    alto: f64,
    segmentos: u32,
) -> Manifold {
    let segmentos = i32::try_from(segmentos).unwrap_or(i32::MAX);
    let z = eje.normalize();
    let (x, _) = z.any_orthonormal_pair();
    let y = z.cross(x);
    Manifold::cylinder(alto, radio_base, radio_fin, segmentos, false).transform(&[
        x.x, x.y, x.z, y.x, y.y, y.z, z.x, z.y, z.z, base.x, base.y, base.z,
    ])
}

/// La herramienta que saca una operación, en coordenadas de la pieza (de medidas
/// `medidas`).
pub fn herramienta(op: &Operacion, medidas: &Medidas) -> Manifold {
    match *op {
        Operacion::Agujero {
            boca,
            eje,
            diametro,
            profundidad,
        } => cilindro(
            boca - eje * SOBRANTE_MM,
            eje,
            diametro / 2.0,
            diametro / 2.0,
            profundidad + SOBRANTE_MM,
            segmentos_para(diametro),
        ),
        Operacion::Avellanado {
            boca,
            eje,
            diametro,
            diametro_fondo,
        } => {
            // Cono de 90°: baja medio milímetro por cada medio milímetro de radio. Se
            // arranca el sobrante más afuera, con el radio que le corresponde.
            let alto = (diametro - diametro_fondo) / 2.0;
            cilindro(
                boca - eje * SOBRANTE_MM,
                eje,
                diametro / 2.0 + SOBRANTE_MM,
                diametro_fondo / 2.0,
                alto + SOBRANTE_MM,
                segmentos_para(diametro),
            )
        }
        Operacion::Caja { min, max } => {
            // Los lados que llegan a una cara de la pieza se estiran hacia afuera.
            let m = medidas.como_vector();
            let (mut a, mut b) = (min, max);
            for i in 0..3 {
                if a[i] <= 1e-6 {
                    a[i] -= SOBRANTE_MM;
                }
                if b[i] >= m[i] - 1e-6 {
                    b[i] += SOBRANTE_MM;
                }
            }
            let t = b - a;
            caja(a.to_array(), t.to_array())
        }
        // El prisma ya viene con lo que tenga que sobresalir (lo arma quien sabe qué
        // caras dan afuera de la pieza).
        Operacion::Prisma { cara, hondo } => {
            let puntos: Vec<[f64; 3]> = cara
                .iter()
                .flat_map(|&p| [p.to_array(), (p + hondo).to_array()])
                .collect();
            Manifold::hull_pts(&puntos)
        }
    }
}

/// La pieza en sus coordenadas (caja de (0, 0, 0) a largo × ancho × espesor) menos todas
/// sus operaciones.
pub fn pieza_con_cortes(medidas: &Medidas, operaciones: &[Operacion]) -> Malla {
    let bloque = caja([0.0; 3], [medidas.largo, medidas.ancho, medidas.espesor]);
    if operaciones.is_empty() {
        return a_malla(&bloque);
    }
    let herramientas: Vec<Manifold> = operaciones
        .iter()
        .map(|op| herramienta(op, medidas))
        .collect();
    a_malla(&bloque.difference(&unir(&herramientas)))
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
    fn pieza_con_agujeros_de_union_volumen_a_mano() {
        // Placa de 400 × 300 × 18 con un agujero de tarugo de Ø8 × 13 en la cara de arriba
        // y otro de Ø8 × 24 en un canto. Volumen: 2 160 000 - área(r 4, 16 lados) · 37.
        let medidas = Medidas {
            largo: 400.0,
            ancho: 300.0,
            espesor: 18.0,
        };
        let ops = [
            Operacion::Agujero {
                boca: DVec3::new(100.0, 100.0, 18.0),
                eje: -DVec3::Z,
                diametro: 8.0,
                profundidad: 13.0,
            },
            Operacion::Agujero {
                boca: DVec3::new(0.0, 150.0, 9.0),
                eje: DVec3::X,
                diametro: 8.0,
                profundidad: 24.0,
            },
        ];
        let malla = pieza_con_cortes(&medidas, &ops);
        assert!(malla.esta_cerrada());
        let esperado = 400.0 * 300.0 * 18.0 - area_poligono_inscripto(4.0, 16) * 37.0;
        assert!((malla.volumen() - esperado).abs() / esperado < 1e-9);
    }

    #[test]
    fn ranura_y_rebaje_como_cajas_volumen_a_mano() {
        // Lateral de 700 × 400 × 18 con una ranura de 700 × 4 × 8 (de y = 386 a 390, desde
        // la cara z = 0) y un rebaje de 700 × 3 × 6 al ras del borde y = 400:
        // 5 040 000 - 22 400 - 12 600 = 5 005 000 mm³.
        let medidas = Medidas {
            largo: 700.0,
            ancho: 400.0,
            espesor: 18.0,
        };
        let ops = [
            Operacion::Caja {
                min: DVec3::new(0.0, 386.0, 0.0),
                max: DVec3::new(700.0, 390.0, 8.0),
            },
            Operacion::Caja {
                min: DVec3::new(0.0, 397.0, 12.0),
                max: DVec3::new(700.0, 400.0, 18.0),
            },
        ];
        let malla = pieza_con_cortes(&medidas, &ops);
        assert!(malla.esta_cerrada());
        assert!(
            (malla.volumen() - 5_005_000.0).abs() < 1e-6,
            "{}",
            malla.volumen()
        );
    }

    #[test]
    fn avellanado_saca_un_cono_de_90_grados() {
        // Placa de 100 × 100 × 18 con un paso de Ø4,5 pasante y avellanado de Ø8. El cono
        // de Ø8 a Ø4,5 mide (8 - 4,5) / 2 = 1,75 de alto. Volumen del tronco de cono
        // (polígonos de 16 lados, que escalan con el radio²): h/3 · (A1 + A2 + √(A1·A2)).
        let medidas = Medidas {
            largo: 100.0,
            ancho: 100.0,
            espesor: 18.0,
        };
        let boca = DVec3::new(50.0, 50.0, 18.0);
        let ops = [
            Operacion::Agujero {
                boca,
                eje: -DVec3::Z,
                diametro: 4.5,
                profundidad: 18.0,
            },
            Operacion::Avellanado {
                boca,
                eje: -DVec3::Z,
                diametro: 8.0,
                diametro_fondo: 4.5,
            },
        ];
        let malla = pieza_con_cortes(&medidas, &ops);
        assert!(malla.esta_cerrada());
        let (a1, a2) = (
            area_poligono_inscripto(4.0, 16),
            area_poligono_inscripto(2.25, 16),
        );
        let h = 1.75;
        let tronco = h / 3.0 * (a1 + a2 + (a1 * a2).sqrt());
        // Lo que queda: bloque - paso por debajo del cono - tronco de cono.
        let esperado = 100.0 * 100.0 * 18.0 - a2 * (18.0 - h) - tronco;
        assert!(
            (malla.volumen() - esperado).abs() < 1e-6,
            "{} vs {esperado}",
            malla.volumen()
        );
    }

    #[test]
    fn prisma_triangular_saca_medio_bloque() {
        // Placa de 100 × 100 × 18 menos el prisma de la mitad de la diagonal (un
        // triángulo que sobresale de la placa): queda la mitad, 100 × 100 / 2 × 18 =
        // 90 000 mm³.
        let medidas = Medidas {
            largo: 100.0,
            ancho: 100.0,
            espesor: 18.0,
        };
        let corte = Operacion::Prisma {
            cara: [
                DVec3::new(-10.0, -10.0, -1.0),
                DVec3::new(110.0, -10.0, -1.0),
                DVec3::new(-10.0, 110.0, -1.0),
                DVec3::new(-10.0, 110.0, -1.0),
            ],
            hondo: DVec3::new(0.0, 0.0, 20.0),
        };
        let bloque = caja([0.0; 3], [100.0, 100.0, 18.0]);
        revisar(&bloque.difference(&herramienta(&corte, &medidas)), 90_000.0);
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
