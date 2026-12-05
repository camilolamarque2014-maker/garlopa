//! Geometría de las uniones: a partir de cómo se tocan las dos piezas, dónde va cada
//! agujero ([`Operacion`], en coordenadas de cada pieza) y cada herraje ([`Herraje`], en
//! el modelo).

use glam::DVec3;
use nucleo::union::{Herraje, Operacion, Parametros, TipoHerraje};
use nucleo::{IdPieza, Pieza, Proyecto, Union};

use crate::contacto::{Contacto, TipoContacto, contacto};

/// Cómo quedó una unión con las piezas como están ahora.
#[derive(Clone, Debug, PartialEq)]
pub enum Estado {
    Bien,
    /// Las piezas ya no se tocan (se movió alguna): la unión no corta nada.
    Suelta,
    /// Se tocan, pero de una forma que esta unión no admite.
    NoCompatible(TipoContacto),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resultado {
    pub estado: Estado,
    pub contacto: Option<Contacto>,
    /// Elementos ubicados a mano que quedaron fuera del contacto (por ejemplo, porque la
    /// pieza se achicó). No se dibujan ni cortan, pero se conservan.
    pub fuera: usize,
    pub operaciones: Vec<(IdPieza, Operacion)>,
    pub herrajes: Vec<Herraje>,
}

impl Resultado {
    fn sin_cortes(estado: Estado, contacto: Option<Contacto>) -> Self {
        Self {
            estado,
            contacto,
            fuera: 0,
            operaciones: Vec::new(),
            herrajes: Vec::new(),
        }
    }
}

/// Posiciones de `cantidad` elementos a lo largo de `largo`: el primero y el último a
/// `margen` de los extremos y el resto repartidos parejo. Con uno solo, al medio. Si el
/// margen no entra, se achica para que entren.
pub fn posiciones(largo: f64, cantidad: u32, margen: f64) -> Vec<f64> {
    match cantidad {
        0 => Vec::new(),
        1 => vec![largo / 2.0],
        n => {
            let margen = margen.clamp(0.0, largo / 2.0);
            let paso = (largo - 2.0 * margen) / f64::from(n - 1);
            (0..n).map(|i| margen + paso * f64::from(i)).collect()
        }
    }
}

/// Dónde van los elementos a lo largo de un contacto de `largo` mm: los ubicados a mano
/// que entran en el contacto, o repartidos parejo. También cuántos quedaron afuera.
pub fn posiciones_de(union: &Union, largo: f64) -> (Vec<f64>, usize) {
    match &union.posiciones {
        Some(lista) => {
            let dentro: Vec<f64> = lista
                .iter()
                .copied()
                .filter(|t| (0.0..=largo).contains(t))
                .collect();
            let fuera = lista.len() - dentro.len();
            (dentro, fuera)
        }
        None => (
            posiciones(
                largo,
                union.parametros.cantidad(),
                union.parametros.margen(),
            ),
            0,
        ),
    }
}

/// Qué contactos admite cada unión.
pub fn admite(parametros: &Parametros, tipo: TipoContacto) -> bool {
    match parametros {
        Parametros::Tarugos { .. } | Parametros::Tornillos { .. } => tipo.es_a_tope(),
    }
}

/// Calcula una unión con las piezas del proyecto.
pub fn calcular_en(union: &Union, proyecto: &Proyecto) -> Resultado {
    match (
        proyecto.pieza(union.piezas[0]),
        proyecto.pieza(union.piezas[1]),
    ) {
        (Some(a), Some(b)) => calcular(union, a, b),
        _ => Resultado::sin_cortes(Estado::Suelta, None),
    }
}

/// Calcula una unión entre dos piezas.
pub fn calcular(union: &Union, a: &Pieza, b: &Pieza) -> Resultado {
    let Some(c) = contacto(a, b) else {
        return Resultado::sin_cortes(Estado::Suelta, None);
    };
    if !admite(&union.parametros, c.tipo) {
        return Resultado::sin_cortes(Estado::NoCompatible(c.tipo), Some(c));
    }
    let (base, entrante) = if c.base == a.id { (a, b) } else { (b, a) };
    let mut r = Resultado::sin_cortes(Estado::Bien, None);
    // Los elementos van por el medio del ancho del contacto (del espesor de la entrante).
    let (a_lo_largo, fuera) = posiciones_de(union, c.largo);
    r.fuera = fuera;
    let puntos: Vec<DVec3> = a_lo_largo
        .into_iter()
        .map(|t| c.punto(t, c.ancho / 2.0))
        .collect();
    let n = c.normal;
    match union.parametros {
        Parametros::Tarugos {
            diametro,
            largo,
            profundidad_base,
            holgura,
            ..
        } => {
            for &p in &puntos {
                // En la cara, justo lo que entra el tarugo; la luz para la cola va en el
                // agujero del canto (wolfcraft, «ABC für Holzverbindungen», p. 6).
                r.operaciones
                    .push(agujero(base, p, -n, diametro, profundidad_base));
                r.operaciones.push(agujero(
                    entrante,
                    p,
                    n,
                    diametro,
                    largo - profundidad_base + holgura,
                ));
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Tarugo { diametro, largo },
                    inicio: p - n * profundidad_base,
                    eje: n,
                });
            }
        }
        Parametros::Tornillos {
            diametro,
            largo,
            agujero_paso,
            agujero_guia,
            avellanado,
            ..
        } => {
            // El tornillo entra por la cara de afuera de la base, la atraviesa y muerde en
            // el canto de la entrante.
            let espesor = espesor_segun(base, n);
            for &p in &puntos {
                let cabeza = p - n * espesor;
                r.operaciones
                    .push(agujero(base, cabeza, n, agujero_paso, espesor));
                if avellanado > 0.0 {
                    r.operaciones.push((
                        base.id,
                        Operacion::Avellanado {
                            boca: base.transformacion.invertir(cabeza),
                            eje: direccion_local(base, n),
                            diametro: avellanado,
                            diametro_fondo: agujero_paso,
                        },
                    ));
                }
                // Sin pre-agujero (0: no hay dato), el tornillo muerde directo.
                let rosca = largo - espesor;
                if rosca > 0.0 && agujero_guia > 0.0 {
                    r.operaciones
                        .push(agujero(entrante, p, n, agujero_guia, rosca));
                }
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Tornillo {
                        diametro,
                        largo,
                        cabeza: avellanado,
                    },
                    inicio: cabeza,
                    eje: n,
                });
            }
        }
    }
    r.contacto = Some(c);
    r
}

/// Un agujero en `pieza`, con la boca en `boca` (modelo) hacia `eje` (modelo).
fn agujero(
    pieza: &Pieza,
    boca: DVec3,
    eje: DVec3,
    diametro: f64,
    profundidad: f64,
) -> (IdPieza, Operacion) {
    (
        pieza.id,
        Operacion::Agujero {
            boca: pieza.transformacion.invertir(boca),
            eje: direccion_local(pieza, eje),
            diametro,
            profundidad,
        },
    )
}

fn direccion_local(pieza: &Pieza, eje: DVec3) -> DVec3 {
    pieza.transformacion.rotacion.inverse() * eje
}

/// Lo que mide la pieza en la dirección `d` (unitaria).
fn espesor_segun(pieza: &Pieza, d: DVec3) -> f64 {
    let local = direccion_local(pieza, d).abs();
    let m = pieza.medidas.como_vector();
    local.dot(m)
}

/// Todas las operaciones de una pieza, de todas sus uniones que están bien.
pub fn operaciones_de_pieza(proyecto: &Proyecto, pieza: IdPieza) -> Vec<Operacion> {
    proyecto
        .uniones_de(pieza)
        .flat_map(|u| calcular_en(u, proyecto).operaciones)
        .filter(|(id, _)| *id == pieza)
        .map(|(_, op)| op)
        .collect()
}

#[cfg(test)]
mod tests {
    use nucleo::IdUnion;

    use super::*;
    use crate::contacto::tests::{caja, lateral};

    fn tarugos() -> Parametros {
        Parametros::Tarugos {
            cantidad: 3,
            diametro: 8.0,
            largo: 35.0,
            margen: 32.0,
            profundidad_base: 12.0,
            holgura: 1.0,
        }
    }

    fn union(parametros: Parametros) -> Union {
        Union {
            id: IdUnion(1),
            piezas: [IdPieza(1), IdPieza(2)],
            parametros,
            posiciones: None,
        }
    }

    fn boca_en_modelo(p: &Pieza, op: &Operacion) -> (DVec3, DVec3, f64) {
        match op {
            Operacion::Agujero {
                boca,
                eje,
                profundidad,
                ..
            } => (
                p.transformacion.aplicar(*boca),
                p.transformacion.rotacion * *eje,
                *profundidad,
            ),
            Operacion::Avellanado { boca, eje, .. } => (
                p.transformacion.aplicar(*boca),
                p.transformacion.rotacion * *eje,
                0.0,
            ),
        }
    }

    #[test]
    fn posiciones_resueltas_a_mano() {
        // 400 mm, 3 elementos a 32 del borde: 32, 200 y 368.
        assert_eq!(posiciones(400.0, 3, 32.0), vec![32.0, 200.0, 368.0]);
        assert_eq!(posiciones(400.0, 1, 32.0), vec![200.0]);
        // Margen que no entra: se achica a la mitad del largo.
        assert_eq!(posiciones(50.0, 2, 40.0), vec![25.0, 25.0]);
    }

    #[test]
    fn tarugos_de_un_estante_contra_un_lateral() {
        // Estante de 564 × 400 × 18 a 300 mm del piso. Contacto: canto de 400 × 18, que va
        // de y = 0 a 400 en x = 18, z = 300 a 318. Tres tarugos de 8 × 35 a 32 mm de los
        // extremos: y = 32, 200 y 368, a media altura del estante (z = 309).
        let lat = lateral();
        let estante = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let r = calcular(&union(tarugos()), &lat, &estante);
        assert_eq!(r.estado, Estado::Bien);
        assert_eq!(r.herrajes.len(), 3);
        assert_eq!(r.operaciones.len(), 6);
        let mut ys = Vec::new();
        for (id, op) in &r.operaciones {
            let pieza = if *id == IdPieza(1) { &lat } else { &estante };
            let (boca, eje, prof) = boca_en_modelo(pieza, op);
            assert!((boca.x - 18.0).abs() < 1e-9 && (boca.z - 309.0).abs() < 1e-9);
            if *id == IdPieza(1) {
                // En el lateral: hacia -X, los 12 que entra el tarugo (sin holgura).
                assert!((eje + DVec3::X).length() < 1e-9);
                assert!((prof - 12.0).abs() < 1e-9);
                ys.push(boca.y);
            } else {
                // En el estante: hacia +X, 35 - 12 + 1 = 24.
                assert!((eje - DVec3::X).length() < 1e-9);
                assert!((prof - 24.0).abs() < 1e-9);
            }
        }
        ys.sort_by(f64::total_cmp);
        for (y, esperado) in ys.iter().zip([32.0, 200.0, 368.0]) {
            assert!((y - esperado).abs() < 1e-9, "{y}");
        }
        // El tarugo arranca 12 mm adentro del lateral (x = 6) y apunta hacia el estante.
        let h = &r.herrajes[0];
        assert!((h.inicio.x - 6.0).abs() < 1e-9 && (h.eje - DVec3::X).length() < 1e-9);
    }

    #[test]
    fn tornillos_de_un_techo_sobre_un_lateral() {
        // Techo de 18 sobre el lateral: el tornillo de 4 × 50 entra por arriba del techo
        // (z = 718), lo atraviesa (18 mm) y muerde 50 - 18 = 32 mm en el canto del lateral.
        let lat = lateral();
        let techo = caja(3, [0.0, 0.0, 700.0], [600.0, 400.0, 18.0]);
        let u = Union {
            id: IdUnion(1),
            piezas: [IdPieza(1), IdPieza(3)],
            parametros: Parametros::Tornillos {
                cantidad: 2,
                diametro: 4.0,
                largo: 50.0,
                margen: 50.0,
                agujero_paso: 4.5,
                agujero_guia: 2.5,
                avellanado: 8.0,
            },
            posiciones: None,
        };
        let r = calcular(&u, &lat, &techo);
        assert_eq!(r.estado, Estado::Bien);
        assert_eq!(r.herrajes.len(), 2);
        // Por tornillo: paso y avellanado en el techo, guía en el lateral.
        assert_eq!(r.operaciones.len(), 6);
        let h = &r.herrajes[0];
        assert!((h.inicio.z - 718.0).abs() < 1e-9 && (h.inicio.x - 9.0).abs() < 1e-9);
        assert!((h.eje + DVec3::Z).length() < 1e-9);
        let guia = r
            .operaciones
            .iter()
            .find(|(id, _)| *id == IdPieza(1))
            .unwrap_or_else(|| panic!("hay guía en el lateral"));
        let (boca, _, prof) = boca_en_modelo(&lat, &guia.1);
        assert!((boca.z - 700.0).abs() < 1e-9 && (prof - 32.0).abs() < 1e-9);
    }

    #[test]
    fn si_se_separan_la_union_queda_suelta() {
        let lejos = caja(2, [100.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let r = calcular(&union(tarugos()), &lateral(), &lejos);
        assert_eq!(r.estado, Estado::Suelta);
        assert!(r.operaciones.is_empty() && r.herrajes.is_empty());
        // Cara contra cara no admite tarugos a tope.
        let a = caja(1, [0.0, 0.0, 0.0], [600.0, 400.0, 18.0]);
        let b = caja(2, [0.0, 0.0, 18.0], [600.0, 400.0, 18.0]);
        let r = calcular(&union(tarugos()), &a, &b);
        assert_eq!(r.estado, Estado::NoCompatible(TipoContacto::CaraCara));
    }

    #[test]
    fn a_mano_usa_las_posiciones_y_cuenta_las_de_afuera() {
        // Estante de 400 de fondo: el contacto mide 400. 50 entra; 500 queda afuera.
        let lat = lateral();
        let estante = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let mut u = union(tarugos());
        u.posiciones = Some(vec![50.0, 500.0]);
        let r = calcular(&u, &lat, &estante);
        assert_eq!((r.herrajes.len(), r.fuera), (1, 1));
        // El que entra está a 50 mm del extremo inicial del contacto.
        let c = r.contacto.unwrap_or_else(|| panic!("hay contacto"));
        let esperado = c.punto(50.0, c.ancho / 2.0);
        let h = &r.herrajes[0];
        assert!((h.inicio + h.eje * 12.0 - esperado).length() < 1e-9);
    }
}
