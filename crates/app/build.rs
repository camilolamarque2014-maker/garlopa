//! Al compilar en Windows, le pone al `.exe` su ícono (el que muestra el Explorador y el
//! de los archivos `.garlopa`) y sus datos (nombre y versión).

fn main() {
    #[cfg(windows)]
    {
        let mut recurso = winresource::WindowsResource::new();
        recurso
            .set_icon("../../empaquetado/icono/garlopa.ico")
            .set("ProductName", "Garlopa")
            .set(
                "FileDescription",
                "Garlopa: diseño de muebles de carpintería",
            );
        if let Err(e) = recurso.compile() {
            // Sin el ícono la app anda igual: avisar y seguir.
            println!("cargo:warning=No se pudo poner el ícono del .exe: {e}");
        }
    }
    println!("cargo:rerun-if-changed=../../empaquetado/icono/garlopa.ico");
}
