//! Dibujo técnico para los planos (`data/dibujo.json`): formatos de lámina, rótulo, tipos
//! de línea, escalas, método de proyección y acotación, según las normas IRAM (con sus
//! fuentes en `docs/FUENTES_DIBUJO.md`).
//!
//! También los datos del proyecto que van en los planos: el rótulo que completa el alumno
//! y las opciones (formato y escala).

use serde::{Deserialize, Serialize};

use crate::herrajes::ErrorDatos;
use crate::insumos::ListaDatos;
use crate::material::Dato;

const DIBUJO_JSON: &str = include_str!("../../../data/dibujo.json");
const VERSION_ESQUEMA: u32 = 1;

/// Largo de la flecha de cota, en mm de papel, cuando el dato falta. Criterio del
/// proyecto: la fuente (IRAM 4513 en un apunte de la UNSJ) solo da la proporción ancho 1,
/// largo 4; con 3 mm y el ángulo de 15° de los datos, el ancho da 0,8 mm (casi 1:4).
pub const LARGO_FLECHA_CRITERIO_MM: f64 = 3.0;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Formato {
    pub id: String,
    #[serde(default)]
    pub ancho_mm: Dato,
    #[serde(default)]
    pub alto_mm: Dato,
    #[serde(default)]
    pub margen_mm: Dato,
    /// Margen del lado izquierdo, para encarpetar.
    #[serde(default)]
    pub margen_archivo_mm: Dato,
}

impl Formato {
    /// Ancho y alto de la hoja, en mm (como se dibuja: el A4 parado, A3 y A2 acostados).
    pub fn tamano(&self) -> Option<(f64, f64)> {
        Some((
            self.ancho_mm.valor_o_centro()?,
            self.alto_mm.valor_o_centro()?,
        ))
    }
}

/// Una casilla del rótulo, en mm desde su esquina de abajo a la izquierda.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct CampoRotulo {
    pub id: String,
    #[serde(default)]
    pub etiqueta: String,
    /// Si la completa el usuario (o la app con un dato del proyecto); si no, va un texto
    /// fijo.
    #[serde(default)]
    pub editable: bool,
    pub x_mm: f64,
    pub y_mm: f64,
    pub ancho_mm: f64,
    pub alto_mm: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct DatosRotulo {
    #[serde(default)]
    pub ancho_mm: Dato,
    #[serde(default)]
    pub alto_mm: Dato,
    #[serde(default)]
    pub campos: Vec<CampoRotulo>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Linea {
    pub id: String,
    #[serde(default)]
    pub espesor_mm: Dato,
    /// Trazo y espacio alternados, en mm (vacío: continua).
    #[serde(default)]
    pub patron_mm: ListaDatos,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Escalas {
    /// 1:N.
    #[serde(default)]
    pub reduccion: Vec<f64>,
    /// N:1.
    #[serde(default)]
    pub ampliacion: Vec<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Acotacion {
    #[serde(default)]
    pub flecha_largo_mm: Dato,
    #[serde(default)]
    pub flecha_angulo_grados: Dato,
    #[serde(default)]
    pub texto_alto_mm: Dato,
    #[serde(default)]
    pub separacion_texto_mm: Dato,
    /// Cuánto pasa la línea auxiliar de la línea de cota.
    #[serde(default)]
    pub extension_mm: Dato,
    /// Hueco entre la pieza y la línea auxiliar.
    #[serde(default)]
    pub separacion_pieza_mm: Dato,
    #[serde(default)]
    pub distancia_primera_cota_mm: Dato,
    #[serde(default)]
    pub separacion_entre_cotas_mm: Dato,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Dibujo {
    #[serde(default)]
    pub formatos: Vec<Formato>,
    #[serde(default)]
    pub rotulo: DatosRotulo,
    #[serde(default)]
    pub lineas: Vec<Linea>,
    #[serde(default)]
    pub escalas: Escalas,
    #[serde(default)]
    pub acotacion: Acotacion,
}

#[derive(Deserialize)]
struct ArchivoDibujo {
    version_esquema: u32,
    #[serde(flatten)]
    dibujo: Dibujo,
}

/// Una escala: cuántos mm de papel por mm del modelo (1:10 es 0,1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Escala(pub f64);

impl Escala {
    /// Como se escribe en el rótulo: «1:10», «1:2,5», «1:1» o «2:1».
    pub fn texto(self) -> String {
        let f = self.0;
        if f >= 1.0 {
            format!("{}:1", crate::medida::formatear(f, 2))
        } else {
            format!("1:{}", crate::medida::formatear(1.0 / f, 2))
        }
    }
}

impl Dibujo {
    pub fn incluido() -> Result<Self, ErrorDatos> {
        Self::desde_json(DIBUJO_JSON)
    }

    pub fn desde_json(texto: &str) -> Result<Self, ErrorDatos> {
        let archivo: ArchivoDibujo =
            serde_json::from_str(texto).map_err(|e| ErrorDatos::Formato {
                archivo: "dibujo.json",
                detalle: e.to_string(),
            })?;
        if archivo.version_esquema != VERSION_ESQUEMA {
            return Err(ErrorDatos::Version {
                archivo: "dibujo.json",
                version: archivo.version_esquema,
            });
        }
        Ok(archivo.dibujo)
    }

    pub fn formato(&self, id: &str) -> Option<&Formato> {
        self.formatos.iter().find(|f| f.id == id)
    }

    pub fn linea(&self, id: &str) -> Option<&Linea> {
        self.lineas.iter().find(|l| l.id == id)
    }

    /// Todas las escalas normalizadas, de la más chica a la más grande (1:100 … 10:1).
    pub fn escalas(&self) -> Vec<Escala> {
        let mut v: Vec<Escala> = self
            .escalas
            .reduccion
            .iter()
            .filter(|n| **n > 0.0)
            .map(|n| Escala(1.0 / n))
            .chain(std::iter::once(Escala(1.0)))
            .chain(
                self.escalas
                    .ampliacion
                    .iter()
                    .filter(|n| **n > 0.0)
                    .map(|n| Escala(*n)),
            )
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
        v
    }

    /// La escala normalizada más grande con la que algo de `ancho` × `alto` mm entra en
    /// `lugar` (ancho, alto) mm de papel. Si ni la más chica alcanza, la más chica.
    pub fn escala_que_entra(&self, ancho: f64, alto: f64, lugar: (f64, f64)) -> Option<Escala> {
        let escalas = self.escalas();
        escalas
            .iter()
            .rev()
            .find(|e| ancho * e.0 <= lugar.0 && alto * e.0 <= lugar.1)
            .or(escalas.first())
            .copied()
    }

    /// El largo de la flecha de cota en mm de papel (el dato, o el criterio del proyecto).
    pub fn largo_flecha(&self) -> f64 {
        self.acotacion
            .flecha_largo_mm
            .valor_o_centro()
            .unwrap_or(LARGO_FLECHA_CRITERIO_MM)
    }

    /// Todos los datos con su nombre, para el test que exige fuente.
    #[cfg(test)]
    fn todos(&self) -> Vec<(String, &Dato)> {
        let mut v: Vec<(String, &Dato)> = Vec::new();
        for f in &self.formatos {
            v.push((format!("{}.ancho", f.id), &f.ancho_mm));
            v.push((format!("{}.alto", f.id), &f.alto_mm));
            v.push((format!("{}.margen", f.id), &f.margen_mm));
            v.push((format!("{}.margen_archivo", f.id), &f.margen_archivo_mm));
        }
        v.push(("rotulo.ancho".into(), &self.rotulo.ancho_mm));
        v.push(("rotulo.alto".into(), &self.rotulo.alto_mm));
        for l in &self.lineas {
            v.push((format!("linea.{}", l.id), &l.espesor_mm));
        }
        let a = &self.acotacion;
        for (n, d) in [
            ("flecha_largo", &a.flecha_largo_mm),
            ("flecha_angulo", &a.flecha_angulo_grados),
            ("texto_alto", &a.texto_alto_mm),
            ("separacion_texto", &a.separacion_texto_mm),
            ("extension", &a.extension_mm),
            ("separacion_pieza", &a.separacion_pieza_mm),
            ("distancia_primera_cota", &a.distancia_primera_cota_mm),
            ("separacion_entre_cotas", &a.separacion_entre_cotas_mm),
        ] {
            v.push((format!("acotacion.{n}"), d));
        }
        v
    }
}

/// Lo que completa el alumno en el rótulo. Se guarda con el proyecto.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rotulo {
    pub titulo: String,
    pub escuela: String,
    pub curso: String,
    pub alumno: String,
    pub profesor: String,
    /// Fecha del dibujo; vacía, la de hoy al exportar.
    pub fecha: String,
    pub tolerancia: String,
}

/// Tamaños de lámina que ofrece la app (los de `dibujo.json`).
pub const FORMATOS: [&str; 3] = ["A4", "A3", "A2"];

/// Las opciones de los planos del proyecto. Se guardan con el proyecto.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Planos {
    pub rotulo: Rotulo,
    /// «A4», «A3» o «A2».
    pub formato: String,
    /// Escala elegida; `None`, la más grande que entra.
    pub escala: Option<Escala>,
    /// Dibujar la isométrica junto a las tres vistas.
    pub isometrica: bool,
    /// Sumar una lámina por cada pieza distinta (las filas del despiece), con sus
    /// mecanizados acotados. La escala de esas láminas es siempre la que entra.
    pub por_pieza: bool,
}

impl Default for Planos {
    fn default() -> Self {
        Self {
            rotulo: Rotulo::default(),
            formato: "A3".into(),
            escala: None,
            isometrica: true,
            por_pieza: false,
        }
    }
}

impl Planos {
    pub fn es_valido(&self) -> bool {
        FORMATOS.contains(&self.formato.as_str())
            && self.escala.is_none_or(|e| e.0.is_finite() && e.0 > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_archivo_incluido_se_lee_y_todo_numero_tiene_fuente() {
        let d = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        for id in FORMATOS {
            assert!(
                d.formato(id).and_then(Formato::tamano).is_some(),
                "falta {id}"
            );
        }
        for id in ["visible", "oculta", "eje", "cota", "marco"] {
            assert!(d.linea(id).is_some(), "falta la línea {id}");
        }
        assert!(!d.rotulo.campos.is_empty());
        for (nombre, dato) in d.todos() {
            assert!(
                dato.tiene_fuente_si_tiene_valor(),
                "{nombre} no tiene fuente"
            );
        }
    }

    #[test]
    fn escalas_normalizadas_y_la_que_entra() {
        let d = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let e = d.escalas();
        assert_eq!(e.first().map(|x| x.texto()), Some("1:100".into()));
        assert_eq!(e.last().map(|x| x.texto()), Some("10:1".into()));
        assert!(e.contains(&Escala(1.0 / 2.5)));
        // Un mueble de 600 × 718 en un lugar de 180 × 120 mm de papel: 1:5 da 120 × 143,6
        // (no entra de alto); 1:10 da 60 × 71,8 (entra).
        let x = d.escala_que_entra(600.0, 718.0, (180.0, 120.0));
        assert_eq!(x.map(Escala::texto), Some("1:10".into()));
        // 1:2,5 se escribe con coma.
        assert_eq!(Escala(0.4).texto(), "1:2,5");
    }

    #[test]
    fn largo_de_flecha_por_criterio_si_falta_el_dato() {
        let d = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(d.largo_flecha(), LARGO_FLECHA_CRITERIO_MM);
    }
}
