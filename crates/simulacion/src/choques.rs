//! Choques al abrir puertas y cajones (especificación 6.3), con las consultas de parry
//! (el motor de colisiones de rapier).
//!
//! - **Formas:** cada pieza es su caja orientada y cada tirador, la caja que ocupa. Las
//!   cajas se achican [`ACHIQUE`] mm de cada lado, para que lo que se toca cerrado (una
//!   puerta contra el canto del lateral) no cuente como choque.
//! - **Qué no choca:** un móvil no choca con sus propias piezas ni con las piezas unidas a
//!   ellas (la del herraje, por ejemplo). Un par que ya se toca con todo cerrado tampoco
//!   cuenta: es así en el dibujo, no un choque al abrir.
//! - **Ángulo exacto:** se abre de a [`PASO`] (1° o 1 mm) hasta el primer choque, y entre
//!   ese paso y el anterior se afina por bisección hasta [`PRECISION`] (0,1° o 0,1 mm).
//! - **Barrido:** cada móvil por separado, con el resto cerrado.
//!
//! - **Habitación:** si está visible, sus paredes y su zócalo son obstáculos (el piso no:
//!   el mueble se apoya en él).

use std::collections::{BTreeMap, BTreeSet};

use glam::{DMat3, DQuat, DVec3};
use nucleo::habitacion::Parte;
use nucleo::pieza::Movimiento;
use nucleo::{IdPieza, IdTirador, IdUnion, Pieza, Proyecto};
use rapier3d::parry::math::{Pose, Rotation, Vector};
use rapier3d::parry::query;
use rapier3d::parry::shape::Cuboid;

use crate::cinematica::{Movil, Moviles, Tipo};

/// Cuánto se achica cada caja de cada lado (mm).
pub const ACHIQUE: f64 = 0.25;
/// Paso del barrido: 1° en una puerta, 1 mm en un cajón.
pub const PASO: f64 = 1.0;
/// Precisión del ángulo o la distancia del choque: 0,1° o 0,1 mm.
pub const PRECISION: f64 = 0.1;
/// Muestras por vuelta para la caja que barre una puerta al girar (la caja que la
/// contiene en todo el giro, para descartar rápido lo que queda lejos).
const MUESTRAS_GIRO: f64 = 72.0;

/// Algo que puede chocar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cosa {
    Pieza(IdPieza),
    Tirador(IdTirador),
    /// Una pared o el zócalo de la habitación.
    Habitacion(Parte),
}

/// Una caja orientada: centro y tres semiejes perpendiculares (en el modelo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caja {
    pub centro: DVec3,
    pub semiejes: [DVec3; 3],
}

impl Caja {
    pub fn de_pieza(p: &Pieza) -> Self {
        let r = p.transformacion.rotacion;
        let m = p.medidas.como_vector() * 0.5;
        Self {
            centro: p.transformacion.aplicar(m),
            semiejes: [r * DVec3::X * m.x, r * DVec3::Y * m.y, r * DVec3::Z * m.z],
        }
    }

    pub fn movida(&self, m: &Movimiento) -> Self {
        let centro = m.aplicar_punto(self.centro);
        Self {
            centro,
            semiejes: self.semiejes.map(|s| m.rotacion * s),
        }
    }

    /// La caja que la contiene, alineada con los ejes: (mínimo, máximo).
    fn alineada(&self) -> (DVec3, DVec3) {
        let e = self.semiejes.iter().map(|s| s.abs()).sum::<DVec3>();
        (self.centro - e, self.centro + e)
    }

    /// La forma de parry, con su pose relativa a `origen` (en f32 cerca del origen, para
    /// no perder precisión lejos).
    fn forma(&self, origen: DVec3) -> (Pose, Cuboid) {
        let largos = self.semiejes.map(DVec3::length);
        let ejes: [DVec3; 3] = std::array::from_fn(|i| {
            if largos[i] > 1e-9 {
                self.semiejes[i] / largos[i]
            } else {
                [DVec3::X, DVec3::Y, DVec3::Z][i]
            }
        });
        // Base de mano derecha (si no, la rotación no existe).
        let z = if ejes[0].cross(ejes[1]).dot(ejes[2]) < 0.0 {
            -ejes[2]
        } else {
            ejes[2]
        };
        let q = DQuat::from_mat3(&DMat3::from_cols(ejes[0], ejes[1], z)).normalize();
        let t = self.centro - origen;
        let pose = Pose::from_parts(
            Vector::new(t.x as f32, t.y as f32, t.z as f32),
            Rotation::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32),
        );
        let medio = largos.map(|l| ((l - ACHIQUE).max(0.01)) as f32);
        (pose, Cuboid::new(Vector::new(medio[0], medio[1], medio[2])))
    }
}

/// Si dos cajas (ya achicadas) se cruzan.
fn se_cruzan(a: &Caja, b: &Caja, origen: DVec3) -> bool {
    let (aa, ab) = a.alineada();
    let (ba, bb) = b.alineada();
    if aa.cmpgt(bb).any() || ba.cmpgt(ab).any() {
        return false;
    }
    let (pa, fa) = a.forma(origen);
    let (pb, fb) = b.forma(origen);
    query::intersection_test(&pa, &fa, &pb, &fb).is_ok_and(|r| r.intersecting)
}

/// Una pieza o un tirador, con su caja.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cuerpo {
    pub cosa: Cosa,
    pub caja: Caja,
}

/// El primer choque de un móvil al abrirse.
#[derive(Clone, Debug, PartialEq)]
pub struct Choque {
    pub movil: IdUnion,
    /// Las piezas o tiradores del móvil que chocan.
    pub propias: Vec<Cosa>,
    /// Contra qué chocan.
    pub contra: Vec<Cosa>,
    /// La apertura del choque (de 0 a 1).
    pub fraccion: f64,
    /// La apertura del choque en grados (puerta) o mm (cajón).
    pub valor: f64,
}

/// El recorrido del móvil en las unidades del barrido: grados o mm.
fn unidades(m: &Movil) -> f64 {
    match m.tipo {
        Tipo::Cajon { recorrido } => recorrido,
        Tipo::Puerta { apertura, .. } => apertura.to_degrees(),
    }
}

/// El primer choque de `movil` (con sus cuerpos `propios`, cerrados) contra los
/// `obstaculos`, abriéndolo desde cerrado hasta todo lo que da.
pub fn primer_choque(movil: &Movil, propios: &[Cuerpo], obstaculos: &[Cuerpo]) -> Option<Choque> {
    let total = unidades(movil);
    if propios.is_empty() || total <= 0.0 || !total.is_finite() {
        return None;
    }
    let origen = propios.iter().map(|c| c.caja.centro).sum::<DVec3>() / propios.len() as f64;
    // Lo que barre el móvil en todo su recorrido, para quedarse con los obstáculos
    // cercanos.
    let muestras = match movil.tipo {
        Tipo::Cajon { .. } => 1,
        Tipo::Puerta { apertura, .. } => {
            ((apertura / std::f64::consts::TAU * MUESTRAS_GIRO).ceil() as usize).max(1)
        }
    };
    let (mut min, mut max) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    let mut radio: f64 = 0.0;
    for k in 0..=muestras {
        let m = movil.movimiento(k as f64 / muestras as f64);
        for c in propios {
            let (a, b) = c.caja.movida(&m).alineada();
            min = min.min(a);
            max = max.max(b);
            if let Tipo::Puerta { pivote, .. } = movil.tipo {
                radio = radio.max(b.distance(pivote)).max(a.distance(pivote));
            }
        }
    }
    // Entre dos muestras, un punto a distancia r del eje se sale de la cuerda como mucho
    // r (1 − cos(medio paso)).
    let medio_paso = std::f64::consts::PI / MUESTRAS_GIRO;
    let margen = radio * (1.0 - medio_paso.cos()) + 1.0;
    let (min, max) = (min - margen, max + margen);
    // Los pares que pueden chocar: cerca y que no se tocan cerrados.
    let mut pares: Vec<(usize, usize)> = Vec::new();
    for (j, o) in obstaculos.iter().enumerate() {
        let (a, b) = o.caja.alineada();
        if a.cmpgt(max).any() || min.cmpgt(b).any() {
            continue;
        }
        for (i, p) in propios.iter().enumerate() {
            if !se_cruzan(&p.caja, &o.caja, origen) {
                pares.push((i, j));
            }
        }
    }
    if pares.is_empty() {
        return None;
    }
    let chocan = |f: f64| -> Vec<(usize, usize)> {
        let m = movil.movimiento(f);
        pares
            .iter()
            .copied()
            .filter(|&(i, j)| se_cruzan(&propios[i].caja.movida(&m), &obstaculos[j].caja, origen))
            .collect()
    };
    let pasos = (total / PASO).ceil().max(1.0) as usize;
    let mut antes = 0.0;
    for k in 1..=pasos {
        let f = (k as f64 / pasos as f64).min(1.0);
        if chocan(f).is_empty() {
            antes = f;
            continue;
        }
        // Bisección entre el último paso libre y el primero que choca.
        let (mut libre, mut choca) = (antes, f);
        while (choca - libre) * total > PRECISION {
            let medio = (libre + choca) / 2.0;
            if chocan(medio).is_empty() {
                libre = medio;
            } else {
                choca = medio;
            }
        }
        let en = chocan(choca);
        let propias: BTreeSet<Cosa> = en.iter().map(|&(i, _)| propios[i].cosa).collect();
        let contra: BTreeSet<Cosa> = en.iter().map(|&(_, j)| obstaculos[j].cosa).collect();
        return Some(Choque {
            movil: movil.union,
            propias: propias.into_iter().collect(),
            contra: contra.into_iter().collect(),
            fraccion: choca,
            valor: choca * total,
        });
    }
    None
}

/// Las piezas visibles y los tiradores del proyecto, cada uno movido según la apertura de
/// su móvil (los que no están en `aperturas`, cerrados).
fn todos(
    proyecto: &Proyecto,
    moviles: &Moviles,
    aperturas: &BTreeMap<IdUnion, f64>,
) -> Vec<(Option<IdUnion>, Cuerpo)> {
    let mut de_pieza: BTreeMap<IdPieza, (IdUnion, Movimiento)> = BTreeMap::new();
    for m in &moviles.moviles {
        let f = aperturas.get(&m.union).copied().unwrap_or(0.0);
        for p in &m.piezas {
            de_pieza.insert(*p, (m.union, m.movimiento(f)));
        }
    }
    let mut v = Vec::new();
    for p in proyecto.piezas_visibles() {
        let mov = de_pieza.get(&p.id);
        let caja = Caja::de_pieza(p);
        v.push((
            mov.map(|m| m.0),
            Cuerpo {
                cosa: Cosa::Pieza(p.id),
                caja: mov.map_or(caja, |m| caja.movida(&m.1)),
            },
        ));
    }
    for t in proyecto.tiradores.values() {
        let Some(p) = proyecto.pieza(t.pieza).filter(|p| proyecto.se_ve(p)) else {
            continue;
        };
        let (centro, semiejes) = t.caja(p);
        let caja = Caja { centro, semiejes };
        let mov = de_pieza.get(&t.pieza);
        v.push((
            mov.map(|m| m.0),
            Cuerpo {
                cosa: Cosa::Tirador(t.id),
                caja: mov.map_or(caja, |m| caja.movida(&m.1)),
            },
        ));
    }
    v
}

/// Las paredes y el zócalo de la habitación visible, como obstáculos.
fn habitacion(proyecto: &Proyecto) -> Vec<Cuerpo> {
    let Some(h) = proyecto.habitacion.as_ref().filter(|h| h.visible) else {
        return Vec::new();
    };
    h.cajas()
        .into_iter()
        .filter(|c| c.parte != Parte::Piso)
        .map(|c| {
            let m = (c.max - c.min) * 0.5;
            Cuerpo {
                cosa: Cosa::Habitacion(c.parte),
                caja: Caja {
                    centro: (c.min + c.max) * 0.5,
                    semiejes: [DVec3::X * m.x, DVec3::Y * m.y, DVec3::Z * m.z],
                },
            }
        })
        .collect()
}

/// Las piezas unidas a las del móvil por alguna unión (la del herraje, por ejemplo): se
/// tocan a propósito.
fn unidas(proyecto: &Proyecto, movil: &Movil) -> BTreeSet<IdPieza> {
    let mut s = BTreeSet::new();
    for id in &movil.piezas {
        for u in proyecto.uniones_de(*id) {
            if let Some(o) = u.otra(*id) {
                s.insert(o);
            }
        }
    }
    s.insert(movil.cuerpo);
    s
}

/// Los cuerpos de `movil` (cerrado) y los obstáculos, con los demás móviles según
/// `aperturas`.
pub fn cuerpos(
    proyecto: &Proyecto,
    moviles: &Moviles,
    movil: &Movil,
    aperturas: &BTreeMap<IdUnion, f64>,
) -> (Vec<Cuerpo>, Vec<Cuerpo>) {
    let mut otras = aperturas.clone();
    otras.remove(&movil.union);
    let unidas = unidas(proyecto, movil);
    let mut propios = Vec::new();
    let mut obstaculos = Vec::new();
    for (de, c) in todos(proyecto, moviles, &otras) {
        if de == Some(movil.union) {
            propios.push(c);
            continue;
        }
        let ignorar = match c.cosa {
            Cosa::Pieza(id) => unidas.contains(&id),
            Cosa::Tirador(_) | Cosa::Habitacion(_) => false,
        };
        if !ignorar {
            obstaculos.push(c);
        }
    }
    obstaculos.extend(habitacion(proyecto));
    (propios, obstaculos)
}

/// El primer choque de un móvil, con los demás según `aperturas`.
pub fn choque_de(
    proyecto: &Proyecto,
    moviles: &Moviles,
    movil: &Movil,
    aperturas: &BTreeMap<IdUnion, f64>,
) -> Option<Choque> {
    let (propios, obstaculos) = cuerpos(proyecto, moviles, movil, aperturas);
    primer_choque(movil, &propios, &obstaculos)
}

/// El barrido: el primer choque de cada móvil, abierto solo, con el resto cerrado.
pub fn barrido(proyecto: &Proyecto, moviles: &Moviles) -> Vec<Choque> {
    let cerrados = BTreeMap::new();
    moviles
        .moviles
        .iter()
        .filter_map(|m| choque_de(proyecto, moviles, m, &cerrados))
        .collect()
}

/// Lo que choca ahora, con los móviles abiertos según `aperturas`: las cosas de cada
/// móvil abierto que se cruzan con otra (sin contar los pares que ya se tocan con todo
/// cerrado). Para pintarlas de rojo mientras se prueba.
pub fn chocando(
    proyecto: &Proyecto,
    moviles: &Moviles,
    aperturas: &BTreeMap<IdUnion, f64>,
) -> BTreeSet<Cosa> {
    let mut rojas = BTreeSet::new();
    let abiertos: Vec<&Movil> = moviles
        .moviles
        .iter()
        .filter(|m| aperturas.get(&m.union).is_some_and(|f| *f > 0.0))
        .collect();
    if abiertos.is_empty() {
        return rojas;
    }
    let ahora = todos(proyecto, moviles, aperturas);
    let cerrado = todos(proyecto, moviles, &BTreeMap::new());
    let paredes = habitacion(proyecto);
    for m in abiertos {
        let unidas = unidas(proyecto, m);
        let propios: Vec<usize> = (0..ahora.len())
            .filter(|&i| ahora[i].0 == Some(m.union))
            .collect();
        for &i in &propios {
            for j in 0..ahora.len() {
                if ahora[j].0 == Some(m.union) {
                    continue;
                }
                if let Cosa::Pieza(id) = ahora[j].1.cosa
                    && unidas.contains(&id)
                {
                    continue;
                }
                let origen = ahora[i].1.caja.centro;
                if se_cruzan(&ahora[i].1.caja, &ahora[j].1.caja, origen)
                    && !se_cruzan(&cerrado[i].1.caja, &cerrado[j].1.caja, origen)
                {
                    rojas.insert(ahora[i].1.cosa);
                    rojas.insert(ahora[j].1.cosa);
                }
            }
            for w in &paredes {
                let origen = ahora[i].1.caja.centro;
                if se_cruzan(&ahora[i].1.caja, &w.caja, origen)
                    && !se_cruzan(&cerrado[i].1.caja, &w.caja, origen)
                {
                    rojas.insert(ahora[i].1.cosa);
                }
            }
        }
    }
    rojas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caja(min: [f64; 3], max: [f64; 3]) -> Caja {
        let (a, b) = (DVec3::from(min), DVec3::from(max));
        let m = (b - a) * 0.5;
        Caja {
            centro: (a + b) * 0.5,
            semiejes: [DVec3::X * m.x, DVec3::Y * m.y, DVec3::Z * m.z],
        }
    }

    #[test]
    fn la_puerta_choca_con_el_tirador_del_cajon_de_al_lado() {
        // Vista de arriba. Puerta de 400 × 18 (x de 0 a 400, y de −18 a 0), con las
        // bisagras en x = 0: gira alrededor del eje vertical por (0, −18), hacia −Y, hasta
        // 170°. A la izquierda, el frente del cajón de al lado tiene un tirador horizontal
        // que sobresale 35 mm: x de −200 a −52, y de −53 a −18.
        //
        // Pasados los 90°, la puerta se acuesta sobre el frente vecino. Con φ = 180° − θ,
        // su cara de afuera es la recta que sale del pivote con pendiente tan φ hacia la
        // izquierda y abajo, y la puerta queda debajo de esa recta. La toca primero la
        // esquina del tirador más cerca del pivote y más afuera, (−52, −53): está 52 a la
        // izquierda y 35 más afuera que el pivote, así que tan φ = 35 / 52, φ = 33,94° y
        // θ = 146,06°. Con las cajas achicadas 0,25 mm, la esquina queda 52,25 a la
        // izquierda y 34,75 más afuera, y la cara de la puerta 0,25 más adentro: el choque
        // es cuando la esquina está a 0,25 de la recta, 52,25 sen θ − 34,75 cos θ = 0,25,
        // que da θ = 146,61°.
        let puerta = Movil {
            union: IdUnion(1),
            piezas: vec![IdPieza(1)],
            cuerpo: IdPieza(9),
            afuera: DVec3::NEG_Y,
            tipo: Tipo::Puerta {
                pivote: DVec3::new(0.0, -18.0, 0.0),
                eje: DVec3::Z,
                apertura: 170f64.to_radians(),
                signo: -1.0,
            },
        };
        let propios = [Cuerpo {
            cosa: Cosa::Pieza(IdPieza(1)),
            caja: caja([0.0, -18.0, 0.0], [400.0, 0.0, 600.0]),
        }];
        let obstaculos = [
            Cuerpo {
                cosa: Cosa::Tirador(IdTirador(7)),
                caja: caja([-200.0, -53.0, 280.0], [-52.0, -18.0, 292.0]),
            },
            // El frente del cajón vecino, al ras de la puerta: no se toca hasta los 180°.
            Cuerpo {
                cosa: Cosa::Pieza(IdPieza(2)),
                caja: caja([-600.0, -18.0, 0.0], [-2.0, 0.0, 600.0]),
            },
        ];
        let c = primer_choque(&puerta, &propios, &obstaculos)
            .unwrap_or_else(|| panic!("tiene que chocar"));
        assert_eq!(c.contra, vec![Cosa::Tirador(IdTirador(7))]);
        assert!((c.valor - 146.61).abs() <= PRECISION, "{}", c.valor);
        // Con una bisagra de 110° no llega.
        let mut corta = puerta.clone();
        corta.tipo = Tipo::Puerta {
            pivote: DVec3::new(0.0, -18.0, 0.0),
            eje: DVec3::Z,
            apertura: 110f64.to_radians(),
            signo: -1.0,
        };
        assert!(primer_choque(&corta, &propios, &obstaculos).is_none());
    }

    #[test]
    fn el_cajon_choca_con_una_pieza_de_adelante() {
        // Cajón con el frente en y de −18 a 0, que sale 400 mm hacia −Y. Adelante hay un
        // tablero en y de −150 a −130. El frente lo toca al salir 130 − 18 = 112 mm; con
        // las dos cajas achicadas 0,25 mm, a los 112,5 mm.
        let cajon = Movil {
            union: IdUnion(1),
            piezas: vec![IdPieza(1)],
            cuerpo: IdPieza(9),
            afuera: DVec3::NEG_Y,
            tipo: Tipo::Cajon { recorrido: 400.0 },
        };
        let propios = [Cuerpo {
            cosa: Cosa::Pieza(IdPieza(1)),
            caja: caja([0.0, -18.0, 0.0], [500.0, 0.0, 200.0]),
        }];
        let obstaculos = [Cuerpo {
            cosa: Cosa::Pieza(IdPieza(2)),
            caja: caja([100.0, -150.0, 50.0], [300.0, -130.0, 900.0]),
        }];
        let c = primer_choque(&cajon, &propios, &obstaculos)
            .unwrap_or_else(|| panic!("tiene que chocar"));
        assert!((c.valor - 112.5).abs() <= PRECISION, "{}", c.valor);
        assert!((c.fraccion - 112.5 / 400.0).abs() < 1e-3);
    }

    #[test]
    fn lo_que_se_toca_cerrado_no_cuenta() {
        // El mismo cajón con una pieza que ya se cruza con el frente cerrado.
        let cajon = Movil {
            union: IdUnion(1),
            piezas: vec![IdPieza(1)],
            cuerpo: IdPieza(9),
            afuera: DVec3::NEG_Y,
            tipo: Tipo::Cajon { recorrido: 400.0 },
        };
        let propios = [Cuerpo {
            cosa: Cosa::Pieza(IdPieza(1)),
            caja: caja([0.0, -18.0, 0.0], [500.0, 0.0, 200.0]),
        }];
        let obstaculos = [Cuerpo {
            cosa: Cosa::Pieza(IdPieza(2)),
            caja: caja([100.0, -30.0, 50.0], [300.0, -10.0, 900.0]),
        }];
        assert!(primer_choque(&cajon, &propios, &obstaculos).is_none());
    }

    #[test]
    fn la_puerta_choca_con_la_pared() {
        // La puerta del primer test (400 de ancho, bisagras en x = 0, gira hacia −Y) con
        // una pared a la izquierda, con la cara interior en x = −100. Pasados los 90°, lo
        // más a la izquierda de la puerta es su esquina de afuera, a 400 cos θ: toca la
        // pared cuando 400 cos θ = −100, θ = 104,48°. Con las cajas achicadas 0,25 mm, la
        // esquina está a (399,75; 0,25) del pivote y la cara de la pared en x = −100,25:
        // 399,75 cos θ + 0,25 sen θ = −100,25 da θ = 104,56°.
        use nucleo::habitacion::{Habitacion, Lado};
        let mut p = Proyecto::nuevo();
        p.habitacion = Some(Habitacion {
            visible: true,
            origen: [-100.0, -1000.0],
            ancho: 2000.0,
            profundidad: 1000.0,
            alto: 2500.0,
            espesor: 150.0,
            paredes: [false, true, false, false],
            piso: true,
            zocalo_alto: 0.0,
            zocalo_espesor: 10.0,
            aberturas: Vec::new(),
        });
        let paredes = habitacion(&p);
        assert_eq!(paredes.len(), 1, "el piso no es obstáculo");
        assert_eq!(
            paredes[0].cosa,
            Cosa::Habitacion(Parte::Pared(Lado::Izquierda))
        );
        let puerta = Movil {
            union: IdUnion(1),
            piezas: vec![IdPieza(1)],
            cuerpo: IdPieza(9),
            afuera: DVec3::NEG_Y,
            tipo: Tipo::Puerta {
                pivote: DVec3::new(0.0, -18.0, 0.0),
                eje: DVec3::Z,
                apertura: 170f64.to_radians(),
                signo: -1.0,
            },
        };
        let propios = [Cuerpo {
            cosa: Cosa::Pieza(IdPieza(1)),
            caja: caja([0.0, -18.0, 0.0], [400.0, 0.0, 600.0]),
        }];
        let c = primer_choque(&puerta, &propios, &paredes)
            .unwrap_or_else(|| panic!("tiene que chocar"));
        assert!((c.valor - 104.56).abs() <= PRECISION, "{}", c.valor);
        // Apagada, la habitación no choca.
        if let Some(h) = &mut p.habitacion {
            h.visible = false;
        }
        assert!(habitacion(&p).is_empty());
    }
}
