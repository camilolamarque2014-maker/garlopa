//! Resistencia de las uniones (especificación 6.4): cuánta fuerza le llega a cada unión y
//! cuánta aguanta, con un semáforo.
//!
//! **Fuerzas** (todas verticales, el peso de lo que sostiene la unión):
//! - Las reacciones de la flexión ([`crate::flexion`]): cada apoyo de una pieza cargada le
//!   pasa su reacción a las uniones que lo forman, repartida en partes iguales.
//! - El peso de cada cajón (sus piezas y lo que se le cargó) en sus correderas.
//! - El peso de cada puerta (sus piezas y lo que se le cargó) en sus bisagras.
//!
//! **Por contacto:** si la pieza cargada se apoya en la otra (la otra está debajo, o la
//! sostiene una ranura de estante), la carga pasa por contacto y la unión casi no trabaja.
//!
//! **Capacidades** (solo con un dato con fuente; si no, «sin dato»):
//! - Soportes de estante (sistema 32): la carga declarada por Häfele para cada soporte,
//!   por la cantidad de soportes de la unión.
//! - Correderas: la carga declarada por Accuride para el par, repartida entre las
//!   correderas del cajón.
//! - Bisagras: el peso de puerta que Blum admite para esa cantidad de bisagras.
//!
//! Son cargas **declaradas por el fabricante**, que ya traen su margen: el semáforo es
//! verde si la fuerza no pasa de lo declarado y rojo si pasa. (El amarillo, entre factor
//! de seguridad 3 y 2, es para capacidades de rotura, que todavía no hay para el corte de
//! estas uniones.) Las demás uniones (tarugos, tornillos, minifix, ensambles) tienen datos
//! de extracción y de momento, pero no de corte: dicen «sin dato».

use std::collections::{BTreeMap, HashMap};

use nucleo::union::{Parametros, TipoUnion};
use nucleo::{IdMaterial, IdPieza, IdUnion, Proyecto};

use crate::cinematica::Moviles;
use crate::flexion::{GRAVEDAD, ResultadoPieza, Semaforo};

/// Lo que hace falta de los datos (todo con fuente; `None` si falta).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosUniones {
    /// kg/m³ de cada material, para pesar puertas y cajones.
    pub densidades: HashMap<IdMaterial, f64>,
    /// Carga declarada de un soporte de estante (N).
    pub soporte_n: Option<f64>,
    /// Carga declarada de un par de correderas (kg).
    pub correderas_par_kg: Option<f64>,
    /// Peso máximo de puerta (kg) para cada cantidad de bisagras de la tabla del
    /// fabricante (cantidad, kg).
    pub bisagras_kg: Vec<(u32, f64)>,
}

impl DatosUniones {
    /// El peso de puerta de la fila con más bisagras que no pase de `cantidad`.
    fn peso_max_puerta_kg(&self, cantidad: u32) -> Option<f64> {
        self.bisagras_kg
            .iter()
            .filter(|(n, _)| *n <= cantidad)
            .max_by_key(|(n, _)| *n)
            .map(|(_, kg)| *kg)
    }
}

/// De dónde le llega la fuerza a una unión.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origen {
    /// Una pieza cargada que se apoya en ella.
    Pieza(IdPieza),
    /// El cajón (por la unión que lo define).
    Cajon(IdUnion),
    /// La puerta (por la unión de sus bisagras).
    Puerta(IdUnion),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Estado {
    /// No le llega ninguna fuerza.
    SinCarga,
    /// La carga pasa por contacto (la pieza cargada se apoya en la otra).
    PorContacto,
    /// No hay una capacidad con fuente para esta unión y este esfuerzo.
    SinDato,
    /// Una pieza de la puerta o del cajón no tiene densidad: no se pudo pesar.
    SinPeso,
    Calculada {
        /// Lo que aguanta (N).
        capacidad_n: f64,
        /// Fuerza / capacidad.
        uso: f64,
        semaforo: Semaforo,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResultadoUnion {
    pub union: IdUnion,
    pub tipo: TipoUnion,
    /// La fuerza vertical que tiene que sostener la unión (N), sin lo que pasa por
    /// contacto.
    pub fuerza_n: f64,
    /// De dónde viene la fuerza.
    pub origenes: Vec<Origen>,
    pub estado: Estado,
}

impl ResultadoUnion {
    pub fn semaforo(&self) -> Option<Semaforo> {
        match self.estado {
            Estado::Calculada { semaforo, .. } => Some(semaforo),
            Estado::PorContacto => Some(Semaforo::Verde),
            _ => None,
        }
    }
}

/// Lo que se va juntando de cada unión.
#[derive(Default)]
struct Suma {
    fuerza: f64,
    por_contacto: bool,
    origenes: Vec<Origen>,
    /// Lo que aguanta, si se sabe por el móvil (correderas y bisagras).
    capacidad: Option<f64>,
    sin_peso: bool,
}

/// Fuerza contra capacidad declarada: verde si no la pasa, rojo si la pasa.
pub fn contra_declarada(fuerza_n: f64, capacidad_n: f64) -> Estado {
    let uso = if capacidad_n > 0.0 {
        fuerza_n / capacidad_n
    } else {
        f64::INFINITY
    };
    Estado::Calculada {
        capacidad_n,
        uso,
        semaforo: if uso <= 1.0 {
            Semaforo::Verde
        } else {
            Semaforo::Rojo
        },
    }
}

/// La resistencia de todas las uniones del proyecto.
pub fn uniones(
    proyecto: &Proyecto,
    flexion: &[ResultadoPieza],
    moviles: &Moviles,
    datos: &DatosUniones,
) -> Vec<ResultadoUnion> {
    let mut sumas: BTreeMap<IdUnion, Suma> = BTreeMap::new();

    // Las reacciones de las piezas cargadas.
    for r in flexion {
        let Ok(c) = &r.resultado else { continue };
        for reaccion in &c.reacciones {
            let Some(apoyo) = c.apoyos.iter().min_by(|a, b| {
                (a.x - reaccion.x)
                    .abs()
                    .total_cmp(&(b.x - reaccion.x).abs())
            }) else {
                continue;
            };
            if apoyo.uniones.is_empty() {
                continue;
            }
            let parte = reaccion.fuerza.abs() / apoyo.uniones.len() as f64;
            for u in &apoyo.uniones {
                let s = sumas.entry(u.union).or_default();
                if u.por_contacto {
                    s.por_contacto = true;
                } else {
                    s.fuerza += parte;
                }
                if !s.origenes.contains(&Origen::Pieza(r.pieza)) {
                    s.origenes.push(Origen::Pieza(r.pieza));
                }
            }
        }
    }

    // El peso de puertas y cajones.
    for m in &moviles.moviles {
        let (kg, sin_peso) = peso_kg(proyecto, &m.piezas, &datos.densidades);
        let peso = kg * GRAVEDAD;
        if m.es_cajon() {
            // Las correderas del cajón: las que tienen una pieza que se mueve.
            let correderas: Vec<IdUnion> = proyecto
                .uniones
                .values()
                .filter(|u| {
                    u.tipo() == TipoUnion::Correderas
                        && u.piezas.iter().any(|p| m.piezas.contains(p))
                })
                .map(|u| u.id)
                .collect();
            let n = correderas.len().max(1) as f64;
            for id in correderas {
                let s = sumas.entry(id).or_default();
                s.fuerza += peso / n;
                s.origenes.push(Origen::Cajon(m.union));
                s.sin_peso |= sin_peso;
                // El par aguanta lo declarado: cada corredera, la mitad.
                s.capacidad = datos.correderas_par_kg.map(|kg| kg * GRAVEDAD / 2.0);
            }
        } else {
            let cantidad = match proyecto.uniones.get(&m.union).map(|u| &u.parametros) {
                Some(Parametros::Bisagras { cantidad, .. }) => *cantidad,
                _ => 0,
            };
            let s = sumas.entry(m.union).or_default();
            s.fuerza += peso;
            s.origenes.push(Origen::Puerta(m.union));
            s.sin_peso |= sin_peso;
            s.capacidad = datos.peso_max_puerta_kg(cantidad).map(|kg| kg * GRAVEDAD);
        }
    }

    proyecto
        .uniones
        .values()
        .map(|u| {
            let s = sumas.remove(&u.id).unwrap_or_default();
            let estado = if s.sin_peso {
                Estado::SinPeso
            } else if s.fuerza <= 0.0 {
                if s.por_contacto {
                    Estado::PorContacto
                } else {
                    Estado::SinCarga
                }
            } else {
                match s.capacidad.or_else(|| capacidad_de(&u.parametros, datos)) {
                    Some(c) => contra_declarada(s.fuerza, c),
                    None => Estado::SinDato,
                }
            };
            ResultadoUnion {
                union: u.id,
                tipo: u.tipo(),
                fuerza_n: s.fuerza,
                origenes: s.origenes,
                estado,
            }
        })
        .collect()
}

/// Lo que aguanta al corte una unión que sostiene una pieza cargada (N), si hay dato.
fn capacidad_de(parametros: &Parametros, datos: &DatosUniones) -> Option<f64> {
    match parametros {
        Parametros::Sistema32 { cantidad, .. } => datos.soporte_n.map(|n| n * f64::from(*cantidad)),
        _ => None,
    }
}

/// El peso de unas piezas (kg) con lo que tienen cargado, y si a alguna le falta la
/// densidad.
fn peso_kg(
    proyecto: &Proyecto,
    piezas: &[IdPieza],
    densidades: &HashMap<IdMaterial, f64>,
) -> (f64, bool) {
    let mut kg = 0.0;
    let mut sin_peso = false;
    for id in piezas {
        let Some(p) = proyecto.pieza(*id) else {
            continue;
        };
        match densidades.get(&p.material) {
            Some(d) => {
                kg += d * p.medidas.largo * p.medidas.ancho * p.medidas.espesor * 1e-9;
            }
            None => sin_peso = true,
        }
    }
    kg += proyecto
        .cargas
        .values()
        .filter(|c| piezas.contains(&c.pieza))
        .map(|c| c.kg())
        .sum::<f64>();
    (kg, sin_peso)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flexion::{Propiedades, flexion};
    use glam::DVec3;
    use nucleo::Pieza;
    use nucleo::carga::{Carga, IdCarga, TipoCarga};
    use nucleo::union::Union;

    const MATERIAL: &str = "prueba";

    fn caja(id: u64, origen: DVec3, ejes: [DVec3; 3], tamanos: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            origen,
            ejes,
            tamanos,
            IdMaterial::from(MATERIAL),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    /// Dos laterales y un estante de 800 × 250 × 18 a 300 mm del piso, sobre soportes
    /// del sistema 32 (`soportes` por lado), con `kg` repartidos.
    fn estante(soportes: u32, kg: f64) -> Proyecto {
        let mut p = Proyecto::nuevo();
        let lateral = [DVec3::Y, DVec3::Z, DVec3::X];
        for pieza in [
            caja(1, DVec3::ZERO, lateral, [250.0, 700.0, 18.0]),
            caja(
                2,
                DVec3::new(818.0, 0.0, 0.0),
                lateral,
                [250.0, 700.0, 18.0],
            ),
            caja(
                3,
                DVec3::new(18.0, 0.0, 300.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [800.0, 250.0, 18.0],
            ),
        ] {
            p.piezas.insert(pieza.id, pieza);
        }
        for lado in [1, 2] {
            let u = Union {
                id: IdUnion(lado),
                piezas: [IdPieza(lado), IdPieza(3)],
                parametros: Parametros::Sistema32 {
                    cantidad: soportes,
                    margen: 37.0,
                    diametro: 5.0,
                    profundidad: 12.0,
                    largo_soporte: 16.0,
                    hilera: 0,
                    paso: 32.0,
                },
                posiciones: None,
            };
            p.uniones.insert(u.id, u);
        }
        let c = Carga {
            id: IdCarga(1),
            pieza: IdPieza(3),
            tipo: TipoCarga::Distribuida { kg },
            sostenida: true,
            nombre: String::new(),
        };
        p.cargas.insert(c.id, c);
        p
    }

    fn calcular(p: &Proyecto) -> Vec<ResultadoUnion> {
        // Sin densidad: la flexión no suma el peso propio y la cuenta queda redonda.
        let materiales = HashMap::from([(
            IdMaterial::from(MATERIAL),
            Propiedades {
                moe: Some(3000.0),
                mor: Some(15.0),
                sin_veta: true,
                ..Propiedades::default()
            },
        )]);
        let f = flexion(p, &materiales);
        let datos = DatosUniones {
            soporte_n: Some(196.2),
            ..DatosUniones::default()
        };
        uniones(p, &f, &Moviles::default(), &datos)
    }

    /// 40 kg repartidos en un estante simplemente apoyado: cada lado sostiene la mitad,
    /// 20 kg × 9,81 = 196,2 N. Con 2 soportes por lado aguanta 2 × 196,2 = 392,4 N (Häfele:
    /// 80 kg los 4): usa el 50 %, verde.
    #[test]
    fn estante_sobre_dos_soportes_por_lado() {
        let r = calcular(&estante(2, 40.0));
        assert_eq!(r.len(), 2);
        for u in &r {
            assert!((u.fuerza_n - 196.2).abs() < 1e-6, "{}", u.fuerza_n);
            assert_eq!(u.origenes, vec![Origen::Pieza(IdPieza(3))]);
            match u.estado {
                Estado::Calculada {
                    capacidad_n,
                    uso,
                    semaforo,
                } => {
                    assert!((capacidad_n - 392.4).abs() < 1e-9);
                    assert!((uso - 0.5).abs() < 1e-9);
                    assert_eq!(semaforo, Semaforo::Verde);
                }
                otro => panic!("{otro:?}"),
            }
        }
    }

    /// Con 50 kg y un soporte por lado: 25 × 9,81 = 245,25 N contra 196,2: usa el 125 %,
    /// rojo.
    #[test]
    fn un_soporte_por_lado_no_alcanza() {
        let r = calcular(&estante(1, 50.0));
        for u in &r {
            match u.estado {
                Estado::Calculada { uso, semaforo, .. } => {
                    assert!((uso - 1.25).abs() < 1e-9, "{uso}");
                    assert_eq!(semaforo, Semaforo::Rojo);
                }
                otro => panic!("{otro:?}"),
            }
        }
    }

    /// Con tarugos no hay un dato de corte con fuente: la fuerza se calcula igual, pero la
    /// unión dice «sin dato». Una unión que no sostiene nada, «sin carga».
    #[test]
    fn sin_dato_y_sin_carga() {
        let mut p = estante(2, 40.0);
        if let Some(u) = p.uniones.get_mut(&IdUnion(1)) {
            u.parametros = Parametros::Tarugos {
                cantidad: 3,
                diametro: 8.0,
                largo: 35.0,
                margen: 32.0,
                profundidad_base: 12.0,
                holgura: 1.0,
            };
        }
        p.cargas.clear();
        let sin_cargas = calcular(&p);
        assert!(sin_cargas.iter().all(|u| u.estado == Estado::SinCarga));
        let mut p = estante(2, 40.0);
        if let Some(u) = p.uniones.get_mut(&IdUnion(1)) {
            u.parametros = Parametros::Tarugos {
                cantidad: 3,
                diametro: 8.0,
                largo: 35.0,
                margen: 32.0,
                profundidad_base: 12.0,
                holgura: 1.0,
            };
        }
        let r = calcular(&p);
        assert_eq!(r[0].estado, Estado::SinDato);
        assert!((r[0].fuerza_n - 196.2).abs() < 1e-6);
    }

    /// Un estante apoyado encima de un listón (el listón termina justo debajo): la carga
    /// pasa por contacto.
    #[test]
    fn apoyado_encima_pasa_por_contacto() {
        let mut p = estante(2, 40.0);
        // Los laterales se cortan a la altura del estante: quedan debajo.
        for id in [1, 2] {
            if let Some(l) = p.piezas.get_mut(&IdPieza(id)) {
                // El alto (700) es la medida más larga.
                l.medidas.largo = 300.0;
            }
        }
        let r = calcular(&p);
        for u in &r {
            assert_eq!(u.estado, Estado::PorContacto);
            assert_eq!(u.fuerza_n, 0.0);
        }
    }

    #[test]
    fn peso_de_puerta_segun_la_cantidad_de_bisagras() {
        let datos = DatosUniones {
            bisagras_kg: vec![(2, 6.8), (3, 13.6)],
            ..DatosUniones::default()
        };
        assert_eq!(datos.peso_max_puerta_kg(1), None);
        assert_eq!(datos.peso_max_puerta_kg(2), Some(6.8));
        assert_eq!(datos.peso_max_puerta_kg(4), Some(13.6));
    }
}
