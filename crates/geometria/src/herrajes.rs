//! Las formas de los herrajes (tarugos, tornillos, bisagras, correderas, tacos) como
//! triángulos en coordenadas del modelo. Las usan el visor 3D y la exportación a STL y OBJ,
//! así se ven igual en los dos lados.
//!
//! Son formas simples, para ubicar el herraje y ver que no choque: no son el modelo del
//! fabricante.

use std::f64::consts::TAU;

use glam::DVec3;
use nucleo::union::{Herraje, TipoHerraje};

/// Lados de los cilindros de los herrajes (son chicos: con 12 alcanza).
pub const LADOS: u32 = 12;
/// Radio del brazo de la bisagra de cazoleta, en mm.
const RADIO_BRAZO: f64 = 6.0;

/// De qué es el herraje, para elegir el color con que se ve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Clase {
    /// Tarugos y tacos.
    Madera,
    /// Tornillos, pernos, bisagras y correderas.
    Metal,
    /// La excéntrica (minifix), de zamak.
    Excentrica,
}

pub fn clase(t: &TipoHerraje) -> Clase {
    match t {
        TipoHerraje::Tarugo { .. } | TipoHerraje::Taco { .. } => Clase::Madera,
        TipoHerraje::Excentrica { .. } => Clase::Excentrica,
        TipoHerraje::Tornillo { .. }
        | TipoHerraje::Perno { .. }
        | TipoHerraje::Cazoleta { .. }
        | TipoHerraje::Corredera { .. } => Clase::Metal,
    }
}

/// Los triángulos del herraje, mirando hacia afuera. Vacío si el eje no tiene largo.
pub fn triangulos(h: &Herraje) -> Vec<[DVec3; 3]> {
    let mut t = Vec::new();
    let inicio = h.inicio;
    let eje = h.eje.normalize_or_zero();
    if eje == DVec3::ZERO {
        return t;
    }
    match h.tipo {
        TipoHerraje::Tarugo { diametro, largo } | TipoHerraje::Perno { diametro, largo } => {
            let r = diametro / 2.0;
            cilindro(&mut t, inicio, eje, r, r, largo);
        }
        TipoHerraje::Tornillo {
            diametro,
            largo,
            cabeza,
        } => {
            let r = diametro / 2.0;
            let rc = cabeza / 2.0;
            // Cabeza fresada de 90°: baja tanto como se achica el radio.
            let alto_cabeza = if rc > r { (rc - r).min(largo) } else { 0.0 };
            if alto_cabeza > 0.0 {
                cilindro(&mut t, inicio, eje, rc, r, alto_cabeza);
            }
            let resto = largo - alto_cabeza;
            if resto > 0.0 {
                cilindro(&mut t, inicio + eje * alto_cabeza, eje, r, r, resto);
            }
        }
        TipoHerraje::Excentrica { diametro, alto } => {
            let r = diametro / 2.0;
            cilindro(&mut t, inicio, eje, r, r, alto);
        }
        TipoHerraje::Cazoleta {
            diametro,
            alto,
            brazo,
        } => {
            let r = diametro / 2.0;
            cilindro(&mut t, inicio, eje, r, r, alto);
            // El brazo, de la cazoleta a la base, por afuera de la puerta.
            let hasta = brazo - inicio;
            let largo = hasta.length();
            if largo > 0.0 {
                cilindro(
                    &mut t,
                    inicio,
                    hasta / largo,
                    RADIO_BRAZO,
                    RADIO_BRAZO,
                    largo,
                );
            }
        }
        TipoHerraje::Corredera {
            largo,
            alto,
            espesor,
            arriba,
            costado,
        } => caja(
            &mut t,
            inicio,
            [eje * largo, arriba * alto, costado * espesor],
        ),
        TipoHerraje::Taco { cara, hondo } => prisma(&mut t, cara, hondo),
    }
    t
}

/// Un prisma (lengüeta, galleta, estaquilla): la cara de cuatro puntos (un triángulo
/// repite uno) y la misma corrida `hondo`, con los costados.
fn prisma(t: &mut Vec<[DVec3; 3]>, cara: [DVec3; 4], hondo: DVec3) {
    let otra = cara.map(|p| p + hondo);
    let centro = (cara.iter().sum::<DVec3>() + otra.iter().sum::<DVec3>()) / 8.0;
    let mut quads = vec![cara, otra];
    for i in 0..4 {
        let j = (i + 1) % 4;
        quads.push([cara[i], cara[j], otra[j], otra[i]]);
    }
    for q in quads {
        for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            // Los triángulos sin superficie (por el vértice repetido) no van.
            if n.length_squared() < 1e-8 {
                continue;
            }
            let medio = (tri[0] + tri[1] + tri[2]) / 3.0;
            if n.dot(medio - centro) < 0.0 {
                t.push([tri[0], tri[2], tri[1]]);
            } else {
                t.push(tri);
            }
        }
    }
}

/// Una caja: una esquina y sus tres aristas (en cualquier orden).
fn caja(t: &mut Vec<[DVec3; 3]>, o: DVec3, aristas: [DVec3; 3]) {
    let centro = o + (aristas[0] + aristas[1] + aristas[2]) / 2.0;
    for k in 0..3 {
        let (a, b) = (aristas[(k + 1) % 3], aristas[(k + 2) % 3]);
        for desde in [o, o + aristas[k]] {
            let mut q = [desde, desde + a, desde + a + b, desde + b];
            // Que la cara mire hacia afuera.
            let medio = desde + (a + b) / 2.0;
            if (q[1] - q[0]).cross(q[2] - q[0]).dot(medio - centro) < 0.0 {
                q.reverse();
            }
            t.push([q[0], q[1], q[2]]);
            t.push([q[0], q[2], q[3]]);
        }
    }
}

/// Cilindro (o tronco de cono), con sus dos tapas.
fn cilindro(
    t: &mut Vec<[DVec3; 3]>,
    base: DVec3,
    eje: DVec3,
    radio_base: f64,
    radio_fin: f64,
    alto: f64,
) {
    // x, y, eje forman una base de mano derecha.
    let x = eje.any_orthonormal_vector();
    let y = eje.cross(x);
    let fin = base + eje * alto;
    let punto = |centro: DVec3, radio: f64, i: u32| {
        let a = TAU * f64::from(i) / f64::from(LADOS);
        centro + (x * a.cos() + y * a.sin()) * radio
    };
    for i in 0..LADOS {
        let (b0, b1) = (punto(base, radio_base, i), punto(base, radio_base, i + 1));
        let (f0, f1) = (punto(fin, radio_fin, i), punto(fin, radio_fin, i + 1));
        // Costado (x, y, eje es mano derecha: el giro va antihorario visto desde la punta).
        t.push([b0, b1, f1]);
        t.push([b0, f1, f0]);
        // Tapas: la de la base mira hacia -eje y la del fin hacia +eje.
        t.push([base, b1, b0]);
        t.push([fin, f0, f1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::IdUnion;

    /// Volumen encerrado por los triángulos (teorema de la divergencia): positivo si las
    /// caras miran hacia afuera.
    fn volumen(t: &[[DVec3; 3]]) -> f64 {
        t.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum()
    }

    fn herraje(tipo: TipoHerraje) -> Herraje {
        Herraje {
            union: IdUnion(1),
            tipo,
            inicio: DVec3::new(10.0, 20.0, 30.0),
            eje: DVec3::NEG_Z,
        }
    }

    #[test]
    fn el_tarugo_es_un_prisma_de_12_lados_cerrado() {
        // Tarugo 8 × 35. Un prisma regular de 12 lados inscripto en r = 4 tiene un área
        // de base 3 r² = 48 mm² (12 triángulos de ½ r² sen 30°). Volumen: 48 × 35 = 1680.
        let t = triangulos(&herraje(TipoHerraje::Tarugo {
            diametro: 8.0,
            largo: 35.0,
        }));
        assert_eq!(t.len(), 4 * LADOS as usize);
        assert!((volumen(&t) - 1680.0).abs() < 1e-6, "{}", volumen(&t));
    }

    #[test]
    fn la_corredera_es_una_caja_cerrada() {
        // 450 × 35 × 13 = 204 750 mm³, con las caras hacia afuera.
        // El eje de la corredera va hacia el fondo del cajón.
        let mut h = herraje(TipoHerraje::Corredera {
            largo: 450.0,
            alto: 35.0,
            espesor: 13.0,
            arriba: DVec3::Z,
            costado: DVec3::NEG_X,
        });
        h.eje = DVec3::Y;
        let t = triangulos(&h);
        assert_eq!(t.len(), 12);
        assert!((volumen(&t) - 204_750.0).abs() < 1e-6, "{}", volumen(&t));
    }

    #[test]
    fn un_eje_nulo_no_da_forma() {
        let mut h = herraje(TipoHerraje::Perno {
            diametro: 6.0,
            largo: 30.0,
        });
        h.eje = DVec3::ZERO;
        assert!(triangulos(&h).is_empty());
    }
}
