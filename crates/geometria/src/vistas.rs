//! Vistas ortogonales con líneas ocultas, para los planos.
//!
//! Para cada vista:
//! 1. Las aristas de cada pieza son las aristas vivas de su malla cortada (donde dos caras
//!    forman un ángulo de verdad) más las siluetas de esa vista (donde una cara mira hacia
//!    quien dibuja y la de al lado no). Con las siluetas, un agujero visto de costado da
//!    sus dos líneas.
//! 2. Cada arista se parte donde se cruza, en el dibujo, con otra.
//! 3. Cada tramo se prueba con un rayo desde su punto medio hacia quien mira: si choca con
//!    alguna cara, está oculto.
//! 4. Los ejes (trazo y punto) salen de los agujeros, que se conocen exactos.
//!
//! Las aristas y las caras se buscan con grillas en el plano del dibujo, para que con
//! cientos de piezas no se pruebe todo contra todo.
//!
//! Las coordenadas del dibujo están en milímetros del modelo: `x` hacia la derecha de la
//! vista y `y` hacia arriba.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use nucleo::Pieza;
use nucleo::union::Operacion;

use crate::aristas::ANGULO_MINIMO_GRADOS;
use crate::malla::Malla;

/// Las vistas de un plano. Las ortogonales siguen las direcciones de SketchUp: el frente se
/// mira desde -Y hacia +Y, con Z hacia arriba.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vista {
    Frente,
    Planta,
    LateralIzquierda,
    LateralDerecha,
    Posterior,
    Inferior,
    /// Desde adelante, a la derecha y arriba.
    Isometrica,
}

/// Cómo se mira una vista: hacia dónde (de quien mira a la escena) y qué queda a la
/// derecha y arriba en el dibujo. Los tres son de largo 1 y perpendiculares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ejes {
    pub mirada: DVec3,
    pub derecha: DVec3,
    pub arriba: DVec3,
}

impl Vista {
    pub fn ejes(self) -> Ejes {
        let (mirada, derecha) = match self {
            Vista::Frente => (DVec3::Y, DVec3::X),
            Vista::Posterior => (DVec3::NEG_Y, DVec3::NEG_X),
            Vista::Planta => (DVec3::NEG_Z, DVec3::X),
            Vista::Inferior => (DVec3::Z, DVec3::X),
            Vista::LateralIzquierda => (DVec3::X, DVec3::NEG_Y),
            Vista::LateralDerecha => (DVec3::NEG_X, DVec3::Y),
            Vista::Isometrica => {
                let m = DVec3::new(-1.0, 1.0, -1.0).normalize();
                (m, m.cross(DVec3::Z).normalize())
            }
        };
        Ejes {
            mirada,
            derecha,
            arriba: derecha.cross(mirada),
        }
    }

    /// Las vistas que se pueden acotar con medidas reales (todas menos la isométrica).
    pub fn es_ortogonal(self) -> bool {
        self != Vista::Isometrica
    }
}

impl Ejes {
    /// Un punto del modelo en el dibujo.
    pub fn proyectar(&self, p: DVec3) -> DVec2 {
        DVec2::new(p.dot(self.derecha), p.dot(self.arriba))
    }

    /// Qué tan cerca de quien mira está un punto (más grande, más cerca).
    pub fn cercania(&self, p: DVec3) -> f64 {
        -p.dot(self.mirada)
    }
}

/// Una pieza para dibujar: con su malla cortada (en sus coordenadas) y sus operaciones.
pub struct PiezaVista<'a> {
    pub pieza: &'a Pieza,
    pub malla: &'a Malla,
    pub operaciones: &'a [Operacion],
}

/// Un tramo del dibujo.
pub type Tramo = (DVec2, DVec2);

/// El dibujo de una vista, en mm del modelo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DibujoVista {
    pub visibles: Vec<Tramo>,
    pub ocultas: Vec<Tramo>,
    pub ejes: Vec<Tramo>,
    /// Lo que ocupa el dibujo (sin los ejes), o `None` si no hay nada.
    pub caja: Option<(DVec2, DVec2)>,
}

/// Opciones del dibujo de una vista.
#[derive(Clone, Copy, Debug)]
pub struct OpcionesVista {
    /// Dibujar las aristas ocultas (en la isométrica, no).
    pub ocultas: bool,
    /// Cuánto pasa cada eje del agujero, en mm del modelo.
    pub extension_ejes: f64,
}

/// Distancia mínima (mm) para que un rayo cuente como choque: los puntos de una arista
/// están sobre sus propias caras.
const TOLERANCIA_RAYO: f64 = 0.01;
/// Un tramo más corto que esto (mm, en el dibujo) no se dibuja.
const LARGO_MINIMO: f64 = 1e-6;

/// Dibuja una vista de las piezas.
pub fn dibujar(piezas: &[PiezaVista], vista: Vista, opciones: OpcionesVista) -> DibujoVista {
    let ejes = vista.ejes();
    let mut triangulos: Vec<Triangulo> = Vec::new();
    let mut aristas: Vec<Arista3> = Vec::new();
    for pv in piezas {
        let t = &pv.pieza.transformacion;
        let vertices: Vec<DVec3> = pv
            .malla
            .vertices
            .iter()
            .map(|v| t.aplicar(DVec3::from(*v)))
            .collect();
        let inicio = triangulos.len();
        for tri in &pv.malla.triangulos {
            let Some(p) = tri
                .iter()
                .map(|&i| vertices.get(i as usize).copied())
                .collect::<Option<Vec<DVec3>>>()
            else {
                continue;
            };
            triangulos.push(Triangulo::nuevo([p[0], p[1], p[2]], &ejes));
        }
        aristas.extend(aristas_de_la_vista(&triangulos[inicio..], &ejes));
    }

    // Aristas en el dibujo (las que no quedan en un punto).
    let aristas: Vec<(Arista3, Tramo)> = aristas
        .into_iter()
        .map(|a| (a, (ejes.proyectar(a.0), ejes.proyectar(a.1))))
        .filter(|(_, (p, q))| p.distance(*q) > LARGO_MINIMO)
        .collect();
    let mut dibujo = DibujoVista {
        caja: caja_de(aristas.iter().flat_map(|(_, (p, q))| [*p, *q])),
        ..DibujoVista::default()
    };
    let Some((min, max)) = dibujo.caja else {
        return dibujo;
    };
    let grilla_aristas = Grilla::nueva(
        min,
        max,
        aristas.len(),
        aristas.iter().map(|(_, (p, q))| (p.min(*q), p.max(*q))),
    );
    let grilla_caras = Grilla::nueva(
        min,
        max,
        triangulos.len(),
        triangulos.iter().map(|t| (t.min, t.max)),
    );

    let mut candidatas = Vec::new();
    for (i, (a3, (p, q))) in aristas.iter().enumerate() {
        // Dónde la cruzan las demás aristas.
        let mut cortes = vec![0.0, 1.0];
        grilla_aristas.buscar(p.min(*q), p.max(*q), &mut candidatas);
        for &j in &candidatas {
            if j == i {
                continue;
            }
            let (r, s) = aristas[j].1;
            if let Some(t) = cruce_2d(*p, *q, r, s) {
                cortes.push(t);
            }
        }
        cortes.sort_by(f64::total_cmp);
        cortes.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        // Cada tramo, visible u oculto; los seguidos iguales se juntan.
        let mut actual: Option<(f64, f64, bool)> = None;
        for w in cortes.windows(2) {
            let (t0, t1) = (w[0], w[1]);
            let medio = a3.0.lerp(a3.1, (t0 + t1) * 0.5);
            let visible = !tapado(medio, &ejes, &triangulos, &grilla_caras, &mut candidatas);
            actual = match actual {
                Some((ini, _, v)) if v == visible => Some((ini, t1, v)),
                Some(tramo) => {
                    agregar(&mut dibujo, *p, *q, tramo, opciones.ocultas);
                    Some((t0, t1, visible))
                }
                None => Some((t0, t1, visible)),
            };
        }
        if let Some(tramo) = actual {
            agregar(&mut dibujo, *p, *q, tramo, opciones.ocultas);
        }
    }

    // Tramos repetidos (las aristas de adelante y de atrás de una pieza vista de frente
    // caen en el mismo lugar): uno solo.
    sin_repetidos(&mut dibujo.visibles);
    sin_repetidos(&mut dibujo.ocultas);

    // Una oculta justo debajo de una visible (la arista de atrás detrás de la de adelante)
    // no aporta nada: se saca.
    if !dibujo.ocultas.is_empty() && !dibujo.visibles.is_empty() {
        let grilla = Grilla::nueva(
            min,
            max,
            dibujo.visibles.len(),
            dibujo.visibles.iter().map(|(p, q)| (p.min(*q), p.max(*q))),
        );
        let visibles = &dibujo.visibles;
        dibujo.ocultas.retain(|(a, b)| {
            grilla.buscar(a.min(*b), a.max(*b), &mut candidatas);
            !candidatas.iter().any(|&j| {
                let (p, q) = visibles[j];
                sobre_tramo(*a, p, q) && sobre_tramo(*b, p, q)
            })
        });
    }

    // Ejes de los agujeros.
    for pv in piezas {
        let t = &pv.pieza.transformacion;
        for op in pv.operaciones {
            let Operacion::Agujero {
                boca,
                eje,
                diametro,
                profundidad,
            } = *op
            else {
                continue;
            };
            let boca = t.aplicar(boca);
            let eje = (t.rotacion * eje).normalize_or_zero();
            let c = ejes.proyectar(boca);
            let paralelo = eje.dot(ejes.mirada).abs();
            if paralelo > 0.999 {
                // Visto de punta: una cruz.
                let r = diametro * 0.5 + opciones.extension_ejes;
                dibujo.ejes.push((c - DVec2::X * r, c + DVec2::X * r));
                dibujo.ejes.push((c - DVec2::Y * r, c + DVec2::Y * r));
            } else if paralelo < 0.001 {
                // Visto de costado: la línea del eje, un poco más larga que el agujero.
                let e = opciones.extension_ejes;
                let a = ejes.proyectar(boca - eje * e);
                let b = ejes.proyectar(boca + eje * (profundidad + e));
                dibujo.ejes.push((a, b));
            }
        }
    }
    dibujo
}

/// Una arista en el modelo.
#[derive(Clone, Copy, Debug)]
struct Arista3(DVec3, DVec3);

struct Triangulo {
    p: [DVec3; 3],
    /// Su caja en el dibujo.
    min: DVec2,
    max: DVec2,
    /// Normal (de largo 1, hacia afuera de la pieza), o cero si es degenerado.
    normal: DVec3,
}

impl Triangulo {
    fn nuevo(p: [DVec3; 3], ejes: &Ejes) -> Self {
        let q = p.map(|v| ejes.proyectar(v));
        Self {
            p,
            min: q[0].min(q[1]).min(q[2]),
            max: q[0].max(q[1]).max(q[2]),
            normal: (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero(),
        }
    }

    /// Distancia a la que el rayo `origen + t·direccion` atraviesa el triángulo
    /// (Möller-Trumbore). Los bordes cuentan: las diagonales de una cara la parten en
    /// triángulos y un punto sobre una diagonal tiene que quedar tapado igual.
    fn choque(&self, origen: DVec3, direccion: DVec3) -> Option<f64> {
        const BORDE: f64 = -1e-9;
        let e1 = self.p[1] - self.p[0];
        let e2 = self.p[2] - self.p[0];
        let h = direccion.cross(e2);
        let det = e1.dot(h);
        // Rayo paralelo a la cara (la cara se ve de canto).
        if det.abs() < 1e-12 * e1.length() * e2.length() {
            return None;
        }
        let f = 1.0 / det;
        let s = origen - self.p[0];
        let u = f * s.dot(h);
        if u < BORDE || u > 1.0 - BORDE {
            return None;
        }
        let q = s.cross(e1);
        let v = f * direccion.dot(q);
        if v < BORDE || u + v > 1.0 - BORDE {
            return None;
        }
        Some(f * e2.dot(q))
    }
}

/// Una arista de la malla por sus dos puntas redondeadas: las normales de las caras que la
/// comparten y sus puntas.
type CarasPorArista = HashMap<([i64; 3], [i64; 3]), (Vec<DVec3>, DVec3, DVec3)>;

/// Las aristas que se dibujan de una pieza en esta vista: las vivas, los bordes sueltos y
/// las siluetas.
fn aristas_de_la_vista(triangulos: &[Triangulo], ejes: &Ejes) -> Vec<Arista3> {
    const ESCALA: f64 = 1e6;
    let coseno_minimo = ANGULO_MINIMO_GRADOS.to_radians().cos();
    let clave = |p: DVec3| (p * ESCALA).round().as_i64vec3().to_array();
    let mut por_arista: CarasPorArista = HashMap::new();
    for t in triangulos {
        if t.normal == DVec3::ZERO {
            continue;
        }
        for i in 0..3 {
            let (a, b) = (t.p[i], t.p[(i + 1) % 3]);
            let (ka, kb) = (clave(a), clave(b));
            if ka == kb {
                continue;
            }
            let (k, a, b) = if ka < kb {
                ((ka, kb), a, b)
            } else {
                ((kb, ka), b, a)
            };
            por_arista
                .entry(k)
                .or_insert_with(|| (Vec::new(), a, b))
                .0
                .push(t.normal);
        }
    }
    // Una cara mira hacia quien dibuja si su normal va contra la mirada.
    let frente = |n: DVec3| -n.dot(ejes.mirada);
    let mut v: Vec<Arista3> = por_arista
        .into_values()
        .filter(|(normales, _, _)| match normales.as_slice() {
            [n1, n2] => {
                let viva = n1.dot(*n2) < coseno_minimo;
                let (f1, f2) = (frente(*n1), frente(*n2));
                let silueta = (f1 > 1e-9 && f2 < -1e-9) || (f1 < -1e-9 && f2 > 1e-9);
                viva || silueta
            }
            _ => true,
        })
        .map(|(_, a, b)| Arista3(a, b))
        .collect();
    // Orden estable, para que el dibujo salga igual cada vez.
    v.sort_by(|x, y| {
        x.0.to_array()
            .partial_cmp(&y.0.to_array())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                x.1.to_array()
                    .partial_cmp(&y.1.to_array())
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    v
}

/// Si alguna cara tapa el punto, mirando desde quien dibuja.
fn tapado(
    p: DVec3,
    ejes: &Ejes,
    triangulos: &[Triangulo],
    grilla: &Grilla,
    candidatas: &mut Vec<usize>,
) -> bool {
    let q = ejes.proyectar(p);
    grilla.buscar(q, q, candidatas);
    let hacia_el_ojo = -ejes.mirada;
    candidatas.iter().any(|&i| {
        let t = &triangulos[i];
        q.x >= t.min.x
            && q.x <= t.max.x
            && q.y >= t.min.y
            && q.y <= t.max.y
            && t.choque(p, hacia_el_ojo)
                .is_some_and(|d| d > TOLERANCIA_RAYO)
    })
}

fn agregar(dibujo: &mut DibujoVista, p: DVec2, q: DVec2, tramo: (f64, f64, bool), ocultas: bool) {
    let (t0, t1, visible) = tramo;
    let a = p.lerp(q, t0);
    let b = p.lerp(q, t1);
    if a.distance(b) <= LARGO_MINIMO {
        return;
    }
    if visible {
        dibujo.visibles.push((a, b));
    } else if ocultas {
        dibujo.ocultas.push((a, b));
    }
}

/// Dónde cruza el tramo `p`–`q` al tramo `r`–`s`, como fracción de `p`–`q`, si se
/// cruzan de verdad (no en las puntas de `p`–`q` y no si son paralelos).
fn cruce_2d(p: DVec2, q: DVec2, r: DVec2, s: DVec2) -> Option<f64> {
    let d = q - p;
    let e = s - r;
    let den = d.perp_dot(e);
    if den.abs() < 1e-12 * d.length() * e.length() {
        return None;
    }
    let w = r - p;
    let t = w.perp_dot(e) / den;
    let u = w.perp_dot(d) / den;
    const E: f64 = 1e-9;
    ((E..=1.0 - E).contains(&t) && (-E..=1.0 + E).contains(&u)).then_some(t)
}

/// Saca los tramos repetidos (con las puntas iguales a una milésima de mm, en cualquier
/// orden), conservando el orden de los demás.
fn sin_repetidos(tramos: &mut Vec<Tramo>) {
    let clave = |p: DVec2| ((p.x * 1e3).round() as i64, (p.y * 1e3).round() as i64);
    let mut vistos = std::collections::HashSet::new();
    tramos.retain(|(a, b)| {
        let (ka, kb) = (clave(*a), clave(*b));
        vistos.insert(if ka <= kb { (ka, kb) } else { (kb, ka) })
    });
}

/// Si el punto `x` está sobre el tramo `p`–`q` (a menos de una milésima de mm).
fn sobre_tramo(x: DVec2, p: DVec2, q: DVec2) -> bool {
    const E: f64 = 1e-3;
    let d = q - p;
    let largo2 = d.length_squared();
    if largo2 < 1e-18 {
        return x.distance(p) < E;
    }
    let t = (x - p).dot(d) / largo2;
    let margen = E / largo2.sqrt();
    (-margen..=1.0 + margen).contains(&t) && x.distance(p + d * t.clamp(0.0, 1.0)) < E
}

fn caja_de(puntos: impl Iterator<Item = DVec2>) -> Option<(DVec2, DVec2)> {
    puntos.fold(None, |c, p| match c {
        None => Some((p, p)),
        Some((a, b)) => Some((a.min(p), b.max(p))),
    })
}

/// Grilla uniforme en el plano del dibujo: cada celda guarda qué elementos (por su caja)
/// la tocan.
struct Grilla {
    min: DVec2,
    lado: f64,
    columnas: usize,
    filas: usize,
    celdas: Vec<Vec<usize>>,
}

impl Grilla {
    fn nueva(
        min: DVec2,
        max: DVec2,
        cantidad: usize,
        cajas: impl Iterator<Item = (DVec2, DVec2)>,
    ) -> Self {
        let tam = (max - min).max(DVec2::splat(1.0));
        // Unas pocas cosas por celda, sin pasarse de un millón de celdas.
        let celdas_deseadas = (cantidad as f64).clamp(1.0, 1.0e6);
        let lado = ((tam.x * tam.y) / celdas_deseadas).sqrt().max(1e-3);
        let columnas = ((tam.x / lado).ceil() as usize).clamp(1, 4096);
        let filas = ((tam.y / lado).ceil() as usize).clamp(1, 4096);
        let mut g = Grilla {
            min,
            lado,
            columnas,
            filas,
            celdas: vec![Vec::new(); columnas * filas],
        };
        for (i, (a, b)) in cajas.enumerate() {
            let (c0, f0) = g.celda(a);
            let (c1, f1) = g.celda(b);
            for f in f0..=f1 {
                for c in c0..=c1 {
                    g.celdas[f * g.columnas + c].push(i);
                }
            }
        }
        g
    }

    fn celda(&self, p: DVec2) -> (usize, usize) {
        let c = ((p.x - self.min.x) / self.lado).floor();
        let f = ((p.y - self.min.y) / self.lado).floor();
        (
            (c.max(0.0) as usize).min(self.columnas - 1),
            (f.max(0.0) as usize).min(self.filas - 1),
        )
    }

    /// Los elementos de las celdas que toca la caja `a`–`b`, sin repetir.
    fn buscar(&self, a: DVec2, b: DVec2, salida: &mut Vec<usize>) {
        salida.clear();
        let (c0, f0) = self.celda(a);
        let (c1, f1) = self.celda(b);
        for f in f0..=f1 {
            for c in c0..=c1 {
                salida.extend_from_slice(&self.celdas[f * self.columnas + c]);
            }
        }
        if (c0, f0) != (c1, f1) {
            salida.sort_unstable();
            salida.dedup();
        }
    }
}

#[cfg(test)]
mod tests {
    use nucleo::{IdMaterial, IdPieza};

    use super::*;
    use crate::csg::pieza_con_cortes;

    fn pieza(id: u64, origen: DVec3, tam: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    const OPCIONES: OpcionesVista = OpcionesVista {
        ocultas: true,
        extension_ejes: 3.0,
    };

    fn largo_total(t: &[Tramo]) -> f64 {
        t.iter().map(|(a, b)| a.distance(*b)).sum()
    }

    #[test]
    fn un_cubo_de_frente_es_un_cuadrado_sin_ocultas() {
        // Cubo de 100: de frente se ve un cuadrado de 400 mm de perímetro. Las aristas de
        // atrás caen justo detrás de las de adelante (en el borde de las caras, que no
        // tapan): no quedan ocultas sueltas. Las de las caras de costado, de canto,
        // tampoco.
        let p = pieza(1, DVec3::ZERO, [100.0, 100.0, 100.0]);
        let malla = pieza_con_cortes(&p.medidas, &[]);
        let d = dibujar(
            &[PiezaVista {
                pieza: &p,
                malla: &malla,
                operaciones: &[],
            }],
            Vista::Frente,
            OPCIONES,
        );
        assert_eq!(
            d.caja,
            Some((DVec2::new(0.0, 0.0), DVec2::new(100.0, 100.0)))
        );
        assert!(d.ocultas.is_empty(), "ocultas: {:?}", d.ocultas);
        // Las cuatro aristas de adelante, y las de atrás encima (visibles, en el borde).
        assert!(largo_total(&d.visibles) >= 400.0 - 1e-6);
    }

    #[test]
    fn un_agujero_pasante_visto_de_costado_da_dos_ocultas_y_un_eje() {
        // Tabla de 200 × 100 × 20 con un agujero Ø10 que la atraviesa de arriba abajo en
        // (100, 50). De frente, el agujero queda adentro: se ven sus dos generatrices como
        // ocultas, de 20 mm cada una, en x = 95 y x = 105 (con el polígono de la malla, un
        // poco hacia adentro), y su eje vertical, de 20 + 2 × 3 mm.
        let p = pieza(1, DVec3::ZERO, [200.0, 100.0, 20.0]);
        let op = Operacion::Agujero {
            boca: DVec3::new(100.0, 50.0, 20.0),
            eje: DVec3::NEG_Z,
            diametro: 10.0,
            profundidad: 20.0,
        };
        let ops = [op];
        let malla = pieza_con_cortes(&p.medidas, &ops);
        let d = dibujar(
            &[PiezaVista {
                pieza: &p,
                malla: &malla,
                operaciones: &ops,
            }],
            Vista::Frente,
            OPCIONES,
        );
        let verticales: Vec<&Tramo> = d
            .ocultas
            .iter()
            .filter(|(a, b)| (a.x - b.x).abs() < 1e-6)
            .collect();
        assert!(!verticales.is_empty(), "ocultas: {:?}", d.ocultas);
        let xs: Vec<f64> = verticales.iter().map(|(a, _)| a.x).collect();
        let (izq, der) = (
            xs.iter().copied().fold(f64::MAX, f64::min),
            xs.iter().copied().fold(f64::MIN, f64::max),
        );
        assert!((94.5..=95.5).contains(&izq) && (104.5..=105.5).contains(&der));
        for (a, b) in &verticales {
            assert!((a.distance(*b) - 20.0).abs() < 1e-6);
        }
        // Un eje vertical de 26 mm por el centro.
        assert_eq!(d.ejes.len(), 1);
        let (a, b) = d.ejes[0];
        assert!((a.x - 100.0).abs() < 1e-9 && (a.distance(b) - 26.0).abs() < 1e-9);

        // Desde arriba, el agujero se ve de punta: su borde es visible y lleva una cruz.
        let d = dibujar(
            &[PiezaVista {
                pieza: &p,
                malla: &malla,
                operaciones: &ops,
            }],
            Vista::Planta,
            OPCIONES,
        );
        assert_eq!(d.ejes.len(), 2);
        let circulo: f64 = d
            .visibles
            .iter()
            .filter(|(a, _)| a.distance(DVec2::new(100.0, 50.0)) < 6.0)
            .map(|(a, b)| a.distance(*b))
            .sum();
        // El perímetro del polígono inscripto (casi π × 10). La boca de abajo queda justo
        // detrás de la de arriba y no se repite.
        let pi_d = std::f64::consts::PI * 10.0;
        assert!(circulo > 0.98 * pi_d && circulo <= pi_d, "{circulo}");
    }

    #[test]
    fn una_pieza_tapa_a_otra() {
        // Una tabla de 300 × 20 × 300 adelante (y de 0 a 20) y un listón de 50 × 50 × 100
        // atrás (y de 100 a 150), en x de 100 a 150 y z de 100 a 200: de frente, el listón
        // queda entero detrás de la tabla, así que sus cuatro aristas de frente salen
        // ocultas: 2 × 50 + 2 × 100 = 300 mm.
        let tabla = pieza(1, DVec3::ZERO, [300.0, 20.0, 300.0]);
        let liston = pieza(2, DVec3::new(100.0, 100.0, 100.0), [50.0, 50.0, 100.0]);
        let mt = pieza_con_cortes(&tabla.medidas, &[]);
        let ml = pieza_con_cortes(&liston.medidas, &[]);
        let piezas = [
            PiezaVista {
                pieza: &tabla,
                malla: &mt,
                operaciones: &[],
            },
            PiezaVista {
                pieza: &liston,
                malla: &ml,
                operaciones: &[],
            },
        ];
        let d = dibujar(&piezas, Vista::Frente, OPCIONES);
        assert!(
            (largo_total(&d.ocultas) - 300.0).abs() < 1e-6,
            "{:?}",
            d.ocultas
        );
        assert!(d.visibles.iter().all(|(a, b)| {
            let m = (*a + *b) * 0.5;
            // Ninguna visible adentro del contorno de la tabla.
            !(m.x > 1.0 && m.x < 299.0 && m.y > 1.0 && m.y < 299.0)
        }));
        // Desde atrás, el listón tapa una parte de la tabla: la tabla no pierde su
        // contorno, que queda afuera del listón.
        let d = dibujar(&piezas, Vista::Posterior, OPCIONES);
        assert!(d.ocultas.is_empty());
        // Sin ocultas (como en la isométrica), no hay ninguna.
        let d = dibujar(
            &piezas,
            Vista::Frente,
            OpcionesVista {
                ocultas: false,
                ..OPCIONES
            },
        );
        assert!(d.ocultas.is_empty());
    }

    #[test]
    fn ejes_de_las_vistas() {
        // De frente se mira hacia +Y, con X a la derecha y Z arriba; la lateral izquierda
        // se mira desde -X: a la derecha queda -Y (el frente del mueble, a la izquierda).
        let f = Vista::Frente.ejes();
        assert_eq!((f.derecha, f.arriba), (DVec3::X, DVec3::Z));
        let l = Vista::LateralIzquierda.ejes();
        assert_eq!((l.derecha, l.arriba), (DVec3::NEG_Y, DVec3::Z));
        let p = Vista::Planta.ejes();
        assert_eq!((p.derecha, p.arriba), (DVec3::X, DVec3::Y));
        let i = Vista::Isometrica.ejes();
        assert!(i.arriba.z > 0.0 && (i.derecha.length() - 1.0).abs() < 1e-12);
    }
}
