//! Datos para la simulación (`data/simulacion.json`): fluencia, presets de carga y los
//! valores de los ensayos de vuelco.
//!
//! Cada número tiene su fuente (ver `docs/FUENTES_SIMULACION.md`). Si un dato falta
//! (`null`), la simulación no lo inventa: no lo usa y la interfaz dice qué falta.

use serde::Deserialize;

use crate::herrajes::ErrorDatos;
use crate::material::{Dato, Material};

const SIMULACION_JSON: &str = include_str!("../../../data/simulacion.json");
const VERSION_ESQUEMA: u32 = 1;

/// Factor de fluencia (creep): cuánto crece la flecha bajo una carga que queda puesta.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Fluencia {
    pub madera_maciza: Dato,
    pub aglomerado: Dato,
    pub mdf: Dato,
    pub multilaminado: Dato,
    pub osb: Dato,
}

impl Fluencia {
    /// El dato que le toca a un material, según sea madera maciza o el tipo de tablero.
    pub fn de(&self, m: &Material) -> &Dato {
        match m {
            Material::Madera(_) => &self.madera_maciza,
            Material::Tablero(t) => match t.tipo.as_str() {
                "mdf" | "enchapado" | "hardboard" => &self.mdf,
                "fenolico" | "multilaminado" => &self.multilaminado,
                "osb" => &self.osb,
                // La melamina es un aglomerado con laminado.
                _ => &self.aglomerado,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPreset {
    /// kg por metro de largo de la pieza.
    DistribuidaPorMetro,
    /// kg por metro cuadrado de la cara de arriba.
    DistribuidaPorM2,
    /// kg en un punto.
    Puntual,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PresetCarga {
    pub id: String,
    pub nombre: String,
    pub tipo: TipoPreset,
    pub valor: Dato,
    #[serde(default)]
    pub sostenida: bool,
}

impl PresetCarga {
    /// Los kg que pone sobre una pieza de `largo` × `ancho` mm. `None` si falta el dato.
    pub fn kg_para(&self, largo: f64, ancho: f64) -> Option<f64> {
        let v = self.valor.valor_o_centro()?;
        Some(match self.tipo {
            TipoPreset::DistribuidaPorMetro => v * largo / 1000.0,
            TipoPreset::DistribuidaPorM2 => v * largo * ancho / 1e6,
            TipoPreset::Puntual => v,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct DatosVuelco {
    pub carga_cajon_kg: Dato,
    pub como_se_abren_los_cajones: String,
    pub fuerza_horizontal_n: Dato,
    pub altura_fuerza: String,
    pub altura_minima_mueble_mm: Dato,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct DatosSimulacion {
    #[serde(default)]
    pub fluencia: Fluencia,
    /// Grado de empotramiento de un estante encolado en una ranura (0 a 1).
    #[serde(default)]
    pub empotramiento_ranura: Dato,
    #[serde(default)]
    pub presets_carga: Vec<PresetCarga>,
    #[serde(default)]
    pub vuelco: DatosVuelco,
    /// Capacidades medidas o declaradas de las uniones (cada una con su condición).
    #[serde(default)]
    pub capacidades_uniones: Vec<CapacidadUnion>,
}

/// Qué esfuerzo aguanta una capacidad de [`CapacidadUnion`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Esfuerzo {
    #[default]
    Extraccion,
    Corte,
    Momento,
}

/// Si una capacidad es de un elemento (un tarugo, un soporte) o de la unión entera.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Por {
    #[default]
    Elemento,
    Union,
}

/// Lo que aguanta un tipo de unión en una condición de ensayo (`capacidades_uniones`).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct CapacidadUnion {
    /// El id del ensamble (`data/ensambles.json`).
    pub id: String,
    pub esfuerzo: Esfuerzo,
    pub por: Por,
    /// N o N·mm.
    pub unidad: String,
    pub condicion: String,
    pub valor_n: Dato,
}

impl DatosSimulacion {
    /// La primera capacidad con valor de `id` para `esfuerzo`, por elemento o por unión.
    pub fn capacidad(&self, id: &str, esfuerzo: Esfuerzo, por: Por) -> Option<&CapacidadUnion> {
        self.capacidades_uniones.iter().find(|c| {
            c.id == id
                && c.esfuerzo == esfuerzo
                && c.por == por
                && c.valor_n.valor_o_centro().is_some()
        })
    }
}

#[derive(Deserialize)]
struct ArchivoSimulacion {
    version_esquema: u32,
    #[serde(flatten)]
    datos: DatosSimulacion,
}

impl DatosSimulacion {
    pub fn incluidos() -> Result<Self, ErrorDatos> {
        Self::desde_json(SIMULACION_JSON)
    }

    pub fn desde_json(texto: &str) -> Result<Self, ErrorDatos> {
        let archivo: ArchivoSimulacion =
            serde_json::from_str(texto).map_err(|e| ErrorDatos::Formato {
                archivo: "simulacion.json",
                detalle: e.to_string(),
            })?;
        if archivo.version_esquema != VERSION_ESQUEMA {
            return Err(ErrorDatos::Version {
                archivo: "simulacion.json",
                version: archivo.version_esquema,
            });
        }
        Ok(archivo.datos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_datos_incluidos_se_leen_y_tienen_fuente() {
        let d = DatosSimulacion::incluidos().unwrap_or_else(|e| panic!("{e}"));
        let f = &d.fluencia;
        let datos = [
            &f.madera_maciza,
            &f.aglomerado,
            &f.mdf,
            &f.multilaminado,
            &f.osb,
            &d.empotramiento_ranura,
            &d.vuelco.carga_cajon_kg,
            &d.vuelco.fuerza_horizontal_n,
            &d.vuelco.altura_minima_mueble_mm,
        ];
        assert!(datos.iter().all(|d| d.tiene_fuente_si_tiene_valor()));
        assert!(
            d.presets_carga
                .iter()
                .all(|p| p.valor.tiene_fuente_si_tiene_valor())
        );
        assert!(
            d.capacidades_uniones
                .iter()
                .all(|c| c.valor_n.tiene_fuente_si_tiene_valor())
        );
        // El soporte de estante de Häfele: 80 kg para 4, 196,2 N cada uno.
        let soporte = d.capacidad("soporte_estante", Esfuerzo::Corte, Por::Elemento);
        assert_eq!(soporte.and_then(|c| c.valor_n.valor), Some(196.2));
    }

    #[test]
    fn kg_de_un_preset() {
        // 25 kg/m sobre un estante de 800 mm: 20 kg. 100 kg/m² sobre 800 × 300: 24 kg.
        let por_metro = PresetCarga {
            id: "a".into(),
            nombre: "A".into(),
            tipo: TipoPreset::DistribuidaPorMetro,
            valor: Dato {
                valor: Some(25.0),
                ..Dato::default()
            },
            sostenida: true,
        };
        assert_eq!(por_metro.kg_para(800.0, 300.0), Some(20.0));
        let por_m2 = PresetCarga {
            tipo: TipoPreset::DistribuidaPorM2,
            valor: Dato {
                valor: Some(100.0),
                ..Dato::default()
            },
            ..por_metro
        };
        assert!(
            por_m2
                .kg_para(800.0, 300.0)
                .is_some_and(|k| (k - 24.0).abs() < 1e-9)
        );
    }
}
