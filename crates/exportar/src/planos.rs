//! Planos del conjunto: una lámina con marco y rótulo IRAM, las vistas en el método E
//! (frente, planta debajo y lateral izquierda a la derecha), la isométrica en el lugar
//! que queda y las cotas: las generales (ancho, alto y profundidad) y las del usuario que
//! quedan paralelas a alguna vista.
//!
//! Todo se arma en una [`Lamina`] (mm de papel) que después se escribe en PDF con
//! [`laminas_a_pdf`] o se muestra en la vista previa.

use std::collections::{BTreeSet, HashMap};

use geometria::csg::pieza_con_cortes;
use geometria::malla::Malla;
use geometria::mecanizados::mecanizados;
use geometria::vistas::{self, DibujoVista, OpcionesVista, PiezaVista, Vista};
use glam::DVec2;
use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Transform};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, LineCap, Stroke, StrokeDash};
use krilla::text::{Font, TextDirection};
use nucleo::Proyecto;
use nucleo::dibujo::{Dibujo, Escala, Planos};
use nucleo::medida::formatear;

use crate::lamina::{Alineacion, Lamina, TipoLinea, estilo};

/// La letra de los planos: OpenGost Type A (OFL 1.1), parecida a la normalizada de IRAM
/// 4503 (ver `docs/FUENTES_DIBUJO.md`).
pub const FUENTE_PLANOS: &[u8] = include_bytes!("../../../data/fuentes/OpenGostTypeA-Regular.ttf");

/// Alturas de letra del rótulo (de la serie de IRAM 4503).
const ALTO_ETIQUETA: f64 = 2.5;
const ALTO_VALOR: f64 = 3.5;
const ALTO_TITULO: f64 = 7.0;
/// Hueco entre una casilla y su texto, en mm.
const RELLENO_CASILLA: f64 = 1.0;
/// Puntos de PDF por milímetro.
const PT_POR_MM: f64 = 72.0 / 25.4;

#[derive(Debug, thiserror::Error)]
pub enum ErrorPlanos {
    #[error("no hay piezas visibles para dibujar")]
    SinPiezas,
    #[error("faltan datos de dibujo del formato {0}")]
    Formato(String),
    #[error("no se pudo leer la letra de los planos")]
    Fuente,
    #[error("no se pudo armar el PDF ({0})")]
    Pdf(String),
}

/// Lo que hace falta para armar los planos.
pub struct EntradaPlanos<'a> {
    pub proyecto: &'a Proyecto,
    pub dibujo: &'a Dibujo,
    pub planos: &'a Planos,
    /// Lo que va en cada casilla editable del rótulo, por su id en `dibujo.json` (la
    /// escala y el número de lámina los pone esta función).
    pub rotulo: HashMap<String, String>,
    /// Una lámina más por cada pieza distinta (las filas del despiece), si se pide.
    pub por_pieza: Option<PorPieza>,
}

/// Las láminas de las piezas: una ficha por fila del despiece, y los textos fijos.
#[derive(Clone, Debug, Default)]
pub struct PorPieza {
    pub fichas: Vec<FichaPieza>,
    pub textos: TextosLamina,
}

/// Lo que dice la lámina de una pieza (la app lo arma con el despiece).
#[derive(Clone, Debug)]
pub struct FichaPieza {
    /// La pieza que se dibuja (la primera de la fila del despiece).
    pub pieza: nucleo::IdPieza,
    /// Para el título del rótulo: los nombres de las piezas de la fila.
    pub titulo: String,
    pub material: String,
    /// Renglones arriba de la tabla de mecanizados: cantidad, tapacantos, veta.
    pub notas: Vec<String>,
    pub veta: nucleo::pieza::Veta,
    /// Qué cantos llevan tapacanto: largo 1, largo 2, ancho 1, ancho 2.
    pub tapacantos: [bool; 4],
}

/// Textos fijos de las láminas de pieza (vienen de `cadenas.rs` de la app).
#[derive(Clone, Debug, Default)]
pub struct TextosLamina {
    /// El nombre de cada cara, en el orden de `Cara::TODAS`.
    pub caras: [String; 6],
    /// Títulos de las columnas de la tabla: cara, mecanizado y cantidad.
    pub columnas: [String; 3],
    pub pasante: String,
    pub avellanado: String,
    pub ranura: String,
    pub corte: String,
    pub veta: String,
}

/// Los planos armados.
#[derive(Clone, Debug)]
pub struct PlanosArmados {
    pub laminas: Vec<Lamina>,
    pub escala: Escala,
    /// La escala elegida a mano no alcanza: las vistas se salen del lugar.
    pub no_entra: bool,
}

/// Mide textos con la letra de los planos.
pub struct Medidor<'a> {
    cara: rustybuzz::Face<'a>,
    /// Altura de las mayúsculas sobre el tamaño de la letra.
    proporcion_mayusculas: f64,
}

impl Medidor<'static> {
    pub fn nuevo() -> Result<Self, ErrorPlanos> {
        let cara = rustybuzz::Face::from_slice(FUENTE_PLANOS, 0).ok_or(ErrorPlanos::Fuente)?;
        let em = f64::from(cara.units_per_em());
        let mayusculas = cara.capital_height().map_or(0.7 * em, f64::from);
        Ok(Self {
            proporcion_mayusculas: (mayusculas / em).clamp(0.3, 1.0),
            cara,
        })
    }
}

impl Medidor<'_> {
    /// El tamaño de letra (cuerpo) para que las mayúsculas midan `alto`.
    pub fn cuerpo(&self, alto: f64) -> f64 {
        alto / self.proporcion_mayusculas
    }

    /// El ancho de un texto con mayúsculas de `alto` mm, en mm.
    pub fn ancho(&self, texto: &str, alto: f64) -> f64 {
        let mut buffer = rustybuzz::UnicodeBuffer::new();
        buffer.push_str(texto);
        let glifos = rustybuzz::shape(&self.cara, &[], buffer);
        let unidades: i64 = glifos
            .glyph_positions()
            .iter()
            .map(|g| i64::from(g.x_advance))
            .sum();
        unidades as f64 * self.cuerpo(alto) / f64::from(self.cara.units_per_em())
    }

    /// Si todos los caracteres del texto están en la letra.
    pub fn tiene_todo(&self, texto: &str) -> bool {
        texto
            .chars()
            .filter(|c| !c.is_whitespace())
            .all(|c| self.cara.glyph_index(c).is_some())
    }
}

/// Medidas de acotación, en mm de papel (de los datos de dibujo).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Acotar {
    pub(crate) flecha: f64,
    pub(crate) medio_ancho_flecha: f64,
    pub(crate) texto: f64,
    pub(crate) separacion_texto: f64,
    pub(crate) extension: f64,
    pub(crate) separacion_pieza: f64,
    pub(crate) primera: f64,
    pub(crate) entre: f64,
}

impl Acotar {
    pub(crate) fn de(d: &Dibujo) -> Self {
        let a = &d.acotacion;
        let flecha = d.largo_flecha();
        let angulo = a.flecha_angulo_grados.valor_o_centro().unwrap_or(15.0);
        // Valores para cuando falte un dato: los de la fuente más usada (UNSJ / EET 3134),
        // ver `docs/FUENTES_DIBUJO.md`.
        Self {
            flecha,
            medio_ancho_flecha: flecha * (angulo.to_radians() * 0.5).tan(),
            texto: a.texto_alto_mm.valor_o_centro().unwrap_or(3.5),
            separacion_texto: a.separacion_texto_mm.valor_o_centro().unwrap_or(2.5),
            extension: a.extension_mm.valor_o_centro().unwrap_or(2.0),
            separacion_pieza: a.separacion_pieza_mm.valor_o_centro().unwrap_or(1.5),
            primera: a.distancia_primera_cota_mm.valor_o_centro().unwrap_or(10.0),
            entre: a.separacion_entre_cotas_mm.valor_o_centro().unwrap_or(10.0),
        }
    }

    /// Lugar libre alrededor de una vista para sus cotas: dos niveles y la cifra.
    fn aire(&self) -> f64 {
        self.primera + self.entre + self.texto + self.separacion_texto + 2.0
    }
}

/// Arma los planos del proyecto.
pub fn armar(e: &EntradaPlanos, medidor: &Medidor) -> Result<PlanosArmados, ErrorPlanos> {
    let piezas: Vec<&nucleo::Pieza> = e.proyecto.piezas_visibles().collect();
    if piezas.is_empty() {
        return Err(ErrorPlanos::SinPiezas);
    }
    let formato = e
        .dibujo
        .formato(&e.planos.formato)
        .ok_or_else(|| ErrorPlanos::Formato(e.planos.formato.clone()))?;
    let (ancho, alto) = formato
        .tamano()
        .ok_or_else(|| ErrorPlanos::Formato(e.planos.formato.clone()))?;
    let margen = formato.margen_mm.valor_o_centro().unwrap_or(10.0);
    let margen_archivo = formato.margen_archivo_mm.valor_o_centro().unwrap_or(margen);
    let rotulo_ancho = e.dibujo.rotulo.ancho_mm.valor_o_centro().unwrap_or(175.0);
    let rotulo_alto = e.dibujo.rotulo.alto_mm.valor_o_centro().unwrap_or(51.0);
    let acotar = Acotar::de(e.dibujo);

    // Marco y lugar para las vistas (arriba del rótulo).
    let marco_min = DVec2::new(margen_archivo, margen);
    let marco_max = DVec2::new(ancho - margen, alto - margen);
    let lugar_min = DVec2::new(marco_min.x, marco_min.y + rotulo_alto);
    let lugar_max = marco_max;
    let lugar = lugar_max - lugar_min;

    // Lo que ocupa cada vista, de las cajas de las piezas (las mallas caben adentro).
    let caja_vista = |v: Vista| {
        let ejes = v.ejes();
        caja_de(
            piezas
                .iter()
                .flat_map(|p| p.esquinas())
                .map(|q| ejes.proyectar(q)),
        )
    };
    let (f_min, f_max) = caja_vista(Vista::Frente);
    let (p_min, p_max) = caja_vista(Vista::Planta);
    let (l_min, l_max) = caja_vista(Vista::LateralIzquierda);
    let (tf, tp, tl) = (f_max - f_min, p_max - p_min, l_max - l_min);
    // Aire: a la izquierda del frente (cota de alto) y entre el frente y la planta (cotas
    // de abajo), entero; entre el frente y la lateral, medio; en los bordes, poco.
    let aire = acotar.aire();
    let (hueco_h, hueco_v, borde) = (aire * 0.5, aire, 5.0);
    let necesario = (tf.x + tl.x, tf.y + tp.y);
    let disponible = (
        lugar.x - aire - hueco_h - borde,
        lugar.y - hueco_v - 2.0 * borde,
    );
    let escala = match e.planos.escala {
        Some(s) => s,
        None => e
            .dibujo
            .escala_que_entra(necesario.0, necesario.1, disponible)
            .unwrap_or(Escala(0.1)),
    };
    let s = escala.0;
    let no_entra = necesario.0 * s > disponible.0 + 1e-9 || necesario.1 * s > disponible.1 + 1e-9;

    // Las vistas, con sus ejes un poco más largos que el agujero.
    let operaciones = mecanizados(e.proyecto).operaciones;
    let mallas: Vec<Malla> = piezas
        .iter()
        .map(|p| {
            let ops = operaciones.get(&p.id).map_or(&[][..], Vec::as_slice);
            pieza_con_cortes(&p.medidas, ops)
        })
        .collect();
    let pvs: Vec<PiezaVista> = piezas
        .iter()
        .zip(&mallas)
        .map(|(p, m)| PiezaVista {
            pieza: p,
            malla: m,
            operaciones: operaciones.get(&p.id).map_or(&[][..], Vec::as_slice),
        })
        .collect();
    let opciones = OpcionesVista {
        ocultas: true,
        extension_ejes: acotar.extension / s,
    };

    let mut l = Lamina {
        ancho,
        alto,
        ..Lamina::default()
    };
    l.rectangulo(marco_min, marco_max, TipoLinea::Marco);

    // Ubicación (método E): frente arriba a la izquierda, planta debajo, lateral izquierda
    // a la derecha. El conjunto, centrado en el lugar.
    let total = DVec2::new((tf.x + tl.x) * s + hueco_h, (tf.y + tp.y) * s + hueco_v);
    let libre = (lugar - total - DVec2::new(aire + borde, 2.0 * borde)).max(DVec2::ZERO);
    let origen = lugar_min + DVec2::new(aire, borde) + libre * 0.5;
    let frente_en = DVec2::new(origen.x, origen.y + tp.y * s + hueco_v);
    let planta_en = DVec2::new(origen.x, origen.y);
    let lateral_en = DVec2::new(origen.x + tf.x * s + hueco_h, frente_en.y);
    let ubicar = |en: DVec2, min: DVec2| move |p: DVec2| en + (p - min) * s;

    let vista_frente = vistas::dibujar(&pvs, Vista::Frente, opciones);
    let vista_planta = vistas::dibujar(&pvs, Vista::Planta, opciones);
    let vista_lateral = vistas::dibujar(&pvs, Vista::LateralIzquierda, opciones);
    poner_vista(&mut l, &vista_frente, ubicar(frente_en, f_min));
    poner_vista(&mut l, &vista_planta, ubicar(planta_en, p_min));
    poner_vista(&mut l, &vista_lateral, ubicar(lateral_en, l_min));

    // Cotas generales: ancho y alto en el frente, profundidad en la lateral.
    let a_papel_f = ubicar(frente_en, f_min);
    let a_papel_l = ubicar(lateral_en, l_min);
    let (fa, fb) = (a_papel_f(f_min), a_papel_f(f_max));
    let (la, lb) = (a_papel_l(l_min), a_papel_l(l_max));
    // Las cotas generales van en el segundo nivel: el primero queda para las del usuario.
    let nivel = acotar.primera + acotar.entre;
    cota(
        &mut l,
        &acotar,
        medidor,
        (DVec2::new(fa.x, fa.y), DVec2::new(fb.x, fa.y)),
        DVec2::new(0.0, -nivel),
        &mm(tf.x),
    );
    cota(
        &mut l,
        &acotar,
        medidor,
        (DVec2::new(fa.x, fa.y), DVec2::new(fa.x, fb.y)),
        DVec2::new(-nivel, 0.0),
        &mm(tf.y),
    );
    cota(
        &mut l,
        &acotar,
        medidor,
        (DVec2::new(la.x, la.y), DVec2::new(lb.x, la.y)),
        DVec2::new(0.0, -nivel),
        &mm(tl.x),
    );

    // Cotas del usuario: en la primera vista a la que quedan paralelas (la medida y el
    // desplazamiento).
    let vistas_ubicadas = [
        (Vista::Frente, frente_en, f_min),
        (Vista::Planta, planta_en, p_min),
        (Vista::LateralIzquierda, lateral_en, l_min),
    ];
    for c in e.proyecto.cotas.values() {
        let Some(g) = c.geometria(e.proyecto) else {
            continue;
        };
        let u = g.b - g.a;
        let Some((_, en, min)) = vistas_ubicadas.iter().find(|(v, _, _)| {
            let m = v.ejes().mirada;
            u.dot(m).abs() < 1e-6 * u.length().max(1.0)
                && c.desplazamiento.dot(m).abs() < 1e-6 * c.desplazamiento.length().max(1.0)
        }) else {
            continue;
        };
        let ejes = vistas_ubicadas
            .iter()
            .find(|(_, e2, _)| e2 == en)
            .map(|(v, _, _)| v.ejes());
        let Some(ejes) = ejes else {
            continue;
        };
        let a_papel = ubicar(*en, *min);
        let p1 = a_papel(ejes.proyectar(g.a));
        let p2 = a_papel(ejes.proyectar(g.b));
        let o = ejes.proyectar(c.desplazamiento) * s;
        cota(&mut l, &acotar, medidor, (p1, p2), o, &mm(g.medida));
    }

    // Isométrica (sin ocultas), en el lugar libre a la derecha de la planta.
    if e.planos.isometrica {
        let iso = vistas::dibujar(
            &pvs,
            Vista::Isometrica,
            OpcionesVista {
                ocultas: false,
                ..opciones
            },
        );
        if let Some((i_min, i_max)) = iso.caja {
            let region_min = DVec2::new(lateral_en.x, lugar_min.y + aire * 0.5);
            let region_max = DVec2::new(lugar_max.x - aire * 0.5, frente_en.y - aire);
            let region = region_max - region_min;
            let ti = i_max - i_min;
            if region.x > 20.0 && region.y > 20.0 && ti.x > 0.0 && ti.y > 0.0 {
                let si = s.min(region.x / ti.x).min(region.y / ti.y);
                let en = region_min + (region - ti * si) * 0.5;
                poner_vista(&mut l, &iso, move |p| en + (p - i_min) * si);
            }
        }
    }

    // Rótulo.
    let fichas = e
        .por_pieza
        .as_ref()
        .map_or(&[][..], |p| p.fichas.as_slice());
    let total = 1 + fichas.len();
    let mut valores = e.rotulo.clone();
    valores.insert("escala".into(), escala.texto());
    valores.insert("lamina".into(), format!("1/{total}"));
    rotulo(
        &mut l,
        e.dibujo,
        medidor,
        DVec2::new(marco_max.x - rotulo_ancho, marco_min.y),
        (rotulo_ancho, rotulo_alto),
        &valores,
    );

    let mut laminas = vec![l];
    if let Some(pp) = &e.por_pieza {
        let hoja = crate::lamina_pieza::Hoja {
            ancho,
            alto,
            marco_min,
            marco_max,
            rotulo: (rotulo_ancho, rotulo_alto),
        };
        for (i, f) in pp.fichas.iter().enumerate() {
            let Some(pieza) = e.proyecto.piezas.get(&f.pieza) else {
                continue;
            };
            let ops = operaciones.get(&f.pieza).map_or(&[][..], Vec::as_slice);
            let mut valores = e.rotulo.clone();
            valores.insert("titulo".into(), f.titulo.clone());
            valores.insert("material".into(), f.material.clone());
            valores.insert("lamina".into(), format!("{}/{total}", i + 2));
            laminas.push(crate::lamina_pieza::armar(
                &crate::lamina_pieza::EntradaPieza {
                    pieza,
                    operaciones: ops,
                    ficha: f,
                    textos: &pp.textos,
                    rotulo: valores,
                },
                &hoja,
                e.dibujo,
                medidor,
            ));
        }
    }

    Ok(PlanosArmados {
        laminas,
        escala,
        no_entra,
    })
}

pub(crate) fn mm(v: f64) -> String {
    formatear(v, 1)
}

fn caja_de(puntos: impl Iterator<Item = DVec2>) -> (DVec2, DVec2) {
    puntos
        .fold(None, |c: Option<(DVec2, DVec2)>, p| match c {
            None => Some((p, p)),
            Some((a, b)) => Some((a.min(p), b.max(p))),
        })
        .unwrap_or((DVec2::ZERO, DVec2::ZERO))
}

fn poner_vista(l: &mut Lamina, d: &DibujoVista, a_papel: impl Fn(DVec2) -> DVec2) {
    for (a, b) in &d.ocultas {
        l.trazo(a_papel(*a), a_papel(*b), TipoLinea::Oculta);
    }
    for (a, b) in &d.ejes {
        l.trazo(a_papel(*a), a_papel(*b), TipoLinea::Eje);
    }
    for (a, b) in &d.visibles {
        l.trazo(a_papel(*a), a_papel(*b), TipoLinea::Visible);
    }
}

/// Una cota entre `p1` y `p2` (en el papel), con la línea de cota corrida `o`.
pub(crate) fn cota(
    l: &mut Lamina,
    a: &Acotar,
    medidor: &Medidor,
    (p1, p2): (DVec2, DVec2),
    o: DVec2,
    valor: &str,
) {
    let largo = p1.distance(p2);
    if largo < 1e-6 {
        return;
    }
    let (q1, q2) = (p1 + o, p2 + o);
    // Líneas auxiliares: desde un poco afuera de la pieza hasta pasar la línea de cota.
    if let Some(n) = o.try_normalize() {
        let hueco = a.separacion_pieza.min(o.length());
        for (p, q) in [(p1, q1), (p2, q2)] {
            l.trazo(p + n * hueco, q + n * a.extension, TipoLinea::Cota);
        }
    }
    l.trazo(q1, q2, TipoLinea::Cota);
    // Flechas: adentro si hay lugar, si no afuera.
    let d = (q2 - q1) / largo;
    let afuera = largo < 2.5 * a.flecha;
    let n = d.perp();
    for (punta, hacia) in [(q1, -d), (q2, d)] {
        let hacia = if afuera { -hacia } else { hacia };
        let base = punta - hacia * a.flecha;
        l.rellenos.push([
            punta,
            base + n * a.medio_ancho_flecha,
            base - n * a.medio_ancho_flecha,
        ]);
        if afuera {
            l.trazo(punta, punta + hacia * a.flecha * 2.0, TipoLinea::Cota);
        }
    }
    // La cifra arriba de la línea, legible desde abajo o desde la derecha.
    let mut direccion = d;
    if direccion.x < -1e-9 || (direccion.x.abs() <= 1e-9 && direccion.y < 0.0) {
        direccion = -direccion;
    }
    let angulo = direccion.y.atan2(direccion.x).to_degrees();
    let arriba = direccion.perp();
    let medio = (q1 + q2) * 0.5;
    // Si la cifra no entra entre las auxiliares, se corre al costado.
    let ancho_texto = medidor.ancho(valor, a.texto);
    let punto = if ancho_texto + 2.0 > largo {
        medio + direccion * ((largo + ancho_texto) * 0.5 + a.flecha)
    } else {
        medio
    };
    l.texto_girado(
        punto + arriba * (a.separacion_texto * 0.4),
        a.texto,
        valor,
        Alineacion::AbajoCentro,
        angulo,
    );
}

/// El rótulo con su retícula (IRAM 4508), con la esquina de abajo a la izquierda en
/// `origen`.
pub(crate) fn rotulo(
    l: &mut Lamina,
    dibujo: &Dibujo,
    medidor: &Medidor,
    origen: DVec2,
    (ancho, alto): (f64, f64),
    valores: &HashMap<String, String>,
) {
    l.rectangulo(origen, origen + DVec2::new(ancho, alto), TipoLinea::Marco);
    // Divisiones internas, sin repetir las que comparten dos casillas.
    let mut lineas: BTreeSet<[i64; 4]> = BTreeSet::new();
    let clave = |a: DVec2, b: DVec2| {
        let k = |v: f64| (v * 1000.0).round() as i64;
        let (a, b) = if (a.x, a.y) <= (b.x, b.y) {
            (a, b)
        } else {
            (b, a)
        };
        [k(a.x), k(a.y), k(b.x), k(b.y)]
    };
    for c in &dibujo.rotulo.campos {
        let min = origen + DVec2::new(c.x_mm, c.y_mm);
        let max = min + DVec2::new(c.ancho_mm, c.alto_mm);
        let lados = [
            (min, DVec2::new(max.x, min.y)),
            (DVec2::new(max.x, min.y), max),
            (DVec2::new(min.x, max.y), max),
            (min, DVec2::new(min.x, max.y)),
        ];
        for (a, b) in lados {
            let en_el_borde = |p: DVec2| {
                (p.x - origen.x).abs() < 1e-6
                    || (p.y - origen.y).abs() < 1e-6
                    || (p.x - origen.x - ancho).abs() < 1e-6
                    || (p.y - origen.y - alto).abs() < 1e-6
            };
            let sobre_el_marco = en_el_borde(a)
                && en_el_borde(b)
                && ((a.x - b.x).abs() < 1e-6 || (a.y - b.y).abs() < 1e-6)
                && ((a.x - origen.x).abs() < 1e-6 && (b.x - origen.x).abs() < 1e-6
                    || (a.y - origen.y).abs() < 1e-6 && (b.y - origen.y).abs() < 1e-6
                    || (a.x - origen.x - ancho).abs() < 1e-6
                        && (b.x - origen.x - ancho).abs() < 1e-6
                    || (a.y - origen.y - alto).abs() < 1e-6
                        && (b.y - origen.y - alto).abs() < 1e-6);
            if !sobre_el_marco && lineas.insert(clave(a, b)) {
                l.trazo(a, b, TipoLinea::Cota);
            }
        }

        let interior = (
            min + DVec2::splat(RELLENO_CASILLA),
            max - DVec2::splat(RELLENO_CASILLA),
        );
        if c.id == "metodo_proyeccion" {
            simbolo_metodo_e(l, (min + max) * 0.5, c.alto_mm);
            continue;
        }
        let valor = if c.editable {
            valores.get(&c.id).map(String::as_str).unwrap_or("")
        } else {
            c.etiqueta.as_str()
        };
        // Etiqueta chica arriba a la izquierda (en las casillas que se completan).
        let mut techo = interior.1.y;
        if c.editable && !c.etiqueta.is_empty() {
            l.texto(
                DVec2::new(interior.0.x, interior.1.y),
                ALTO_ETIQUETA,
                &c.etiqueta,
                Alineacion::ArribaIzquierda,
            );
            techo -= ALTO_ETIQUETA + RELLENO_CASILLA;
        }
        if valor.is_empty() {
            continue;
        }
        let deseado = match c.id.as_str() {
            "titulo" => ALTO_TITULO,
            "lamina" => 5.0,
            _ => ALTO_VALOR,
        };
        let lugar = DVec2::new(interior.1.x - interior.0.x, techo - interior.0.y);
        let (alto_letra, renglones) = acomodar(medidor, valor, deseado, lugar);
        let centro = DVec2::new(
            (interior.0.x + interior.1.x) * 0.5,
            (interior.0.y + techo) * 0.5,
        );
        // Los renglones, centrados en la casilla.
        let paso = alto_letra * INTERLINEA;
        let total = paso * (renglones.len() as f64 - 1.0);
        for (i, r) in renglones.iter().enumerate() {
            let y = centro.y + total * 0.5 - paso * i as f64;
            l.texto(DVec2::new(centro.x, y), alto_letra, r, Alineacion::Centro);
        }
    }
}

/// Distancia entre renglones, en alturas de letra.
const INTERLINEA: f64 = 1.7;
/// Alturas de letra que se prueban para un valor del rótulo, de la más grande a la más
/// chica (IRAM 4503 no baja de 2,5 mm).
const ALTURAS_ROTULO: [f64; 5] = [7.0, 5.0, 3.5, 2.5, 1.8];

/// La altura de letra y los renglones con que un valor entra en una casilla de `lugar`:
/// primero se prueba en un renglón, después partido en palabras, achicando la letra de a
/// un paso. Si ni así entra, un renglón con la letra justa.
fn acomodar(medidor: &Medidor, valor: &str, deseado: f64, lugar: DVec2) -> (f64, Vec<String>) {
    for h in ALTURAS_ROTULO.into_iter().filter(|h| *h <= deseado) {
        let renglones = partir(medidor, valor, h, lugar.x);
        let alto_total = h + h * INTERLINEA * (renglones.len() as f64 - 1.0);
        let entran = renglones.iter().all(|r| medidor.ancho(r, h) <= lugar.x);
        if entran && alto_total <= lugar.y {
            return (h, renglones);
        }
    }
    // El ancho crece en proporción a la altura.
    let ancho_por_mm = medidor.ancho(valor, 1.0);
    let h = if ancho_por_mm > 0.0 {
        (lugar.x / ancho_por_mm).min(deseado).min(lugar.y)
    } else {
        1.8
    };
    (h, vec![valor.to_owned()])
}

/// Parte un texto en renglones de hasta `ancho` mm (por palabras; una palabra más larga
/// que el renglón queda sola).
fn partir(medidor: &Medidor, texto: &str, alto: f64, ancho: f64) -> Vec<String> {
    let mut renglones: Vec<String> = Vec::new();
    let mut actual = String::new();
    for palabra in texto.split_whitespace() {
        let probado = if actual.is_empty() {
            palabra.to_owned()
        } else {
            format!("{actual} {palabra}")
        };
        if actual.is_empty() || medidor.ancho(&probado, alto) <= ancho {
            actual = probado;
        } else {
            renglones.push(std::mem::take(&mut actual));
            actual = palabra.to_owned();
        }
    }
    if !actual.is_empty() || renglones.is_empty() {
        renglones.push(actual);
    }
    renglones
}

/// Símbolo del método de proyección E (primer diedro, ISO 128): el cono truncado de
/// frente (un trapecio con la punta hacia la derecha) y, a su derecha, la vista desde la
/// izquierda (dos círculos), con sus ejes.
fn simbolo_metodo_e(l: &mut Lamina, centro: DVec2, alto_casilla: f64) {
    let h = (alto_casilla - 2.0 * RELLENO_CASILLA).max(2.0);
    let r_grande = h * 0.5;
    let r_chico = h * 0.25;
    let largo = h * 1.1;
    // Trapecio a la izquierda: lado grande a la izquierda, chico a la derecha.
    let x0 = centro.x - largo - 0.5;
    let x1 = centro.x - 0.5;
    let tr = [
        DVec2::new(x0, centro.y - r_grande),
        DVec2::new(x1, centro.y - r_chico),
        DVec2::new(x1, centro.y + r_chico),
        DVec2::new(x0, centro.y + r_grande),
    ];
    for i in 0..4 {
        l.trazo(tr[i], tr[(i + 1) % 4], TipoLinea::Visible);
    }
    // Círculos a la derecha.
    let c = DVec2::new(centro.x + 1.5 + r_grande, centro.y);
    l.circulo(c, r_grande, 32, TipoLinea::Visible);
    l.circulo(c, r_chico, 24, TipoLinea::Visible);
    // Ejes.
    l.trazo(
        DVec2::new(x0 - 1.0, centro.y),
        DVec2::new(c.x + r_grande + 1.0, centro.y),
        TipoLinea::Eje,
    );
    l.trazo(
        DVec2::new(c.x, centro.y - r_grande - 1.0),
        DVec2::new(c.x, centro.y + r_grande + 1.0),
        TipoLinea::Eje,
    );
}

// ---------------------------------------------------------------------------------------
// PDF
// ---------------------------------------------------------------------------------------

/// Escribe las láminas en un PDF (una página por lámina, en su tamaño).
pub fn laminas_a_pdf(
    laminas: &[Lamina],
    dibujo: &Dibujo,
    titulo: &str,
    medidor: &Medidor,
) -> Result<Vec<u8>, ErrorPlanos> {
    let fuente = Font::new(FUENTE_PLANOS.into(), 0).ok_or(ErrorPlanos::Fuente)?;
    let mut doc = Document::new();
    doc.set_metadata(
        Metadata::new()
            .title(titulo.to_owned())
            .creator("Garlopa".to_owned()),
    );
    for lamina in laminas {
        let ajustes = PageSettings::from_wh(
            (lamina.ancho * PT_POR_MM) as f32,
            (lamina.alto * PT_POR_MM) as f32,
        )
        .ok_or_else(|| ErrorPlanos::Pdf("tamaño de hoja inválido".into()))?;
        let mut page = doc.start_page_with(ajustes);
        let mut s = page.surface();
        // En el PDF de krilla, y crece hacia abajo y la unidad es el punto.
        let a_pt = |p: DVec2| {
            Point::from_xy(
                (p.x * PT_POR_MM) as f32,
                ((lamina.alto - p.y) * PT_POR_MM) as f32,
            )
        };
        let negro = || rgb::Color::new(0, 0, 0);
        for tipo in TipoLinea::TODOS {
            let mut pb = PathBuilder::new();
            let mut hay = false;
            for t in lamina.trazos.iter().filter(|t| t.tipo == tipo) {
                let (a, b) = (a_pt(t.a), a_pt(t.b));
                pb.move_to(a.x, a.y);
                pb.line_to(b.x, b.y);
                hay = true;
            }
            if !hay {
                continue;
            }
            let Some(path) = pb.finish() else {
                continue;
            };
            let e = estilo(dibujo, tipo);
            let dash = (!e.patron.is_empty()).then(|| StrokeDash {
                array: e.patron.iter().map(|v| (v * PT_POR_MM) as f32).collect(),
                offset: 0.0,
            });
            s.set_fill(None);
            s.set_stroke(Some(Stroke {
                paint: negro().into(),
                width: (e.espesor * PT_POR_MM) as f32,
                line_cap: if dash.is_some() {
                    LineCap::Butt
                } else {
                    LineCap::Round
                },
                dash,
                ..Stroke::default()
            }));
            s.draw_path(&path);
        }
        s.set_stroke(None);
        if !lamina.rellenos.is_empty() {
            let mut pb = PathBuilder::new();
            for [a, b, c] in &lamina.rellenos {
                let (a, b, c) = (a_pt(*a), a_pt(*b), a_pt(*c));
                pb.move_to(a.x, a.y);
                pb.line_to(b.x, b.y);
                pb.line_to(c.x, c.y);
                pb.close();
            }
            if let Some(path) = pb.finish() {
                s.set_fill(Some(Fill {
                    paint: negro().into(),
                    ..Fill::default()
                }));
                s.draw_path(&path);
            }
        }
        s.set_fill(Some(Fill {
            paint: negro().into(),
            ..Fill::default()
        }));
        for t in &lamina.textos {
            let ancho = medidor.ancho(&t.texto, t.alto);
            // Corrimiento del punto de inicio de la línea de base, en el sistema del texto.
            let (dx, dy) = match t.alineacion {
                Alineacion::AbajoIzquierda => (0.0, 0.0),
                Alineacion::AbajoCentro => (-ancho * 0.5, 0.0),
                Alineacion::Centro => (-ancho * 0.5, -t.alto * 0.5),
                Alineacion::ArribaIzquierda => (0.0, -t.alto),
            };
            let p = a_pt(t.punto);
            s.push_transform(&Transform::from_rotate_at(-(t.angulo as f32), p.x, p.y));
            s.draw_text(
                Point::from_xy(p.x + (dx * PT_POR_MM) as f32, p.y - (dy * PT_POR_MM) as f32),
                fuente.clone(),
                (medidor.cuerpo(t.alto) * PT_POR_MM) as f32,
                &t.texto,
                false,
                TextDirection::Auto,
            );
            s.pop();
        }
        s.finish();
        page.finish();
    }
    doc.finish().map_err(|e| ErrorPlanos::Pdf(format!("{e:?}")))
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use nucleo::{Comando, IdMaterial, Pieza};

    use super::*;

    fn mesa() -> Proyecto {
        // Mesa de 1200 × 700 × 750: cuatro patas de 70 × 70 × 725 y una tapa de 25.
        let mut p = Proyecto::nuevo();
        let mut piezas = Vec::new();
        for (x, y) in [(0.0, 0.0), (1130.0, 0.0), (0.0, 630.0), (1130.0, 630.0)] {
            let id = p.reservar_id();
            piezas.push(
                Pieza::desde_caja(
                    id,
                    DVec3::new(x, y, 0.0),
                    [DVec3::X, DVec3::Y, DVec3::Z],
                    [70.0, 70.0, 725.0],
                    IdMaterial::from("algarrobo"),
                )
                .unwrap_or_else(|| panic!("medidas válidas")),
            );
        }
        let id = p.reservar_id();
        piezas.push(
            Pieza::desde_caja(
                id,
                DVec3::new(0.0, 0.0, 725.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [1200.0, 700.0, 25.0],
                IdMaterial::from("algarrobo"),
            )
            .unwrap_or_else(|| panic!("medidas válidas")),
        );
        Comando::CrearPiezas(piezas)
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        p
    }

    fn armar_mesa(planos: &Planos) -> PlanosArmados {
        let p = mesa();
        let dibujo = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let mut rotulo = HashMap::new();
        rotulo.insert("titulo".into(), "Mesa".into());
        rotulo.insert("alumno".into(), "Juana Pérez".into());
        armar(
            &EntradaPlanos {
                proyecto: &p,
                dibujo: &dibujo,
                planos,
                rotulo,
                por_pieza: None,
            },
            &medidor,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn la_mesa_en_a3_entra_a_1_10() {
        // A3 acostada (420 × 297) con márgenes 25 y 10: el lugar de las vistas es 385 ×
        // (277 − 51) = 385 × 226 mm. El aire de las cotas es 10 + 10 + 3,5 + 2,5 + 2 =
        // 28 mm: a lo ancho se descuentan 28 + 14 + 5 (quedan 338) y a lo alto 28 + 10
        // (quedan 188). Las vistas suman 1200 + 700 de ancho (frente y lateral) y
        // 750 + 700 de alto (frente y planta): a 1:5 no entran (380 > 338) y a 1:10 sí
        // (190 × 145).
        let planos = Planos::default();
        let a = armar_mesa(&planos);
        assert_eq!(a.escala.texto(), "1:10");
        assert!(!a.no_entra);
        let l = &a.laminas[0];
        assert_eq!((l.ancho, l.alto), (420.0, 297.0));
        let textos: Vec<&str> = l.textos.iter().map(|t| t.texto.as_str()).collect();
        for esperado in [
            "1:10",
            "Mesa",
            "Juana Pérez",
            "1200",
            "750",
            "700",
            "Medidas en mm",
        ] {
            assert!(
                textos.contains(&esperado),
                "falta «{esperado}» en {textos:?}"
            );
        }
        // Todo adentro de la hoja.
        assert!(l.trazos.iter().all(|t| {
            [t.a, t.b]
                .iter()
                .all(|p| p.x >= 0.0 && p.y >= 0.0 && p.x <= l.ancho && p.y <= l.alto)
        }));
        // Las patas de atrás se ven ocultas detrás de las de adelante solo en la lateral y
        // el frente, donde coinciden: no quedan ocultas sueltas en el frente.
        assert!(l.trazos.iter().any(|t| t.tipo == TipoLinea::Visible));
    }

    #[test]
    fn un_titulo_largo_se_parte_en_renglones() {
        // La casilla del título mide 74 × 34 mm (72 × 32 por dentro): este título no entra
        // en un renglón ni con letra de 3,5, pero partido sí, sin bajar de 3,5.
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let titulo = "Lateral izquierdo, Lateral derecho, Costado izquierdo, Costado derecho";
        let lugar = DVec2::new(72.0, 32.0);
        assert!(medidor.ancho(titulo, 3.5) > lugar.x);
        let (alto, renglones) = acomodar(&medidor, titulo, 7.0, lugar);
        assert!(alto >= 3.5, "{alto}");
        assert!(renglones.len() > 1);
        assert!(renglones.iter().all(|r| medidor.ancho(r, alto) <= lugar.x));
        assert_eq!(renglones.join(" "), titulo);
        // Uno corto queda en un renglón y con la letra grande.
        assert_eq!(
            acomodar(&medidor, "Mesa", 7.0, lugar),
            (7.0, vec!["Mesa".to_owned()])
        );
    }

    #[test]
    fn una_escala_a_mano_que_no_entra_se_avisa() {
        let planos = Planos {
            formato: "A4".into(),
            escala: Some(Escala(1.0)),
            ..Planos::default()
        };
        let a = armar_mesa(&planos);
        assert!(a.no_entra);
        assert_eq!(a.escala.texto(), "1:1");
    }

    #[test]
    fn el_pdf_se_arma_y_la_letra_tiene_los_acentos() {
        let a = armar_mesa(&Planos::default());
        let dibujo = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let pdf =
            laminas_a_pdf(&a.laminas, &dibujo, "Mesa", &medidor).unwrap_or_else(|e| panic!("{e}"));
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(medidor.tiene_todo("Lámina N.º Título áéíóúñÑ Ø 1:2,5"));
        if let Some(dir) = std::env::var_os("GARLOPA_MUESTRAS") {
            std::fs::write(std::path::Path::new(&dir).join("planos_mesa.pdf"), &pdf).ok();
        }
    }
}
