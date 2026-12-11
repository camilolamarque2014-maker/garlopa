//! La biblioteca en el disco: una carpeta de la app con un `.garlopa` por elemento
//! (ESPECIFICACION 3.4, FASES 7.2). Se puede abrir como un proyecto más y copiar a otra PC.

use std::fs;
use std::path::{Path, PathBuf};

use exportar::archivo::{self, EXTENSION, Manifiesto};

use crate::cadenas as t;
use crate::documento::Documento;

/// La carpeta de la biblioteca (la crea si falta). `None` si el sistema no da una carpeta
/// de datos para la app.
pub fn carpeta() -> Option<PathBuf> {
    let dir = eframe::storage_dir("garlopa")?.join("biblioteca");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// Los elementos guardados, por nombre.
pub fn elementos() -> Vec<PathBuf> {
    let Some(dir) = carpeta() else {
        return Vec::new();
    };
    let mut lista: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
        })
        .collect();
    lista.sort_by_key(|p| nombre(p).to_lowercase());
    lista
}

/// El nombre de un elemento (el del archivo, sin la extensión).
pub fn nombre(ruta: &Path) -> String {
    ruta.file_stem()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// Pide dónde guardar lo elegido (arranca en la carpeta de la biblioteca) y lo guarda.
pub fn guardar_seleccion(frame: &eframe::Frame, doc: &mut Documento) {
    if doc.seleccion().is_empty() {
        doc.avisar_error(t::ERROR_BIBLIOTECA_SIN_SELECCION.to_owned());
        return;
    }
    let mut dialogo = rfd::FileDialog::new()
        .set_title(t::BIBLIOTECA_TITULO_GUARDAR)
        .add_filter(t::ARCHIVO_FILTRO, &[EXTENSION])
        .set_file_name(format!("{}.{EXTENSION}", doc.nombre_para_biblioteca()))
        .set_can_create_directories(true)
        .set_parent(frame);
    if let Some(dir) = carpeta() {
        dialogo = dialogo.set_directory(dir);
    }
    let Some(mut ruta) = dialogo.save_file() else {
        return;
    };
    if !ruta
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
    {
        ruta.set_extension(EXTENSION);
    }
    let Some(item) = doc.elemento_de_biblioteca(&nombre(&ruta)) else {
        return;
    };
    let manifiesto = Manifiesto::nuevo(env!("CARGO_PKG_VERSION"));
    match archivo::guardar(&ruta, &item, &manifiesto, None) {
        Ok(()) => doc.avisar(t::mensaje_biblioteca_guardado(&item.nombre)),
        Err(e) => doc.avisar_error(format!("{} «{}»: {e}.", t::ERROR_GUARDAR, ruta.display())),
    }
}

/// Mete en el proyecto el elemento guardado en `ruta`.
pub fn insertar(ruta: &Path, doc: &mut Documento) {
    match archivo::abrir(ruta) {
        Ok(abierto) => {
            let mut item = abierto.proyecto;
            if item.nombre.is_empty() {
                item.nombre = nombre(ruta);
            }
            doc.insertar_de_biblioteca(&item);
        }
        Err(e) => doc.avisar_error(format!("{} «{}»: {e}.", t::ERROR_ABRIR, ruta.display())),
    }
}

/// Pide un `.garlopa` cualquiera y lo mete en el proyecto.
pub fn insertar_otro(frame: &eframe::Frame, doc: &mut Documento) {
    let mut dialogo = rfd::FileDialog::new()
        .set_title(t::BIBLIOTECA_TITULO_INSERTAR)
        .add_filter(t::ARCHIVO_FILTRO, &[EXTENSION])
        .set_parent(frame);
    if let Some(dir) = carpeta() {
        dialogo = dialogo.set_directory(dir);
    }
    if let Some(ruta) = dialogo.pick_file() {
        insertar(&ruta, doc);
    }
}
