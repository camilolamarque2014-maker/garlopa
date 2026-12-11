//! La entrega (ESPECIFICACION 8, «paquete enriquecido»): un ZIP común con una carpeta
//! con los documentos para entregar (despiece, planos, cortes, armado, simulación) y el
//! proyecto `.garlopa` al lado, para quien quiera abrirlo en la app. Se abre con
//! cualquier descompresor, sin Garlopa.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::archivo::ErrorArchivo;

/// Un archivo de la entrega.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjunto {
    /// Nombre del archivo, sin carpeta (`despiece.pdf`).
    pub nombre: String,
    pub datos: Vec<u8>,
}

/// Arma el ZIP: todos los `adjuntos` dentro de la carpeta `carpeta`. Una barra en un
/// nombre se cambia por `_`, así nada queda fuera de la carpeta.
pub fn zip(carpeta: &str, adjuntos: &[Adjunto]) -> Result<Vec<u8>, ErrorArchivo> {
    let sin_barras = |s: &str| s.replace(['/', '\\'], "_");
    let carpeta = sin_barras(carpeta);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opciones = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for a in adjuntos {
        zip.start_file(format!("{carpeta}/{}", sin_barras(&a.nombre)), opciones)?;
        zip.write_all(&a.datos)?;
    }
    Ok(zip.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// Los adjuntos quedan en la carpeta, con su contenido; un nombre con barra no se
    /// escapa de ella.
    #[test]
    fn todo_queda_en_la_carpeta() {
        let adjuntos = [
            Adjunto {
                nombre: "despiece.csv".into(),
                datos: b"Pieza;Largo".to_vec(),
            },
            Adjunto {
                nombre: "../planos.pdf".into(),
                datos: b"%PDF".to_vec(),
            },
        ];
        let bytes = zip("Mesa - entrega", &adjuntos).unwrap_or_else(|e| panic!("{e}"));
        let mut z = zip::ZipArchive::new(Cursor::new(&bytes[..])).unwrap_or_else(|e| panic!("{e}"));
        let nombres: Vec<String> = z
            .file_names()
            .filter_map(Result::ok)
            .map(|n| n.into_owned())
            .collect();
        assert_eq!(nombres.len(), 2);
        assert!(nombres.iter().all(|n| n.starts_with("Mesa - entrega/")));
        assert!(nombres.contains(&"Mesa - entrega/.._planos.pdf".to_owned()));
        let mut csv = String::new();
        z.by_name("Mesa - entrega/despiece.csv")
            .unwrap_or_else(|e| panic!("{e}"))
            .read_to_string(&mut csv)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(csv, "Pieza;Largo");
    }
}
