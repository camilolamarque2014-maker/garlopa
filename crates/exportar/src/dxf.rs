//! DXF (R2000, crate `dxf`): las vistas de los planos y los mecanizados de cada pieza.
//!
//! - **Vistas:** la misma lámina de los planos, agrandada por la escala para que las
//!   piezas queden a tamaño real (1:1, como se dibuja en un CAD), con el marco y el rótulo
//!   a la misma escala. Cada tipo de línea va en su capa (VISIBLE, OCULTA, EJES, COTAS,
//!   MARCO) con su tipo de línea y su espesor; los textos van en TEXTOS.
//! - **Pieza:** la cara A, los cantos y la cara B que tienen mecanizados, desplegados a
//!   tamaño real como en la lámina de la pieza (ver `geometria::caras`), con cada
//!   mecanizado en una capa que dice la cara, qué es y cuánto entra:
//!   `CARA_A_AGUJERO_D8_P12`, `CANTO_A1_AGUJERO_D8_P30`, `CARA_A_RANURA_P8`.

use ::dxf::Drawing;
use ::dxf::entities::{Circle, Entity, EntityType, Line, Solid, Text};
use ::dxf::enums::{
    AcadVersion, DrawingUnits, HorizontalTextJustification, Units, VerticalTextJustification,
};
use ::dxf::tables::{Layer, LineType};
use ::dxf::{Color, Point};
use geometria::caras::{Cara, Forma, MecanizadoCara};
use glam::DVec2;
use nucleo::Medidas;
use nucleo::dibujo::Dibujo;

use crate::lamina::{Alineacion, Lamina, TipoLinea, estilo};

#[derive(Debug, thiserror::Error)]
pub enum ErrorDxf {
    #[error("no se pudo armar el DXF ({0})")]
    Escribir(String),
}

/// Separación entre las caras desplegadas de una pieza, en mm.
const SEPARACION_CARAS: f64 = 30.0;
/// Altura de los nombres de las caras en el DXF de una pieza, en mm.
const ALTO_NOMBRE_CARA: f64 = 5.0;
/// Capas fijas.
const CAPA_TEXTOS: &str = "TEXTOS";
const CAPA_CONTORNO: &str = "CONTORNO";
/// Espesores de línea que acepta el DXF, en centésimas de mm.
const ESPESORES_DXF: [i16; 24] = [
    0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200,
    211,
];

fn capa_de(tipo: TipoLinea) -> &'static str {
    match tipo {
        TipoLinea::Visible => "VISIBLE",
        TipoLinea::Oculta => "OCULTA",
        TipoLinea::Eje => "EJES",
        TipoLinea::Cota => "COTAS",
        TipoLinea::Marco => "MARCO",
    }
}

/// Color de cada capa (índices de AutoCAD): blanco/negro, azul, rojo, verde.
fn color_de(tipo: TipoLinea) -> u8 {
    match tipo {
        TipoLinea::Visible | TipoLinea::Marco => 7,
        TipoLinea::Oculta => 5,
        TipoLinea::Eje => 1,
        TipoLinea::Cota => 3,
    }
}

/// El espesor del DXF más cercano a uno en mm.
fn espesor_dxf(mm: f64) -> i16 {
    let centesimas = mm * 100.0;
    ESPESORES_DXF
        .into_iter()
        .min_by(|a, b| {
            (f64::from(*a) - centesimas)
                .abs()
                .total_cmp(&(f64::from(*b) - centesimas).abs())
        })
        .unwrap_or(25)
}

fn punto(p: DVec2) -> Point {
    Point::new(p.x, p.y, 0.0)
}

/// Un dibujo vacío en mm, R2000, con el tipo de línea de cada tipo de la lámina.
fn dibujo_nuevo(dibujo: &Dibujo, escala_tipos_de_linea: f64) -> Drawing {
    let mut d = Drawing::new();
    d.header.version = AcadVersion::R2000;
    d.header.default_drawing_units = Units::Millimeters;
    d.header.drawing_units = DrawingUnits::Metric;
    d.header.line_type_scale = escala_tipos_de_linea;
    for tipo in TipoLinea::TODOS {
        let e = estilo(dibujo, tipo);
        let nombre_tipo = if e.patron.is_empty() {
            "CONTINUOUS".to_owned()
        } else {
            let nombre = format!("GARLOPA_{}", capa_de(tipo));
            // Trazos en positivo, espacios en negativo.
            let largos: Vec<f64> = e
                .patron
                .iter()
                .enumerate()
                .map(|(i, v)| if i % 2 == 0 { *v } else { -v.abs() })
                .collect();
            d.add_line_type(LineType {
                name: nombre.clone(),
                description: capa_de(tipo).to_owned(),
                alignment_code: 65, // 'A'
                element_count: i32::try_from(largos.len()).unwrap_or(0),
                total_pattern_length: largos.iter().map(|v| v.abs()).sum(),
                dash_dot_space_lengths: largos.clone(),
                complex_line_type_element_types: vec![0; largos.len()],
                shape_numbers: vec![0; largos.len()],
                scale_values: vec![1.0; largos.len()],
                rotation_angles: vec![0.0; largos.len()],
                x_offsets: vec![0.0; largos.len()],
                y_offsets: vec![0.0; largos.len()],
                text_strings: vec![String::new(); largos.len()],
                ..Default::default()
            });
            nombre
        };
        d.add_layer(Layer {
            name: capa_de(tipo).to_owned(),
            color: Color::from_index(color_de(tipo)),
            line_type_name: nombre_tipo,
            ..Default::default()
        });
    }
    d.add_layer(Layer {
        name: CAPA_TEXTOS.to_owned(),
        color: Color::from_index(7),
        ..Default::default()
    });
    d
}

fn agregar(d: &mut Drawing, especifica: EntityType, capa: &str, espesor: Option<i16>) {
    let mut e = Entity::new(especifica);
    e.common.layer = capa.to_owned();
    if let Some(w) = espesor {
        e.common.lineweight_enum_value = w;
    }
    d.add_entity(e);
}

fn texto(
    d: &mut Drawing,
    capa: &str,
    p: DVec2,
    alto: f64,
    valor: &str,
    al: Alineacion,
    angulo: f64,
) {
    let (h, v) = match al {
        Alineacion::AbajoIzquierda => (
            HorizontalTextJustification::Left,
            VerticalTextJustification::Baseline,
        ),
        Alineacion::AbajoCentro => (
            HorizontalTextJustification::Center,
            VerticalTextJustification::Baseline,
        ),
        Alineacion::Centro => (
            HorizontalTextJustification::Center,
            VerticalTextJustification::Middle,
        ),
        Alineacion::ArribaIzquierda => (
            HorizontalTextJustification::Left,
            VerticalTextJustification::Top,
        ),
    };
    let t = Text {
        location: punto(p),
        // En el DXF la altura es la de las mayúsculas, como en la lámina.
        text_height: alto,
        value: valor.to_owned(),
        rotation: angulo,
        horizontal_text_justification: h,
        vertical_text_justification: v,
        // Con otra justificación que abajo a la izquierda, el punto que vale es este.
        second_alignment_point: punto(p),
        ..Default::default()
    };
    agregar(d, EntityType::Text(t), capa, None);
}

fn guardar(d: &Drawing) -> Result<Vec<u8>, ErrorDxf> {
    let mut b = Vec::new();
    d.save(&mut b)
        .map_err(|e| ErrorDxf::Escribir(e.to_string()))?;
    Ok(b)
}

/// La lámina de los planos en DXF, con las piezas a tamaño real: todo se agranda por
/// `1 / escala` (a 1:10, por 10), salvo los espesores de línea (que son de impresión).
/// Los patrones de los tipos de línea se agrandan igual con la escala general de tipos
/// de línea, así que impresa a la escala de los planos queda como el PDF.
pub fn lamina_a_dxf(l: &Lamina, dibujo: &Dibujo, escala: f64) -> Result<Vec<u8>, ErrorDxf> {
    let f = if escala > 0.0 { 1.0 / escala } else { 1.0 };
    let mut d = dibujo_nuevo(dibujo, f);
    let espesores: Vec<(TipoLinea, i16)> = TipoLinea::TODOS
        .iter()
        .map(|&t| (t, espesor_dxf(estilo(dibujo, t).espesor)))
        .collect();
    let espesor = |t: TipoLinea| espesores.iter().find(|(x, _)| *x == t).map(|(_, w)| *w);
    for tr in &l.trazos {
        agregar(
            &mut d,
            EntityType::Line(Line::new(punto(tr.a * f), punto(tr.b * f))),
            capa_de(tr.tipo),
            espesor(tr.tipo),
        );
    }
    for tri in &l.rellenos {
        let s = Solid {
            first_corner: punto(tri[0] * f),
            second_corner: punto(tri[1] * f),
            third_corner: punto(tri[2] * f),
            fourth_corner: punto(tri[2] * f),
            ..Default::default()
        };
        agregar(&mut d, EntityType::Solid(s), capa_de(TipoLinea::Cota), None);
    }
    for t in &l.textos {
        texto(
            &mut d,
            CAPA_TEXTOS,
            t.punto * f,
            t.alto * f,
            &t.texto,
            t.alineacion,
            t.angulo,
        );
    }
    guardar(&d)
}

/// Un número para el nombre de una capa: sin decimales si es entero, con coma si no.
fn numero_capa(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-9 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}").replace('.', ",")
    }
}

fn prefijo(cara: Cara) -> String {
    if cara.es_canto() {
        format!("CANTO_{}", cara.id())
    } else {
        format!("CARA_{}", cara.id())
    }
}

/// La capa de un mecanizado: cara, qué es y cuánto entra.
pub fn capa_mecanizado(m: &MecanizadoCara) -> String {
    let p = prefijo(m.cara);
    match &m.forma {
        Forma::Agujero {
            diametro,
            profundidad,
            pasante,
            ..
        } => {
            let hondo = if *pasante {
                "PASANTE".to_owned()
            } else {
                format!("P{}", numero_capa(*profundidad))
            };
            format!("{p}_AGUJERO_D{}_{hondo}", numero_capa(*diametro))
        }
        Forma::Avellanado { diametro, .. } => {
            format!("{p}_AVELLANADO_D{}", numero_capa(*diametro))
        }
        Forma::Rectangulo {
            profundidad,
            pasante,
            ..
        } => {
            if *pasante {
                format!("{p}_RANURA_PASANTE")
            } else {
                format!("{p}_RANURA_P{}", numero_capa(*profundidad))
            }
        }
        Forma::Poligono { profundidad, .. } => {
            format!("{p}_CORTE_P{}", numero_capa(*profundidad))
        }
    }
}

/// Dónde va (esquina de abajo a la izquierda) el dibujo de cada cara, desplegadas
/// alrededor de la cara A como en la lámina de la pieza.
pub fn origen_cara(cara: Cara, m: &Medidas, separacion: f64) -> DVec2 {
    let (l, w, e, s) = (m.largo, m.ancho, m.espesor, separacion);
    match cara {
        Cara::A => DVec2::ZERO,
        Cara::Largo1 => DVec2::new(0.0, w + s),
        Cara::Largo2 => DVec2::new(0.0, -(e + s)),
        Cara::Ancho1 => DVec2::new(l + s, 0.0),
        Cara::Ancho2 => DVec2::new(-(e + s), 0.0),
        Cara::B => DVec2::new(l + s + e + s, 0.0),
    }
}

/// Las caras que se dibujan de una pieza: la A siempre, y las otras si tienen
/// mecanizados.
pub fn caras_a_dibujar(mecanizados: &[MecanizadoCara]) -> Vec<Cara> {
    Cara::TODAS
        .into_iter()
        .filter(|c| *c == Cara::A || mecanizados.iter().any(|m| m.cara == *c))
        .collect()
}

/// Una pieza en DXF: el contorno de cada cara y sus mecanizados, a tamaño real. `nombres`
/// son los nombres de las caras (para el texto al lado de cada una).
pub fn pieza_a_dxf(
    m: &Medidas,
    mecanizados: &[MecanizadoCara],
    dibujo: &Dibujo,
    nombre_cara: impl Fn(Cara) -> String,
) -> Result<Vec<u8>, ErrorDxf> {
    let mut d = dibujo_nuevo(dibujo, 1.0);
    d.add_layer(Layer {
        name: CAPA_CONTORNO.to_owned(),
        color: Color::from_index(7),
        ..Default::default()
    });
    let visible = espesor_dxf(estilo(dibujo, TipoLinea::Visible).espesor);
    let mut capas: Vec<String> = Vec::new();
    for cara in caras_a_dibujar(mecanizados) {
        let o = origen_cara(cara, m, SEPARACION_CARAS);
        let t = cara.tamano(m);
        let esquinas = [o, o + DVec2::new(t.x, 0.0), o + t, o + DVec2::new(0.0, t.y)];
        for i in 0..4 {
            agregar(
                &mut d,
                EntityType::Line(Line::new(punto(esquinas[i]), punto(esquinas[(i + 1) % 4]))),
                CAPA_CONTORNO,
                Some(visible),
            );
        }
        texto(
            &mut d,
            CAPA_TEXTOS,
            o + DVec2::new(0.0, t.y + 2.0),
            ALTO_NOMBRE_CARA,
            &nombre_cara(cara),
            Alineacion::AbajoIzquierda,
            0.0,
        );
        for mec in mecanizados.iter().filter(|x| x.cara == cara) {
            let capa = capa_mecanizado(mec);
            if !capas.contains(&capa) {
                d.add_layer(Layer {
                    name: capa.clone(),
                    color: Color::from_index(color_mecanizado(&mec.forma)),
                    ..Default::default()
                });
                capas.push(capa.clone());
            }
            match &mec.forma {
                Forma::Agujero {
                    centro, diametro, ..
                }
                | Forma::Avellanado { centro, diametro } => {
                    agregar(
                        &mut d,
                        EntityType::Circle(Circle::new(punto(o + *centro), diametro * 0.5)),
                        &capa,
                        None,
                    );
                }
                Forma::Rectangulo { min, max, .. } => {
                    let r = [
                        *min,
                        DVec2::new(max.x, min.y),
                        *max,
                        DVec2::new(min.x, max.y),
                    ];
                    for i in 0..4 {
                        agregar(
                            &mut d,
                            EntityType::Line(Line::new(punto(o + r[i]), punto(o + r[(i + 1) % 4]))),
                            &capa,
                            None,
                        );
                    }
                }
                Forma::Poligono { puntos, .. } => {
                    for i in 0..puntos.len() {
                        let (a, b) = (puntos[i], puntos[(i + 1) % puntos.len()]);
                        agregar(
                            &mut d,
                            EntityType::Line(Line::new(punto(o + a), punto(o + b))),
                            &capa,
                            None,
                        );
                    }
                }
            }
        }
    }
    guardar(&d)
}

/// Agujeros en rojo, avellanados en magenta, ranuras en cian, cortes en amarillo.
fn color_mecanizado(f: &Forma) -> u8 {
    match f {
        Forma::Agujero { .. } => 1,
        Forma::Avellanado { .. } => 6,
        Forma::Rectangulo { .. } => 4,
        Forma::Poligono { .. } => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;
    use nucleo::union::Operacion;

    fn leer(bytes: &[u8]) -> Drawing {
        let mut c = std::io::Cursor::new(bytes);
        Drawing::load(&mut c).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn las_capas_dicen_cara_tipo_y_profundidad() {
        let m = MecanizadoCara {
            cara: Cara::A,
            forma: Forma::Agujero {
                centro: DVec2::ZERO,
                diametro: 8.0,
                profundidad: 12.0,
                pasante: false,
            },
        };
        assert_eq!(capa_mecanizado(&m), "CARA_A_AGUJERO_D8_P12");
        let m = MecanizadoCara {
            cara: Cara::Ancho1,
            forma: Forma::Agujero {
                centro: DVec2::ZERO,
                diametro: 3.5,
                profundidad: 30.0,
                pasante: false,
            },
        };
        assert_eq!(capa_mecanizado(&m), "CANTO_A1_AGUJERO_D3,5_P30");
        let m = MecanizadoCara {
            cara: Cara::A,
            forma: Forma::Rectangulo {
                min: DVec2::ZERO,
                max: DVec2::ONE,
                profundidad: 8.0,
                pasante: false,
            },
        };
        assert_eq!(capa_mecanizado(&m), "CARA_A_RANURA_P8");
    }

    /// El DXF de un lateral con dos agujeros en la cara A, uno en el canto A1 y una
    /// ranura se vuelve a leer con el mismo crate: tiene sus capas, sus círculos y sus
    /// líneas.
    #[test]
    fn el_dxf_de_una_pieza_se_vuelve_a_leer() {
        let medidas = Medidas {
            largo: 700.0,
            ancho: 400.0,
            espesor: 18.0,
        };
        let ops = [
            Operacion::Agujero {
                boca: DVec3::new(37.0, 50.0, 18.0),
                eje: DVec3::NEG_Z,
                diametro: 8.0,
                profundidad: 12.0,
            },
            Operacion::Agujero {
                boca: DVec3::new(37.0, 350.0, 18.0),
                eje: DVec3::NEG_Z,
                diametro: 8.0,
                profundidad: 12.0,
            },
            Operacion::Agujero {
                boca: DVec3::new(0.0, 200.0, 9.0),
                eje: DVec3::X,
                diametro: 8.0,
                profundidad: 30.0,
            },
            Operacion::Caja {
                min: DVec3::new(0.0, 380.0, 10.0),
                max: DVec3::new(700.0, 383.0, 18.0),
            },
        ];
        let mec = geometria::caras::por_cara(&medidas, &ops);
        let dibujo = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let bytes = pieza_a_dxf(&medidas, &mec, &dibujo, |c| format!("Cara {}", c.id()))
            .unwrap_or_else(|e| panic!("{e}"));
        let d = leer(&bytes);
        let capas: Vec<String> = d.layers().map(|c| c.name.clone()).collect();
        for c in [
            "CONTORNO",
            "CARA_A_AGUJERO_D8_P12",
            "CANTO_A1_AGUJERO_D8_P30",
            "CARA_A_RANURA_P8",
        ] {
            assert!(
                capas.iter().any(|x| x == c),
                "falta la capa {c} en {capas:?}"
            );
        }
        let circulos: Vec<&Circle> = d
            .entities()
            .filter_map(|e| match &e.specific {
                EntityType::Circle(c) => Some(c),
                _ => None,
            })
            .collect();
        assert_eq!(circulos.len(), 3);
        // El del canto A1, a la derecha de la cara A (700 + 30), al medio del espesor.
        assert!(
            circulos
                .iter()
                .any(|c| (c.center.x - 739.0).abs() < 1e-9 && (c.center.y - 200.0).abs() < 1e-9)
        );
        // Contorno de la cara A y del canto A1 (4 + 4 líneas) y la ranura (4).
        let lineas = d
            .entities()
            .filter(|e| matches!(e.specific, EntityType::Line(_)))
            .count();
        assert_eq!(lineas, 12);
        if let Some(dir) = std::env::var_os("GARLOPA_MUESTRAS") {
            std::fs::write(std::path::PathBuf::from(dir).join("lateral.dxf"), &bytes).ok();
        }
    }

    #[test]
    fn el_espesor_mas_cercano() {
        assert_eq!(espesor_dxf(0.5), 50);
        assert_eq!(espesor_dxf(0.25), 25);
        assert_eq!(espesor_dxf(0.7), 70);
        assert_eq!(espesor_dxf(0.18), 18);
    }
}
