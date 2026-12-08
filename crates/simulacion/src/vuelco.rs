//! Estabilidad y vuelco del mueble (especificación 6.2).
//!
//! - **Centro de masa:** densidad × volumen de cada pieza visible (la caja llena; los
//!   agujeros y los herrajes no se cuentan: no hay datos de masa de los herrajes), más las
//!   cargas de uso y la carga del cajón si el escenario las pide.
//! - **Polígono de apoyo:** la envolvente convexa de las esquinas de abajo de las piezas que
//!   tocan el piso (el punto más bajo del mueble).
//! - **Vuelca** si la vertical del centro de masa cae fuera del polígono, o si la fuerza
//!   horizontal del escenario 4 le gana al peso. Para cada borde del polígono el peso
//!   sostiene con un momento `P · d` (d: distancia horizontal del centro de masa al borde)
//!   y la fuerza vuelca con `F · h` (h: altura de la fuerza sobre el piso). El margen es
//!   `d − F · h / P` en el borde más desfavorable.
//! - **Fuerza que lo vuelca:** la fuerza horizontal arriba que falta para volcarlo,
//!   `F = P · margen / h`.
//! - **Ángulo crítico:** cuánto hay que inclinarlo para que el centro de masa pase por
//!   encima del borde, `atan(d / z)` (z: altura del centro de masa sobre el piso).
//!
//! Escenarios (seleccionables y combinables): mueble vacío (ninguno marcado), cajones y
//! puertas abiertos, carga en el cajón abierto, fuerza horizontal arriba y cargas de uso.
//!
//! - **Cajones y puertas** ([`crate::cinematica`]): los cajones salen todo lo que da la
//!   corredera y las puertas giran 90° (6.2), aunque su bisagra abra más. Se mueven solo
//!   para el cálculo: el modelo no cambia.
//! - **Carga en el cajón:** la del ensayo ASTM F2057-23 (con fuente en
//!   `data/simulacion.json`), colgada del frente del cajón abierto que más lo hace volcar.
//!   Como en el ensayo, abre todos los cajones y puertas aunque el escenario 2 no esté
//!   marcado. El ensayo además inclina el mueble con un taco de 10,9 mm bajo las patas de
//!   atrás: eso no se simula.
//! - **Fuerza arriba:** la del ensayo ASTM F2057-23, en el borde de arriba del mueble pero
//!   no más alto que 1422 mm, en la dirección más desfavorable.
//! - **Anclaje:** con un anclaje a la pared el mueble no vuelca; igual se calcula el margen.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use nucleo::carga::TipoCarga;
use nucleo::pieza::Movimiento;
use nucleo::{IdMaterial, IdPieza, Pieza, Proyecto};

use crate::cinematica;
use crate::flexion::GRAVEDAD;

/// Una esquina que está a menos de esto (mm) del punto más bajo toca el piso.
const TOLERANCIA_PISO: f64 = 0.5;
/// Altura máxima de la fuerza horizontal: 56 in = 1422 mm (ASTM F2057-23, ensayo 9.2.2,
/// según el resumen de la CPSC; ver `altura_fuerza` en `data/simulacion.json`).
pub const ALTURA_MAXIMA_FUERZA: f64 = 1422.0;
/// Ángulo de apertura de las puertas en el escenario 2 (6.2).
const APERTURA_PUERTA: f64 = std::f64::consts::FRAC_PI_2;

/// Qué escenarios se suman. Todos en `false` es el mueble vacío.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Escenarios {
    /// 2: todos los cajones abiertos y las puertas a 90°.
    pub abiertos: bool,
    /// 3: la carga del ensayo en el cajón abierto más desfavorable.
    pub carga_cajon: bool,
    /// 4: la fuerza horizontal del ensayo en el borde de arriba.
    pub fuerza_arriba: bool,
    /// 5: las cargas del usuario (herramienta Cargas).
    pub cargas_uso: bool,
}

/// Lo que el vuelco necesita de los datos y de los materiales.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DatosVuelco {
    /// kg/m³ de cada material que tiene el dato.
    pub densidades: HashMap<IdMaterial, f64>,
    /// La carga del cajón abierto (kg), si hay dato.
    pub carga_cajon_kg: Option<f64>,
    /// La fuerza horizontal arriba (N), si hay dato.
    pub fuerza_n: Option<f64>,
    /// Altura desde la que aplica el ensayo (mm), si hay dato.
    pub altura_minima_mm: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    NoVuelca,
    Vuelca,
    /// Tiene anclaje a la pared: no vuelca (aunque el cálculo diga que sí).
    Anclado,
}

/// Por qué no se pudo calcular.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SinCalcular {
    /// No hay piezas visibles.
    SinPiezas,
    /// Ninguna pieza visible tiene densidad.
    SinMasa,
    /// Lo que toca el piso no forma una superficie (una sola pieza de canto, un punto).
    SinApoyo,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aviso {
    /// Estas piezas no tienen densidad y no se contaron.
    SinDensidad(usize),
    /// El escenario de la carga en el cajón no tiene el dato.
    SinDatoCargaCajon,
    /// El escenario de la fuerza arriba no tiene el dato.
    SinDatoFuerza,
    /// El escenario de la carga en el cajón no encontró cajones con correderas.
    SinCajones,
    /// Puertas con bisagras de eje no vertical (rebatibles): no se abrieron.
    PuertaNoVertical(usize),
    /// Un cajón o puerta está unido con uniones fijas al cuerpo del mueble: no se movió.
    MovilTrabado(usize),
    /// El mueble es más bajo que la altura desde la que aplica el ensayo (mm).
    MasBajoQueElEnsayo(f64),
}

/// Un cajón o una puerta, con cómo se mueve en el escenario.
#[derive(Clone, Debug, PartialEq)]
pub struct Movil {
    pub piezas: Vec<IdPieza>,
    pub movimiento: Movimiento,
    pub es_cajon: bool,
    /// Hacia dónde sale (horizontal y unitario).
    pub afuera: DVec3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resultado {
    pub estado: Estado,
    /// Masa del mueble más lo que se le cargó (kg).
    pub masa_kg: f64,
    /// Centro de masa con el escenario.
    pub centro_masa: DVec3,
    /// La altura del piso (el punto más bajo del mueble).
    pub piso: f64,
    /// Alto del mueble (mm).
    pub alto: f64,
    /// El polígono de apoyo, en el plano del piso, en sentido antihorario.
    pub poligono: Vec<DVec2>,
    /// Distancia que le queda al centro de masa hasta el borde más desfavorable, ya
    /// descontada la fuerza del escenario (mm). Negativa: vuelca.
    pub margen: f64,
    /// El borde más desfavorable (dos puntos del polígono).
    pub borde: [DVec2; 2],
    /// Fuerza horizontal arriba que falta para volcarlo (N). 0 si ya vuelca.
    pub fuerza_vuelco_n: f64,
    /// Altura de esa fuerza sobre el piso (mm).
    pub altura_fuerza: f64,
    /// Cuánto hay que inclinarlo para que vuelque (grados). 0 si ya vuelca.
    pub angulo_critico: f64,
    /// Los cajones y puertas movidos por el escenario.
    pub moviles: Vec<Movil>,
    /// Dónde cuelga la carga del cajón, si el escenario la puso.
    pub carga_cajon: Option<DVec3>,
    pub avisos: Vec<Aviso>,
}

/// Calcula el vuelco del mueble (todas las piezas visibles) con los escenarios dados.
pub fn vuelco(
    proyecto: &Proyecto,
    datos: &DatosVuelco,
    escenarios: Escenarios,
) -> Result<Resultado, SinCalcular> {
    let visibles: Vec<&Pieza> = proyecto.piezas_visibles().collect();
    if visibles.is_empty() {
        return Err(SinCalcular::SinPiezas);
    }
    let mut avisos = Vec::new();

    // El piso y el polígono de apoyo, con el mueble como está dibujado.
    let piso = visibles
        .iter()
        .flat_map(|p| p.esquinas())
        .map(|e| e.z)
        .fold(f64::INFINITY, f64::min);
    let techo = visibles
        .iter()
        .flat_map(|p| p.esquinas())
        .map(|e| e.z)
        .fold(f64::NEG_INFINITY, f64::max);
    let alto = techo - piso;
    let abajo: Vec<DVec2> = visibles
        .iter()
        .flat_map(|p| p.esquinas())
        .filter(|e| e.z - piso <= TOLERANCIA_PISO)
        .map(|e| e.truncate())
        .collect();
    let poligono = envolvente(&abajo);
    if poligono.len() < 3 {
        return Err(SinCalcular::SinApoyo);
    }

    // Cajones y puertas.
    let abrir = escenarios.abiertos || escenarios.carga_cajon;
    let moviles = if abrir {
        moviles(proyecto, &mut avisos)
    } else {
        Vec::new()
    };
    let mut mov_de: HashMap<IdPieza, Movimiento> = HashMap::new();
    for m in &moviles {
        for id in &m.piezas {
            mov_de.insert(*id, m.movimiento);
        }
    }
    let mover = |id: IdPieza, punto: DVec3| match mov_de.get(&id) {
        Some(m) => m.aplicar_punto(punto),
        None => punto,
    };

    // Masa de las piezas.
    let mut masa = 0.0;
    let mut momento = DVec3::ZERO;
    let mut sin_densidad = 0;
    for p in &visibles {
        let Some(d) = datos.densidades.get(&p.material) else {
            sin_densidad += 1;
            continue;
        };
        let kg = d * p.volumen() * 1e-9;
        let centro = p.transformacion.aplicar(p.medidas.como_vector() * 0.5);
        masa += kg;
        momento += mover(p.id, centro) * kg;
    }
    if sin_densidad > 0 {
        avisos.push(Aviso::SinDensidad(sin_densidad));
    }
    if masa <= 0.0 {
        return Err(SinCalcular::SinMasa);
    }

    // Cargas de uso, en la pieza (o donde quedó la pieza si se movió).
    if escenarios.cargas_uso {
        for c in proyecto.cargas.values() {
            let Some(p) = proyecto.pieza(c.pieza).filter(|p| proyecto.se_ve(p)) else {
                continue;
            };
            let local = match c.tipo {
                TipoCarga::Distribuida { .. } => p.medidas.como_vector() * 0.5,
                TipoCarga::Puntual { local, .. } => local,
            };
            masa += c.kg();
            momento += mover(p.id, p.transformacion.aplicar(local)) * c.kg();
        }
    }

    let altura_fuerza = alto.min(ALTURA_MAXIMA_FUERZA);
    let fuerza = if escenarios.fuerza_arriba {
        if datos.fuerza_n.is_none() {
            avisos.push(Aviso::SinDatoFuerza);
        }
        datos.fuerza_n.unwrap_or(0.0)
    } else {
        0.0
    };

    // La carga del cajón: se prueba en cada cajón y se queda la peor.
    let base = Base {
        poligono: &poligono,
        fuerza,
        altura_fuerza,
    };
    let mut carga_cajon = None;
    let mut eval = base.evaluar(masa, momento);
    if escenarios.carga_cajon {
        match datos.carga_cajon_kg {
            None => avisos.push(Aviso::SinDatoCargaCajon),
            Some(kg) => {
                let puntos: Vec<DVec3> = moviles
                    .iter()
                    .filter(|m| m.es_cajon)
                    .filter_map(|m| frente_abierto(proyecto, m))
                    .collect();
                if puntos.is_empty() {
                    avisos.push(Aviso::SinCajones);
                }
                for punto in puntos {
                    let e = base.evaluar(masa + kg, momento + punto * kg);
                    if carga_cajon.is_none() || e.margen < eval.margen {
                        eval = e;
                        carga_cajon = Some(punto);
                    }
                }
                if carga_cajon.is_some() {
                    masa += kg;
                }
            }
        }
    }

    if let Some(minimo) = datos.altura_minima_mm
        && (escenarios.carga_cajon || escenarios.fuerza_arriba)
        && alto < minimo
    {
        avisos.push(Aviso::MasBajoQueElEnsayo(minimo));
    }

    let anclado = proyecto
        .anclajes
        .values()
        .any(|a| proyecto.pieza(a.pieza).is_some_and(|p| proyecto.se_ve(p)));
    let estado = if anclado {
        Estado::Anclado
    } else if eval.margen < 0.0 {
        Estado::Vuelca
    } else {
        Estado::NoVuelca
    };
    let peso = masa * GRAVEDAD;
    let fuerza_vuelco_n = if altura_fuerza > 0.0 {
        (peso * eval.margen / altura_fuerza).max(0.0)
    } else {
        0.0
    };
    let z = eval.centro.z - piso;
    let angulo_critico = if eval.distancia_cm > 0.0 && z > 0.0 {
        (eval.distancia_cm / z).atan().to_degrees()
    } else {
        0.0
    };
    Ok(Resultado {
        estado,
        masa_kg: masa,
        centro_masa: eval.centro,
        piso,
        alto,
        poligono,
        margen: eval.margen,
        borde: eval.borde,
        fuerza_vuelco_n,
        altura_fuerza,
        angulo_critico,
        moviles,
        carga_cajon,
        avisos,
    })
}

/// El polígono y la fuerza del escenario, para evaluar un centro de masa.
struct Base<'a> {
    poligono: &'a [DVec2],
    fuerza: f64,
    altura_fuerza: f64,
}

struct Evaluacion {
    centro: DVec3,
    margen: f64,
    borde: [DVec2; 2],
    /// La menor distancia del centro de masa a un borde (sin la fuerza).
    distancia_cm: f64,
}

impl Base<'_> {
    /// `masa` en kg y `momento` = Σ kg · posición.
    fn evaluar(&self, masa: f64, momento: DVec3) -> Evaluacion {
        let centro = momento / masa;
        let c = centro.truncate();
        // Lo que la fuerza le resta al brazo del peso: F · h / P.
        let resta = if self.fuerza > 0.0 {
            self.fuerza * self.altura_fuerza / (masa * GRAVEDAD)
        } else {
            0.0
        };
        let n = self.poligono.len();
        let mut margen = f64::INFINITY;
        let mut distancia_cm = f64::INFINITY;
        let mut borde = [DVec2::ZERO; 2];
        for i in 0..n {
            let a = self.poligono[i];
            let b = self.poligono[(i + 1) % n];
            let d = distancia_adentro(c, a, b);
            distancia_cm = distancia_cm.min(d);
            if d - resta < margen {
                margen = d - resta;
                borde = [a, b];
            }
        }
        Evaluacion {
            centro,
            margen,
            borde,
            distancia_cm,
        }
    }
}

/// Distancia de `p` a la recta del borde `a → b` de un polígono antihorario: positiva
/// hacia adentro.
fn distancia_adentro(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let d = b - a;
    let adentro = DVec2::new(-d.y, d.x).normalize_or_zero();
    (p - a).dot(adentro)
}

/// Envolvente convexa en sentido antihorario, sin puntos alineados (Andrew).
pub fn envolvente(puntos: &[DVec2]) -> Vec<DVec2> {
    let mut p: Vec<DVec2> = puntos.to_vec();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    p.dedup_by(|a, b| a.distance(*b) < 1e-6);
    if p.len() < 3 {
        return p;
    }
    let giro = |o: DVec2, a: DVec2, b: DVec2| (a - o).perp_dot(b - o);
    let mut casco: Vec<DVec2> = Vec::with_capacity(2 * p.len());
    for pasada in [p.clone(), p.iter().rev().copied().collect()] {
        let inicio = casco.len();
        for q in pasada {
            while casco.len() >= inicio + 2
                && giro(casco[casco.len() - 2], casco[casco.len() - 1], q) <= 1e-9
            {
                casco.pop();
            }
            casco.push(q);
        }
        casco.pop();
    }
    casco
}

/// Los cajones y puertas abiertos para el vuelco: los cajones todo afuera y las puertas a
/// 90° (6.2), con los avisos de lo que no se pudo abrir.
pub fn moviles(proyecto: &Proyecto, avisos: &mut Vec<Aviso>) -> Vec<Movil> {
    let m = cinematica::moviles(proyecto);
    if m.no_verticales > 0 {
        avisos.push(Aviso::PuertaNoVertical(m.no_verticales));
    }
    if m.trabados > 0 {
        avisos.push(Aviso::MovilTrabado(m.trabados));
    }
    m.moviles
        .into_iter()
        .map(|x| Movil {
            movimiento: x.girada(APERTURA_PUERTA),
            es_cajon: x.es_cajon(),
            afuera: x.afuera,
            piezas: x.piezas,
        })
        .collect()
}

/// El punto del frente de un cajón abierto: lo más afuera del cajón, al medio a lo ancho y
/// arriba.
fn frente_abierto(proyecto: &Proyecto, m: &Movil) -> Option<DVec3> {
    let esquinas: Vec<DVec3> = m
        .piezas
        .iter()
        .filter_map(|id| proyecto.pieza(*id))
        .flat_map(|p| p.esquinas())
        .map(|e| m.movimiento.aplicar_punto(e))
        .collect();
    if esquinas.is_empty() {
        return None;
    }
    let min = esquinas.iter().fold(DVec3::INFINITY, |a, e| a.min(*e));
    let max = esquinas.iter().fold(DVec3::NEG_INFINITY, |a, e| a.max(*e));
    let medio = (min + max) * 0.5;
    let afuera = esquinas
        .iter()
        .map(|e| e.dot(m.afuera))
        .fold(f64::NEG_INFINITY, f64::max);
    // El medio, corrido a lo largo de `afuera` hasta el frente.
    let punto = medio + m.afuera * (afuera - medio.dot(m.afuera));
    Some(DVec3::new(punto.x, punto.y, max.z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::Union;
    use nucleo::carga::{Anclaje, Carga, IdAnclaje, IdCarga};
    use nucleo::union::{IdUnion, Parametros};

    /// Todo de 1000 kg/m³ (1 kg por dm³), para hacer las cuentas a mano.
    fn datos() -> DatosVuelco {
        DatosVuelco {
            densidades: HashMap::from([(IdMaterial::from("x"), 1000.0)]),
            carga_cajon_kg: Some(27.2),
            fuerza_n: Some(44.5),
            altura_minima_mm: Some(686.0),
        }
    }

    fn pieza(id: u64, origen: [f64; 3], tam: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            DVec3::from(origen),
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            IdMaterial::from("x"),
        )
        .unwrap_or_else(|| panic!("pieza {id} inválida"))
    }

    fn proyecto(piezas: Vec<Pieza>) -> Proyecto {
        let mut p = Proyecto::nuevo();
        for x in piezas {
            p.piezas.insert(x.id, x);
        }
        p
    }

    fn cerca(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn un_cubo_resuelto_a_mano() {
        // Cubo de 600 mm: 0,216 m³ × 500 kg/m³ = 108 kg, centro a 300 mm de cada borde y
        // a 300 mm de alto.
        // - Fuerza que lo vuelca, arriba (h = 600 mm): F = P · d / h = 108 · 9,81 · 300 /
        //   600 = 529,74 N.
        // - Ángulo crítico: atan(300 / 300) = 45°.
        let p = proyecto(vec![pieza(1, [0.0; 3], [600.0; 3])]);
        let mut d = datos();
        d.densidades.insert(IdMaterial::from("x"), 500.0);
        let r = vuelco(&p, &d, Escenarios::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::NoVuelca);
        assert!(cerca(r.masa_kg, 108.0, 1e-9));
        assert!(cerca(r.margen, 300.0, 1e-9));
        assert!(cerca(r.fuerza_vuelco_n, 529.74, 1e-6));
        assert!(cerca(r.angulo_critico, 45.0, 1e-9));
        assert_eq!(r.poligono.len(), 4);

        // Con la fuerza del ensayo (44,5 N a 600 mm): le resta al brazo
        // F · h / P = 44,5 · 600 / 1059,48 = 25,20 mm → margen 274,80 mm.
        let fuerza = Escenarios {
            fuerza_arriba: true,
            ..Escenarios::default()
        };
        let r = vuelco(&p, &d, fuerza).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(cerca(r.margen, 300.0 - 44.5 * 600.0 / (108.0 * 9.81), 1e-9));
        assert!(cerca(r.margen, 274.80, 0.01));
        // Abajo de 686 mm el ensayo no aplica: se avisa.
        assert!(r.avisos.contains(&Aviso::MasBajoQueElEnsayo(686.0)));
    }

    /// Una base de 400 × 400 × 20 y una columna de 100 × 100 × 1000 cerca del borde de
    /// x = 400 (de x 300 a 400), más un voladizo arriba que sale de 400 a 700.
    fn mueble_alto() -> Proyecto {
        proyecto(vec![
            pieza(1, [0.0, 0.0, 0.0], [400.0, 400.0, 20.0]),
            pieza(2, [300.0, 150.0, 20.0], [100.0, 100.0, 1000.0]),
            pieza(3, [400.0, 150.0, 1000.0], [300.0, 100.0, 20.0]),
        ])
    }

    #[test]
    fn mueble_alto_con_el_centro_corrido() {
        // Masas (1 kg/dm³): base 3,2 kg en x = 200, z = 10; columna 10 kg en x = 350,
        // z = 520; voladizo 0,6 kg en x = 550, z = 1010. Total 13,8 kg.
        // x del centro = (640 + 3500 + 330) / 13,8 = 323,91 → 76,09 mm al borde x = 400.
        // z del centro = (32 + 5200 + 606) / 13,8 = 423,04 → ángulo atan(76,09 / 423,04)
        // = 10,20°. Alto 1020 → F = 13,8 · 9,81 · 76,09 / 1020 = 10,10 N.
        let p = mueble_alto();
        let r = vuelco(&p, &datos(), Escenarios::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::NoVuelca);
        let x = (640.0 + 3500.0 + 330.0) / 13.8;
        assert!(cerca(r.centro_masa.x, x, 1e-6));
        assert!(cerca(r.margen, 400.0 - x, 1e-6));
        assert!(r.borde.iter().all(|b| cerca(b.x, 400.0, 1e-9)));
        let z = (32.0 + 5200.0 + 606.0) / 13.8;
        assert!(cerca(
            r.angulo_critico,
            ((400.0 - x) / z).atan().to_degrees(),
            1e-9
        ));
        assert!(cerca(r.angulo_critico, 10.20, 0.01));
        assert!(cerca(r.fuerza_vuelco_n, 10.10, 0.01));
    }

    #[test]
    fn una_carga_de_uso_en_el_voladizo_lo_vuelca() {
        // 20 kg repartidos en el voladizo (centro en x = 550):
        // x = (4470 + 20 · 550) / 33,8 = 457,69 → 57,69 mm afuera del borde x = 400.
        let mut p = mueble_alto();
        p.cargas.insert(
            IdCarga(1),
            Carga {
                id: IdCarga(1),
                pieza: IdPieza(3),
                tipo: TipoCarga::Distribuida { kg: 20.0 },
                sostenida: true,
                nombre: String::new(),
            },
        );
        let vacio = vuelco(&p, &datos(), Escenarios::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            vacio.estado,
            Estado::NoVuelca,
            "sin el escenario 5 no cuenta"
        );
        let uso = Escenarios {
            cargas_uso: true,
            ..Escenarios::default()
        };
        let r = vuelco(&p, &datos(), uso).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::Vuelca);
        assert!(cerca(r.margen, 400.0 - 15470.0 / 33.8, 1e-6));
        assert!(cerca(r.margen, -57.69, 0.01));
        assert_eq!(r.fuerza_vuelco_n, 0.0);
        assert_eq!(r.angulo_critico, 0.0);
    }

    /// Dos laterales de 18 × 400 × 1000 (el mueble mide 400 × 400 y el frente mira a −Y),
    /// y un cajón arriba: un costado de 18 × 380 × 150 a 12,7 mm del lateral izquierdo, con
    /// corredera de 350 mm, y un frente de 400 × 18 × 200 encolado al costado.
    fn mueble_con_cajon() -> Proyecto {
        let mut p = proyecto(vec![
            pieza(1, [0.0, 0.0, 0.0], [18.0, 400.0, 1000.0]),
            pieza(2, [382.0, 0.0, 0.0], [18.0, 400.0, 1000.0]),
            pieza(3, [30.7, 0.0, 800.0], [18.0, 380.0, 150.0]),
            pieza(4, [0.0, -18.0, 780.0], [400.0, 18.0, 200.0]),
        ]);
        let uniones = [
            Union {
                id: IdUnion(1),
                piezas: [IdPieza(1), IdPieza(3)],
                parametros: Parametros::Correderas {
                    largo: 350.0,
                    alto: 45.0,
                    retroceso: 3.2,
                    diametro: 4.0,
                    profundidad: 10.0,
                    retiro_primer: 37.0,
                    paso: 32.0,
                },
                posiciones: None,
            },
            Union {
                id: IdUnion(2),
                piezas: [IdPieza(4), IdPieza(3)],
                parametros: Parametros::Encolado,
                posiciones: None,
            },
        ];
        for u in uniones {
            p.uniones.insert(u.id, u);
        }
        p
    }

    #[test]
    fn el_cajon_abierto_con_carga_lo_vuelca() {
        // Masas: laterales 7,2 kg cada uno (y = 200), costado 1,026 kg (y = 190), frente
        // 1,44 kg (y = −9). Total 16,866 kg.
        // - Cerrado: y = (2880 + 194,94 − 12,96) / 16,866 = 181,55 → no vuelca.
        // - Abierto (el cajón sale 350 mm hacia −Y): y = (2880 − 164,16 − 516,96) /
        //   16,866 = 130,37 → no vuelca.
        // - Con 27,2 kg colgados del frente (y = −368):
        //   y = (2198,88 − 10009,6) / 44,066 = −177,25 → vuelca, 177,25 mm afuera.
        let p = mueble_con_cajon();
        let cerrado =
            vuelco(&p, &datos(), Escenarios::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(cerrado.estado, Estado::NoVuelca);
        assert!(cerca(cerrado.margen, 3061.98 / 16.866, 0.01));

        let abiertos = Escenarios {
            abiertos: true,
            ..Escenarios::default()
        };
        let r = vuelco(&p, &datos(), abiertos).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.moviles.len(), 1);
        assert_eq!(r.moviles[0].piezas, vec![IdPieza(3), IdPieza(4)]);
        assert!(r.moviles[0].afuera.distance(DVec3::NEG_Y) < 1e-9);
        assert_eq!(r.estado, Estado::NoVuelca);
        assert!(cerca(r.margen, 2198.88 / 16.866, 0.01));

        let con_carga = Escenarios {
            abiertos: true,
            carga_cajon: true,
            ..Escenarios::default()
        };
        let r = vuelco(&p, &datos(), con_carga).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::Vuelca);
        let punto = r.carga_cajon.unwrap_or_else(|| panic!("sin carga"));
        assert!(punto.distance(DVec3::new(200.0, -368.0, 980.0)) < 1e-6);
        assert!(cerca(r.margen, -177.25, 0.01));
        assert!(cerca(r.masa_kg, 44.066, 1e-9));
    }

    #[test]
    fn con_anclaje_no_vuelca() {
        let mut p = mueble_con_cajon();
        p.anclajes.insert(
            IdAnclaje(1),
            Anclaje {
                id: IdAnclaje(1),
                pieza: IdPieza(1),
                local: DVec3::new(990.0, 390.0, 9.0),
            },
        );
        let todo = Escenarios {
            abiertos: true,
            carga_cajon: true,
            fuerza_arriba: true,
            cargas_uso: true,
        };
        let r = vuelco(&p, &datos(), todo).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::Anclado);
        // El cálculo sigue diciendo cuánto le falta: sin el anclaje volcaría.
        assert!(r.margen < 0.0);
    }

    #[test]
    fn envolvente_de_un_cuadrado_con_puntos_de_adentro() {
        let p = [
            DVec2::new(0.0, 0.0),
            DVec2::new(1.0, 0.0),
            DVec2::new(0.5, 0.5),
            DVec2::new(1.0, 1.0),
            DVec2::new(0.0, 1.0),
            DVec2::new(0.5, 0.0),
        ];
        let e = envolvente(&p);
        assert_eq!(e.len(), 4);
        // Antihorario: el centro queda adentro de todos los bordes.
        for i in 0..4 {
            assert!(distancia_adentro(DVec2::splat(0.5), e[i], e[(i + 1) % 4]) > 0.0);
        }
    }
}
