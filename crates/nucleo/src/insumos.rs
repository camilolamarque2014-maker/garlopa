//! Insumos para el despiece y la lista de compras (`data/insumos.json`): consumo de cola,
//! tapacantos, sobremedidas de la madera maciza y espesor de la hoja de sierra.
//!
//! Cada número tiene su fuente (ver `docs/FUENTES_INSUMOS.md`). Si un dato falta (`null`),
//! el despiece no lo inventa: usa 0 y la interfaz dice qué falta, salvo que el usuario
//! ponga su propio valor en las opciones del despiece.

use serde::{Deserialize, Serialize};

use crate::herrajes::ErrorDatos;
use crate::material::{Dato, TipoFuente};
use crate::pieza::Tapacanto;

const INSUMOS_JSON: &str = include_str!("../../../data/insumos.json");
const VERSION_ESQUEMA: u32 = 1;

/// Una lista de números con una sola fuente (por ejemplo, los anchos comerciales).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListaDatos {
    pub valores: Vec<f64>,
    pub fuente: Option<String>,
    pub tipo_fuente: Option<TipoFuente>,
    pub nota: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Cola {
    pub id: String,
    pub nombre: String,
    /// Gramos por metro cuadrado de una cara.
    #[serde(default)]
    pub consumo_g_m2: Dato,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct DatosTapacanto {
    pub id: String,
    pub nombre: String,
    #[serde(default)]
    pub espesor_mm: Dato,
    #[serde(default)]
    pub anchos_mm: ListaDatos,
    /// Largo de más que se corta en cada canto para refilar.
    #[serde(default)]
    pub sobrante_por_canto_mm: Dato,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct SobremedidasMacizo {
    #[serde(default)]
    pub largo_mm: Dato,
    #[serde(default)]
    pub ancho_mm: Dato,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct HojaDeSierra {
    #[serde(default)]
    pub placa: Dato,
    #[serde(default)]
    pub macizo: Dato,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Insumos {
    #[serde(default)]
    pub colas: Vec<Cola>,
    #[serde(default)]
    pub tapacantos: Vec<DatosTapacanto>,
    #[serde(default)]
    pub sobremedidas_macizo: SobremedidasMacizo,
    #[serde(default)]
    pub hoja_de_sierra_mm: HojaDeSierra,
}

#[derive(Deserialize)]
struct ArchivoInsumos {
    version_esquema: u32,
    #[serde(flatten)]
    insumos: Insumos,
}

impl Insumos {
    pub fn incluidos() -> Result<Self, ErrorDatos> {
        Self::desde_json(INSUMOS_JSON)
    }

    pub fn desde_json(texto: &str) -> Result<Self, ErrorDatos> {
        let archivo: ArchivoInsumos =
            serde_json::from_str(texto).map_err(|e| ErrorDatos::Formato {
                archivo: "insumos.json",
                detalle: e.to_string(),
            })?;
        if archivo.version_esquema != VERSION_ESQUEMA {
            return Err(ErrorDatos::Version {
                archivo: "insumos.json",
                version: archivo.version_esquema,
            });
        }
        Ok(archivo.insumos)
    }

    /// Los datos de un tipo de tapacanto (`None` para «ninguno» o si no está en el archivo).
    pub fn tapacanto(&self, tipo: Tapacanto) -> Option<&DatosTapacanto> {
        let id = match tipo {
            Tapacanto::Ninguno => return None,
            Tapacanto::Pvc045 => "pvc_045",
            Tapacanto::Pvc2 => "pvc_2",
            Tapacanto::Chapa => "chapa",
        };
        self.tapacantos.iter().find(|t| t.id == id)
    }

    /// La cola vinílica, la que se usa para estimar el consumo.
    pub fn cola_vinilica(&self) -> Option<&Cola> {
        self.colas.iter().find(|c| c.id == "cola_vinilica")
    }

    /// Todos los datos con su nombre, para el test que exige fuente.
    #[cfg(test)]
    fn todos(&self) -> Vec<(String, &Dato)> {
        let mut v: Vec<(String, &Dato)> = Vec::new();
        for c in &self.colas {
            v.push((format!("{}.consumo_g_m2", c.id), &c.consumo_g_m2));
        }
        for t in &self.tapacantos {
            v.push((format!("{}.espesor_mm", t.id), &t.espesor_mm));
            v.push((
                format!("{}.sobrante_por_canto_mm", t.id),
                &t.sobrante_por_canto_mm,
            ));
        }
        v.push((
            "sobremedidas_macizo.largo_mm".into(),
            &self.sobremedidas_macizo.largo_mm,
        ));
        v.push((
            "sobremedidas_macizo.ancho_mm".into(),
            &self.sobremedidas_macizo.ancho_mm,
        ));
        v.push((
            "hoja_de_sierra_mm.placa".into(),
            &self.hoja_de_sierra_mm.placa,
        ));
        v.push((
            "hoja_de_sierra_mm.macizo".into(),
            &self.hoja_de_sierra_mm.macizo,
        ));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_archivo_incluido_se_lee() {
        let i = Insumos::incluidos().unwrap_or_else(|e| panic!("{e}"));
        assert!(i.cola_vinilica().is_some());
        for t in [Tapacanto::Pvc045, Tapacanto::Pvc2, Tapacanto::Chapa] {
            assert!(i.tapacanto(t).is_some(), "falta el tapacanto {t:?}");
        }
        assert!(i.tapacanto(Tapacanto::Ninguno).is_none());
    }

    #[test]
    fn todo_numero_tiene_fuente() {
        let i = Insumos::incluidos().unwrap_or_else(|e| panic!("{e}"));
        for (nombre, d) in i.todos() {
            assert!(d.tiene_fuente_si_tiene_valor(), "{nombre} no tiene fuente");
        }
        for t in &i.tapacantos {
            let a = &t.anchos_mm;
            assert!(
                a.valores.is_empty() || a.fuente.as_deref().is_some_and(|f| !f.trim().is_empty()),
                "{}.anchos_mm no tiene fuente",
                t.id
            );
        }
    }

    #[test]
    fn otra_version_del_esquema_se_rechaza() {
        let r = Insumos::desde_json(r#"{"version_esquema": 99}"#);
        assert!(matches!(r, Err(ErrorDatos::Version { version: 99, .. })));
    }
}
