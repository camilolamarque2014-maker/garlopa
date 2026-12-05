//! Datos de herrajes y reglas de ensambles (`data/herrajes.json` y `data/ensambles.json`),
//! y las medidas con las que arranca una unión nueva.
//!
//! Cada número sale de esos archivos, con su fuente (ver `docs/FUENTES_HERRAJES.md`). Si
//! un dato falta (`null`), la propuesta no lo inventa: lo deja en 0 y el panel avisa.
//! Lo que no es un dato técnico sino un punto de partida para que el usuario ajuste (la
//! cantidad de elementos) está marcado como criterio del proyecto.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;
use serde_json::Value;

use crate::material::Dato;
use crate::taller::{GrupoHerramientas, Requisito};
use crate::union::{Parametros, TipoUnion};

const HERRAJES_JSON: &str = include_str!("../../../data/herrajes.json");
const ENSAMBLES_JSON: &str = include_str!("../../../data/ensambles.json");
const HERRAMIENTAS_JSON: &str = include_str!("../../../data/herramientas.json");
const VERSION_ESQUEMA: u32 = 1;

/// Criterio del proyecto, no un dato técnico: una unión nueva arranca con dos elementos
/// (el mínimo para que la pieza no gire) y el usuario suma los que quiera. Las fuentes
/// consultadas no dan una separación máxima para muebles de placa.
const CANTIDAD_INICIAL: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDatos {
    Formato {
        archivo: &'static str,
        detalle: String,
    },
    Version {
        archivo: &'static str,
        version: u32,
    },
}

impl fmt::Display for ErrorDatos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDatos::Formato { archivo, detalle } => {
                write!(f, "el archivo {archivo} tiene un error: {detalle}")
            }
            ErrorDatos::Version { archivo, version } => write!(
                f,
                "el archivo {archivo} es de la versión {version} del esquema y la app espera la {VERSION_ESQUEMA}"
            ),
        }
    }
}

impl std::error::Error for ErrorDatos {}

#[derive(Clone, Debug, Deserialize)]
pub struct Tarugo {
    pub id: String,
    pub nombre: String,
    pub diametro_mm: Dato,
    pub largo_mm: Dato,
    pub agujero_diametro_mm: Dato,
    /// Espesor de tablero para el que se recomienda.
    #[serde(default)]
    pub espesor_tablero_mm: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct PreAgujero {
    pub madera_blanda: Dato,
    pub madera_dura: Dato,
    pub tablero: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct MechaEscalonada {
    pub piloto_mm: Dato,
    pub cuerpo_mm: Dato,
    pub avellanado_mm: Dato,
    /// La cajera de la mecha del tornillo oculto.
    pub cajera_mm: Dato,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tornillo {
    pub id: String,
    pub nombre: String,
    /// "fresado", "confirmat", "pocket" o "tirafondo".
    pub tipo: String,
    pub diametro_mm: Dato,
    pub largo_mm: Dato,
    #[serde(default)]
    pub pre_agujero_mm: PreAgujero,
    #[serde(default)]
    pub avellanado_diametro_mm: Dato,
    #[serde(default)]
    pub mecha_escalonada: Option<MechaEscalonada>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Sistema32 {
    pub diametro_mm: Dato,
    pub profundidad_mm: Dato,
    pub retiro_desde_frente_mm: Dato,
    pub paso_mm: Dato,
}

/// Una fila de la tabla de la excéntrica del minifix: desde qué espesor sirve.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct FilaExcentrica {
    pub espesor_desde_mm: Dato,
    pub profundidad_mm: Dato,
    pub cota_a_mm: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Minifix {
    pub excentrica_diametro_mm: Dato,
    pub excentrica_profundidad_por_espesor: Vec<FilaExcentrica>,
    pub excentrica_centro_al_canto_opciones_mm: Vec<Dato>,
    pub agujero_canto_diametro_mm: Dato,
    pub agujero_canto_profundidad_mm: Dato,
    pub perno_agujero_cara_diametro_mm: Dato,
    pub perno_agujero_cara_profundidad_mm: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SoporteEstante {
    pub agujero_diametro_mm: Dato,
    /// Lo que entra en el agujero.
    pub perno_largo_mm: Dato,
    pub largo_total_mm: Dato,
}

#[derive(Deserialize)]
struct ArchivoHerrajes {
    version_esquema: u32,
    tarugos: Vec<Tarugo>,
    tornillos: Vec<Tornillo>,
    #[serde(default)]
    sistema_32: Sistema32,
    #[serde(default)]
    minifix: Minifix,
    #[serde(default)]
    soporte_estante: SoporteEstante,
}

/// Fila de la tabla de Kreg: espesor de la pieza que topa y largo del tornillo.
#[derive(Deserialize)]
struct FilaPocket {
    espesor_mm: Dato,
    largo_mm: Dato,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Ensamble {
    pub id: String,
    pub nombre: String,
    #[serde(default)]
    pub contactos: Vec<String>,
    #[serde(default)]
    pub resistencia: Dato,
    #[serde(default)]
    pub facilidad: Dato,
    /// Casi todas son un [`Dato`]; algunas son tablas o textos.
    #[serde(default)]
    pub reglas: BTreeMap<String, Value>,
    #[serde(default)]
    pub descripcion: String,
}

#[derive(Deserialize)]
struct ArchivoEnsambles {
    version_esquema: u32,
    ensambles: Vec<Ensamble>,
}

#[derive(Deserialize)]
struct ArchivoHerramientas {
    version_esquema: u32,
    grupos: Vec<GrupoHerramientas>,
    requisitos: Vec<Requisito>,
}

/// De qué es la pieza, para elegir tornillo y pre-agujero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoMaterial {
    MaderaBlanda,
    MaderaDura,
    Tablero,
}

/// Lo que se sabe de las dos piezas al proponer una unión a tope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PiezasDeLaUnion {
    /// Espesor de la pieza que recibe por la cara (mm).
    pub espesor_base: f64,
    /// Espesor de la pieza que apoya el canto (mm).
    pub espesor_entrante: f64,
    pub material_base: TipoMaterial,
    pub material_entrante: TipoMaterial,
}

/// Vacío si no se pudieron leer los archivos (la app avisa y sigue sin propuestas).
#[derive(Clone, Debug, Default)]
pub struct DatosHerrajes {
    pub tarugos: Vec<Tarugo>,
    pub tornillos: Vec<Tornillo>,
    pub sistema_32: Sistema32,
    pub minifix: Minifix,
    pub soporte_estante: SoporteEstante,
    pub ensambles: Vec<Ensamble>,
    /// Herramientas del perfil de taller, agrupadas.
    pub grupos_herramientas: Vec<GrupoHerramientas>,
    /// Qué herramientas hacen falta para cada ensamble.
    pub requisitos: Vec<Requisito>,
}

impl DatosHerrajes {
    /// Los datos incluidos en la app.
    pub fn incluidos() -> Result<Self, ErrorDatos> {
        Self::desde_json(HERRAJES_JSON, ENSAMBLES_JSON, HERRAMIENTAS_JSON)
    }

    pub fn desde_json(
        herrajes: &str,
        ensambles: &str,
        herramientas: &str,
    ) -> Result<Self, ErrorDatos> {
        let h: ArchivoHerrajes = leer(herrajes, "herrajes.json")?;
        let e: ArchivoEnsambles = leer(ensambles, "ensambles.json")?;
        let t: ArchivoHerramientas = leer(herramientas, "herramientas.json")?;
        for (archivo, version) in [
            ("herrajes.json", h.version_esquema),
            ("ensambles.json", e.version_esquema),
            ("herramientas.json", t.version_esquema),
        ] {
            if version != VERSION_ESQUEMA {
                return Err(ErrorDatos::Version { archivo, version });
            }
        }
        Ok(Self {
            tarugos: h.tarugos,
            tornillos: h.tornillos,
            sistema_32: h.sistema_32,
            minifix: h.minifix,
            soporte_estante: h.soporte_estante,
            ensambles: e.ensambles,
            grupos_herramientas: t.grupos,
            requisitos: t.requisitos,
        })
    }

    /// El nombre de una herramienta, o su id si no está en el catálogo.
    pub fn nombre_herramienta<'a>(&'a self, id: &'a str) -> &'a str {
        self.grupos_herramientas
            .iter()
            .flat_map(|g| &g.herramientas)
            .find(|h| h.id == id)
            .map_or(id, |h| h.nombre.as_str())
    }

    pub fn ensamble(&self, id: &str) -> Option<&Ensamble> {
        self.ensambles.iter().find(|e| e.id == id)
    }

    /// Una regla que es un dato simple.
    fn regla(&self, ensamble: &str, regla: &str) -> Option<Dato> {
        let v = self.ensamble(ensamble)?.reglas.get(regla)?;
        serde_json::from_value(v.clone()).ok()
    }

    /// Medidas con las que arranca una unión nueva entre estas piezas.
    pub fn propuesta(&self, tipo: TipoUnion, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        match tipo {
            TipoUnion::Tarugos => self.propuesta_tarugos(piezas),
            TipoUnion::Tornillos => self.propuesta_tornillos(piezas),
            // La ranura y el rebaje salen de dónde están las piezas: la holgura arranca
            // en 0 porque ninguna fuente da un número («el juego que el usuario elija»,
            // ensambles.json → ranura_fondo.ancho_mm).
            TipoUnion::Ranura => Some(Parametros::Ranura { holgura: 0.0 }),
            TipoUnion::Rebaje => Some(Parametros::Rebaje { holgura: 0.0 }),
            TipoUnion::Minifix => self.propuesta_minifix(piezas),
            TipoUnion::TornilloOculto => self.propuesta_tornillo_oculto(piezas),
            TipoUnion::Sistema32 => self.propuesta_sistema_32(piezas),
        }
    }

    /// Minifix 15 (Häfele):
    /// - la profundidad de la excéntrica, de la fila de la tabla cuyo espesor mínimo es el
    ///   mayor que no pasa el de la pieza que apoya el canto; menos de 12 mm, no hay;
    /// - el centro de la excéntrica a 24 mm del canto (la primera cota B);
    /// - el perno en la cara de la otra pieza, en un agujero de Ø 5 × 12 (si la pieza no es
    ///   más gruesa que eso, no hay propuesta: lo atravesaría);
    /// - el primero y el último, al retiro del sistema 32, como los tarugos.
    fn propuesta_minifix(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let m = &self.minifix;
        let e = piezas.espesor_entrante;
        let fila = m
            .excentrica_profundidad_por_espesor
            .iter()
            .filter_map(|f| Some((f.espesor_desde_mm.valor?, f.profundidad_mm.valor?)))
            .filter(|(desde, _)| *desde <= e)
            .max_by(|a, b| a.0.total_cmp(&b.0))?;
        let profundidad_perno = m.perno_agujero_cara_profundidad_mm.valor?;
        if piezas.espesor_base <= profundidad_perno {
            return None;
        }
        Some(Parametros::Minifix {
            cantidad: CANTIDAD_INICIAL,
            margen: self.sistema_32.retiro_desde_frente_mm.valor?,
            diametro_excentrica: m.excentrica_diametro_mm.valor?,
            profundidad_excentrica: fila.1,
            centro_al_canto: m.excentrica_centro_al_canto_opciones_mm.first()?.valor?,
            diametro_canto: m.agujero_canto_diametro_mm.valor?,
            diametro_perno: m.perno_agujero_cara_diametro_mm.valor?,
            profundidad_perno,
            otro_lado: false,
        })
    }

    /// Tornillo oculto (Kreg):
    /// - el largo del tornillo, de la fila de la tabla de Kreg con el espesor más cercano
    ///   al de la pieza que topa (hasta 3 mm de diferencia; si no, no hay propuesta). El
    ///   diámetro y la cajera, del tornillo pocket de los datos (todos los #8 son iguales);
    /// - 15° con la cara, y el tornillo sale por el medio del canto;
    /// - entra en la otra pieza lo mínimo que pide Kreg (1/2", 12,7 mm). Kreg no da la
    ///   profundidad de la cajera en mm: sale de esto;
    /// - el primero y el último a 51 mm de los extremos (Kreg).
    fn propuesta_tornillo_oculto(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        const DIFERENCIA_MAXIMA_MM: f64 = 3.0;
        let e = piezas.espesor_entrante;
        let tabla: Vec<FilaPocket> = serde_json::from_value(
            self.ensamble("tornillo_oculto")?
                .reglas
                .get("largo_tornillo_por_espesor")?
                .clone(),
        )
        .ok()?;
        let (espesor, largo) = tabla
            .iter()
            .filter_map(|f| Some((f.espesor_mm.valor?, f.largo_mm.valor?)))
            .min_by(|a, b| (a.0 - e).abs().total_cmp(&(b.0 - e).abs()))?;
        if (espesor - e).abs() > DIFERENCIA_MAXIMA_MM {
            return None;
        }
        let tornillo = self.tornillos.iter().find(|t| t.tipo == "pocket")?;
        let cajera = tornillo.mecha_escalonada.as_ref()?.cajera_mm.valor?;
        let angulo = self.regla("tornillo_oculto", "angulo_grados")?.valor?;
        Some(Parametros::TornilloOculto {
            cantidad: CANTIDAD_INICIAL,
            margen: self
                .regla("tornillo_oculto", "primer_agujero_desde_canto_mm")?
                .valor?,
            diametro: tornillo.diametro_mm.valor?,
            largo,
            angulo: angulo.to_radians(),
            penetracion: self
                .regla("tornillo_oculto", "penetracion_min_segunda_pieza_mm")?
                .valor?,
            diametro_cajera: cajera,
            otro_lado: false,
        })
    }

    /// Soportes de estante del sistema 32: agujeros de Ø 5 a 37 mm de adelante y de atrás,
    /// cada 32 mm en la hilera. Ninguna fuente da la profundidad del agujero: se usa lo que
    /// entra el perno soporte (8 mm), lo mínimo que lo aloja.
    fn propuesta_sistema_32(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let s = &self.sistema_32;
        let soporte = &self.soporte_estante;
        let profundidad = s.profundidad_mm.valor.or(soporte.perno_largo_mm.valor)?;
        if piezas.espesor_base <= profundidad {
            return None;
        }
        Some(Parametros::Sistema32 {
            cantidad: CANTIDAD_INICIAL,
            margen: s.retiro_desde_frente_mm.valor?,
            diametro: s.diametro_mm.valor.or(soporte.agujero_diametro_mm.valor)?,
            profundidad,
            largo_soporte: soporte.largo_total_mm.valor?,
            hilera: 0,
            paso: s.paso_mm.valor?,
        })
    }

    /// Tarugos (wolfcraft, «ABC für Holzverbindungen», p. 6):
    /// - el tarugo cuyo rango de espesor de tablero incluye el de la pieza que apoya el
    ///   canto (el que limita el diámetro); entre los que sirven, el más largo, como en el
    ///   ejemplo de la guía (tablero de 18 con tarugo de 40);
    /// - en la cara entra hasta 2/3 del espesor de la base, redondeado hacia abajo al
    ///   medio milímetro;
    /// - el agujero del canto lleva la luz mínima para la cola (2 mm);
    /// - el primero y el último, al retiro del sistema 32 (37 mm), donde los arman las
    ///   plantillas y las agujereadoras de hilera.
    fn propuesta_tarugos(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let e = piezas.espesor_entrante;
        let tarugo = self
            .tarugos
            .iter()
            .filter(|t| {
                let r = &t.espesor_tablero_mm;
                matches!((r.min, r.max), (Some(min), Some(max)) if e >= min && e <= max)
            })
            .filter_map(|t| Some((t, t.diametro_mm.valor?, t.largo_mm.valor?)))
            .max_by(|a, b| a.2.total_cmp(&b.2))?;
        let (t, diametro_nominal, largo) = tarugo;
        let diametro = t.agujero_diametro_mm.valor.unwrap_or(diametro_nominal);
        let fraccion = self
            .regla("tarugos", "profundidad_max_en_cara_fraccion_espesor")?
            .valor?;
        let profundidad_base = (piezas.espesor_base * fraccion * 2.0).floor() / 2.0;
        let holgura = self.regla("tarugos", "holgura_cola_mm")?.min?;
        let margen = self.sistema_32.retiro_desde_frente_mm.valor?;
        Some(Parametros::Tarugos {
            cantidad: CANTIDAD_INICIAL,
            diametro,
            largo,
            margen,
            profundidad_base,
            holgura,
        })
    }

    /// Tornillos:
    /// - si alguna pieza es un tablero, confirmat 7 × 50 con su mecha escalonada (cuerpo
    ///   en la base, piloto en el canto, avellanado);
    /// - en madera maciza, el tornillo fresado más corto cuya rosca entra al menos 7
    ///   diámetros en la otra pieza (Wood Handbook, cap. 8). El agujero de paso es igual
    ///   a la caña. El pre-agujero y el avellanado, si no hay dato, quedan en 0;
    /// - el primero y el último, a no menos que el espesor de la pieza que se sujeta de
    ///   los extremos (Wood Handbook, cap. 8).
    fn propuesta_tornillos(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let margen_fraccion = self
            .regla(
                "tornillos",
                "distancia_min_al_extremo_fraccion_espesor_pieza_sujeta",
            )?
            .valor?;
        let margen = piezas.espesor_base * margen_fraccion;
        let hay_tablero = piezas.material_base == TipoMaterial::Tablero
            || piezas.material_entrante == TipoMaterial::Tablero;
        if hay_tablero && let Some(p) = self.propuesta_confirmat(piezas, margen) {
            return Some(p);
        }
        let penetracion = self
            .regla("tornillos", "penetracion_recomendada_diametros")?
            .valor?;
        let cana = self
            .regla("tornillos", "pre_agujero_cana_fraccion")?
            .valor?;
        let mut fresados: Vec<(&Tornillo, f64, f64)> = self
            .tornillos
            .iter()
            .filter(|t| t.tipo == "fresado")
            .filter_map(|t| Some((t, t.diametro_mm.valor?, t.largo_mm.valor?)))
            .filter(|(_, d, l)| l - piezas.espesor_base >= penetracion * d)
            .collect();
        fresados.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.1.total_cmp(&b.1)));
        let (t, diametro, largo) = *fresados.first()?;
        let guia = match piezas.material_entrante {
            TipoMaterial::MaderaBlanda => &t.pre_agujero_mm.madera_blanda,
            TipoMaterial::MaderaDura => &t.pre_agujero_mm.madera_dura,
            TipoMaterial::Tablero => &t.pre_agujero_mm.tablero,
        };
        Some(Parametros::Tornillos {
            cantidad: CANTIDAD_INICIAL,
            diametro,
            largo,
            margen,
            agujero_paso: diametro * cana,
            agujero_guia: guia.valor.unwrap_or(0.0),
            avellanado: t.avellanado_diametro_mm.valor.unwrap_or(0.0),
        })
    }

    fn propuesta_confirmat(&self, piezas: &PiezasDeLaUnion, margen: f64) -> Option<Parametros> {
        let t = self.tornillos.iter().find(|t| t.tipo == "confirmat")?;
        let mecha = t.mecha_escalonada.as_ref()?;
        let largo = t.largo_mm.valor?;
        if largo <= piezas.espesor_base {
            return None;
        }
        Some(Parametros::Tornillos {
            cantidad: CANTIDAD_INICIAL,
            diametro: t.diametro_mm.valor?,
            largo,
            margen,
            agujero_paso: mecha.cuerpo_mm.valor?,
            agujero_guia: mecha.piloto_mm.valor?,
            avellanado: mecha.avellanado_mm.valor?,
        })
    }
}

fn leer<'a, T: Deserialize<'a>>(texto: &'a str, archivo: &'static str) -> Result<T, ErrorDatos> {
    serde_json::from_str(texto).map_err(|e| ErrorDatos::Formato {
        archivo,
        detalle: e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn datos() -> DatosHerrajes {
        DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"))
    }

    fn placas(espesor: f64, material: TipoMaterial) -> PiezasDeLaUnion {
        PiezasDeLaUnion {
            espesor_base: espesor,
            espesor_entrante: espesor,
            material_base: material,
            material_entrante: material,
        }
    }

    #[test]
    fn minifix_en_melamina_de_18() {
        // Fila de 18 mm de la tabla de Häfele: excéntrica de Ø 15 × 13,5; cota B 24;
        // agujero del canto Ø 8; perno en un agujero de Ø 5 × 12; a 37 de los extremos.
        let p = datos()
            .propuesta(TipoUnion::Minifix, &placas(18.0, TipoMaterial::Tablero))
            .unwrap_or_else(|| panic!("hay propuesta"));
        let Parametros::Minifix {
            margen,
            diametro_excentrica,
            profundidad_excentrica,
            centro_al_canto,
            diametro_canto,
            diametro_perno,
            profundidad_perno,
            ..
        } = p
        else {
            panic!("{p:?}")
        };
        assert_eq!(
            (diametro_excentrica, profundidad_excentrica, centro_al_canto),
            (15.0, 13.5, 24.0)
        );
        assert_eq!(
            (diametro_canto, diametro_perno, profundidad_perno, margen),
            (8.0, 5.0, 12.0, 37.0)
        );
        // 17 mm usa la fila de 16 (12,5); menos de 12 mm no hay minifix.
        let p17 = datos().propuesta(TipoUnion::Minifix, &placas(17.0, TipoMaterial::Tablero));
        assert!(matches!(
            p17,
            Some(Parametros::Minifix { profundidad_excentrica, .. }) if profundidad_excentrica == 12.5
        ));
        assert!(
            datos()
                .propuesta(TipoUnion::Minifix, &placas(10.0, TipoMaterial::Tablero))
                .is_none()
        );
    }

    #[test]
    fn tornillo_oculto_en_18() {
        // 18 mm está más cerca de la fila de 3/4" (19 mm) de Kreg: tornillo de 32.
        let p = datos()
            .propuesta(
                TipoUnion::TornilloOculto,
                &placas(18.0, TipoMaterial::Tablero),
            )
            .unwrap_or_else(|| panic!("hay propuesta"));
        let Parametros::TornilloOculto {
            margen,
            diametro,
            largo,
            angulo,
            penetracion,
            diametro_cajera,
            ..
        } = p
        else {
            panic!("{p:?}")
        };
        assert_eq!(
            (largo, margen, penetracion, diametro_cajera),
            (32.0, 51.0, 12.7, 9.5)
        );
        assert!((angulo - 15f64.to_radians()).abs() < 1e-12);
        assert!((diametro - 4.17).abs() < 1e-9);
        // 45 mm queda a más de 3 mm de la última fila (38): no hay propuesta.
        assert!(
            datos()
                .propuesta(
                    TipoUnion::TornilloOculto,
                    &placas(45.0, TipoMaterial::Tablero)
                )
                .is_none()
        );
    }

    #[test]
    fn soportes_del_sistema_32() {
        // Ø 5, 8 mm de profundidad (lo que entra el perno), soporte de 23, cada 32.
        let p = datos()
            .propuesta(TipoUnion::Sistema32, &placas(18.0, TipoMaterial::Tablero))
            .unwrap_or_else(|| panic!("hay propuesta"));
        assert_eq!(
            p,
            Parametros::Sistema32 {
                cantidad: 2,
                margen: 37.0,
                diametro: 5.0,
                profundidad: 8.0,
                largo_soporte: 23.0,
                hilera: 0,
                paso: 32.0,
            }
        );
    }

    /// Recorre el JSON entero: todo objeto con `valor`, `min` o `max` numérico tiene que
    /// tener `fuente`, o declarar en la nota que es un criterio del proyecto (las escalas
    /// de resistencia y facilidad de 1 a 5). Junta las rutas que fallan.
    fn sin_fuente(v: &Value, ruta: &str, fallas: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                let con_numero = ["valor", "min", "max"]
                    .iter()
                    .any(|k| m.get(*k).is_some_and(Value::is_number));
                let fuente = m
                    .get("fuente")
                    .and_then(Value::as_str)
                    .is_some_and(|f| !f.trim().is_empty());
                let criterio = m
                    .get("nota")
                    .and_then(Value::as_str)
                    .is_some_and(|n| n.starts_with("Criterio del proyecto"));
                if con_numero && !fuente && !criterio {
                    fallas.push(ruta.to_owned());
                }
                for (k, hijo) in m {
                    sin_fuente(hijo, &format!("{ruta}.{k}"), fallas);
                }
            }
            Value::Array(l) => {
                for (i, hijo) in l.iter().enumerate() {
                    sin_fuente(hijo, &format!("{ruta}[{i}]"), fallas);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn los_datos_incluidos_se_leen_y_todo_numero_tiene_fuente() {
        let d = datos();
        assert_eq!(d.tarugos.len(), 6);
        for tipo in TipoUnion::TODAS {
            assert!(d.ensamble(tipo.clave()).is_some(), "falta {}", tipo.clave());
        }
        // Cada requisito habla de un ensamble que existe y de herramientas del catálogo.
        assert_eq!(d.grupos_herramientas.len(), 5);
        for r in &d.requisitos {
            assert!(d.ensamble(&r.ensamble).is_some(), "{}", r.ensamble);
            for h in r.alternativas.iter().flatten() {
                assert_ne!(d.nombre_herramienta(h), h, "herramienta desconocida: {h}");
            }
        }
        let mut fallas = Vec::new();
        for (nombre, texto) in [
            ("herrajes", HERRAJES_JSON),
            ("ensambles", ENSAMBLES_JSON),
            ("herramientas", HERRAMIENTAS_JSON),
        ] {
            let v: Value = serde_json::from_str(texto).unwrap_or_else(|e| panic!("{e}"));
            sin_fuente(&v, nombre, &mut fallas);
        }
        assert!(fallas.is_empty(), "números sin fuente: {fallas:#?}");
    }

    /// Placa de 18 (caso de la guía de wolfcraft, p. 6): sirven los tarugos de 8 (para
    /// 15 a 18 mm) y se elige el de 40. En la cara entran 2/3 × 18 = 12,006 → 12 mm; en
    /// el canto, 40 − 12 = 28 más 2 de luz = 30 mm, como en el ejemplo de la guía.
    #[test]
    fn tarugos_para_placa_de_18() {
        let p = datos()
            .propuesta(TipoUnion::Tarugos, &placas(18.0, TipoMaterial::Tablero))
            .unwrap_or_else(|| panic!("hay propuesta"));
        let Parametros::Tarugos {
            cantidad,
            diametro,
            largo,
            margen,
            profundidad_base,
            holgura,
        } = p
        else {
            panic!("son tarugos");
        };
        assert_eq!((cantidad, diametro, largo), (2, 8.0, 40.0));
        assert_eq!((profundidad_base, holgura, margen), (12.0, 2.0, 37.0));
        assert_eq!(largo - profundidad_base + holgura, 30.0);
        assert!(p.son_validos());
    }

    /// Tabla de 25: tarugo de 10 (para 19 a 30 mm), el de 50. En la cara,
    /// 2/3 × 25 = 16,675 → 16,5 mm.
    #[test]
    fn tarugos_para_tabla_de_25() {
        let p = datos().propuesta(TipoUnion::Tarugos, &placas(25.0, TipoMaterial::MaderaDura));
        let Some(Parametros::Tarugos {
            diametro,
            largo,
            profundidad_base,
            ..
        }) = p
        else {
            panic!("hay propuesta de tarugos");
        };
        assert_eq!((diametro, largo, profundidad_base), (10.0, 50.0, 16.5));
    }

    #[test]
    fn sin_tarugo_para_ese_espesor_no_hay_propuesta() {
        // 40 mm queda fuera de todos los rangos de la tabla.
        assert!(
            datos()
                .propuesta(TipoUnion::Tarugos, &placas(40.0, TipoMaterial::MaderaDura))
                .is_none()
        );
    }

    /// Melamina de 18: confirmat 7 × 50 con la mecha escalonada del catálogo (cuerpo 7,
    /// piloto 5, avellanado 10). Del extremo, al menos el espesor de la base: 18 mm.
    #[test]
    fn tornillos_en_tablero_son_confirmat() {
        let p = datos()
            .propuesta(TipoUnion::Tornillos, &placas(18.0, TipoMaterial::Tablero))
            .unwrap_or_else(|| panic!("hay propuesta"));
        assert_eq!(
            p,
            Parametros::Tornillos {
                cantidad: 2,
                diametro: 7.0,
                largo: 50.0,
                margen: 18.0,
                agujero_paso: 7.0,
                agujero_guia: 5.0,
                avellanado: 10.0,
            }
        );
    }

    /// Pino de 18: la rosca tiene que entrar 7 diámetros. 3,5 × 40 deja 22 < 24,5 y no
    /// alcanza; 4 × 50 deja 32 ≥ 28 y es el primero que sirve. Paso = caña = 4 mm. El
    /// pre-agujero en mm y el avellanado no tienen dato: quedan en 0.
    #[test]
    fn tornillos_en_madera_maciza_por_penetracion() {
        let p = datos()
            .propuesta(
                TipoUnion::Tornillos,
                &placas(18.0, TipoMaterial::MaderaBlanda),
            )
            .unwrap_or_else(|| panic!("hay propuesta"));
        assert_eq!(
            p,
            Parametros::Tornillos {
                cantidad: 2,
                diametro: 4.0,
                largo: 50.0,
                margen: 18.0,
                agujero_paso: 4.0,
                agujero_guia: 0.0,
                avellanado: 0.0,
            }
        );
        assert!(p.son_validos());
    }
}
