//! Diagramas de corte de placas (ESPECIFICACION 7.5): una lámina A4 apaisada por placa,
//! con la placa a escala y cada pieza con su nombre y sus medidas. Los textos ya vienen
//! armados por la app (con `cadenas.rs`); acá solo se acomodan.

use glam::DVec2;

use crate::lamina::{Alineacion, Lamina, TipoLinea};
use crate::planos::Medidor;

/// A4 apaisada, en mm.
const HOJA: [f64; 2] = [297.0, 210.0];
const MARGEN: f64 = 10.0;
/// Alto de las mayúsculas del título, del subtítulo y de los rótulos de las piezas.
const ALTO_TITULO: f64 = 5.0;
const ALTO_SUBTITULO: f64 = 3.0;
const ALTO_ROTULO: f64 = 2.5;
/// Por debajo de esto un rótulo no se lee: se prueba girado, y si no, no se escribe.
const ALTO_MINIMO: f64 = 1.2;

/// Una placa para dibujar.
#[derive(Clone, Debug, PartialEq)]
pub struct HojaCorte {
    pub titulo: String,
    pub subtitulo: String,
    /// Largo × ancho de la placa, mm.
    pub placa: [f64; 2],
    pub piezas: Vec<RectanguloCorte>,
}

/// Una pieza en la placa: esquina (x a lo largo, y a lo ancho), medidas y dos renglones.
#[derive(Clone, Debug, PartialEq)]
pub struct RectanguloCorte {
    pub x: f64,
    pub y: f64,
    pub largo: f64,
    pub ancho: f64,
    pub nombre: String,
    pub medidas: String,
}

/// Una lámina por placa.
pub fn laminas(hojas: &[HojaCorte], medidor: &Medidor) -> Vec<Lamina> {
    hojas.iter().map(|h| lamina(h, medidor)).collect()
}

fn lamina(h: &HojaCorte, medidor: &Medidor) -> Lamina {
    let mut l = Lamina {
        ancho: HOJA[0],
        alto: HOJA[1],
        ..Lamina::default()
    };
    let arriba = HOJA[1] - MARGEN;
    l.texto(
        DVec2::new(MARGEN, arriba),
        ALTO_TITULO,
        &h.titulo,
        Alineacion::ArribaIzquierda,
    );
    l.texto(
        DVec2::new(MARGEN, arriba - ALTO_TITULO - 3.0),
        ALTO_SUBTITULO,
        &h.subtitulo,
        Alineacion::ArribaIzquierda,
    );
    // Lugar para la placa: debajo de los títulos, centrada.
    let techo = arriba - ALTO_TITULO - ALTO_SUBTITULO - 9.0;
    let (ancho_util, alto_util) = (HOJA[0] - 2.0 * MARGEN, techo - MARGEN);
    let [largo, ancho] = h.placa;
    if largo <= 0.0 || ancho <= 0.0 {
        return l;
    }
    let escala = (ancho_util / largo).min(alto_util / ancho);
    let origen = DVec2::new(
        MARGEN + (ancho_util - largo * escala) / 2.0,
        MARGEN + (alto_util - ancho * escala) / 2.0,
    );
    let a_papel = |x: f64, y: f64| origen + DVec2::new(x, y) * escala;
    l.rectangulo(a_papel(0.0, 0.0), a_papel(largo, ancho), TipoLinea::Marco);
    for p in &h.piezas {
        let (min, max) = (a_papel(p.x, p.y), a_papel(p.x + p.largo, p.y + p.ancho));
        l.rectangulo(min, max, TipoLinea::Visible);
        rotulo(&mut l, medidor, min, max, &p.nombre, &p.medidas);
    }
    l
}

/// Dos renglones centrados en el rectángulo, del tamaño que entre; girados si la pieza es
/// angosta y así entran más grandes.
fn rotulo(l: &mut Lamina, medidor: &Medidor, min: DVec2, max: DVec2, nombre: &str, medidas: &str) {
    let tam = max - min;
    let alto_para = |w: f64, h: f64| {
        let mas_largo = medidor
            .ancho(nombre, 1.0)
            .max(medidor.ancho(medidas, 1.0))
            .max(1e-6);
        // Dos renglones de alto `a` con 0,6 · a entre ellos, y un poco de aire.
        ALTO_ROTULO.min(0.85 * w / mas_largo).min(0.8 * h / 2.6)
    };
    let derecho = alto_para(tam.x, tam.y);
    let girado = alto_para(tam.y, tam.x);
    let (alto, angulo) = if girado > derecho * 1.2 {
        (girado, 90.0)
    } else {
        (derecho, 0.0)
    };
    if alto < ALTO_MINIMO {
        return;
    }
    let centro = (min + max) / 2.0;
    // El renglón de arriba y el de abajo, separados 0,8 · alto del centro.
    let corrimiento = if angulo == 0.0 {
        DVec2::new(0.0, 0.8 * alto)
    } else {
        DVec2::new(-0.8 * alto, 0.0)
    };
    l.texto_girado(
        centro + corrimiento,
        alto,
        nombre,
        Alineacion::Centro,
        angulo,
    );
    l.texto_girado(
        centro - corrimiento,
        alto,
        medidas,
        Alineacion::Centro,
        angulo,
    );
}

// --- Tablas de macizo ------------------------------------------------------------------

/// Alto de cada tabla dibujada y espacio para su rótulo, en mm de papel. Las tablas van a
/// escala a lo largo; a lo ancho, todas del mismo alto (el ancho real va en el rótulo).
const ALTO_TABLA: f64 = 14.0;
const ESPACIO_TABLA: f64 = 9.0;

/// Las tablas de una sección comercial (por ejemplo, 1" × 6") para dibujar.
#[derive(Clone, Debug, PartialEq)]
pub struct HojaTablas {
    pub titulo: String,
    pub subtitulo: String,
    pub tablas: Vec<TablaDibujo>,
}

/// Una tabla: su rótulo (por ejemplo «Tabla 1 · 3,05 m»), su largo y las piezas (`y` y
/// `ancho` no se usan: cada pieza ocupa el alto de la tabla).
#[derive(Clone, Debug, PartialEq)]
pub struct TablaDibujo {
    pub rotulo: String,
    pub largo: f64,
    pub piezas: Vec<RectanguloCorte>,
}

/// Una lámina (o más, si no entran) por sección, con las tablas una debajo de la otra, a
/// la misma escala a lo largo.
pub fn laminas_tablas(hojas: &[HojaTablas], medidor: &Medidor) -> Vec<Lamina> {
    let mut laminas = Vec::new();
    for h in hojas {
        let arriba = HOJA[1] - MARGEN;
        let techo = arriba - ALTO_TITULO - ALTO_SUBTITULO - 9.0;
        let por_hoja = (((techo - MARGEN) / (ALTO_TABLA + ESPACIO_TABLA)).floor() as usize).max(1);
        let mas_larga = h.tablas.iter().map(|t| t.largo).fold(0.0, f64::max);
        if mas_larga <= 0.0 {
            continue;
        }
        let escala = (HOJA[0] - 2.0 * MARGEN) / mas_larga;
        for tramo in h.tablas.chunks(por_hoja) {
            let mut l = Lamina {
                ancho: HOJA[0],
                alto: HOJA[1],
                ..Lamina::default()
            };
            l.texto(
                DVec2::new(MARGEN, arriba),
                ALTO_TITULO,
                &h.titulo,
                Alineacion::ArribaIzquierda,
            );
            l.texto(
                DVec2::new(MARGEN, arriba - ALTO_TITULO - 3.0),
                ALTO_SUBTITULO,
                &h.subtitulo,
                Alineacion::ArribaIzquierda,
            );
            let mut y = techo;
            for t in tramo {
                l.texto(
                    DVec2::new(MARGEN, y - 1.0),
                    ALTO_SUBTITULO,
                    &t.rotulo,
                    Alineacion::ArribaIzquierda,
                );
                let base = y - ESPACIO_TABLA - ALTO_TABLA + 3.0;
                let a_papel = |x: f64, alto: f64| DVec2::new(MARGEN + x * escala, base + alto);
                l.rectangulo(
                    a_papel(0.0, 0.0),
                    a_papel(t.largo, ALTO_TABLA),
                    TipoLinea::Marco,
                );
                for p in &t.piezas {
                    let (min, max) = (a_papel(p.x, 0.0), a_papel(p.x + p.largo, ALTO_TABLA));
                    l.rectangulo(min, max, TipoLinea::Visible);
                    rotulo(&mut l, medidor, min, max, &p.nombre, &p.medidas);
                }
                y -= ALTO_TABLA + ESPACIO_TABLA;
            }
            laminas.push(l);
        }
    }
    laminas
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una placa de 2750 × 1830 con una pieza de 1375 × 915 en la esquina. Lugar útil:
    /// 277 mm de ancho y 173 de alto (210 − 10 de margen − 5 − 3 − 9 de títulos − 10). Manda
    /// el alto: 173 / 1830 = 0,0945 mm de papel por mm (277 / 2750 = 0,1007 es mayor), así
    /// que la placa mide 2750 · 173 / 1830 = 259,97 mm, y la pieza, la mitad,
    /// con sus dos renglones.
    #[test]
    fn una_placa_a_escala() {
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let hoja = HojaCorte {
            titulo: "Melamina 18 mm".into(),
            subtitulo: "Placa 1 de 1".into(),
            placa: [2750.0, 1830.0],
            piezas: vec![RectanguloCorte {
                x: 0.0,
                y: 0.0,
                largo: 1375.0,
                ancho: 915.0,
                nombre: "Lateral".into(),
                medidas: "1375 × 915".into(),
            }],
        };
        let l = &laminas(&[hoja], &medidor)[0];
        // 4 trazos de la placa y 4 de la pieza.
        assert_eq!(l.trazos.len(), 8);
        let placa = &l.trazos[0..4];
        let ancho_placa = placa[0].b.x - placa[0].a.x;
        assert!(
            (ancho_placa - 2750.0 * 173.0 / 1830.0).abs() < 1e-9,
            "{ancho_placa}"
        );
        let pieza = &l.trazos[4];
        assert!(((pieza.b.x - pieza.a.x) - ancho_placa / 2.0).abs() < 1e-9);
        let textos: Vec<&str> = l.textos.iter().map(|t| t.texto.as_str()).collect();
        assert_eq!(
            textos,
            ["Melamina 18 mm", "Placa 1 de 1", "Lateral", "1375 × 915"]
        );
    }
}

#[cfg(test)]
mod tests_tablas {
    use super::*;

    /// Diez tablas de una sección: con 173 mm útiles y 23 mm por tabla (14 + 9) entran 7
    /// por hoja, así que van dos hojas (7 y 3). La más larga (3050) ocupa los 277 mm de
    /// ancho útil; una de 1525, la mitad.
    #[test]
    fn diez_tablas_en_dos_hojas() {
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let tablas: Vec<TablaDibujo> = (0..10)
            .map(|i| TablaDibujo {
                rotulo: format!("Tabla {}", i + 1),
                largo: if i == 0 { 3050.0 } else { 1525.0 },
                piezas: Vec::new(),
            })
            .collect();
        let hoja = HojaTablas {
            titulo: "Pino".into(),
            subtitulo: "1\" × 6\"".into(),
            tablas,
        };
        let l = laminas_tablas(&[hoja], &medidor);
        assert_eq!(l.len(), 2);
        // 4 trazos por tabla.
        assert_eq!(l[0].trazos.len(), 7 * 4);
        assert_eq!(l[1].trazos.len(), 3 * 4);
        let largo = |k: usize| l[0].trazos[k].b.x - l[0].trazos[k].a.x;
        assert!((largo(0) - 277.0).abs() < 1e-9);
        assert!((largo(4) - 138.5).abs() < 1e-9);
    }
}
