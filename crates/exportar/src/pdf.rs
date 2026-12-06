//! Un [`Informe`] como PDF: hoja A4 apaisada, tablas con encabezado repetido en cada
//! página, celdas con el texto partido en renglones, y pie con el número de página.
//!
//! Se arma en dos pasos: primero se acomoda todo en páginas (midiendo cada texto con la
//! fuente) y después se dibuja, así el pie sabe cuántas páginas hay.

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};

use crate::informe::{Alineacion, Informe, Seccion};

/// Fuente incrustada (DejaVu Sans Condensed, licencia en `data/fuentes/`).
const FUENTE_NORMAL: &[u8] = include_bytes!("../../../data/fuentes/DejaVuSansCondensed.ttf");
const FUENTE_NEGRITA: &[u8] = include_bytes!("../../../data/fuentes/DejaVuSansCondensed-Bold.ttf");

/// Puntos de PDF por milímetro.
const PT_POR_MM: f32 = 72.0 / 25.4;
/// A4 apaisada.
const ANCHO_HOJA: f32 = 297.0 * PT_POR_MM;
const ALTO_HOJA: f32 = 210.0 * PT_POR_MM;
const MARGEN: f32 = 12.0 * PT_POR_MM;

const TAM_TITULO: f32 = 14.0;
const TAM_ENCABEZADO: f32 = 9.0;
const TAM_SECCION: f32 = 11.0;
const TAM_TABLA: f32 = 8.0;
const TAM_NOTA: f32 = 7.5;
const TAM_PIE: f32 = 7.0;
/// Alto de un renglón, en veces el tamaño de la letra.
const INTERLINEA: f32 = 1.25;
/// Espacio entre el borde de la celda y el texto.
const RELLENO: f32 = 2.5;

#[derive(Debug, thiserror::Error)]
pub enum ErrorPdf {
    #[error("no se pudo leer la fuente del PDF")]
    Fuente,
    #[error("no se pudo armar el PDF ({0})")]
    Armado(String),
}

/// Mide textos con la fuente (con rustybuzz, como krilla al dibujarlos).
struct Medidor<'a> {
    normal: rustybuzz::Face<'a>,
    negrita: rustybuzz::Face<'a>,
}

impl Medidor<'_> {
    fn nuevo() -> Result<Self, ErrorPdf> {
        Ok(Self {
            normal: rustybuzz::Face::from_slice(FUENTE_NORMAL, 0).ok_or(ErrorPdf::Fuente)?,
            negrita: rustybuzz::Face::from_slice(FUENTE_NEGRITA, 0).ok_or(ErrorPdf::Fuente)?,
        })
    }

    fn ancho(&self, texto: &str, tam: f32, negrita: bool) -> f32 {
        let cara = if negrita { &self.negrita } else { &self.normal };
        let mut buffer = rustybuzz::UnicodeBuffer::new();
        buffer.push_str(texto);
        let glifos = rustybuzz::shape(cara, &[], buffer);
        let unidades: i32 = glifos.glyph_positions().iter().map(|g| g.x_advance).sum();
        unidades as f32 * tam / cara.units_per_em() as f32
    }

    /// Parte un texto en renglones que entren en `ancho` (por palabras; una palabra más
    /// larga que el renglón se corta donde haga falta).
    fn renglones(&self, texto: &str, tam: f32, negrita: bool, ancho: f32) -> Vec<String> {
        let mut lineas = Vec::new();
        for parrafo in texto.split('\n') {
            let mut actual = String::new();
            for palabra in parrafo.split_whitespace() {
                let probado = if actual.is_empty() {
                    palabra.to_owned()
                } else {
                    format!("{actual} {palabra}")
                };
                if self.ancho(&probado, tam, negrita) <= ancho || actual.is_empty() {
                    actual = probado;
                } else {
                    lineas.push(std::mem::take(&mut actual));
                    actual = palabra.to_owned();
                }
                // Una palabra sola que no entra: se corta por letras.
                while self.ancho(&actual, tam, negrita) > ancho && actual.chars().count() > 1 {
                    let mut corte = String::new();
                    for c in actual.chars() {
                        let mut con = corte.clone();
                        con.push(c);
                        if self.ancho(&con, tam, negrita) > ancho && !corte.is_empty() {
                            break;
                        }
                        corte = con;
                    }
                    let resto: String = actual.chars().skip(corte.chars().count()).collect();
                    lineas.push(corte);
                    actual = resto;
                }
            }
            lineas.push(actual);
        }
        lineas
    }
}

/// Algo ya acomodado en una página, con su posición vertical (arriba) y su alto.
#[derive(Clone, Debug)]
enum Elemento {
    Texto {
        texto: String,
        tam: f32,
        negrita: bool,
        gris: bool,
    },
    Fila {
        /// Renglones de cada celda.
        celdas: Vec<Vec<String>>,
        anchos: Vec<f32>,
        alineaciones: Vec<Alineacion>,
        encabezado: bool,
    },
}

struct Puesto {
    y: f32,
    alto: f32,
    elemento: Elemento,
}

struct Acomodo<'a> {
    medidor: &'a Medidor<'a>,
    paginas: Vec<Vec<Puesto>>,
    y: f32,
}

impl Acomodo<'_> {
    fn limite() -> f32 {
        // Deja lugar para el pie.
        ALTO_HOJA - MARGEN - TAM_PIE * 2.0
    }

    fn nueva_pagina(&mut self) {
        self.paginas.push(Vec::new());
        self.y = MARGEN;
    }

    fn entra(&self, alto: f32) -> bool {
        self.y + alto <= Self::limite()
    }

    fn poner(&mut self, alto: f32, elemento: Elemento) {
        if let Some(p) = self.paginas.last_mut() {
            p.push(Puesto {
                y: self.y,
                alto,
                elemento,
            });
        }
        self.y += alto;
    }

    fn texto(&mut self, texto: &str, tam: f32, negrita: bool, gris: bool, despues: f32) {
        let ancho = ANCHO_HOJA - 2.0 * MARGEN;
        for l in self.medidor.renglones(texto, tam, negrita, ancho) {
            let alto = tam * INTERLINEA;
            if !self.entra(alto) {
                self.nueva_pagina();
            }
            self.poner(
                alto,
                Elemento::Texto {
                    texto: l,
                    tam,
                    negrita,
                    gris,
                },
            );
        }
        self.y += despues;
    }

    fn fila(&self, seccion: &Seccion, celdas: &[String], encabezado: bool) -> (f32, Elemento) {
        let total: f32 = seccion.columnas.iter().map(|c| c.peso.max(0.01)).sum();
        let ancho = ANCHO_HOJA - 2.0 * MARGEN;
        let anchos: Vec<f32> = seccion
            .columnas
            .iter()
            .map(|c| ancho * c.peso.max(0.01) / total)
            .collect();
        let renglones: Vec<Vec<String>> = anchos
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let texto = celdas.get(i).map_or("", String::as_str);
                self.medidor
                    .renglones(texto, TAM_TABLA, encabezado, a - 2.0 * RELLENO)
            })
            .collect();
        let n = renglones.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let alto = n as f32 * TAM_TABLA * INTERLINEA + 2.0 * RELLENO;
        let elemento = Elemento::Fila {
            celdas: renglones,
            anchos,
            alineaciones: seccion.columnas.iter().map(|c| c.alineacion).collect(),
            encabezado,
        };
        (alto, elemento)
    }

    fn seccion(&mut self, seccion: &Seccion) {
        let titulos: Vec<String> = seccion.columnas.iter().map(|c| c.titulo.clone()).collect();
        let (alto_enc, enc) = self.fila(seccion, &titulos, true);
        // El título de la sección no queda solo al pie: con él, el encabezado y una fila.
        let primera = seccion
            .filas
            .first()
            .map_or(0.0, |f| self.fila(seccion, f, false).0);
        if !self.entra(TAM_SECCION * INTERLINEA * 2.0 + alto_enc + primera) {
            self.nueva_pagina();
        }
        self.texto(&seccion.titulo, TAM_SECCION, true, false, 2.0);
        self.poner(alto_enc, enc.clone());
        for f in &seccion.filas {
            let (alto, elemento) = self.fila(seccion, f, false);
            if !self.entra(alto) {
                self.nueva_pagina();
                self.poner(alto_enc, enc.clone());
            }
            self.poner(alto, elemento);
        }
        self.y += 3.0;
        for n in &seccion.notas {
            self.texto(n, TAM_NOTA, false, true, 0.0);
        }
        self.y += TAM_SECCION;
    }
}

fn color(gris: u8) -> rgb::Color {
    rgb::Color::new(gris, gris, gris)
}

fn relleno(gris: u8) -> Fill {
    Fill {
        paint: color(gris).into(),
        ..Fill::default()
    }
}

fn linea(s: &mut Surface, x0: f32, y0: f32, x1: f32, y1: f32, ancho: f32, gris: u8) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    if let Some(path) = pb.finish() {
        s.set_fill(None);
        s.set_stroke(Some(Stroke {
            paint: color(gris).into(),
            width: ancho,
            ..Stroke::default()
        }));
        s.draw_path(&path);
        s.set_stroke(None);
    }
}

struct Fuentes {
    normal: Font,
    negrita: Font,
}

/// Cómo se escribe un texto: tamaño, negrita y gris (0 = negro).
#[derive(Clone, Copy)]
struct Estilo {
    tam: f32,
    negrita: bool,
    gris: u8,
}

/// Texto con la línea de base a `tam` por debajo de `arriba` (aprox. la altura de las
/// mayúsculas más el interlineado).
fn texto(s: &mut Surface, f: &Fuentes, x: f32, arriba: f32, t: &str, e: Estilo) {
    s.set_stroke(None);
    s.set_fill(Some(relleno(e.gris)));
    let fuente = if e.negrita { &f.negrita } else { &f.normal };
    s.draw_text(
        Point::from_xy(x, arriba + e.tam),
        fuente.clone(),
        e.tam,
        t,
        false,
        TextDirection::Auto,
    );
}

fn dibujar(s: &mut Surface, f: &Fuentes, m: &Medidor, puesto: &Puesto) {
    match &puesto.elemento {
        Elemento::Texto {
            texto: t,
            tam,
            negrita,
            gris,
        } => texto(
            s,
            f,
            MARGEN,
            puesto.y,
            t,
            Estilo {
                tam: *tam,
                negrita: *negrita,
                gris: if *gris { 90 } else { 0 },
            },
        ),
        Elemento::Fila {
            celdas,
            anchos,
            alineaciones,
            encabezado,
        } => {
            let ancho_total: f32 = anchos.iter().sum();
            if *encabezado
                && let Some(r) = Rect::from_xywh(MARGEN, puesto.y, ancho_total, puesto.alto)
            {
                s.set_stroke(None);
                s.set_fill(Some(relleno(225)));
                let mut pb = PathBuilder::new();
                pb.push_rect(r);
                if let Some(path) = pb.finish() {
                    s.draw_path(&path);
                }
            }
            let mut x = MARGEN;
            for (i, renglones) in celdas.iter().enumerate() {
                let a = anchos.get(i).copied().unwrap_or(0.0);
                let al = alineaciones.get(i).copied().unwrap_or_default();
                for (k, r) in renglones.iter().enumerate() {
                    let w = m.ancho(r, TAM_TABLA, *encabezado);
                    let tx = match al {
                        Alineacion::Izquierda => x + RELLENO,
                        Alineacion::Derecha => x + a - RELLENO - w,
                        Alineacion::Centro => x + (a - w) * 0.5,
                    };
                    let arriba = puesto.y + RELLENO + k as f32 * TAM_TABLA * INTERLINEA - 1.0;
                    let estilo = Estilo {
                        tam: TAM_TABLA,
                        negrita: *encabezado,
                        gris: 0,
                    };
                    texto(s, f, tx, arriba, r, estilo);
                }
                x += a;
            }
            // Raya de abajo (más marcada debajo del encabezado).
            let y = puesto.y + puesto.alto;
            if *encabezado {
                linea(s, MARGEN, y, MARGEN + ancho_total, y, 0.8, 60);
            } else {
                linea(s, MARGEN, y, MARGEN + ancho_total, y, 0.3, 160);
            }
        }
    }
}

/// Acomoda el informe en páginas.
fn acomodar<'a>(informe: &Informe, medidor: &'a Medidor<'a>) -> Vec<Vec<Puesto>> {
    let mut a = Acomodo {
        medidor,
        paginas: Vec::new(),
        y: MARGEN,
    };
    a.nueva_pagina();
    a.texto(&informe.titulo, TAM_TITULO, true, false, 2.0);
    for l in &informe.encabezado {
        a.texto(l, TAM_ENCABEZADO, false, true, 0.0);
    }
    a.y += TAM_SECCION;
    for s in &informe.secciones {
        a.seccion(s);
    }
    a.paginas
}

pub fn informe_a_pdf(informe: &Informe) -> Result<Vec<u8>, ErrorPdf> {
    let medidor = Medidor::nuevo()?;
    let paginas = acomodar(informe, &medidor);
    let fuentes = Fuentes {
        normal: Font::new(FUENTE_NORMAL.into(), 0).ok_or(ErrorPdf::Fuente)?,
        negrita: Font::new(FUENTE_NEGRITA.into(), 0).ok_or(ErrorPdf::Fuente)?,
    };
    let mut doc = Document::new();
    doc.set_metadata(
        Metadata::new()
            .title(informe.titulo.clone())
            .creator("Garlopa".to_owned()),
    );
    let total = paginas.len();
    let ajustes = PageSettings::from_wh(ANCHO_HOJA, ALTO_HOJA)
        .ok_or_else(|| ErrorPdf::Armado("tamaño de hoja inválido".into()))?;
    for (n, pagina) in paginas.iter().enumerate() {
        let mut page = doc.start_page_with(ajustes.clone());
        let mut s = page.surface();
        for puesto in pagina {
            dibujar(&mut s, &fuentes, &medidor, puesto);
        }
        let pie = informe
            .pie
            .replace("{pagina}", &(n + 1).to_string())
            .replace("{total}", &total.to_string());
        let w = medidor.ancho(&pie, TAM_PIE, false);
        texto(
            &mut s,
            &fuentes,
            ANCHO_HOJA - MARGEN - w,
            ALTO_HOJA - MARGEN - TAM_PIE,
            &pie,
            Estilo {
                tam: TAM_PIE,
                negrita: false,
                gris: 90,
            },
        );
        s.finish();
        page.finish();
    }
    doc.finish().map_err(|e| ErrorPdf::Armado(format!("{e:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::informe::Columna;

    fn informe(filas: usize) -> Informe {
        Informe {
            titulo: "Despiece — Mesa ñandú".into(),
            encabezado: vec!["Proyecto: prueba".into()],
            secciones: vec![Seccion {
                titulo: "Piezas".into(),
                columnas: vec![
                    Columna::new("Nombre", 3.0, Alineacion::Izquierda),
                    Columna::new("Cant.", 1.0, Alineacion::Derecha),
                    Columna::new("Operaciones", 6.0, Alineacion::Izquierda),
                ],
                filas: (0..filas)
                    .map(|i| {
                        vec![
                            format!("Pieza {i}"),
                            "2".into(),
                            "6 agujeros Ø8 × 12, 1 ranura 3 × 8 de punta a punta, 2 cazoletas Ø35 × 13 y un texto largo para que se parta en varios renglones".into(),
                        ]
                    })
                    .collect(),
                notas: vec!["Medidas en mm.".into()],
            }],
            pie: "Página {pagina} de {total}".into(),
        }
    }

    #[test]
    fn arma_un_pdf_de_varias_paginas() {
        let m = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        // 80 filas de dos renglones no entran en una hoja; 3 sí.
        let paginas = acomodar(&informe(80), &m);
        assert!(paginas.len() > 1);
        assert_eq!(acomodar(&informe(3), &m).len(), 1);
        // En cada página nueva se repite el encabezado de la tabla antes de las filas.
        for p in &paginas[1..] {
            assert!(matches!(
                p.first().map(|x| &x.elemento),
                Some(Elemento::Fila {
                    encabezado: true,
                    ..
                })
            ));
        }
        // Nada se pasa del límite de abajo.
        assert!(
            paginas
                .iter()
                .flatten()
                .all(|x| x.y + x.alto <= Acomodo::limite() + 0.01)
        );
        let pdf = informe_a_pdf(&informe(80)).unwrap_or_else(|e| panic!("{e}"));
        assert!(pdf.starts_with(b"%PDF-"));
    }

    /// Escribe un PDF de muestra para mirarlo (`cargo test -p exportar muestra -- --ignored`).
    #[test]
    #[ignore]
    fn muestra() {
        let pdf = informe_a_pdf(&informe(40)).unwrap_or_else(|e| panic!("{e}"));
        let ruta = std::env::temp_dir().join("garlopa_muestra.pdf");
        std::fs::write(&ruta, pdf).unwrap_or_else(|e| panic!("{e}"));
        eprintln!("{}", ruta.display());
    }

    #[test]
    fn parte_los_textos_en_renglones() {
        let m = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let r = m.renglones("uno dos tres cuatro cinco seis", 8.0, false, 40.0);
        assert!(r.len() > 1);
        assert!(r.iter().all(|l| m.ancho(l, 8.0, false) <= 40.0));
        // Una palabra más larga que el renglón se corta.
        let r = m.renglones("supercalifragilístico", 8.0, false, 20.0);
        assert!(r.len() > 1);
        assert_eq!(r.concat(), "supercalifragilístico");
    }
}
