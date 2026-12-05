//! Encastre magnético: al mover piezas cerca de otra, se apoyan cara contra cara y se
//! alinean a los cantos.
//!
//! Trabaja con las cajas envolventes alineadas a los ejes (en el modelo). Para piezas
//! derechas, que son la gran mayoría en un mueble, es exacto; para piezas giradas en
//! ángulos raros, es aproximado.

use glam::DVec3;

/// Caja alineada a los ejes: mínimo y máximo.
pub type Caja = (DVec3, DVec3);

/// Ajusta `delta` (lo que se mueve la caja `movil`) para que, si una cara de la caja movida
/// queda a menos de `tolerancia` mm de una cara opuesta de alguna de las `fijas` (y se
/// superponen en los otros dos ejes), queden pegadas. Después alinea los cantos con esa
/// pieza si están a menos de `tolerancia`. Solo toca los ejes `permitidos`.
///
/// Devuelve el delta ajustado, o `None` si no hubo encastre.
pub fn encastrar(
    movil: Caja,
    delta: DVec3,
    fijas: &[Caja],
    tolerancia: f64,
    permitidos: [bool; 3],
) -> Option<DVec3> {
    let (m0, m1) = (movil.0 + delta, movil.1 + delta);
    // 1. Contacto cara contra cara: el ajuste más chico en cada eje.
    let mut ajuste: [Option<f64>; 3] = [None; 3];
    let mut contacto: Vec<(usize, usize)> = Vec::new();
    for (k, (f0, f1)) in fijas.iter().enumerate() {
        for i in (0..3).filter(|i| permitidos[*i]) {
            let superpuestas = (0..3)
                .filter(|j| *j != i)
                .all(|j| m1[j].min(f1[j]) - m0[j].max(f0[j]) > 1e-6);
            if !superpuestas {
                continue;
            }
            // La cara de arriba de la móvil contra la de abajo de la fija, y al revés.
            for hueco in [f0[i] - m1[i], f1[i] - m0[i]] {
                if hueco.abs() <= tolerancia && ajuste[i].is_none_or(|a| hueco.abs() < a.abs()) {
                    ajuste[i] = Some(hueco);
                    contacto.retain(|(_, e)| *e != i);
                    contacto.push((k, i));
                }
            }
        }
    }
    if contacto.is_empty() {
        return None;
    }
    let mut d = delta;
    for i in 0..3 {
        d[i] += ajuste[i].unwrap_or(0.0);
    }
    // 2. Alinear los cantos con las piezas tocadas, en los ejes que no son de contacto.
    let (m0, m1) = (movil.0 + d, movil.1 + d);
    for j in (0..3).filter(|j| permitidos[*j] && ajuste[*j].is_none()) {
        let mut mejor: Option<f64> = None;
        for (k, _) in &contacto {
            let (f0, f1) = fijas[*k];
            for hueco in [f0[j] - m0[j], f1[j] - m1[j]] {
                if hueco.abs() <= tolerancia && mejor.is_none_or(|b| hueco.abs() < b.abs()) {
                    mejor = Some(hueco);
                }
            }
        }
        d[j] += mejor.unwrap_or(0.0);
    }
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODOS: [bool; 3] = [true; 3];

    fn caja(min: [f64; 3], max: [f64; 3]) -> Caja {
        (DVec3::from(min), DVec3::from(max))
    }

    #[test]
    fn una_pata_se_apoya_bajo_la_tapa_y_se_alinea_a_la_esquina() {
        // Tapa de 1000 × 600 × 18 a 700 mm de altura. Pata de 50 × 50 × 700 que se arrima
        // desde abajo: queda 4 mm corta (z máx 696) y 3 mm corrida de la esquina.
        let tapa = caja([0.0, 0.0, 700.0], [1000.0, 600.0, 718.0]);
        let pata = caja([0.0, 0.0, 0.0], [50.0, 50.0, 700.0]);
        let delta = DVec3::new(3.0, -2.0, -4.0);
        let d = encastrar(pata, delta, &[tapa], 10.0, TODOS)
            .unwrap_or_else(|| panic!("tiene que encastrar"));
        // Sube 4 mm hasta tocar la tapa y se alinea con la esquina (0, 0).
        assert_eq!(d, DVec3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn lejos_no_encastra() {
        let tapa = caja([0.0, 0.0, 700.0], [1000.0, 600.0, 718.0]);
        let pata = caja([0.0, 0.0, 0.0], [50.0, 50.0, 700.0]);
        assert_eq!(
            encastrar(pata, DVec3::new(0.0, 0.0, -30.0), &[tapa], 10.0, TODOS),
            None
        );
    }

    #[test]
    fn un_costado_contra_otro() {
        // Dos laterales de 18 × 400 × 700: el móvil queda a 6 mm del fijo en X.
        let fijo = caja([0.0, 0.0, 0.0], [18.0, 400.0, 700.0]);
        let movil = caja([0.0, 0.0, 0.0], [18.0, 400.0, 700.0]);
        let d = encastrar(movil, DVec3::new(24.0, 5.0, 0.0), &[fijo], 10.0, TODOS)
            .unwrap_or_else(|| panic!("tiene que encastrar"));
        assert_eq!(d, DVec3::new(18.0, 0.0, 0.0));
    }

    #[test]
    fn respeta_el_bloqueo_de_eje() {
        // Bloqueado sobre X: no corrige Y aunque esté a 5 mm de alinearse.
        let fijo = caja([0.0, 0.0, 0.0], [18.0, 400.0, 700.0]);
        let movil = caja([0.0, 0.0, 0.0], [18.0, 400.0, 700.0]);
        let d = encastrar(
            movil,
            DVec3::new(24.0, 5.0, 0.0),
            &[fijo],
            10.0,
            [true, false, false],
        )
        .unwrap_or_else(|| panic!("tiene que encastrar"));
        assert_eq!(d, DVec3::new(18.0, 5.0, 0.0));
    }

    #[test]
    fn sin_superposicion_en_los_otros_ejes_no_hay_contacto() {
        // La pata está al lado de la tapa (no debajo): no hay cara contra cara en Z.
        let tapa = caja([0.0, 0.0, 700.0], [1000.0, 600.0, 718.0]);
        let pata = caja([0.0, 0.0, 0.0], [50.0, 50.0, 700.0]);
        assert_eq!(
            encastrar(pata, DVec3::new(2000.0, 0.0, -4.0), &[tapa], 10.0, TODOS),
            None
        );
    }
}
