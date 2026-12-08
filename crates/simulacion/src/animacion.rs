//! Animación del vuelco con rapier (especificación 6.2: «animación opcional del vuelco,
//! solo visual»).
//!
//! El mueble, en la posición del escenario (cajones y puertas como los dejó
//! [`crate::vuelco`]), es **un solo cuerpo rígido** hecho de una caja por pieza, con la
//! masa de cada pieza (densidad × volumen), más la carga del cajón y las cargas de uso
//! como masas en su lugar. Se apoya en un piso fijo y cae con la gravedad. Si el escenario
//! tiene la fuerza horizontal arriba, se aplica durante [`FUERZA_DURANTE`] (alguien que se
//! apoya y después suelta).
//!
//! El resultado son los cuadros del movimiento (uno por paso de 1/60 s): el visor los
//! reproduce. Es solo para mirar: el «vuelca / no vuelca» sale del cálculo estático de
//! [`crate::vuelco`], no de acá. Las piezas no se rompen ni se separan.

use std::collections::HashMap;

use glam::{DQuat, DVec3};
use nucleo::carga::TipoCarga;
use nucleo::pieza::Movimiento;
use nucleo::{IdPieza, Proyecto};
use rapier3d::prelude::*;

use crate::flexion::GRAVEDAD;
use crate::vuelco::{DatosVuelco, Escenarios, Resultado};

/// Paso de la simulación y de los cuadros (s).
pub const PASO: f64 = 1.0 / 60.0;
/// Cuánto dura la animación (s): alcanza para que un mueble de 2 m llegue al piso.
pub const DURACION: f64 = 3.0;
/// Cuánto dura la fuerza horizontal del escenario (s).
pub const FUERZA_DURANTE: f64 = 1.0;
/// Rozamiento con el piso y entre piezas: alto, para que gire sobre el borde y no
/// resbale (criterio del proyecto; es solo visual).
const ROZAMIENTO: f32 = 0.8;
/// Radio de las masas puntuales (m).
const RADIO_CARGA: f32 = 0.01;
/// Medio espesor del piso (m).
const MEDIO_PISO: f32 = 0.5;
/// Medio lado del piso (m).
const LADO_PISO: f32 = 50.0;
/// mm por m.
const MM: f64 = 1000.0;
/// Choques: el piso solo con el cuerpo del mueble. Los cajones y puertas abiertos y las
/// cargas no tocan el piso (suman su masa nada más), como en el cálculo, que apoya el
/// mueble solo en lo que toca el piso cerrado. Si no, el frente de un cajón de abajo, que
/// queda a pocos mm del piso, frena el vuelco apenas empieza.
const PISO: InteractionGroups =
    InteractionGroups::new(Group::GROUP_1, Group::GROUP_2, InteractionTestMode::And);
const CUERPO: InteractionGroups =
    InteractionGroups::new(Group::GROUP_2, Group::GROUP_1, InteractionTestMode::And);
const SIN_CHOQUES: InteractionGroups = InteractionGroups::none();

/// Los cuadros de la animación.
#[derive(Clone, Debug, PartialEq)]
pub struct Animacion {
    /// El movimiento de todo el mueble en cada cuadro, desde la posición del escenario.
    pub cuadros: Vec<Movimiento>,
    /// Lo que cada cajón o puerta movió antes de empezar (el escenario).
    pub escenario: HashMap<IdPieza, Movimiento>,
    /// Segundos entre cuadros.
    pub paso: f64,
}

impl Animacion {
    /// El cuadro del instante `t` (s); después del último, el último.
    pub fn cuadro(&self, t: f64) -> Option<&Movimiento> {
        let i = (t.max(0.0) / self.paso) as usize;
        self.cuadros.get(i).or(self.cuadros.last())
    }

    /// Cuánto dura (s).
    pub fn duracion(&self) -> f64 {
        self.cuadros.len() as f64 * self.paso
    }

    /// El movimiento total de una pieza en el instante `t`: el del escenario y después el
    /// del cuadro.
    pub fn movimiento_de(&self, pieza: IdPieza, t: f64) -> Option<Movimiento> {
        let cuadro = *self.cuadro(t)?;
        Some(match self.escenario.get(&pieza) {
            Some(m) => componer(m, &cuadro),
            None => cuadro,
        })
    }
}

/// Primero `a`, después `b`.
fn componer(a: &Movimiento, b: &Movimiento) -> Movimiento {
    // p' = b(a(p)) = cb + Rb·(ca + Ra·(p − ca) + ta − cb) + tb
    //    = ca + Rb·Ra·(p − ca) + [cb + Rb·(ca + ta − cb) + tb − ca]
    let rotacion = b.rotacion * a.rotacion;
    let traslacion =
        b.centro + b.rotacion * (a.centro + a.traslacion - b.centro) + b.traslacion - a.centro;
    Movimiento {
        rotacion,
        centro: a.centro,
        traslacion,
    }
}

/// Un punto del modelo (mm) a la escena de rapier (m), relativo a `origen`.
fn a_metros(p: DVec3, origen: DVec3) -> Vector {
    let v = (p - origen) / MM;
    Vector::new(v.x as f32, v.y as f32, v.z as f32)
}

/// Simula cómo cae el mueble con el escenario del resultado `r`.
pub fn animar(
    proyecto: &Proyecto,
    datos: &DatosVuelco,
    escenarios: Escenarios,
    r: &Resultado,
) -> Animacion {
    let origen = r.centro_masa;
    let mut escenario: HashMap<IdPieza, Movimiento> = HashMap::new();
    for m in &r.moviles {
        for id in &m.piezas {
            escenario.insert(*id, m.movimiento);
        }
    }
    let mover = |id: IdPieza, p: DVec3| escenario.get(&id).map_or(p, |m| m.aplicar_punto(p));

    let mut mundo = PhysicsWorld::new();
    mundo.gravity = Vector::new(0.0, 0.0, -GRAVEDAD as f32);
    mundo.integration_parameters.dt = PASO as f32;

    // El piso, fijo, con su cara de arriba en `r.piso`.
    let piso = mundo.insert_body(RigidBodyBuilder::fixed());
    let arriba_piso = a_metros(DVec3::new(origen.x, origen.y, r.piso), origen);
    mundo.insert_collider(
        ColliderBuilder::cuboid(LADO_PISO, LADO_PISO, MEDIO_PISO)
            .translation(Vector::new(0.0, 0.0, arriba_piso.z - MEDIO_PISO))
            .friction(ROZAMIENTO)
            .collision_groups(PISO),
        Some(piso),
    );

    // El mueble: una caja por pieza visible, con su masa.
    let cuerpo = mundo.insert_body(RigidBodyBuilder::dynamic().can_sleep(false));
    for p in proyecto.piezas_visibles() {
        let kg = datos
            .densidades
            .get(&p.material)
            .map_or(0.0, |d| d * p.volumen() * 1e-9);
        let centro = mover(
            p.id,
            p.transformacion.aplicar(p.medidas.como_vector() * 0.5),
        );
        let giro = escenario
            .get(&p.id)
            .map_or(p.transformacion.rotacion, |m| {
                m.rotacion * p.transformacion.rotacion
            })
            .normalize();
        let medio = p.medidas.como_vector() / MM * 0.5;
        let pose = Pose::from_parts(
            a_metros(centro, origen),
            Rotation::from_xyzw(giro.x as f32, giro.y as f32, giro.z as f32, giro.w as f32),
        );
        mundo.insert_collider(
            ColliderBuilder::cuboid(medio.x as f32, medio.y as f32, medio.z as f32)
                .position(pose)
                .mass(kg as f32)
                .friction(ROZAMIENTO)
                .collision_groups(if escenario.contains_key(&p.id) {
                    SIN_CHOQUES
                } else {
                    CUERPO
                }),
            Some(cuerpo),
        );
    }

    // Las masas que se suman: la carga del cajón y las cargas de uso.
    let mut masas: Vec<(DVec3, f64)> = Vec::new();
    if let (Some(punto), Some(kg)) = (r.carga_cajon, datos.carga_cajon_kg) {
        masas.push((punto, kg));
    }
    if escenarios.cargas_uso {
        for c in proyecto.cargas.values() {
            let Some(p) = proyecto.pieza(c.pieza).filter(|p| proyecto.se_ve(p)) else {
                continue;
            };
            let local = match c.tipo {
                TipoCarga::Distribuida { .. } => p.medidas.como_vector() * 0.5,
                TipoCarga::Puntual { local, .. } => local,
            };
            masas.push((mover(p.id, p.transformacion.aplicar(local)), c.kg()));
        }
    }
    for (punto, kg) in masas {
        mundo.insert_collider(
            ColliderBuilder::ball(RADIO_CARGA)
                .translation(a_metros(punto, origen))
                .mass(kg as f32)
                .collision_groups(SIN_CHOQUES),
            Some(cuerpo),
        );
    }

    // La fuerza horizontal: hacia afuera del borde más desfavorable, a su altura.
    let fuerza = (escenarios.fuerza_arriba)
        .then_some(datos.fuerza_n)
        .flatten()
        .filter(|f| *f > 0.0)
        .map(|f| {
            let [a, b] = r.borde;
            let d = b - a;
            // El polígono va en sentido antihorario: afuera queda a la derecha del borde.
            let afuera = glam::DVec2::new(d.y, -d.x).normalize_or_zero() * f;
            let punto = DVec3::new(origen.x, origen.y, r.piso + r.altura_fuerza);
            (
                Vector::new(afuera.x as f32, afuera.y as f32, 0.0),
                a_metros(punto, origen),
            )
        });
    if let Some((f, punto)) = fuerza {
        mundo.bodies[cuerpo].add_force_at_point(f, punto, true);
    }

    let pasos = (DURACION / PASO).round() as usize;
    let pasos_fuerza = (FUERZA_DURANTE / PASO).round() as usize;
    let mut cuadros = Vec::with_capacity(pasos + 1);
    cuadros.push(Movimiento::default());
    for i in 0..pasos {
        if i == pasos_fuerza && fuerza.is_some() {
            mundo.bodies[cuerpo].reset_forces(true);
        }
        mundo.step();
        let pose = mundo.bodies[cuerpo].position();
        let q = pose.rotation;
        let t = pose.translation;
        cuadros.push(Movimiento {
            rotacion: DQuat::from_xyzw(
                f64::from(q.x),
                f64::from(q.y),
                f64::from(q.z),
                f64::from(q.w),
            )
            .normalize(),
            centro: origen,
            traslacion: DVec3::new(f64::from(t.x), f64::from(t.y), f64::from(t.z)) * MM,
        });
    }
    Animacion {
        cuadros,
        escenario,
        paso: PASO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vuelco::{self, Estado};
    use nucleo::{IdMaterial, Pieza};

    const MATERIAL: &str = "prueba";

    fn caja(id: u64, origen: DVec3, tamanos: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            tamanos,
            IdMaterial::from(MATERIAL),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    fn datos() -> DatosVuelco {
        DatosVuelco {
            densidades: HashMap::from([(IdMaterial::from(MATERIAL), 500.0)]),
            ..DatosVuelco::default()
        }
    }

    /// El ángulo que giró el mueble en el cuadro `t` (grados).
    fn giro(a: &Animacion, t: f64) -> f64 {
        a.cuadro(t)
            .map_or(0.0, |m| m.rotacion.to_axis_angle().1.to_degrees())
    }

    fn proyecto(piezas: Vec<Pieza>) -> Proyecto {
        let mut p = Proyecto::nuevo();
        for pieza in piezas {
            p.piezas.insert(pieza.id, pieza);
        }
        p
    }

    /// Una columna de 100 × 100 × 1000 con una tapa de 600 × 100 × 100 que sale 500 mm
    /// para un lado: las dos son del mismo material, así que el centro de masa queda en
    /// x = (100·1000·50 + 600·100·300) / (100·1000 + 600·100) = 143,75 mm, fuera de la base
    /// (de 0 a 100). El cálculo dice que vuelca, y la animación la tira al piso: a los 3 s
    /// giró bastante más de 45°.
    #[test]
    fn lo_que_vuelca_se_cae() {
        let p = proyecto(vec![
            caja(1, DVec3::ZERO, [100.0, 100.0, 1000.0]),
            caja(2, DVec3::new(0.0, 0.0, 1000.0), [600.0, 100.0, 100.0]),
        ]);
        let r =
            vuelco::vuelco(&p, &datos(), Escenarios::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::Vuelca);
        assert!((r.centro_masa.x - 143.75).abs() < 1e-6);
        let a = animar(&p, &datos(), Escenarios::default(), &r);
        assert_eq!(a.cuadros.len(), 181);
        assert!(giro(&a, 0.0) < 1e-6);
        assert!(giro(&a, DURACION) > 60.0, "{}", giro(&a, DURACION));
        // Cae hacia +x (del lado de la tapa): el punto de arriba de la columna se corre
        // hacia +x y baja.
        let fin = a.cuadro(DURACION).copied().unwrap_or_default();
        let punta = fin.aplicar_punto(DVec3::new(50.0, 50.0, 1000.0));
        assert!(punta.x > 500.0 && punta.z < 500.0, "{punta:?}");
    }

    /// Una caja ancha y baja (600 × 400 × 300) no vuelca: se queda quieta.
    #[test]
    fn lo_que_no_vuelca_se_queda() {
        let p = proyecto(vec![caja(1, DVec3::ZERO, [600.0, 400.0, 300.0])]);
        let r =
            vuelco::vuelco(&p, &datos(), Escenarios::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(r.estado, Estado::NoVuelca);
        let a = animar(&p, &datos(), Escenarios::default(), &r);
        assert!(giro(&a, DURACION) < 1.0, "{}", giro(&a, DURACION));
        let fin = a.cuadro(DURACION).copied().unwrap_or_default();
        assert!(fin.traslacion.length() < 2.0, "{:?}", fin.traslacion);
    }

    /// Componer: primero girar 90° alrededor de z por el origen, después trasladar 10 en x.
    #[test]
    fn componer_movimientos() {
        let a = Movimiento::rotacion(DVec3::ZERO, DVec3::Z, std::f64::consts::FRAC_PI_2);
        let b = Movimiento::traslacion(DVec3::new(10.0, 0.0, 0.0));
        let c = componer(&a, &b);
        let p = c.aplicar_punto(DVec3::new(1.0, 0.0, 0.0));
        assert!((p - DVec3::new(10.0, 1.0, 0.0)).length() < 1e-9, "{p:?}");
        let c = componer(&b, &a);
        let p = c.aplicar_punto(DVec3::new(1.0, 0.0, 0.0));
        assert!((p - DVec3::new(0.0, 11.0, 0.0)).length() < 1e-9, "{p:?}");
    }
}
