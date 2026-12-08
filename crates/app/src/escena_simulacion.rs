//! La simulación en el visor 3D (especificación 6): las piezas cargadas, partidas en tramos
//! a lo largo de la luz, bajadas por la flecha (exagerada) y pintadas con el mapa de
//! colores de la tensión.
//!
//! La deformación se dibuja sobre la caja de la pieza (sin los agujeros): alcanza para ver
//! la forma, y son unos pocos cientos de triángulos por pieza. Las piezas originales no se
//! dibujan mientras tanto.
//!
//! Del vuelco (6.2): el centro de masa (una cruz y su vertical hasta el piso), el polígono
//! de apoyo en el piso (con el borde más desfavorable en el color del resultado), los
//! cajones y puertas en la posición del escenario, semitransparentes, y la carga del cajón.

use std::collections::BTreeSet;

use glam::{DVec3, Vec3};
use nucleo::{IdPieza, IdUnion, Pieza};
use render::Escena;
use simulacion::flexion::{Calculo, ResultadoPieza, SEGURIDAD_AMARILLA, SEGURIDAD_VERDE, Semaforo};
use simulacion::vuelco;

use crate::documento::Documento;
use crate::escena_modelo::srgb;
use crate::paneles::simulacion::color_semaforo;
use crate::tema::Paleta;

/// La flecha más grande se dibuja como esta parte de su luz (exageración automática).
const FLECHA_A_LA_VISTA: f64 = 0.05;
pub const EXAGERACION_MINIMA: f64 = 1.0;
pub const EXAGERACION_MAXIMA: f64 = 100.0;

/// Colores del mapa de tensión (σ / MOR): azul sin tensión, verde, amarillo en el factor
/// de seguridad 3 y rojo desde el factor 2 (los límites del semáforo, 6.1).
const AZUL: [u8; 3] = [60, 110, 220];
const VERDE: [u8; 3] = [70, 180, 90];
const AMARILLO: [u8; 3] = [235, 200, 60];
const ROJO: [u8; 3] = [220, 60, 50];

/// Las paradas del mapa: (σ / MOR, color).
pub fn paradas() -> [(f64, [u8; 3]); 4] {
    [
        (0.0, AZUL),
        (0.5 / SEGURIDAD_VERDE, VERDE),
        (1.0 / SEGURIDAD_VERDE, AMARILLO),
        (1.0 / SEGURIDAD_AMARILLA, ROJO),
    ]
}

/// El color del mapa para una tensión relativa (σ / MOR).
pub fn color_tension(r: f64) -> [u8; 3] {
    let p = paradas();
    if r.is_nan() || r <= p[0].0 {
        return p[0].1;
    }
    for w in p.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if r <= b {
            let t = ((r - a) / (b - a)).clamp(0.0, 1.0);
            let mezcla = |i: usize| {
                (f64::from(ca[i]) + (f64::from(cb[i]) - f64::from(ca[i])) * t).round() as u8
            };
            return [mezcla(0), mezcla(1), mezcla(2)];
        }
    }
    p[p.len() - 1].1
}

/// La exageración que deja la flecha más grande en el 5 % de su luz (entre ×1 y ×100).
pub fn exageracion_automatica(resultados: &[ResultadoPieza]) -> f64 {
    resultados
        .iter()
        .filter_map(|r| r.resultado.as_ref().ok())
        .filter(|c| c.flecha > 1e-9)
        .map(|c| FLECHA_A_LA_VISTA * c.luz / c.flecha)
        .fold(f64::INFINITY, f64::min)
        .clamp(EXAGERACION_MINIMA, EXAGERACION_MAXIMA)
}

/// Lo que el visor dibuja en lugar de las piezas cargadas.
pub struct EscenaSimulacion {
    /// Cambia cuando cambia lo que hay que dibujar.
    pub clave: (u64, u64),
    pub ocultas: BTreeSet<IdPieza>,
    pub escena: Escena,
    /// Con el vuelco, el modelo se ve en rayos X: así se ven el centro de masa y la base,
    /// que quedan adentro y abajo del mueble.
    pub transparente: bool,
    /// Las uniones cuyos herrajes se dibujan acá, con el color de su semáforo (el modelo
    /// no los dibuja mientras tanto).
    pub uniones_coloreadas: BTreeSet<IdUnion>,
}

pub fn armar(
    piezas: &[(&Pieza, &Calculo)],
    exageracion: f64,
    paleta: &Paleta,
    clave: (u64, u64),
    doc: &Documento,
    vuelco: Option<&vuelco::Resultado>,
    uniones: &[(IdUnion, Semaforo)],
) -> EscenaSimulacion {
    let mut escena = Escena::default();
    let mut ocultas = BTreeSet::new();
    for (p, c) in piezas {
        let arista = crate::escena_modelo::color(if doc.esta_seleccionada(p.id) {
            paleta.seleccion_visor
        } else {
            paleta.aristas
        });
        agregar(&mut escena, p, c, exageracion, paleta, arista);
        ocultas.insert(p.id);
    }
    if let Some(r) = vuelco {
        agregar_vuelco(&mut escena, doc, r, paleta);
    }
    // Los herrajes de las uniones con semáforo, de su color (en su lugar sin deformar).
    let mut uniones_coloreadas = BTreeSet::new();
    for (id, s) in uniones {
        let Some(u) = doc.proyecto.uniones.get(id) else {
            continue;
        };
        let visibles = u.piezas.iter().all(|p| {
            doc.proyecto
                .pieza(*p)
                .is_some_and(|p| doc.proyecto.se_ve(p))
        });
        if !visibles {
            continue;
        }
        let c = crate::escena_modelo::color(color_semaforo(*s, paleta));
        for h in &geometria::uniones::calcular_en(u, &doc.proyecto).herrajes {
            crate::escena_modelo::agregar_herraje(&mut escena, h, Some(c));
        }
        uniones_coloreadas.insert(*id);
    }
    EscenaSimulacion {
        clave,
        ocultas,
        escena,
        transparente: vuelco.is_some(),
        uniones_coloreadas,
    }
}

fn agregar(
    e: &mut Escena,
    p: &Pieza,
    c: &Calculo,
    exageracion: f64,
    paleta: &Paleta,
    arista: render::escena::Color,
) {
    let curva = &c.curva;
    let n = curva.xs.len();
    if n < 2 || curva.flecha.len() != n {
        return;
    }
    let m = p.medidas.como_vector();
    let k = if curva.eje == DVec3::X { 0 } else { 1 };
    let o = 1 - k;
    let tr = &p.transformacion;
    // Un punto de la pieza deformada: `x` a lo largo de la luz, `y` a lo ancho, `z` en el
    // espesor (en los ejes de la pieza); baja (en el modelo) la flecha en `x`.
    let punto = |i: usize, y: f64, z: f64| -> Vec3 {
        let mut local = DVec3::ZERO;
        local[k] = curva.xs[i];
        local[o] = y;
        local[2] = z;
        (tr.aplicar(local) - DVec3::Z * curva.flecha[i] * exageracion).as_vec3()
    };
    let color_tramo = |i: usize| {
        let rgb = if curva.tension.len() == n {
            color_tension((curva.tension[i] + curva.tension[i + 1]) * 0.5)
        } else {
            let c32 = color_semaforo(c.semaforo, paleta);
            [c32.r(), c32.g(), c32.b()]
        };
        srgb(rgb)
    };
    let (ancho, espesor) = (m[o], m.z);
    for i in 0..n - 1 {
        let color = color_tramo(i);
        // El centro del tramo, para que cada cara mire hacia afuera.
        let centro =
            (punto(i, ancho * 0.5, espesor * 0.5) + punto(i + 1, ancho * 0.5, espesor * 0.5)) * 0.5;
        let mut caras = vec![
            // Arriba y abajo.
            [
                punto(i, 0.0, espesor),
                punto(i + 1, 0.0, espesor),
                punto(i + 1, ancho, espesor),
                punto(i, ancho, espesor),
            ],
            [
                punto(i, 0.0, 0.0),
                punto(i + 1, 0.0, 0.0),
                punto(i + 1, ancho, 0.0),
                punto(i, ancho, 0.0),
            ],
            // Los dos cantos a lo largo de la luz.
            [
                punto(i, 0.0, 0.0),
                punto(i + 1, 0.0, 0.0),
                punto(i + 1, 0.0, espesor),
                punto(i, 0.0, espesor),
            ],
            [
                punto(i, ancho, 0.0),
                punto(i + 1, ancho, 0.0),
                punto(i + 1, ancho, espesor),
                punto(i, ancho, espesor),
            ],
        ];
        // Las puntas.
        for j in [0, n - 1] {
            if j == i || j == i + 1 {
                caras.push([
                    punto(j, 0.0, 0.0),
                    punto(j, ancho, 0.0),
                    punto(j, ancho, espesor),
                    punto(j, 0.0, espesor),
                ]);
            }
        }
        for q in caras {
            cuadrilatero(e, q, centro, color);
        }
        // Las aristas largas.
        for (y, z) in [(0.0, 0.0), (ancho, 0.0), (0.0, espesor), (ancho, espesor)] {
            e.agregar_linea(punto(i, y, z), punto(i + 1, y, z), arista);
        }
    }
    for j in [0, n - 1] {
        let esquinas = [
            punto(j, 0.0, 0.0),
            punto(j, ancho, 0.0),
            punto(j, ancho, espesor),
            punto(j, 0.0, espesor),
        ];
        for a in 0..4 {
            e.agregar_linea(esquinas[a], esquinas[(a + 1) % 4], arista);
        }
    }
}

/// Opacidad de los cajones y puertas abiertos.
const OPACIDAD_ABIERTOS: f32 = 0.35;
/// Medio largo de los brazos de la cruz del centro de masa (mm).
const CRUZ: f32 = 150.0;
/// Lado del cubito del centro de masa (mm).
const MARCA: Vec3 = Vec3::splat(50.0);
/// Ancho de la franja del borde por donde volcaría (mm).
const FRANJA: f32 = 16.0;
/// Opacidad del relleno de la base de apoyo.
const OPACIDAD_BASE: f32 = 0.25;
/// Lado de la caja que representa la carga del cajón (mm).
const CAJA_CARGA: f32 = 120.0;
/// Las marcas del piso van apenas arriba, para que no se peleen con las caras de abajo.
const SOBRE_PISO: f64 = 1.0;

fn agregar_vuelco(e: &mut Escena, doc: &Documento, r: &vuelco::Resultado, paleta: &Paleta) {
    use crate::escena_modelo::color;
    let resultado = color(match r.estado {
        vuelco::Estado::Vuelca => paleta.error,
        _ => paleta.bien,
    });
    let tenue = color(paleta.aristas);
    let piso = r.piso + SOBRE_PISO;
    let en_piso = |p: glam::DVec2| p.extend(piso).as_vec3();

    // Cajones y puertas abiertos, como fantasmas.
    for m in &r.moviles {
        for id in &m.piezas {
            let Some(p) = doc.proyecto.pieza(*id).filter(|p| doc.proyecto.se_ve(p)) else {
                continue;
            };
            let movida = m.movimiento.aplicar(p);
            let mut cara = srgb(doc.color_de_pieza(p));
            cara[3] = OPACIDAD_ABIERTOS;
            crate::escena_modelo::agregar_pieza(e, &movida, cara, tenue);
            for t in doc.proyecto.tiradores_de(*id) {
                crate::escena_modelo::agregar_tirador(e, t, &movida, None);
            }
        }
    }

    // La base de apoyo: rellena y tenue, con su contorno y, en el color del resultado, una
    // franja en el borde por donde volcaría.
    let n = r.poligono.len();
    let mut relleno = color(paleta.bien);
    relleno[3] = OPACIDAD_BASE;
    for i in 1..n.saturating_sub(1) {
        let (a, b, c) = (r.poligono[0], r.poligono[i], r.poligono[i + 1]);
        e.agregar_triangulo([en_piso(a), en_piso(b), en_piso(c)], relleno);
    }
    for i in 0..n {
        let (a, b) = (r.poligono[i], r.poligono[(i + 1) % n]);
        e.agregar_linea(en_piso(a), en_piso(b), tenue);
    }
    let [a, b] = r.borde;
    let lado = (b - a).perp().normalize_or_zero() * f64::from(FRANJA) * 0.5;
    let q = [
        en_piso(a - lado),
        en_piso(b - lado),
        en_piso(b + lado),
        en_piso(a + lado),
    ];
    for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
        e.agregar_triangulo_herraje(t, resultado);
        e.agregar_triangulo_herraje([t[0], t[2], t[1]], resultado);
    }

    // El centro de masa (un cubito con su cruz), su vertical y dónde cae en el piso.
    let c = r.centro_masa.as_vec3();
    caja_opaca(e, c, MARCA, resultado, tenue);
    for eje in [Vec3::X, Vec3::Y, Vec3::Z] {
        e.agregar_linea(c - eje * CRUZ, c + eje * CRUZ, resultado);
    }
    let abajo = Vec3::new(c.x, c.y, piso as f32);
    e.agregar_linea(c, abajo, resultado);
    caja_opaca(e, abajo, Vec3::new(MARCA.x, MARCA.y, 2.0), resultado, tenue);

    // Los anclajes a la pared: un cubito en cada uno.
    for a in doc.proyecto.anclajes.values() {
        let Some(p) = doc.proyecto.pieza(a.pieza) else {
            continue;
        };
        let centro = p.transformacion.aplicar(a.local).as_vec3();
        caja_opaca(
            e,
            centro,
            Vec3::splat(CAJA_CARGA * 0.5),
            color(paleta.bien),
            tenue,
        );
    }

    // La carga del cajón: una caja colgada del frente.
    if let Some(punto) = r.carga_cajon {
        let p = punto.as_vec3();
        let medio = CAJA_CARGA * 0.5;
        let centro = p - Vec3::Z * (CAJA_CARGA * 1.5);
        e.agregar_linea(p, centro + Vec3::Z * medio, resultado);
        caja_opaca(
            e,
            centro,
            Vec3::splat(CAJA_CARGA),
            color(paleta.aviso),
            resultado,
        );
    }
}

/// Una caja de lados `tam` centrada en `centro`, como herraje: en rayos X se ve opaca a
/// través de las piezas.
fn caja_opaca(
    e: &mut Escena,
    centro: Vec3,
    tam: Vec3,
    cara: render::escena::Color,
    arista: render::escena::Color,
) {
    let mut t = Escena::default();
    t.agregar_caja(centro - tam * 0.5, centro + tam * 0.5, cara, arista);
    e.herrajes.extend(t.caras);
    e.aristas.extend(t.aristas);
}

/// Un cuadrilátero que mira hacia afuera (lejos de `centro`).
fn cuadrilatero(e: &mut Escena, mut q: [Vec3; 4], centro: Vec3, color: render::escena::Color) {
    let medio = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    if (q[1] - q[0]).cross(q[2] - q[0]).dot(medio - centro) < 0.0 {
        q.reverse();
    }
    e.agregar_triangulo([q[0], q[1], q[2]], color);
    e.agregar_triangulo([q[0], q[2], q[3]], color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_mapa_va_de_azul_a_rojo_con_los_limites_del_semaforo() {
        assert_eq!(color_tension(0.0), AZUL);
        assert_eq!(color_tension(1.0 / 3.0), AMARILLO);
        assert_eq!(color_tension(0.5), ROJO);
        assert_eq!(color_tension(2.0), ROJO);
        assert_eq!(color_tension(f64::NAN), AZUL);
    }
}
