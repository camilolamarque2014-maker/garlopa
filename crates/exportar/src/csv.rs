//! Un [`Informe`] como CSV para planillas en castellano: separador `;` (la coma es el
//! decimal), UTF-8 con BOM para que Excel reconozca los acentos, y fin de línea CRLF.
//! Cada sección va con su título, separada por una línea vacía.

use crate::informe::Informe;

const SEPARADOR: char = ';';

/// Un campo entre comillas si hace falta (tiene separador, comillas o saltos de línea).
fn campo(texto: &str) -> String {
    if texto.contains([SEPARADOR, '"', '\n', '\r']) {
        format!("\"{}\"", texto.replace('"', "\"\""))
    } else {
        texto.to_owned()
    }
}

fn linea<'a>(salida: &mut String, campos: impl IntoIterator<Item = &'a str>) {
    let campos: Vec<String> = campos.into_iter().map(campo).collect();
    salida.push_str(&campos.join(&SEPARADOR.to_string()));
    salida.push_str("\r\n");
}

pub fn informe_a_csv(informe: &Informe) -> Vec<u8> {
    let mut s = String::from('\u{feff}');
    linea(&mut s, [informe.titulo.as_str()]);
    for l in &informe.encabezado {
        linea(&mut s, [l.as_str()]);
    }
    for seccion in &informe.secciones {
        s.push_str("\r\n");
        linea(&mut s, [seccion.titulo.as_str()]);
        linea(&mut s, seccion.columnas.iter().map(|c| c.titulo.as_str()));
        for fila in &seccion.filas {
            linea(&mut s, fila.iter().map(String::as_str));
        }
        for nota in &seccion.notas {
            linea(&mut s, [nota.as_str()]);
        }
    }
    s.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::informe::{Alineacion, Columna, Seccion};

    #[test]
    fn csv_con_bom_punto_y_coma_y_comillas() {
        let informe = Informe {
            titulo: "Despiece".into(),
            encabezado: vec!["Proyecto: Mesa".into()],
            secciones: vec![Seccion {
                titulo: "Piezas".into(),
                columnas: vec![
                    Columna::new("Nombre", 1.0, Alineacion::Izquierda),
                    Columna::new("Largo", 1.0, Alineacion::Derecha),
                ],
                filas: vec![
                    vec!["Pata; trasera".into(), "720,5".into()],
                    vec!["Tapa \"grande\"".into(), "1200".into()],
                ],
                notas: vec![],
            }],
            pie: String::new(),
        };
        let texto = String::from_utf8(informe_a_csv(&informe)).unwrap_or_default();
        assert!(texto.starts_with('\u{feff}'));
        let lineas: Vec<&str> = texto.trim_start_matches('\u{feff}').split("\r\n").collect();
        assert_eq!(lineas[0], "Despiece");
        assert_eq!(lineas[1], "Proyecto: Mesa");
        assert_eq!(lineas[2], "");
        assert_eq!(lineas[3], "Piezas");
        assert_eq!(lineas[4], "Nombre;Largo");
        assert_eq!(lineas[5], "\"Pata; trasera\";720,5");
        assert_eq!(lineas[6], "\"Tapa \"\"grande\"\"\";1200");
    }
}
