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

/// Guarda lo elegido directo en la carpeta de la biblioteca, sin preguntar dónde: así no
/// se confunde con guardar el proyecto, y todo lo guardado aparece en «Insertar de la
/// biblioteca». El nombre es el del grupo (o «Mueble»); si ya hay uno igual, se le suma
/// un número. Avisa bien visible que se guardó.
pub fn guardar_seleccion(doc: &mut Documento) {
    if doc.seleccion().is_empty() {
        doc.avisar_error(t::ERROR_BIBLIOTECA_SIN_SELECCION.to_owned());
        return;
    }
    let Some(dir) = carpeta() else {
        doc.avisar_error(t::ERROR_BIBLIOTECA_CARPETA.to_owned());
        return;
    };
    let base = nombre_de_archivo(&doc.nombre_para_biblioteca());
    let nombre = nombre_libre(&base, |n| dir.join(format!("{n}.{EXTENSION}")).exists());
    let ruta = dir.join(format!("{nombre}.{EXTENSION}"));
    let Some(item) = doc.elemento_de_biblioteca(&nombre) else {
        return;
    };
    let manifiesto = Manifiesto::nuevo(env!("CARGO_PKG_VERSION"));
    match archivo::guardar(&ruta, &item, &manifiesto, None, &Default::default()) {
        Ok(()) => doc.avisar_exito(t::mensaje_biblioteca_guardado(&item.nombre)),
        Err(e) => doc.avisar_error(format!("{} «{}»: {e}.", t::ERROR_GUARDAR, ruta.display())),
    }
}

/// Un nombre que sirve como nombre de archivo en Windows y en Linux: sin los caracteres
/// que no se permiten, sin espacios ni puntos en las puntas y sin pasarse de largo.
fn nombre_de_archivo(nombre: &str) -> String {
    let limpio: String = nombre
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .take(80)
        .collect();
    let limpio = limpio.trim().trim_matches('.').trim();
    if limpio.is_empty() {
        t::BIBLIOTECA_NOMBRE_GENERICO.to_owned()
    } else {
        limpio.to_owned()
    }
}

/// `base`, o `base (2)`, `base (3)`… el primero que no esté usado.
fn nombre_libre(base: &str, usado: impl Fn(&str) -> bool) -> String {
    if !usado(base) {
        return base.to_owned();
    }
    (2..)
        .map(|n| format!("{base} ({n})"))
        .find(|n| !usado(n))
        .unwrap_or_else(|| base.to_owned())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_de_archivo_validos() {
        assert_eq!(nombre_de_archivo("Bajo mesada"), "Bajo mesada");
        assert_eq!(
            nombre_de_archivo("Mesa 1/2: \"chica\""),
            "Mesa 1-2- -chica-"
        );
        assert_eq!(nombre_de_archivo("  ..  "), t::BIBLIOTECA_NOMBRE_GENERICO);
    }

    /// Si «Mueble» y «Mueble (2)» ya están, el nuevo es «Mueble (3)».
    #[test]
    fn no_pisa_lo_guardado() {
        let usados = ["Mueble", "Mueble (2)"];
        assert_eq!(
            nombre_libre("Mueble", |n| usados.contains(&n)),
            "Mueble (3)"
        );
        assert_eq!(nombre_libre("Silla", |n| usados.contains(&n)), "Silla");
    }
}
