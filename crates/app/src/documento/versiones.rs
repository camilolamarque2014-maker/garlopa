//! Historial de versiones del documento (ESPECIFICACION 9): guardar una versión con un
//! comentario y restaurar una vieja. Restaurar reemplaza el modelo entero, como abrir un
//! archivo (no se deshace con Ctrl+Z); por eso, antes, lo de ahora queda como versión.

use std::time::SystemTime;

use exportar::archivo::fecha_iso;

use super::Documento;
use crate::cadenas as t;

impl Documento {
    /// Agrega una versión con comentario (el archivo se guarda aparte).
    pub fn guardar_version(&mut self, comentario: &str) -> Result<(), String> {
        let comentario = comentario.trim();
        let comentario = if comentario.is_empty() {
            t::VERSION_SIN_COMENTARIO
        } else {
            comentario
        };
        self.versiones
            .agregar(
                &self.proyecto,
                comentario,
                false,
                fecha_iso(SystemTime::now()),
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Vuelve a la versión `numero`. Si lo de ahora no está guardado como versión, lo
    /// guarda antes («Antes de restaurar la versión N»), así no se pierde nada.
    pub fn restaurar_version(&mut self, numero: u32) -> Result<(), String> {
        let mut viejo = self.versiones.proyecto(numero).map_err(|e| e.to_string())?;
        // Las referencias importadas no son parte del diseño (y su malla no va en las
        // versiones): quedan las de ahora.
        viejo.referencias = self.proyecto.referencias.clone();
        let mut versiones = std::mem::take(&mut self.versiones);
        if !versiones.contiene(&self.proyecto) {
            let r = versiones.agregar(
                &self.proyecto,
                &t::version_antes_de_restaurar(numero),
                false,
                fecha_iso(SystemTime::now()),
            );
            if let Err(e) = r {
                self.versiones = versiones;
                return Err(e.to_string());
            }
        }
        let ruta = self.ruta.clone();
        let manifiesto = self.manifiesto.clone();
        self.reemplazar(viejo, ruta, manifiesto, true);
        self.versiones = versiones;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::{Catalogo, Comando};

    fn pieza(doc: &mut Documento) {
        let id = doc.proyecto.reservar_id();
        let p = nucleo::Pieza::desde_caja(
            id,
            glam::DVec3::ZERO,
            [glam::DVec3::X, glam::DVec3::Y, glam::DVec3::Z],
            [400.0, 300.0, 18.0],
            nucleo::IdMaterial::from("melamina"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.ejecutar(Comando::CrearPiezas(vec![p]), "crear"));
    }

    /// Versión 1 con una pieza; se agrega otra y se restaura la 1: vuelve a haber una
    /// pieza, y las dos piezas quedan en la versión 2 («Antes de restaurar…»). Restaurar
    /// otra vez la 1 no agrega una versión nueva (lo de ahora ya es la 1).
    #[test]
    fn restaurar_guarda_lo_de_ahora() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        pieza(&mut doc);
        doc.guardar_version("  ").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(doc.versiones.lista[0].comentario, t::VERSION_SIN_COMENTARIO);
        pieza(&mut doc);
        doc.restaurar_version(1).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(doc.proyecto.piezas.len(), 1);
        assert!(doc.hay_cambios());
        assert_eq!(doc.versiones.lista.len(), 2);
        assert_eq!(doc.versiones.lista[1].piezas, 2);
        doc.restaurar_version(1).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(doc.versiones.lista.len(), 2);
        doc.restaurar_version(2).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(doc.proyecto.piezas.len(), 2);
        assert!(doc.restaurar_version(9).is_err());
    }
}

#[cfg(test)]
mod tests_referencias {
    use super::*;
    use nucleo::referencia::{MallaReferencia, Referencia};
    use nucleo::{Catalogo, Comando};

    /// Una referencia agregada después de una versión sigue ahí al restaurarla: no es parte
    /// del diseño (y su malla no viaja en las versiones).
    #[test]
    fn restaurar_deja_las_referencias() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.guardar_version("vacío")
            .unwrap_or_else(|e| panic!("{e}"));
        let t = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let r = Referencia {
            nombre: "silla.obj".into(),
            origen: glam::DVec3::ZERO,
            visible: true,
            malla: std::sync::Arc::new(
                MallaReferencia::nueva(&[t], 1000.0, false).unwrap_or_else(|| panic!("malla")),
            ),
        };
        assert!(doc.ejecutar(Comando::CambiarReferencias(vec![r.clone()]), "importar"));
        doc.restaurar_version(1).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(doc.proyecto.referencias, vec![r]);
    }
}
