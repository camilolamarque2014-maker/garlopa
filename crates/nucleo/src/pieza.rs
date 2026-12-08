//! La pieza: un sólido de madera con medidas, material, veta, tapacantos y posición.

use glam::{DMat3, DQuat, DVec3};
use serde::{Deserialize, Serialize};

use crate::material::IdMaterial;

/// Identificador de una pieza dentro de un proyecto. No se reutiliza.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdPieza(pub u64);

/// Identificador de una etiqueta (capa).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdEtiqueta(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPieza {
    #[default]
    Tabla,
    Liston,
    Placa,
    /// Tarugo o espiga redonda.
    Tarugo,
    /// Pieza torneada simple (cilindro).
    Torneada,
}

/// Hacia dónde corre la veta, en los ejes de la pieza.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Veta {
    /// A lo largo del largo (lo normal).
    #[default]
    Largo,
    Ancho,
    /// MDF, aglomerado y otros tableros sin dirección.
    SinVeta,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Tapacanto {
    #[default]
    Ninguno,
    /// PVC de 0,45 mm.
    Pvc045,
    /// PVC de 2 mm.
    Pvc2,
    /// Chapa de madera.
    Chapa,
}

/// Medidas de la pieza en mm. Por convención, largo ≥ ancho ≥ espesor
/// (ver [`Pieza::desde_caja`]); el despiece y la veta dependen de eso.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Medidas {
    pub largo: f64,
    pub ancho: f64,
    pub espesor: f64,
}

impl Medidas {
    pub fn como_vector(&self) -> DVec3 {
        DVec3::new(self.largo, self.ancho, self.espesor)
    }

    pub fn son_validas(&self) -> bool {
        [self.largo, self.ancho, self.espesor]
            .iter()
            .all(|v| v.is_finite() && *v >= MEDIDA_MINIMA)
    }
}

/// Medida más chica que se acepta: 0,1 mm.
pub const MEDIDA_MINIMA: f64 = 0.1;

/// Dónde está la pieza: un punto del modelo cae en
/// `posicion + rotacion * punto_local`.
///
/// En los ejes propios de la pieza, la caja va de (0, 0, 0) a (largo, ancho, espesor):
/// X local = largo, Y local = ancho, Z local = espesor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transformacion {
    pub posicion: DVec3,
    pub rotacion: DQuat,
}

impl Default for Transformacion {
    fn default() -> Self {
        Self {
            posicion: DVec3::ZERO,
            rotacion: DQuat::IDENTITY,
        }
    }
}

impl Transformacion {
    pub fn aplicar(&self, local: DVec3) -> DVec3 {
        self.posicion + self.rotacion * local
    }

    /// Lleva un punto del modelo a los ejes de la pieza.
    pub fn invertir(&self, mundo: DVec3) -> DVec3 {
        self.rotacion.inverse() * (mundo - self.posicion)
    }
}

/// Un movimiento rígido: rotar alrededor de `centro` y después trasladar. Es lo que hacen
/// las herramientas Mover y Rotar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movimiento {
    pub rotacion: DQuat,
    pub centro: DVec3,
    pub traslacion: DVec3,
}

impl Default for Movimiento {
    fn default() -> Self {
        Self {
            rotacion: DQuat::IDENTITY,
            centro: DVec3::ZERO,
            traslacion: DVec3::ZERO,
        }
    }
}

impl Movimiento {
    pub fn traslacion(d: DVec3) -> Self {
        Self {
            traslacion: d,
            ..Self::default()
        }
    }

    /// Giro de `angulo` radianes alrededor del eje que pasa por `centro` con dirección `eje`
    /// (regla de la mano derecha).
    pub fn rotacion(centro: DVec3, eje: DVec3, angulo: f64) -> Self {
        Self {
            rotacion: DQuat::from_axis_angle(eje.normalize_or(DVec3::Z), angulo),
            centro,
            traslacion: DVec3::ZERO,
        }
    }

    pub fn aplicar_punto(&self, p: DVec3) -> DVec3 {
        self.centro + self.rotacion * (p - self.centro) + self.traslacion
    }

    pub fn aplicar_transformacion(&self, t: &Transformacion) -> Transformacion {
        Transformacion {
            posicion: self.aplicar_punto(t.posicion),
            rotacion: (self.rotacion * t.rotacion).normalize(),
        }
    }

    /// La misma pieza movida (mismo id).
    pub fn aplicar(&self, pieza: &Pieza) -> Pieza {
        let mut p = pieza.clone();
        p.transformacion = self.aplicar_transformacion(&pieza.transformacion);
        p
    }

    /// El movimiento repetido `n` veces (para los arreglos de copias). Con `n = 0`, ninguno.
    pub fn repetido(&self, n: u32) -> Self {
        let mut m = Movimiento {
            centro: self.centro,
            ..Self::default()
        };
        for _ in 0..n {
            m = Movimiento {
                rotacion: (self.rotacion * m.rotacion).normalize(),
                centro: self.centro,
                traslacion: self.rotacion * m.traslacion + self.traslacion,
            };
        }
        m
    }

    /// Una fracción del movimiento: la traslación y el ángulo multiplicados por `f`.
    pub fn fraccion(&self, f: f64) -> Self {
        let (eje, angulo) = self.rotacion.to_axis_angle();
        Self {
            rotacion: DQuat::from_axis_angle(eje, angulo * f),
            centro: self.centro,
            traslacion: self.traslacion * f,
        }
    }

    pub fn es_nulo(&self) -> bool {
        self.traslacion.length() < 1e-9 && self.rotacion.angle_between(DQuat::IDENTITY) < 1e-12
    }
}

/// Cantos de una pieza, para el tapacanto: los dos del largo y los dos del ancho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tapacantos {
    pub largo_1: Tapacanto,
    pub largo_2: Tapacanto,
    pub ancho_1: Tapacanto,
    pub ancho_2: Tapacanto,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pieza {
    pub id: IdPieza,
    pub nombre: String,
    #[serde(default)]
    pub tipo: TipoPieza,
    pub medidas: Medidas,
    pub material: IdMaterial,
    #[serde(default)]
    pub veta: Veta,
    #[serde(default)]
    pub tapacantos: Tapacantos,
    #[serde(default)]
    pub notas: String,
    #[serde(default)]
    pub etiqueta: Option<IdEtiqueta>,
    /// Color de identificación opcional (sRGB); si no hay, se usa el del material.
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    pub transformacion: Transformacion,
    #[serde(default)]
    pub oculta: bool,
    /// Bloqueada: no se mueve, no se gira, no cambia de medidas ni se borra (sí se puede
    /// elegir, ocultar, etiquetar o cambiarle el material).
    #[serde(default)]
    pub bloqueada: bool,
}

impl Pieza {
    /// Crea una pieza que ocupa una caja dada por un origen, tres ejes y tres tamaños.
    ///
    /// - `ejes` tiene que ser una base ortonormal de mano derecha (por ejemplo, los ejes
    ///   del modelo, o los de la cara de otra pieza sobre la que se dibuja).
    /// - Los tamaños pueden ser negativos (se dibujó hacia el otro lado): la caja ocupa
    ///   desde `origen` hasta `origen + Σ ejes[i] · tamanos[i]`.
    ///
    /// La pieza queda con largo ≥ ancho ≥ espesor: se eligen como X, Y y Z locales los
    /// ejes del tamaño más grande, el del medio y el más chico, sin cambiar el lugar que
    /// ocupa. Devuelve `None` si algún tamaño es menor que [`MEDIDA_MINIMA`].
    /// La misma pieza con otras medidas, creciendo desde su esquina de origen en sus mismos
    /// ejes. Si cambia el orden (por ejemplo, el ancho pasa a ser mayor que el largo), los
    /// ejes se reacomodan para seguir con largo ≥ ancho ≥ espesor sin mover la pieza.
    /// Devuelve `None` si alguna medida no es válida.
    pub fn con_medidas(&self, medidas: Medidas) -> Option<Pieza> {
        let r = self.transformacion.rotacion;
        let nueva = Pieza::desde_caja(
            self.id,
            self.transformacion.posicion,
            [r * DVec3::X, r * DVec3::Y, r * DVec3::Z],
            [medidas.largo, medidas.ancho, medidas.espesor],
            self.material.clone(),
        )?;
        Some(Pieza {
            medidas: nueva.medidas,
            transformacion: nueva.transformacion,
            ..self.clone()
        })
    }

    pub fn desde_caja(
        id: IdPieza,
        origen: DVec3,
        ejes: [DVec3; 3],
        tamanos: [f64; 3],
        material: IdMaterial,
    ) -> Option<Self> {
        if tamanos
            .iter()
            .any(|t| !t.is_finite() || t.abs() < MEDIDA_MINIMA)
        {
            return None;
        }
        // Ejes y tamaños positivos: si un tamaño es negativo se da vuelta el eje.
        let mut ejes_pos = ejes;
        let mut tam = [0.0; 3];
        for i in 0..3 {
            if tamanos[i] < 0.0 {
                ejes_pos[i] = -ejes[i];
            }
            tam[i] = tamanos[i].abs();
        }
        // Orden de mayor a menor.
        let mut orden = [0usize, 1, 2];
        orden.sort_by(|&a, &b| tam[b].total_cmp(&tam[a]));
        let x = ejes_pos[orden[0]];
        let y = ejes_pos[orden[1]];
        // Z = X × Y garantiza mano derecha; puede apuntar al revés del eje original.
        let z = x.cross(y);
        let medidas = Medidas {
            largo: tam[orden[0]],
            ancho: tam[orden[1]],
            espesor: tam[orden[2]],
        };
        let rotacion = DQuat::from_mat3(&DMat3::from_cols(x, y, z)).normalize();

        // La caja pedida ocupa [origen, origen + Σ ejes·tamaños]; su esquina "mínima" en
        // los ejes nuevos es el punto que tiene coordenada local (0, 0, 0).
        let opuesta = origen + ejes[0] * tamanos[0] + ejes[1] * tamanos[1] + ejes[2] * tamanos[2];
        let centro = (origen + opuesta) * 0.5;
        let posicion = centro - rotacion * (medidas.como_vector() * 0.5);

        Some(Self {
            id,
            nombre: String::new(),
            tipo: TipoPieza::default(),
            medidas,
            material,
            veta: Veta::default(),
            tapacantos: Tapacantos::default(),
            notas: String::new(),
            etiqueta: None,
            color: None,
            transformacion: Transformacion { posicion, rotacion },
            oculta: false,
            bloqueada: false,
        })
    }

    /// Las 8 esquinas en coordenadas del modelo. El bit 0 del índice elige largo, el bit 1
    /// ancho y el bit 2 espesor.
    pub fn esquinas(&self) -> [DVec3; 8] {
        let m = self.medidas.como_vector();
        std::array::from_fn(|i| {
            let local = DVec3::new(
                if i & 1 == 0 { 0.0 } else { m.x },
                if i & 2 == 0 { 0.0 } else { m.y },
                if i & 4 == 0 { 0.0 } else { m.z },
            );
            self.transformacion.aplicar(local)
        })
    }

    /// Caja alineada a los ejes del modelo que envuelve la pieza (mínimo, máximo).
    pub fn caja_envolvente(&self) -> (DVec3, DVec3) {
        let e = self.esquinas();
        let min = e.iter().fold(DVec3::splat(f64::INFINITY), |a, p| a.min(*p));
        let max = e
            .iter()
            .fold(DVec3::splat(f64::NEG_INFINITY), |a, p| a.max(*p));
        (min, max)
    }

    /// La pieza reflejada en el plano que pasa por `punto` con normal `normal` (unitaria).
    ///
    /// Una caja reflejada sigue siendo una caja con las mismas medidas, pero el reflejo da
    /// vuelta la mano de los ejes. Para volver a ejes de mano derecha se invierte el eje local
    /// más parecido a la normal (el que el espejo da vuelta) y el origen pasa a la otra
    /// punta de ese eje. Devuelve la pieza y ese eje: lo que estaba en la coordenada local
    /// `c` de ese eje queda en `medida − c` (ver [`reflejar_local`]).
    pub fn reflejada(&self, punto: DVec3, normal: DVec3) -> (Pieza, usize) {
        let reflejar = |v: DVec3| v - 2.0 * v.dot(normal) * normal;
        let r = self.transformacion.rotacion;
        let ejes = [r * DVec3::X, r * DVec3::Y, r * DVec3::Z];
        let k = (0..3)
            .max_by(|&a, &b| {
                ejes[a]
                    .dot(normal)
                    .abs()
                    .total_cmp(&ejes[b].dot(normal).abs())
            })
            .unwrap_or(2);
        let medida = self.medidas.como_vector()[k];
        let mut nuevos = ejes.map(reflejar);
        nuevos[k] = -nuevos[k];
        let p = self.transformacion.posicion;
        let espejo = p - 2.0 * (p - punto).dot(normal) * normal;
        // El origen nuevo: el reflejo de la otra punta del eje k.
        let posicion = espejo + reflejar(ejes[k]) * medida;
        let rotacion =
            DQuat::from_mat3(&DMat3::from_cols(nuevos[0], nuevos[1], nuevos[2])).normalize();
        (
            Pieza {
                transformacion: Transformacion { posicion, rotacion },
                ..self.clone()
            },
            k,
        )
    }

    /// Volumen en mm³ (caja llena; los cortes de ensambles se restan en la Fase 2).
    pub fn volumen(&self) -> f64 {
        self.medidas.largo * self.medidas.ancho * self.medidas.espesor
    }
}

/// Lleva un punto en los ejes de una pieza a los ejes de su reflejo (ver
/// [`Pieza::reflejada`]): la coordenada del eje `k` pasa a `medida − c`.
pub fn reflejar_local(local: DVec3, k: usize, medida: f64) -> DVec3 {
    let mut v = local;
    v[k] = medida - v[k];
    v
}

/// Lleva una dirección en los ejes de una pieza a los ejes de su reflejo: se invierte la
/// componente del eje `k`.
pub fn reflejar_direccion(local: DVec3, k: usize) -> DVec3 {
    let mut v = local;
    v[k] = -v[k];
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const EJES: [DVec3; 3] = [DVec3::X, DVec3::Y, DVec3::Z];

    fn material() -> IdMaterial {
        IdMaterial::from("pino_elliottii_taeda")
    }

    fn cerca(a: DVec3, b: DVec3) -> bool {
        (a - b).length() < 1e-9
    }

    #[test]
    fn una_tabla_acostada_queda_igual() {
        // Tabla de 600 × 400 × 18 dibujada en el piso desde el origen.
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::ZERO,
            EJES,
            [600.0, 400.0, 18.0],
            material(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert_eq!(
            p.medidas,
            Medidas {
                largo: 600.0,
                ancho: 400.0,
                espesor: 18.0
            }
        );
        let (min, max) = p.caja_envolvente();
        assert!(cerca(min, DVec3::ZERO));
        assert!(cerca(max, DVec3::new(600.0, 400.0, 18.0)));
    }

    #[test]
    fn una_pata_parada_tiene_el_largo_en_vertical() {
        // Pata de 45 × 45 × 720 dibujada como cuadrado en el piso y levantada: el largo
        // (720) es el eje Z del modelo, y la caja ocupa el mismo lugar.
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(100.0, 50.0, 0.0),
            EJES,
            [45.0, 45.0, 720.0],
            material(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert_eq!(p.medidas.largo, 720.0);
        assert_eq!(p.medidas.ancho, 45.0);
        assert_eq!(p.medidas.espesor, 45.0);
        assert!(cerca(p.transformacion.rotacion * DVec3::X, DVec3::Z));
        let (min, max) = p.caja_envolvente();
        assert!(cerca(min, DVec3::new(100.0, 50.0, 0.0)));
        assert!(cerca(max, DVec3::new(145.0, 95.0, 720.0)));
    }

    #[test]
    fn dibujar_hacia_el_lado_negativo_ocupa_el_mismo_lugar() {
        // Desde (600, 400, 0) hacia -X y -Y es la misma tabla que desde el origen.
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(600.0, 400.0, 0.0),
            EJES,
            [-600.0, -400.0, 18.0],
            material(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        let (min, max) = p.caja_envolvente();
        assert!(cerca(min, DVec3::ZERO));
        assert!(cerca(max, DVec3::new(600.0, 400.0, 18.0)));
    }

    #[test]
    fn la_rotacion_es_de_mano_derecha_en_todos_los_ordenes() {
        // Todas las permutaciones de tamaños dan rotaciones propias (sin espejar).
        for t in [
            [10.0, 20.0, 30.0],
            [30.0, 10.0, 20.0],
            [20.0, 30.0, -10.0],
            [-30.0, -20.0, -10.0],
        ] {
            let p = Pieza::desde_caja(IdPieza(1), DVec3::ZERO, EJES, t, material())
                .unwrap_or_else(|| panic!("medidas válidas"));
            let m = DMat3::from_quat(p.transformacion.rotacion);
            assert!((m.determinant() - 1.0).abs() < 1e-9, "{t:?}");
            assert!(p.medidas.largo >= p.medidas.ancho && p.medidas.ancho >= p.medidas.espesor);
            // Volumen y caja se conservan.
            assert!((p.volumen() - 6000.0).abs() < 1e-9);
        }
    }

    #[test]
    fn medidas_nulas_no_crean_pieza() {
        assert!(
            Pieza::desde_caja(
                IdPieza(1),
                DVec3::ZERO,
                EJES,
                [600.0, 0.0, 18.0],
                material()
            )
            .is_none()
        );
        assert!(
            Pieza::desde_caja(
                IdPieza(1),
                DVec3::ZERO,
                EJES,
                [f64::NAN, 1.0, 1.0],
                material()
            )
            .is_none()
        );
    }

    #[test]
    fn cambiar_medidas_mantiene_el_origen_y_el_orden() {
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(10.0, 20.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            material(),
        )
        .unwrap_or_else(|| panic!("válida"));
        let mut m = p.medidas;
        m.largo = 800.0;
        let q = p.con_medidas(m).unwrap_or_else(|| panic!("válida"));
        assert_eq!(
            q.caja_envolvente(),
            (DVec3::new(10.0, 20.0, 0.0), DVec3::new(810.0, 420.0, 18.0))
        );
        // Un "largo" de 300 queda más corto que el ancho: se reordena sin moverse.
        m.largo = 300.0;
        let r = p.con_medidas(m).unwrap_or_else(|| panic!("válida"));
        assert_eq!((r.medidas.largo, r.medidas.ancho), (400.0, 300.0));
        let (min, max) = r.caja_envolvente();
        assert!((min - DVec3::new(10.0, 20.0, 0.0)).length() < 1e-9);
        assert!((max - DVec3::new(310.0, 420.0, 18.0)).length() < 1e-9);
        m.espesor = 0.0;
        assert!(p.con_medidas(m).is_none());
    }

    #[test]
    fn mover_y_rotar_una_pieza() {
        // Tabla de 600 × 400 × 18 en el origen. Girada 90° alrededor del eje Z por el
        // origen, ocupa x de -400 a 0 e y de 0 a 600; después se traslada 1000 en X.
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::ZERO,
            EJES,
            [600.0, 400.0, 18.0],
            material(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        let giro = Movimiento::rotacion(DVec3::ZERO, DVec3::Z, std::f64::consts::FRAC_PI_2);
        let m = Movimiento {
            traslacion: DVec3::new(1000.0, 0.0, 0.0),
            ..giro
        };
        let (min, max) = m.aplicar(&p).caja_envolvente();
        assert!(cerca(min, DVec3::new(600.0, 0.0, 0.0)), "{min:?}");
        assert!(cerca(max, DVec3::new(1000.0, 600.0, 18.0)), "{max:?}");
        assert_eq!(m.aplicar(&p).medidas, p.medidas);
    }

    #[test]
    fn repetir_y_dividir_un_movimiento() {
        let d = Movimiento::traslacion(DVec3::new(100.0, 0.0, 0.0));
        assert!(cerca(d.repetido(4).traslacion, DVec3::new(400.0, 0.0, 0.0)));
        assert!(cerca(
            d.fraccion(0.25).traslacion,
            DVec3::new(25.0, 0.0, 0.0)
        ));
        assert!(d.repetido(0).es_nulo());
        // Cuatro giros de 90° son una vuelta entera: el punto vuelve a su lugar.
        let g = Movimiento::rotacion(
            DVec3::new(10.0, 0.0, 0.0),
            DVec3::Z,
            std::f64::consts::FRAC_PI_2,
        );
        let p = DVec3::new(50.0, 20.0, 3.0);
        assert!(cerca(g.repetido(4).aplicar_punto(p), p));
        assert!(cerca(
            g.fraccion(0.5).repetido(2).aplicar_punto(p),
            g.aplicar_punto(p)
        ));
    }

    #[test]
    fn transformar_ida_y_vuelta() {
        let t = Transformacion {
            posicion: DVec3::new(10.0, -5.0, 3.0),
            rotacion: DQuat::from_rotation_z(0.7),
        };
        let p = DVec3::new(1.0, 2.0, 3.0);
        assert!(cerca(t.invertir(t.aplicar(p)), p));
    }

    #[test]
    fn reflejar_una_tabla_en_el_plano_x_0() {
        // Tabla de 400 × 300 × 18 que va de x = 100 a x = 500: su reflejo en x = 0 va de
        // -500 a -100, con las mismas medidas.
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(100.0, 0.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [400.0, 300.0, 18.0],
            material(),
        )
        .unwrap_or_else(|| panic!());
        let (r, k) = p.reflejada(DVec3::ZERO, DVec3::X);
        assert_eq!(
            k, 0,
            "se invierte el largo, que es el eje paralelo a la normal"
        );
        assert_eq!(r.medidas, p.medidas);
        let (min, max) = r.caja_envolvente();
        assert!(cerca(min, DVec3::new(-500.0, 0.0, 0.0)), "{min}");
        assert!(cerca(max, DVec3::new(-100.0, 300.0, 18.0)), "{max}");
        // Un agujero a 50 mm del borde izquierdo (x = 150) queda en x = -150, que en la
        // pieza nueva está a 400 − 50 = 350 mm de su origen.
        let local = DVec3::new(50.0, 10.0, 18.0);
        let nuevo = r.transformacion.aplicar(reflejar_local(local, k, 400.0));
        assert!(cerca(nuevo, DVec3::new(-150.0, 10.0, 18.0)), "{nuevo}");
    }

    #[test]
    fn reflejar_una_pieza_girada_conserva_la_mano_y_los_puntos() {
        let mut p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(30.0, 40.0, 50.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 200.0, 18.0],
            material(),
        )
        .unwrap_or_else(|| panic!());
        p = Movimiento::rotacion(DVec3::ZERO, DVec3::new(1.0, 2.0, 3.0).normalize(), 0.7)
            .aplicar(&p);
        let normal = DVec3::new(1.0, -1.0, 0.5).normalize();
        let punto = DVec3::new(10.0, 0.0, 0.0);
        let (r, k) = p.reflejada(punto, normal);
        let espejo = |v: DVec3| v - 2.0 * (v - punto).dot(normal) * normal;
        let m = DMat3::from_quat(r.transformacion.rotacion);
        assert!((m.determinant() - 1.0).abs() < 1e-9, "mano derecha");
        for local in [
            DVec3::ZERO,
            DVec3::new(600.0, 0.0, 0.0),
            DVec3::new(123.0, 45.0, 6.0),
            DVec3::new(600.0, 200.0, 18.0),
        ] {
            let medida = p.medidas.como_vector()[k];
            let a = espejo(p.transformacion.aplicar(local));
            let b = r.transformacion.aplicar(reflejar_local(local, k, medida));
            assert!(cerca(a, b), "{a} ≠ {b}");
        }
        // Las direcciones también: la normal de una cara sigue siendo la de su reflejo.
        let d = DVec3::Z;
        let a = espejo(p.transformacion.aplicar(d)) - espejo(p.transformacion.aplicar(DVec3::ZERO));
        let b = r.transformacion.rotacion * reflejar_direccion(d, k);
        assert!(cerca(a, b), "{a} ≠ {b}");
    }
}
