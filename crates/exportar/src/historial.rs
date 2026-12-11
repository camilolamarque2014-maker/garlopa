//! Historial de versiones del proyecto (ESPECIFICACION 9): copias completas del modelo
//! que viajan dentro del `.garlopa`, en `historial/`. Las que el usuario guarda con un
//! comentario quedan siempre; las automáticas (una cada vez que se guarda, si hubo
//! cambios) se conservan solo las últimas.

use nucleo::Proyecto;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::archivo::{ErrorArchivo, VERSION_FORMATO, migrar};

/// Cuántas versiones automáticas se conservan (las con comentario no cuentan).
pub const MAX_AUTOMATICAS: usize = 10;

pub(crate) const CARPETA: &str = "historial/";
pub(crate) const INDICE: &str = "historial/indice.json";

/// Una versión guardada.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Version {
    /// Número de la versión: crece y no se repite.
    pub numero: u32,
    /// Fecha y hora UTC en ISO 8601.
    pub fecha: String,
    #[serde(default)]
    pub comentario: String,
    #[serde(default)]
    pub automatica: bool,
    /// Formato del modelo guardado (para migrarlo al restaurar).
    pub version_formato: u32,
    /// Cuántas piezas tenía (para mostrarlo sin leer el modelo).
    #[serde(default)]
    pub piezas: usize,
    /// El modelo en JSON (con los materiales propios). Va en su propio archivo del ZIP.
    #[serde(skip)]
    pub datos: Vec<u8>,
}

impl Version {
    pub(crate) fn nombre_archivo(&self) -> String {
        format!("{CARPETA}{:04}.json", self.numero)
    }
}

/// Las versiones de un proyecto, de la más vieja a la más nueva.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Versiones {
    pub lista: Vec<Version>,
}

impl Versiones {
    /// Guarda una versión del proyecto. Una automática igual a la última versión no se
    /// guarda (devuelve `false`): guardar sin cambios no llena el historial. Después se
    /// borran las automáticas más viejas que pasen de [`MAX_AUTOMATICAS`].
    pub fn agregar(
        &mut self,
        proyecto: &Proyecto,
        comentario: &str,
        automatica: bool,
        fecha: String,
    ) -> Result<bool, ErrorArchivo> {
        let datos = serde_json::to_vec(proyecto).map_err(|e| ErrorArchivo::Dañado {
            archivo: CARPETA.into(),
            detalle: e.to_string(),
        })?;
        if automatica && self.lista.last().is_some_and(|v| v.datos == datos) {
            return Ok(false);
        }
        let numero = self.lista.iter().map(|v| v.numero).max().unwrap_or(0) + 1;
        self.lista.push(Version {
            numero,
            fecha,
            comentario: comentario.to_owned(),
            automatica,
            version_formato: VERSION_FORMATO,
            piezas: proyecto.piezas.len(),
            datos,
        });
        let automaticas = self.lista.iter().filter(|v| v.automatica).count();
        let mut sobran = automaticas.saturating_sub(MAX_AUTOMATICAS);
        self.lista.retain(|v| {
            if v.automatica && sobran > 0 {
                sobran -= 1;
                false
            } else {
                true
            }
        });
        Ok(true)
    }

    /// Si alguna versión guardada es igual a `proyecto`.
    pub fn contiene(&self, proyecto: &Proyecto) -> bool {
        serde_json::to_vec(proyecto).is_ok_and(|d| self.lista.iter().any(|v| v.datos == d))
    }

    /// El modelo de la versión `numero`, migrado al formato de esta app.
    pub fn proyecto(&self, numero: u32) -> Result<Proyecto, ErrorArchivo> {
        let v = self
            .lista
            .iter()
            .find(|v| v.numero == numero)
            .ok_or_else(|| ErrorArchivo::Falta(format!("{CARPETA}{numero:04}.json")))?;
        let nombre = v.nombre_archivo();
        if v.version_formato > VERSION_FORMATO {
            return Err(ErrorArchivo::MasNuevo(v.version_formato));
        }
        let mut valor: Value =
            serde_json::from_slice(&v.datos).map_err(|e| ErrorArchivo::Dañado {
                archivo: nombre.clone(),
                detalle: e.to_string(),
            })?;
        migrar(v.version_formato, &mut valor)?;
        serde_json::from_value(valor).map_err(|e| ErrorArchivo::Dañado {
            archivo: nombre,
            detalle: e.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con_nombre(n: &str) -> Proyecto {
        let mut p = Proyecto::nuevo();
        p.nombre = n.into();
        p
    }

    /// Una automática igual a la anterior no se guarda; una con comentario, sí.
    #[test]
    fn sin_cambios_no_hay_version_automatica() {
        let mut h = Versiones::default();
        let p = con_nombre("A");
        assert!(h.agregar(&p, "", true, "f1".into()).unwrap_or(false));
        assert!(!h.agregar(&p, "", true, "f2".into()).unwrap_or(true));
        assert!(
            h.agregar(&p, "Entrega 1", false, "f3".into())
                .unwrap_or(false)
        );
        assert_eq!(h.lista.len(), 2);
        assert_eq!(h.lista[1].numero, 2);
    }

    /// Trece versiones: la 5 con comentario y las otras doce automáticas. De las automáticas
    /// quedan las diez más nuevas (se borran la 1 y la 2), y la 5 queda siempre: de la 3 a
    /// la 13, once en total.
    #[test]
    fn se_conservan_las_ultimas_automaticas() {
        let mut h = Versiones::default();
        for i in 1..=13 {
            let comentario = if i == 5 { "A mano" } else { "" };
            h.agregar(
                &con_nombre(&i.to_string()),
                comentario,
                i != 5,
                format!("f{i}"),
            )
            .unwrap_or_else(|e| panic!("{e}"));
        }
        assert_eq!(h.lista.len(), 11);
        assert!(h.lista.iter().any(|v| v.numero == 5 && !v.automatica));
        let numeros: Vec<u32> = h.lista.iter().map(|v| v.numero).collect();
        assert_eq!(numeros, [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
    }

    #[test]
    fn restaurar_devuelve_el_modelo() {
        let mut h = Versiones::default();
        h.agregar(&con_nombre("Mesa"), "Primera", false, "f".into())
            .unwrap_or_else(|e| panic!("{e}"));
        let p = h.proyecto(1).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.nombre, "Mesa");
        assert!(h.proyecto(7).is_err());
    }
}
