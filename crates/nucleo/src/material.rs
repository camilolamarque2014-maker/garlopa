//! Materiales: el catálogo de maderas y tableros (`data/maderas.json`, `data/tableros.json`).
//!
//! El esquema de los JSON está en docs/DECISIONES.md. Cada dato numérico lleva su fuente;
//! si no hay un dato confiable queda en `null` y el material se marca con datos incompletos.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Identificador de un material del catálogo (por ejemplo `pino_elliottii_taeda` o `melamina`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdMaterial(pub String);

impl From<&str> for IdMaterial {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}

impl fmt::Display for IdMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoFuente {
    Primaria,
    Secundaria,
}

/// Un dato técnico con su fuente. `valor` puede faltar (no hay dato confiable).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dato {
    pub valor: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub fuente: Option<String>,
    pub tipo_fuente: Option<TipoFuente>,
    pub nota: Option<String>,
}

impl Dato {
    /// Un número sin fuente no vale: se exige en los tests del catálogo.
    pub fn tiene_fuente_si_tiene_valor(&self) -> bool {
        let con_numero = self.valor.is_some() || self.min.is_some() || self.max.is_some();
        !con_numero || self.fuente.as_deref().is_some_and(|f| !f.trim().is_empty())
    }

    /// El valor, o el centro del rango si solo hay rango.
    pub fn valor_o_centro(&self) -> Option<f64> {
        self.valor.or(match (self.min, self.max) {
            (Some(a), Some(b)) => Some((a + b) * 0.5),
            _ => None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Categoria {
    Dura,
    Semidura,
    Blanda,
    Tablero,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Madera {
    pub id: IdMaterial,
    pub nombre: String,
    #[serde(default)]
    pub nombres_cientificos: Vec<String>,
    pub categoria: Categoria,
    #[serde(default)]
    pub origen: Option<String>,
    #[serde(default)]
    pub densidad_kg_m3: Dato,
    #[serde(default)]
    pub janka_n: Dato,
    #[serde(default)]
    pub moe_mpa: Dato,
    #[serde(default)]
    pub mor_mpa: Dato,
    #[serde(default)]
    pub contraccion_tangencial_pct: Dato,
    #[serde(default)]
    pub contraccion_radial_pct: Dato,
    #[serde(default)]
    pub exterior: bool,
    #[serde(default)]
    pub trabajabilidad: Option<String>,
    #[serde(default)]
    pub encolado: Option<String>,
    pub color_base: String,
    #[serde(default)]
    pub color_veta: Option<String>,
    #[serde(default)]
    pub escala_veta_mm: Option<f64>,
    #[serde(default)]
    pub figura: Option<String>,
    #[serde(default)]
    pub usos: Vec<String>,
    #[serde(default)]
    pub apta_para: Vec<String>,
    #[serde(default)]
    pub usala_cuando: String,
    #[serde(default)]
    pub evitala_cuando: String,
    #[serde(default)]
    pub al_trabajarla: String,
    #[serde(default)]
    pub datos_incompletos: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tablero {
    pub id: IdMaterial,
    pub nombre: String,
    pub tipo: String,
    /// Medidas de placa (largo, ancho) en mm.
    #[serde(default)]
    pub medidas_placa_mm: Vec<[f64; 2]>,
    #[serde(default)]
    pub espesores_mm: Vec<f64>,
    #[serde(default)]
    pub fuente_medidas: Option<String>,
    #[serde(default)]
    pub densidad_kg_m3: Dato,
    #[serde(default)]
    pub moe_mpa: Dato,
    #[serde(default)]
    pub mor_mpa: Dato,
    #[serde(default = "verdadero")]
    pub sin_veta: bool,
    #[serde(default)]
    pub exterior: bool,
    pub color_base: String,
    #[serde(default)]
    pub usos: Vec<String>,
    #[serde(default)]
    pub apta_para: Vec<String>,
    #[serde(default)]
    pub usala_cuando: String,
    #[serde(default)]
    pub evitala_cuando: String,
    #[serde(default)]
    pub al_trabajarla: String,
    #[serde(default)]
    pub datos_incompletos: bool,
}

fn verdadero() -> bool {
    true
}

/// Espesor comercial de madera maciza: nominal en pulgadas, bruto y cepillado en mm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EspesorComercial {
    pub nombre: String,
    pub bruto_mm: f64,
    pub cepillado_mm_min: f64,
    pub cepillado_mm_max: f64,
}

/// Ancho comercial de tabla (bruto).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnchoComercial {
    pub nombre: String,
    pub bruto_mm: f64,
}

/// Medidas en que se vende la madera maciza (`medidas_comerciales` de maderas.json).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MedidasComerciales {
    #[serde(default)]
    pub fuente: String,
    #[serde(default)]
    pub espesores: Vec<EspesorComercial>,
    #[serde(default)]
    pub anchos: Vec<AnchoComercial>,
    #[serde(default)]
    pub largos_m: Vec<f64>,
    #[serde(default)]
    pub listones_y_tirantes: Vec<ListonComercial>,
}

/// Listón o tirante comercial: dos medidas brutas (por ejemplo 2" × 2").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListonComercial {
    pub nombre: String,
    pub bruto_mm: [f64; 2],
}

#[derive(Clone, Debug, Deserialize)]
struct ArchivoMaderas {
    version_esquema: u32,
    #[serde(default)]
    medidas_comerciales: MedidasComerciales,
    maderas: Vec<Madera>,
}

#[derive(Clone, Debug, Deserialize)]
struct ArchivoTableros {
    version_esquema: u32,
    tableros: Vec<Tablero>,
}

/// Versión de esquema de los JSON del catálogo que entiende esta versión de la app.
pub const VERSION_ESQUEMA_CATALOGO: u32 = 1;

/// Un material, sea madera maciza o tablero, con lo que necesita el modelo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "clase", rename_all = "snake_case")]
pub enum Material {
    Madera(Box<Madera>),
    Tablero(Box<Tablero>),
}

impl Material {
    pub fn id(&self) -> &IdMaterial {
        match self {
            Material::Madera(m) => &m.id,
            Material::Tablero(t) => &t.id,
        }
    }

    pub fn nombre(&self) -> &str {
        match self {
            Material::Madera(m) => &m.nombre,
            Material::Tablero(t) => &t.nombre,
        }
    }

    pub fn categoria(&self) -> Categoria {
        match self {
            Material::Madera(m) => m.categoria,
            Material::Tablero(_) => Categoria::Tablero,
        }
    }

    /// Color base en sRGB, leído de `#RRGGBB`. Si está mal escrito, gris.
    pub fn color(&self) -> [u8; 3] {
        let texto = match self {
            Material::Madera(m) => &m.color_base,
            Material::Tablero(t) => &t.color_base,
        };
        color_desde_hex(texto).unwrap_or([160, 160, 160])
    }

    pub fn sin_veta(&self) -> bool {
        matches!(self, Material::Tablero(t) if t.sin_veta)
    }

    pub fn exterior(&self) -> bool {
        match self {
            Material::Madera(m) => m.exterior,
            Material::Tablero(t) => t.exterior,
        }
    }

    pub fn apta_para(&self) -> &[String] {
        match self {
            Material::Madera(m) => &m.apta_para,
            Material::Tablero(t) => &t.apta_para,
        }
    }

    pub fn datos_incompletos(&self) -> bool {
        match self {
            Material::Madera(m) => m.datos_incompletos,
            Material::Tablero(t) => t.datos_incompletos,
        }
    }

    /// Cambia el id y el nombre (para duplicar un material y editarlo).
    pub fn renombrado(&self, id: IdMaterial, nombre: String) -> Material {
        let mut copia = self.clone();
        match &mut copia {
            Material::Madera(m) => {
                m.id = id;
                m.nombre = nombre;
            }
            Material::Tablero(t) => {
                t.id = id;
                t.nombre = nombre;
            }
        }
        copia
    }

    pub fn densidad(&self) -> Option<f64> {
        match self {
            Material::Madera(m) => m.densidad_kg_m3.valor_o_centro(),
            Material::Tablero(t) => t.densidad_kg_m3.valor_o_centro(),
        }
    }
}

/// Lee `#RRGGBB`.
pub fn color_desde_hex(texto: &str) -> Option<[u8; 3]> {
    let h = texto.trim().strip_prefix('#')?;
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let canal = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([canal(0)?, canal(2)?, canal(4)?])
}

#[derive(Debug, thiserror::Error)]
pub enum ErrorCatalogo {
    #[error("el archivo {archivo} no se pudo leer: {detalle}")]
    Formato {
        archivo: &'static str,
        detalle: String,
    },
    #[error(
        "el archivo {archivo} tiene la versión de esquema {version}, y esta versión de la app entiende la {VERSION_ESQUEMA_CATALOGO}"
    )]
    Version { archivo: &'static str, version: u32 },
    #[error("el material «{0}» aparece dos veces en el catálogo")]
    Repetido(IdMaterial),
}

/// Catálogo de materiales, ordenado por id.
#[derive(Clone, Debug, Default)]
pub struct Catalogo {
    materiales: BTreeMap<IdMaterial, Material>,
    comerciales: MedidasComerciales,
}

/// El catálogo que viene con la app (embebido: funciona sin conexión).
const MADERAS_JSON: &str = include_str!("../../../data/maderas.json");
const TABLEROS_JSON: &str = include_str!("../../../data/tableros.json");

impl Catalogo {
    /// El catálogo incluido en la app.
    pub fn incluido() -> Result<Self, ErrorCatalogo> {
        Self::desde_json(MADERAS_JSON, TABLEROS_JSON)
    }

    pub fn desde_json(maderas: &str, tableros: &str) -> Result<Self, ErrorCatalogo> {
        let m: ArchivoMaderas =
            serde_json::from_str(maderas).map_err(|e| ErrorCatalogo::Formato {
                archivo: "maderas.json",
                detalle: e.to_string(),
            })?;
        let t: ArchivoTableros =
            serde_json::from_str(tableros).map_err(|e| ErrorCatalogo::Formato {
                archivo: "tableros.json",
                detalle: e.to_string(),
            })?;
        if m.version_esquema != VERSION_ESQUEMA_CATALOGO {
            return Err(ErrorCatalogo::Version {
                archivo: "maderas.json",
                version: m.version_esquema,
            });
        }
        if t.version_esquema != VERSION_ESQUEMA_CATALOGO {
            return Err(ErrorCatalogo::Version {
                archivo: "tableros.json",
                version: t.version_esquema,
            });
        }
        let mut c = Catalogo {
            comerciales: m.medidas_comerciales,
            ..Catalogo::default()
        };
        for mat in m
            .maderas
            .into_iter()
            .map(|m| Material::Madera(Box::new(m)))
            .chain(
                t.tableros
                    .into_iter()
                    .map(|t| Material::Tablero(Box::new(t))),
            )
        {
            let id = mat.id().clone();
            if c.materiales.insert(id.clone(), mat).is_some() {
                return Err(ErrorCatalogo::Repetido(id));
            }
        }
        Ok(c)
    }

    pub fn get(&self, id: &IdMaterial) -> Option<&Material> {
        self.materiales.get(id)
    }

    /// Todos, ordenados por categoría y después por nombre.
    pub fn ordenados(&self) -> Vec<&Material> {
        let mut v: Vec<&Material> = self.materiales.values().collect();
        v.sort_by(|a, b| {
            a.categoria()
                .cmp(&b.categoria())
                .then_with(|| a.nombre().cmp(b.nombre()))
        });
        v
    }

    /// Las medidas comerciales de la madera maciza.
    pub fn comerciales(&self) -> &MedidasComerciales {
        &self.comerciales
    }

    pub fn len(&self) -> usize {
        self.materiales.len()
    }

    pub fn is_empty(&self) -> bool {
        self.materiales.is_empty()
    }
}

/// Material para las piezas nuevas si no se eligió otro.
pub const MATERIAL_POR_DEFECTO: &str = "pino_elliottii_taeda";

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogo() -> Catalogo {
        match Catalogo::incluido() {
            Ok(c) => c,
            Err(e) => panic!("el catálogo incluido no carga: {e}"),
        }
    }

    #[test]
    fn el_catalogo_incluido_carga_y_tiene_todo() {
        let c = catalogo();
        // docs/MADERAS.md: 12 duras + 12 semiduras + 7 blandas, y 8 tableros.
        let contar = |cat| {
            c.ordenados()
                .iter()
                .filter(|m| m.categoria() == cat)
                .count()
        };
        assert_eq!(contar(Categoria::Dura), 12);
        assert_eq!(contar(Categoria::Semidura), 12);
        assert_eq!(contar(Categoria::Blanda), 7);
        assert_eq!(contar(Categoria::Tablero), 8);
        assert!(c.get(&IdMaterial::from(MATERIAL_POR_DEFECTO)).is_some());
        // Las medidas comerciales de la madera maciza vienen en maderas.json.
        assert!(!c.comerciales().espesores.is_empty());
        assert!(!c.comerciales().anchos.is_empty());
        assert!(!c.comerciales().largos_m.is_empty());
    }

    #[test]
    fn un_material_va_y_vuelve_por_json() {
        let c = catalogo();
        for id in ["melamina", MATERIAL_POR_DEFECTO] {
            let m = c
                .get(&IdMaterial::from(id))
                .unwrap_or_else(|| panic!("{id} existe"));
            let texto = serde_json::to_string(m).unwrap_or_else(|e| panic!("{e}"));
            let vuelta: Material = serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(&vuelta, m);
        }
    }

    #[test]
    fn ningun_numero_del_catalogo_esta_sin_fuente() {
        for m in catalogo().ordenados() {
            let datos: Vec<&Dato> = match m {
                Material::Madera(x) => vec![
                    &x.densidad_kg_m3,
                    &x.janka_n,
                    &x.moe_mpa,
                    &x.mor_mpa,
                    &x.contraccion_tangencial_pct,
                    &x.contraccion_radial_pct,
                ],
                Material::Tablero(x) => vec![&x.densidad_kg_m3, &x.moe_mpa, &x.mor_mpa],
            };
            for d in datos {
                assert!(d.tiene_fuente_si_tiene_valor(), "{}: {d:?}", m.id());
            }
        }
    }

    #[test]
    fn los_colores_del_catalogo_estan_bien_escritos() {
        for m in catalogo().ordenados() {
            let texto = match m {
                Material::Madera(x) => &x.color_base,
                Material::Tablero(x) => &x.color_base,
            };
            assert!(color_desde_hex(texto).is_some(), "{}: {texto}", m.id());
        }
    }

    #[test]
    fn leer_colores_hex() {
        assert_eq!(color_desde_hex("#FF8000"), Some([255, 128, 0]));
        assert_eq!(color_desde_hex("  #00ff10 "), Some([0, 255, 16]));
        assert_eq!(color_desde_hex("FF8000"), None);
        assert_eq!(color_desde_hex("#FF80"), None);
        assert_eq!(color_desde_hex("#GG0000"), None);
    }

    #[test]
    fn un_dato_con_numero_y_sin_fuente_no_vale() {
        let mut d = Dato {
            valor: Some(500.0),
            ..Dato::default()
        };
        assert!(!d.tiene_fuente_si_tiene_valor());
        d.fuente = Some("USDA FPL".into());
        assert!(d.tiene_fuente_si_tiene_valor());
        assert!(Dato::default().tiene_fuente_si_tiene_valor());
    }

    #[test]
    fn version_de_esquema_desconocida_da_error_claro() {
        let r = Catalogo::desde_json(
            r#"{"version_esquema": 99, "maderas": []}"#,
            r#"{"version_esquema": 1, "tableros": []}"#,
        );
        assert!(matches!(r, Err(ErrorCatalogo::Version { version: 99, .. })));
    }

    #[test]
    fn materiales_repetidos_dan_error() {
        let madera =
            r##"{"id": "x", "nombre": "X", "categoria": "blanda", "color_base": "#AAAAAA"}"##;
        let r = Catalogo::desde_json(
            &format!(r#"{{"version_esquema": 1, "maderas": [{madera}, {madera}]}}"#),
            r#"{"version_esquema": 1, "tableros": []}"#,
        );
        assert!(matches!(r, Err(ErrorCatalogo::Repetido(_))));
    }
}
