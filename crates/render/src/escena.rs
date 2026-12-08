//! Geometría que dibuja el visor: vértices de caras y de líneas, y los constructores de la
//! grilla, los ejes y el cubo de prueba.
//!
//! Los colores son `[r, g, b, a]` en 0..1, en espacio sRGB (los mismos valores que la paleta
//! de la interfaz).
//!
//! Las caras y aristas de las piezas no llevan su color: llevan el número de su pieza, y el
//! color sale de una tabla chica que está en la GPU ([`ColoresPieza`]). Así, elegir o
//! resaltar una pieza reescribe solo la tabla, sin volver a subir la geometría. Los
//! vértices con pieza [`SIN_PIEZA`] (herrajes, ejes, grilla, vistas previas) usan su propio
//! color.

use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Vec3};

pub type Color = [f32; 4];

/// Número de pieza de los vértices que usan su propio color.
pub const SIN_PIEZA: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct VerticeCara {
    pub posicion: [f32; 3],
    pub normal: [f32; 3],
    pub color: Color,
    /// Entrada de la tabla de colores, o [`SIN_PIEZA`].
    pub pieza: u32,
    /// Posición en las coordenadas de su pieza (mm), para que la veta del modo realista
    /// quede pegada a la pieza aunque se mueva.
    pub local: [f32; 3],
    /// Veta empaquetada ([`Veta::empaquetar`]); 0 es «sin veta».
    pub veta: u32,
    /// Color de la veta relativo al de la madera, por canal (`unorm4x8`).
    pub tono: u32,
}

/// El dibujo de la veta: recta, entrelazada, ondulada o jaspeada (campo `figura` del JSON).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figura {
    Recta,
    Entrelazada,
    Ondulada,
    Jaspeada,
}

impl Figura {
    pub fn desde_texto(texto: &str) -> Figura {
        match texto {
            "entrelazada" => Figura::Entrelazada,
            "ondulada" => Figura::Ondulada,
            "jaspeada" => Figura::Jaspeada,
            _ => Figura::Recta,
        }
    }

    fn codigo(self) -> u32 {
        match self {
            Figura::Recta => 0,
            Figura::Entrelazada => 1,
            Figura::Ondulada => 2,
            Figura::Jaspeada => 3,
        }
    }
}

/// La veta de una pieza, para el modo realista.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veta {
    /// Del mundo a las coordenadas de la pieza (X largo, Y ancho, Z espesor).
    pub a_local: Affine3A,
    /// Separación entre anillos, en mm.
    pub escala_mm: f32,
    /// La veta corre a lo largo de X local (`false`) o de Y local (`true`).
    pub a_lo_ancho: bool,
    pub figura: Figura,
    /// Para que dos piezas de la misma madera no tengan el mismo dibujo.
    pub semilla: u8,
    /// Color de la veta dividido el de la madera (sRGB), por canal.
    pub tono: [f32; 3],
}

impl Veta {
    /// Escala en décimas de mm (1 byte), eje, figura y semilla. Nunca da 0.
    pub fn empaquetar(&self) -> u32 {
        let escala = (self.escala_mm * 10.0).round().clamp(1.0, 255.0) as u32;
        escala
            | (u32::from(self.a_lo_ancho) << 8)
            | (self.figura.codigo() << 16)
            | (u32::from(self.semilla) << 24)
    }

    pub fn tono_empaquetado(&self) -> u32 {
        let b = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
        b(self.tono[0]) | (b(self.tono[1]) << 8) | (b(self.tono[2]) << 16) | (255 << 24)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct VerticeLinea {
    pub posicion: [f32; 3],
    pub color: Color,
    /// Entrada de la tabla de colores, o [`SIN_PIEZA`].
    pub pieza: u32,
}

/// Colores de una pieza en la tabla de la GPU.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColoresPieza {
    pub cara: Color,
    pub arista: Color,
}

/// Lo que hay en el modelo: caras (triángulos) y aristas (segmentos).
#[derive(Clone, Debug, Default)]
pub struct Escena {
    pub caras: Vec<VerticeCara>,
    pub aristas: Vec<VerticeLinea>,
    /// Triángulos de los herrajes (tarugos, tornillos…). Van aparte porque en rayos X se
    /// dibujan opacos mientras las piezas se vuelven transparentes.
    pub herrajes: Vec<VerticeCara>,
    /// Entrada de la tabla de colores de lo que se agrega ahora (caras y aristas; los
    /// herrajes van siempre con su color). Con [`SIN_PIEZA`], cada vértice lleva el suyo.
    pub pieza: u32,
    /// Caja que envuelve la escena (mínimo, máximo), para "zoom a todo".
    pub caja: Option<(Vec3, Vec3)>,
    /// La veta de lo que se agrega ahora (caras de piezas), o `None`.
    pub veta: Option<Veta>,
}

/// Un vértice de cara, con la veta que corresponda.
fn vertice(
    posicion: Vec3,
    normal: [f32; 3],
    color: Color,
    pieza: u32,
    veta: Option<&Veta>,
) -> VerticeCara {
    let (local, empaquetada, tono) = match veta {
        Some(v) => (
            v.a_local.transform_point3(posicion).to_array(),
            v.empaquetar(),
            v.tono_empaquetado(),
        ),
        None => ([0.0; 3], 0, 0),
    };
    VerticeCara {
        posicion: posicion.to_array(),
        normal,
        color,
        pieza,
        local,
        veta: empaquetada,
        tono,
    }
}

impl Escena {
    /// Agrega una caja alineada a los ejes, con caras y sus 12 aristas.
    pub fn agregar_caja(
        &mut self,
        minimo: Vec3,
        maximo: Vec3,
        color_cara: Color,
        color_arista: Color,
    ) {
        let esquina = |i: usize| {
            Vec3::new(
                if i & 1 == 0 { minimo.x } else { maximo.x },
                if i & 2 == 0 { minimo.y } else { maximo.y },
                if i & 4 == 0 { minimo.z } else { maximo.z },
            )
        };
        // Cada cara: normal y sus 4 esquinas en sentido antihorario visto desde afuera.
        let caras: [(Vec3, [usize; 4]); 6] = [
            (-Vec3::X, [0, 4, 6, 2]),
            (Vec3::X, [1, 3, 7, 5]),
            (-Vec3::Y, [0, 1, 5, 4]),
            (Vec3::Y, [2, 6, 7, 3]),
            (-Vec3::Z, [0, 2, 3, 1]),
            (Vec3::Z, [4, 5, 7, 6]),
        ];
        for (normal, [a, b, c, d]) in caras {
            for i in [a, b, c, a, c, d] {
                self.caras.push(vertice(
                    esquina(i),
                    normal.to_array(),
                    color_cara,
                    self.pieza,
                    self.veta.as_ref(),
                ));
            }
        }
        let aristas = [
            (0, 1),
            (2, 3),
            (4, 5),
            (6, 7), // paralelas a X
            (0, 2),
            (1, 3),
            (4, 6),
            (5, 7), // paralelas a Y
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7), // paralelas a Z
        ];
        for (a, b) in aristas {
            for i in [a, b] {
                self.aristas.push(VerticeLinea {
                    posicion: esquina(i).to_array(),
                    color: color_arista,
                    pieza: self.pieza,
                });
            }
        }
        self.caja = Some(match self.caja {
            Some((min, max)) => (min.min(minimo), max.max(maximo)),
            None => (minimo, maximo),
        });
    }

    /// Agrega un cuadrilátero plano (dos triángulos). Las esquinas van en sentido
    /// antihorario visto desde el lado de la normal.
    pub fn agregar_cuadrilatero(&mut self, esquinas: [Vec3; 4], normal: Vec3, color: Color) {
        let [a, b, c, d] = esquinas;
        for v in [a, b, c, a, c, d] {
            self.caras.push(vertice(
                v,
                normal.to_array(),
                color,
                self.pieza,
                self.veta.as_ref(),
            ));
        }
        for v in esquinas {
            self.ampliar_caja(v, v);
        }
    }

    /// Agrega un triángulo de pieza con normal plana. Los vértices van en sentido
    /// antihorario visto desde afuera. Los triángulos degenerados se descartan.
    pub fn agregar_triangulo(&mut self, vertices: [Vec3; 3], color: Color) {
        if empujar_triangulo(
            &mut self.caras,
            vertices,
            color,
            self.pieza,
            self.veta.as_ref(),
        ) {
            let [a, b, c] = vertices;
            self.ampliar_caja(a.min(b).min(c), a.max(b).max(c));
        }
    }

    /// Como [`Self::agregar_triangulo`], pero para un herraje.
    pub fn agregar_triangulo_herraje(&mut self, vertices: [Vec3; 3], color: Color) {
        empujar_triangulo(&mut self.herrajes, vertices, color, SIN_PIEZA, None);
    }

    pub fn agregar_linea(&mut self, a: Vec3, b: Vec3, color: Color) {
        for v in [a, b] {
            self.aristas.push(VerticeLinea {
                posicion: v.to_array(),
                color,
                pieza: self.pieza,
            });
        }
        self.ampliar_caja(a.min(b), a.max(b));
    }

    fn ampliar_caja(&mut self, minimo: Vec3, maximo: Vec3) {
        self.caja = Some(match self.caja {
            Some((min, max)) => (min.min(minimo), max.max(maximo)),
            None => (minimo, maximo),
        });
    }

    /// Suma otra escena (con sus colores propios: sus vértices conservan su `pieza`).
    pub fn extender(&mut self, otra: &Escena) {
        self.caras.extend_from_slice(&otra.caras);
        self.aristas.extend_from_slice(&otra.aristas);
        self.herrajes.extend_from_slice(&otra.herrajes);
        if let Some((min, max)) = otra.caja {
            self.ampliar_caja(min, max);
        }
    }

    pub fn esta_vacia(&self) -> bool {
        self.caras.is_empty() && self.aristas.is_empty() && self.herrajes.is_empty()
    }

    /// Cubo de prueba apoyado en el piso, con una esquina en el origen.
    pub fn cubo_de_prueba(lado: f32, color_cara: Color, color_arista: Color) -> Self {
        let mut e = Escena::default();
        e.agregar_caja(Vec3::ZERO, Vec3::splat(lado), color_cara, color_arista);
        e
    }
}

/// Agrega un triángulo con su normal geométrica. Devuelve `false` si era degenerado.
fn empujar_triangulo(
    destino: &mut Vec<VerticeCara>,
    v: [Vec3; 3],
    color: Color,
    pieza: u32,
    veta: Option<&Veta>,
) -> bool {
    let normal = (v[1] - v[0]).cross(v[2] - v[0]);
    if normal.length_squared() <= f32::EPSILON * f32::EPSILON {
        return false;
    }
    let normal = normal.normalize().to_array();
    for p in v {
        destino.push(vertice(p, normal, color, pieza, veta));
    }
    true
}

/// Colores del entorno del visor (salen de la paleta del tema).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EstiloVisor {
    pub fondo: Color,
    pub grilla_menor: Color,
    pub grilla_mayor: Color,
    pub eje_x: Color,
    pub eje_y: Color,
    pub eje_z: Color,
}

/// Separación de la grilla menor y cada cuántas líneas va una mayor (100 mm y 1 m).
pub const PASO_GRILLA: f32 = 100.0;
const LINEAS_POR_MAYOR: i32 = 10;
/// Medio lado de la grilla: 20 m alcanzan para una habitación entera.
pub const MEDIO_LADO_GRILLA: f32 = 20_000.0;
/// Largo de los ejes a cada lado del origen.
const LARGO_EJES: f32 = 20_000.0;

/// Líneas de la grilla del piso (plano XY), sin las que coinciden con los ejes.
pub fn lineas_grilla(estilo: &EstiloVisor) -> Vec<VerticeLinea> {
    let n = (MEDIO_LADO_GRILLA / PASO_GRILLA) as i32;
    let l = MEDIO_LADO_GRILLA;
    let mut v = Vec::with_capacity((4 * (2 * n + 1)) as usize);
    for i in -n..=n {
        if i == 0 {
            continue; // ahí van los ejes
        }
        let color = if i % LINEAS_POR_MAYOR == 0 {
            estilo.grilla_mayor
        } else {
            estilo.grilla_menor
        };
        let c = i as f32 * PASO_GRILLA;
        for (a, b) in [([c, -l, 0.0], [c, l, 0.0]), ([-l, c, 0.0], [l, c, 0.0])] {
            for posicion in [a, b] {
                v.push(VerticeLinea {
                    posicion,
                    color,
                    pieza: SIN_PIEZA,
                });
            }
        }
    }
    v
}

/// Ejes rojo/verde/azul: llenos del lado positivo y tenues del lado negativo, como SketchUp.
pub fn lineas_ejes(estilo: &EstiloVisor) -> Vec<VerticeLinea> {
    let tenue = |c: Color| [c[0], c[1], c[2], c[3] * 0.35];
    let mut v = Vec::with_capacity(12);
    for (eje, color) in [
        (Vec3::X, estilo.eje_x),
        (Vec3::Y, estilo.eje_y),
        (Vec3::Z, estilo.eje_z),
    ] {
        let positivo = (eje * LARGO_EJES).to_array();
        let negativo = (-eje * LARGO_EJES).to_array();
        for (posicion, color) in [
            ([0.0; 3], color),
            (positivo, color),
            ([0.0; 3], tenue(color)),
            (negativo, tenue(color)),
        ] {
            v.push(VerticeLinea {
                posicion,
                color,
                pieza: SIN_PIEZA,
            });
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEGRO: Color = [0.0, 0.0, 0.0, 1.0];
    const BLANCO: Color = [1.0; 4];

    #[test]
    fn una_caja_tiene_12_triangulos_y_12_aristas() {
        let e = Escena::cubo_de_prueba(500.0, BLANCO, NEGRO);
        assert_eq!(e.caras.len(), 6 * 2 * 3);
        assert_eq!(e.aristas.len(), 12 * 2);
        assert_eq!(e.caja, Some((Vec3::ZERO, Vec3::splat(500.0))));
    }

    #[test]
    fn los_triangulos_de_la_caja_miran_hacia_afuera() {
        // El sentido antihorario de cada triángulo tiene que coincidir con su normal: si no,
        // el descarte de caras ocultas se comería las caras visibles.
        let e = Escena::cubo_de_prueba(500.0, BLANCO, NEGRO);
        for t in e.caras.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|v| Vec3::from(v.posicion));
            let normal_geometrica = (b - a).cross(c - a).normalize();
            assert!(normal_geometrica.dot(Vec3::from(t[0].normal)) > 0.99);
        }
    }

    #[test]
    fn un_triangulo_lleva_su_normal_y_los_degenerados_no_entran() {
        let mut e = Escena::default();
        e.agregar_triangulo([Vec3::ZERO, Vec3::X, Vec3::Y], BLANCO);
        assert_eq!(e.caras.len(), 3);
        assert_eq!(e.caras[0].normal, [0.0, 0.0, 1.0]);
        assert_eq!(e.caja, Some((Vec3::ZERO, Vec3::new(1.0, 1.0, 0.0))));
        e.agregar_triangulo([Vec3::ZERO, Vec3::X, Vec3::X * 2.0], BLANCO);
        assert_eq!(e.caras.len(), 3);
        e.agregar_triangulo_herraje([Vec3::ZERO, Vec3::Y, Vec3::Z], NEGRO);
        assert_eq!(e.herrajes[0].normal, [1.0, 0.0, 0.0]);
    }

    #[test]
    fn las_piezas_llevan_su_numero_y_los_herrajes_no() {
        let mut e = Escena {
            pieza: 7,
            ..Escena::default()
        };
        e.agregar_caja(Vec3::ZERO, Vec3::ONE, BLANCO, NEGRO);
        e.agregar_triangulo_herraje([Vec3::ZERO, Vec3::Y, Vec3::Z], NEGRO);
        assert!(e.caras.iter().all(|v| v.pieza == 7));
        assert!(e.aristas.iter().all(|v| v.pieza == 7));
        assert!(e.herrajes.iter().all(|v| v.pieza == SIN_PIEZA));
    }

    #[test]
    fn la_veta_va_en_coordenadas_de_la_pieza() {
        let veta = Veta {
            a_local: Affine3A::from_translation(Vec3::new(-100.0, 0.0, 0.0)),
            escala_mm: 4.0,
            a_lo_ancho: true,
            figura: Figura::Ondulada,
            semilla: 9,
            tono: [0.5, 1.0, 0.0],
        };
        let mut e = Escena {
            veta: Some(veta),
            ..Escena::default()
        };
        e.agregar_triangulo(
            [
                Vec3::new(100.0, 0.0, 0.0),
                Vec3::X * 200.0,
                Vec3::new(100.0, 5.0, 0.0),
            ],
            BLANCO,
        );
        assert_eq!(e.caras[0].local, [0.0, 0.0, 0.0]);
        assert_eq!(e.caras[1].local, [100.0, 0.0, 0.0]);
        // 40 décimas, a lo ancho, ondulada (2), semilla 9.
        assert_eq!(e.caras[0].veta, 40 | (1 << 8) | (2 << 16) | (9 << 24));
        assert_eq!(e.caras[0].tono, 128 | (255 << 8) | (255 << 24));
        // Los herrajes nunca llevan veta.
        e.agregar_triangulo_herraje([Vec3::ZERO, Vec3::Y, Vec3::Z], NEGRO);
        assert_eq!(e.herrajes[0].veta, 0);
    }

    #[test]
    fn la_grilla_no_se_superpone_con_los_ejes() {
        let estilo = EstiloVisor {
            fondo: NEGRO,
            grilla_menor: BLANCO,
            grilla_mayor: BLANCO,
            eje_x: BLANCO,
            eje_y: BLANCO,
            eje_z: BLANCO,
        };
        let grilla = lineas_grilla(&estilo);
        let n = (MEDIO_LADO_GRILLA / PASO_GRILLA) as usize;
        assert_eq!(grilla.len(), 2 * 2 * (2 * n));
        assert!(
            grilla
                .chunks(2)
                .all(|s| !(s[0].posicion[0] == 0.0 && s[1].posicion[0] == 0.0)
                    && !(s[0].posicion[1] == 0.0 && s[1].posicion[1] == 0.0))
        );
        assert_eq!(lineas_ejes(&estilo).len(), 12);
    }
}
