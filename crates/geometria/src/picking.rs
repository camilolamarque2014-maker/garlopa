//! Picking: qué pieza está bajo el mouse, y selección por rectángulo (ventana o cruce).

use std::collections::HashMap;
use std::sync::Arc;

use glam::{DVec2, DVec3};
use nucleo::{IdPieza, Pieza};

use crate::cache::MallaPieza;
use crate::malla::Malla;
use crate::pieza::{Cara, aristas, esquinas_de_cara, normal};

/// Las mallas cortadas de las piezas que tienen cortes, tal como se dibujan. Las demás se
/// eligen con su caja.
pub type MallasPiezas = HashMap<IdPieza, Arc<MallaPieza>>;

/// Una semirrecta: desde `origen` hacia `direccion` (normalizada).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rayo {
    pub origen: DVec3,
    pub direccion: DVec3,
}

impl Rayo {
    pub fn nuevo(origen: DVec3, direccion: DVec3) -> Self {
        Self {
            origen,
            direccion: direccion.normalize_or(DVec3::NEG_Z),
        }
    }

    pub fn punto(&self, distancia: f64) -> DVec3 {
        self.origen + self.direccion * distancia
    }

    /// Dónde corta un plano (dado por un punto y su normal), si lo corta adelante.
    pub fn cortar_plano(&self, punto: DVec3, normal: DVec3) -> Option<DVec3> {
        let denominador = self.direccion.dot(normal);
        if denominador.abs() < 1e-12 {
            return None;
        }
        let t = (punto - self.origen).dot(normal) / denominador;
        (t >= 0.0).then(|| self.punto(t))
    }

    /// Distancia, sobre la recta que pasa por `punto` con dirección `eje`, del punto más
    /// cercano al rayo. Sirve para "levantar" el espesor con el mouse.
    pub fn parametro_mas_cercano_en_recta(&self, punto: DVec3, eje: DVec3) -> Option<f64> {
        // Mínima distancia entre dos rectas: p(s) = punto + s·eje, r(t) = origen + t·dir.
        let w = punto - self.origen;
        let a = eje.dot(eje);
        let b = eje.dot(self.direccion);
        let c = self.direccion.dot(self.direccion);
        let d = eje.dot(w);
        let e = self.direccion.dot(w);
        let denominador = a * c - b * b;
        if denominador.abs() < 1e-12 {
            return None; // paralelas
        }
        Some((b * e - c * d) / denominador)
    }
}

/// Dónde el rayo toca una pieza.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impacto {
    pub distancia: f64,
    pub punto: DVec3,
    pub normal: DVec3,
    pub cara: Cara,
}

/// Corta el rayo con la caja de la pieza (método de las placas, en los ejes de la pieza).
pub fn intersecar_pieza(rayo: &Rayo, pieza: &Pieza) -> Option<Impacto> {
    let t = &pieza.transformacion;
    let o = t.invertir(rayo.origen);
    let d = t.rotacion.inverse() * rayo.direccion;
    let tam = pieza.medidas.como_vector();

    let mut t_entrada = f64::NEG_INFINITY;
    let mut t_salida = f64::INFINITY;
    let mut cara_entrada = None;
    for eje in 0..3 {
        if d[eje].abs() < 1e-12 {
            if o[eje] < 0.0 || o[eje] > tam[eje] {
                return None;
            }
            continue;
        }
        let t0 = (0.0 - o[eje]) / d[eje];
        let t1 = (tam[eje] - o[eje]) / d[eje];
        // Entra por la cara negativa si avanza hacia +, por la positiva si avanza hacia -.
        let (cerca, lejos, positiva) = if t0 < t1 {
            (t0, t1, false)
        } else {
            (t1, t0, true)
        };
        if cerca > t_entrada {
            t_entrada = cerca;
            cara_entrada = Some(Cara { eje, positiva });
        }
        t_salida = t_salida.min(lejos);
        if t_entrada > t_salida {
            return None;
        }
    }
    let cara = cara_entrada?;
    // Si el origen está adentro de la pieza (t_entrada < 0) no cuenta.
    if t_entrada < 0.0 {
        return None;
    }
    Some(Impacto {
        distancia: t_entrada,
        punto: rayo.punto(t_entrada),
        normal: normal(pieza, cara),
        cara,
    })
}

/// Corta el rayo con la malla cortada de la pieza (en sus coordenadas): lo que se ve, con
/// los agujeros, las colas y los ingletes. La cara es la de la caja a la que mira el
/// triángulo tocado.
pub fn intersecar_malla(rayo: &Rayo, pieza: &Pieza, malla: &Malla) -> Option<Impacto> {
    let t = &pieza.transformacion;
    let o = t.invertir(rayo.origen);
    let d = t.rotacion.inverse() * rayo.direccion;
    let vertice = |i: u32| malla.vertices.get(i as usize).map(|&v| DVec3::from(v));
    let mut mejor: Option<(f64, DVec3)> = None;
    for tri in &malla.triangulos {
        let (Some(a), Some(b), Some(c)) = (vertice(tri[0]), vertice(tri[1]), vertice(tri[2]))
        else {
            continue;
        };
        if let Some(dist) = cortar_triangulo(o, d, a, b, c)
            && mejor.is_none_or(|(m, _)| dist < m)
        {
            mejor = Some((dist, (b - a).cross(c - a)));
        }
    }
    let (distancia, n) = mejor?;
    // La normal, del lado de donde viene el rayo; la cara, la del eje en que más apunta.
    let n = if n.dot(d) > 0.0 { -n } else { n };
    let eje = (0..3)
        .max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs()))
        .unwrap_or(2);
    let cara = Cara {
        eje,
        positiva: n[eje] > 0.0,
    };
    Some(Impacto {
        distancia,
        punto: rayo.punto(distancia),
        normal: normal(pieza, cara),
        cara,
    })
}

/// Möller–Trumbore, sin importar de qué lado mira el triángulo: la distancia sobre el rayo
/// (`d` unitaria) hasta el triángulo, si lo corta adelante.
fn cortar_triangulo(o: DVec3, d: DVec3, a: DVec3, b: DVec3, c: DVec3) -> Option<f64> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(-1e-9..=1.0 + 1e-9).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < -1e-9 || u + v > 1.0 + 1e-9 {
        return None;
    }
    let dist = e2.dot(q) * inv;
    (dist > 1e-9).then_some(dist)
}

/// La pieza más cercana que toca el rayo. Las que tienen cortes se prueban con su malla
/// (si está al día con sus medidas): donde dos piezas se superponen (una cola de milano,
/// un inglete) gana la que se ve, y por un agujero o una parte cortada se pasa de largo.
pub fn pieza_bajo_rayo<'a>(
    rayo: &Rayo,
    piezas: impl IntoIterator<Item = &'a Pieza>,
    mallas: &MallasPiezas,
) -> Option<(IdPieza, Impacto)> {
    let mut cajas: Vec<(&Pieza, Impacto)> = piezas
        .into_iter()
        .filter_map(|p| intersecar_pieza(rayo, p).map(|i| (p, i)))
        .collect();
    cajas.sort_by(|a, b| a.1.distancia.total_cmp(&b.1.distancia));
    let mut mejor: Option<(IdPieza, Impacto)> = None;
    for (p, caja) in cajas {
        // La malla está adentro de la caja: una caja más lejos no puede ganar.
        if mejor.is_some_and(|(_, m)| caja.distancia > m.distancia) {
            break;
        }
        let impacto = match mallas.get(&p.id).filter(|m| m.medidas == p.medidas) {
            Some(m) => intersecar_malla(rayo, p, &m.malla),
            None => Some(caja),
        };
        if let Some(i) = impacto
            && mejor.is_none_or(|(_, m)| i.distancia < m.distancia)
        {
            mejor = Some((p.id, i));
        }
    }
    mejor
}

/// Selección por rectángulo, como AutoCAD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModoRectangulo {
    /// De izquierda a derecha: solo lo que queda entero adentro.
    Ventana,
    /// De derecha a izquierda: todo lo que el rectángulo toca.
    Cruce,
}

/// Rectángulo de pantalla (mínimo y máximo, en píxeles o puntos).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rectangulo {
    pub min: DVec2,
    pub max: DVec2,
}

impl Rectangulo {
    pub fn desde_puntos(a: DVec2, b: DVec2) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }

    pub fn contiene(&self, p: DVec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    fn esquinas(&self) -> [DVec2; 4] {
        [
            self.min,
            DVec2::new(self.max.x, self.min.y),
            self.max,
            DVec2::new(self.min.x, self.max.y),
        ]
    }

    /// Si el segmento a-b toca el rectángulo.
    fn toca_segmento(&self, a: DVec2, b: DVec2) -> bool {
        if self.contiene(a) || self.contiene(b) {
            return true;
        }
        let e = self.esquinas();
        (0..4).any(|i| segmentos_se_cortan(a, b, e[i], e[(i + 1) % 4]))
    }
}

fn orientacion(a: DVec2, b: DVec2, c: DVec2) -> f64 {
    (b - a).perp_dot(c - a)
}

fn segmentos_se_cortan(p1: DVec2, p2: DVec2, q1: DVec2, q2: DVec2) -> bool {
    let d1 = orientacion(q1, q2, p1);
    let d2 = orientacion(q1, q2, p2);
    let d3 = orientacion(p1, p2, q1);
    let d4 = orientacion(p1, p2, q2);
    (d1 * d2 < 0.0) && (d3 * d4 < 0.0)
}

/// Si el punto está adentro del cuadrilátero convexo (en cualquier sentido de giro).
fn dentro_de_convexo(p: DVec2, poligono: &[DVec2; 4]) -> bool {
    let signos: Vec<f64> = (0..4)
        .map(|i| orientacion(poligono[i], poligono[(i + 1) % 4], p))
        .collect();
    signos.iter().all(|s| *s >= 0.0) || signos.iter().all(|s| *s <= 0.0)
}

/// Las piezas que selecciona un rectángulo de pantalla. `proyectar` lleva un punto del
/// modelo a la pantalla, o devuelve `None` si está detrás de la cámara (esas piezas no se
/// seleccionan por rectángulo).
pub fn seleccion_por_rectangulo<'a>(
    piezas: impl IntoIterator<Item = &'a Pieza>,
    rect: Rectangulo,
    modo: ModoRectangulo,
    proyectar: impl Fn(DVec3) -> Option<DVec2>,
) -> Vec<IdPieza> {
    piezas
        .into_iter()
        .filter(|p| {
            let Some(esquinas) = p
                .esquinas()
                .iter()
                .map(|e| proyectar(*e))
                .collect::<Option<Vec<DVec2>>>()
            else {
                return false;
            };
            match modo {
                ModoRectangulo::Ventana => esquinas.iter().all(|e| rect.contiene(*e)),
                ModoRectangulo::Cruce => {
                    // La proyección de una caja es la unión de sus caras: el rectángulo la
                    // toca si toca una arista o si queda entero adentro de una cara.
                    let toca_arista =
                        aristas(p)
                            .iter()
                            .any(|(a, b)| match (proyectar(*a), proyectar(*b)) {
                                (Some(a), Some(b)) => rect.toca_segmento(a, b),
                                _ => false,
                            });
                    toca_arista || {
                        let centro = (rect.min + rect.max) * 0.5;
                        Cara::TODAS.iter().any(|c| {
                            let q = esquinas_de_cara(p, *c).map(&proyectar);
                            match q {
                                [Some(a), Some(b), Some(c), Some(d)] => {
                                    dentro_de_convexo(centro, &[a, b, c, d])
                                }
                                _ => false,
                            }
                        })
                    }
                }
            }
        })
        .map(|p| p.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use glam::DQuat;
    use nucleo::IdMaterial;

    use super::*;

    fn tabla(id: u64, origen: DVec3, tam: [f64; 3]) -> Pieza {
        Pieza::desde_caja(
            IdPieza(id),
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    #[test]
    fn un_rayo_desde_arriba_toca_la_cara_de_arriba() {
        // Tabla de 600 × 400 × 18 en el piso; rayo vertical desde z = 1000 en (300, 200).
        let p = tabla(1, DVec3::ZERO, [600.0, 400.0, 18.0]);
        let r = Rayo::nuevo(DVec3::new(300.0, 200.0, 1000.0), DVec3::NEG_Z);
        let i = intersecar_pieza(&r, &p).unwrap_or_else(|| panic!("tiene que tocar"));
        assert!((i.distancia - 982.0).abs() < 1e-9);
        assert!((i.punto - DVec3::new(300.0, 200.0, 18.0)).length() < 1e-9);
        assert!((i.normal - DVec3::Z).length() < 1e-9);
        assert_eq!(
            i.cara,
            Cara {
                eje: 2,
                positiva: true
            }
        );
    }

    #[test]
    fn un_rayo_que_pasa_al_costado_no_toca() {
        let p = tabla(1, DVec3::ZERO, [600.0, 400.0, 18.0]);
        let r = Rayo::nuevo(DVec3::new(700.0, 200.0, 1000.0), DVec3::NEG_Z);
        assert_eq!(intersecar_pieza(&r, &p), None);
        // Mirando para el otro lado tampoco.
        let r = Rayo::nuevo(DVec3::new(300.0, 200.0, 1000.0), DVec3::Z);
        assert_eq!(intersecar_pieza(&r, &p), None);
    }

    #[test]
    fn toca_una_pieza_rotada() {
        // Cubo de 100 mm girado 45° sobre Z alrededor de su esquina en el origen. Visto
        // desde arriba es un rombo con vértices en (0, 0), (70,71, 70,71), (-70,71, 70,71)
        // y (0, 141,42). Un rayo horizontal por y = 70,71 entra por el vértice izquierdo.
        let mut p = tabla(1, DVec3::ZERO, [100.0, 100.0, 100.0]);
        p.transformacion.rotacion = DQuat::from_rotation_z(std::f64::consts::FRAC_PI_4);
        let h = 50.0 * std::f64::consts::SQRT_2;
        let r = Rayo::nuevo(DVec3::new(-500.0, h, 50.0), DVec3::X);
        let i = intersecar_pieza(&r, &p).unwrap_or_else(|| panic!("tiene que tocar"));
        // El vértice izquierdo del rombo está en x = -70,71.
        assert!((i.punto.x + h).abs() < 1e-6, "{:?}", i.punto);
    }

    #[test]
    fn elige_la_pieza_mas_cercana() {
        let abajo = tabla(1, DVec3::ZERO, [600.0, 400.0, 18.0]);
        let arriba = tabla(2, DVec3::new(0.0, 0.0, 300.0), [600.0, 400.0, 18.0]);
        let r = Rayo::nuevo(DVec3::new(300.0, 200.0, 1000.0), DVec3::NEG_Z);
        let (id, _) = pieza_bajo_rayo(&r, [&abajo, &arriba], &MallasPiezas::new())
            .unwrap_or_else(|| panic!("toca"));
        assert_eq!(id, IdPieza(2));
    }

    #[test]
    fn cortar_el_piso() {
        let r = Rayo::nuevo(DVec3::new(0.0, 0.0, 100.0), DVec3::new(1.0, 0.0, -1.0));
        let p = r
            .cortar_plano(DVec3::ZERO, DVec3::Z)
            .unwrap_or_else(|| panic!("corta"));
        assert!((p - DVec3::new(100.0, 0.0, 0.0)).length() < 1e-9);
        // Mirando para arriba no corta el piso.
        let r = Rayo::nuevo(DVec3::new(0.0, 0.0, 100.0), DVec3::Z);
        assert_eq!(r.cortar_plano(DVec3::ZERO, DVec3::Z), None);
    }

    #[test]
    fn punto_mas_cercano_sobre_una_recta_vertical() {
        // Rayo horizontal a z = 250 que pasa por encima del eje Z: el punto más cercano
        // sobre la recta vertical por el origen está a 250 mm.
        let r = Rayo::nuevo(DVec3::new(-1000.0, 0.0, 250.0), DVec3::X);
        let s = r
            .parametro_mas_cercano_en_recta(DVec3::ZERO, DVec3::Z)
            .unwrap_or_else(|| panic!("no son paralelas"));
        assert!((s - 250.0).abs() < 1e-9);
    }

    /// Proyección de prueba: vista desde arriba, 1 mm = 1 píxel, y hacia abajo en pantalla.
    fn desde_arriba(p: DVec3) -> Option<DVec2> {
        Some(DVec2::new(p.x, -p.y))
    }

    #[test]
    fn ventana_solo_toma_lo_que_queda_entero_adentro() {
        let chica = tabla(1, DVec3::ZERO, [100.0, 100.0, 18.0]);
        let grande = tabla(2, DVec3::new(200.0, 0.0, 0.0), [500.0, 100.0, 18.0]);
        let rect = Rectangulo::desde_puntos(DVec2::new(-10.0, 10.0), DVec2::new(400.0, -110.0));
        let ids = seleccion_por_rectangulo(
            [&chica, &grande],
            rect,
            ModoRectangulo::Ventana,
            desde_arriba,
        );
        assert_eq!(ids, vec![IdPieza(1)]);
        let ids =
            seleccion_por_rectangulo([&chica, &grande], rect, ModoRectangulo::Cruce, desde_arriba);
        assert_eq!(ids, vec![IdPieza(1), IdPieza(2)]);
    }

    #[test]
    fn cruce_toma_una_pieza_aunque_el_rectangulo_quede_adentro_de_una_cara() {
        let grande = tabla(1, DVec3::ZERO, [1000.0, 1000.0, 18.0]);
        let rect = Rectangulo::desde_puntos(DVec2::new(400.0, -400.0), DVec2::new(500.0, -500.0));
        assert_eq!(
            seleccion_por_rectangulo([&grande], rect, ModoRectangulo::Cruce, desde_arriba),
            vec![IdPieza(1)]
        );
        assert!(
            seleccion_por_rectangulo([&grande], rect, ModoRectangulo::Ventana, desde_arriba)
                .is_empty()
        );
    }

    #[test]
    fn las_piezas_detras_de_la_camara_no_se_seleccionan() {
        let p = tabla(1, DVec3::ZERO, [100.0, 100.0, 18.0]);
        let rect = Rectangulo::desde_puntos(DVec2::splat(-1e6), DVec2::splat(1e6));
        assert!(seleccion_por_rectangulo([&p], rect, ModoRectangulo::Cruce, |_| None).is_empty());
    }

    #[test]
    fn en_un_inglete_gana_la_pieza_que_se_ve() {
        use nucleo::union::{IdUnion, Parametros, Union};
        use std::time::Duration;
        // Esquina de caja: costado de 18 × 300 × 90 y frente de 400 × 18 × 90, superpuestos
        // en la columna de 18 × 18 × 90 de la esquina (0, 0). El inglete parte la columna
        // en la diagonal de (0, 0) a (18, 18): la cara de afuera del frente (y = 0) llega
        // hasta x = 0 y la del costado (x = 0), hasta y = 0.
        let costado = tabla(1, DVec3::ZERO, [18.0, 300.0, 90.0]);
        let frente = tabla(2, DVec3::ZERO, [400.0, 18.0, 90.0]);
        let union = Union {
            id: IdUnion(1),
            piezas: [costado.id, frente.id],
            parametros: Parametros::IngleteSimple,
            posiciones: None,
        };
        let r = crate::uniones::calcular(&union, &costado, &frente);
        let mut mallas = MallasPiezas::new();
        for p in [&costado, &frente] {
            let ops: Vec<_> = r
                .operaciones
                .iter()
                .filter(|(id, _)| *id == p.id)
                .map(|(_, op)| op.clone())
                .collect();
            assert!(!ops.is_empty(), "el inglete corta las dos");
            let malla = MallaPieza {
                medidas: p.medidas,
                malla: crate::csg::pieza_con_cortes(&p.medidas, &ops),
                aristas: Vec::new(),
                duracion: Duration::ZERO,
            };
            mallas.insert(p.id, Arc::new(malla));
        }
        let piezas = [&costado, &frente];
        // Desde adelante, en x = 4 (dentro de la columna): las dos cajas empiezan en y = 0
        // y empatan; con las mallas, ahí se ve el frente.
        let adelante = Rayo::nuevo(DVec3::new(4.0, -100.0, 45.0), DVec3::Y);
        let (id, i) = pieza_bajo_rayo(&adelante, piezas, &mallas).unwrap_or_else(|| panic!("toca"));
        assert_eq!(id, frente.id);
        assert!((i.distancia - 100.0).abs() < 1e-6);
        // La cara es la misma que da la caja: la de afuera del frente.
        let cara_caja = intersecar_pieza(&adelante, &frente).map(|c| c.cara);
        assert_eq!(Some(i.cara), cara_caja);
        assert!((i.normal - DVec3::NEG_Y).length() < 1e-9);
        // Desde el costado, en y = 4: se ve el costado.
        let costado_afuera = Rayo::nuevo(DVec3::new(-100.0, 4.0, 45.0), DVec3::X);
        let (id, i) =
            pieza_bajo_rayo(&costado_afuera, piezas, &mallas).unwrap_or_else(|| panic!("toca"));
        assert_eq!(id, costado.id);
        assert!((i.distancia - 100.0).abs() < 1e-6);
        // Desde arriba, en (4, 10): la diagonal pasa por (10, 10), así que (4, 10) queda del
        // lado del costado (x < y).
        let arriba = Rayo::nuevo(DVec3::new(4.0, 10.0, 200.0), DVec3::NEG_Z);
        let (id, i) = pieza_bajo_rayo(&arriba, piezas, &mallas).unwrap_or_else(|| panic!("toca"));
        assert_eq!(id, costado.id);
        assert!((i.distancia - 110.0).abs() < 1e-6);
        // Y en (10, 4), del lado del frente.
        let arriba = Rayo::nuevo(DVec3::new(10.0, 4.0, 200.0), DVec3::NEG_Z);
        let (id, _) = pieza_bajo_rayo(&arriba, piezas, &mallas).unwrap_or_else(|| panic!("toca"));
        assert_eq!(id, frente.id);
    }
}
