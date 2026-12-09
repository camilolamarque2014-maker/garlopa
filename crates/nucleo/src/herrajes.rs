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

use crate::material::{Categoria, Dato};
use crate::taller::{GrupoHerramientas, Requisito};
use crate::union::{FormaMediaMadera, Parametros, TipoUnion};

const HERRAJES_JSON: &str = include_str!("../../../data/herrajes.json");
const ENSAMBLES_JSON: &str = include_str!("../../../data/ensambles.json");
const HERRAMIENTAS_JSON: &str = include_str!("../../../data/herramientas.json");
const VERSION_ESQUEMA: u32 = 1;

/// Criterio del proyecto, no un dato técnico: una unión nueva arranca con dos elementos
/// (el mínimo para que la pieza no gire) y el usuario suma los que quiera. Las fuentes
/// consultadas no dan una separación máxima para muebles de placa.
const CANTIDAD_INICIAL: u32 = 2;
/// De la bisagra de cada punta al extremo de la puerta. Criterio del proyecto: Blum no
/// da un número.
const MARGEN_BISAGRAS_MM: f64 = 100.0;
/// Criterio del proyecto: una cola de milano cada tantos espesores de la tabla de las
/// colas (ninguna fuente da cuántas).
const COLAS_CADA_ESPESORES: f64 = 3.0;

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

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Codo {
    pub id: String,
    pub nombre: String,
    /// La «distancia fija» de Blum: solape = distancia fija + C − altura de la placa.
    pub distancia_fija_mm: Dato,
    /// Cuánto cubre la puerta el canto del lateral (rango en min y max).
    pub cubre_canto_mm: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct FilaBisagrasPorAlto {
    /// Alto máximo de la puerta para esta cantidad (en `max`).
    pub hasta_mm: Dato,
    pub cantidad: u32,
    /// Peso máximo de la puerta para esta cantidad (kg).
    pub peso_max_kg: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct BaseBisagra {
    pub retiro_desde_frente_mm: Dato,
    pub separacion_agujeros_mm: Dato,
    pub diametro_agujero_mm: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct BisagraCazoleta {
    pub cazoleta_diametro_mm: Dato,
    pub cazoleta_profundidad_mm: Dato,
    pub distancia_c_canto_a_cazoleta_mm: Dato,
    pub base: BaseBisagra,
    pub codos: Vec<Codo>,
    pub cantidad_por_alto: Vec<FilaBisagrasPorAlto>,
    /// Ángulos de apertura de los modelos (grados).
    pub aperturas_grados: Vec<Dato>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct CorrederaTelescopica {
    pub luz_por_lado_mm: Dato,
    pub largos_mm: Vec<Dato>,
    pub alto_mm: Dato,
    pub retroceso_frente_interior_mm: Dato,
    /// Carga que aguanta el par de correderas (kg), según el fabricante.
    pub carga_kg: Dato,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Correderas {
    pub telescopicas: CorrederaTelescopica,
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
    #[serde(default)]
    bisagra_cazoleta: BisagraCazoleta,
    #[serde(default)]
    correderas: Correderas,
    #[serde(default)]
    tiradores: Vec<ModeloTirador>,
}

/// Un modelo de tirador de los datos (`tiradores` en `data/herrajes.json`).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ModeloTirador {
    pub id: String,
    pub nombre: String,
    pub tipo: crate::tirador::TipoTirador,
    pub entre_agujeros_mm: Dato,
    pub largo_mm: Dato,
    pub sobresale_mm: Dato,
    pub diametro_mm: Dato,
    pub fuente_general: String,
}

impl ModeloTirador {
    /// Las medidas (entre agujeros, largo, sobresale, diámetro), si están todas. En un pomo
    /// el entre agujeros puede faltar (es 0) y el largo es el diámetro.
    pub fn medidas(&self) -> Option<[f64; 4]> {
        let d = self.diametro_mm.valor_o_centro()?;
        let s = self.sobresale_mm.valor_o_centro()?;
        let (e, l) = match self.tipo {
            crate::tirador::TipoTirador::Pomo => (
                self.entre_agujeros_mm.valor_o_centro().unwrap_or(0.0),
                self.largo_mm.valor_o_centro().unwrap_or(d),
            ),
            _ => (
                self.entre_agujeros_mm.valor_o_centro()?,
                self.largo_mm.valor_o_centro()?,
            ),
        };
        Some([e, l, s, d])
    }
}

/// Un tamaño de galleta Lamello.
#[derive(Deserialize)]
struct TamanoGalleta {
    /// Largo × ancho × espesor, como texto («47 × 15 × 4»).
    medidas_mm: String,
    profundidad_ranura_mm: Dato,
    espesor_min_a_tope_mm: Dato,
}

impl TamanoGalleta {
    fn medidas(&self) -> Option<[f64; 3]> {
        let v: Vec<f64> = self
            .medidas_mm
            .split('×')
            .map(|x| x.trim().replace(',', ".").parse().ok())
            .collect::<Option<_>>()?;
        <[f64; 3]>::try_from(v).ok()
    }
}

/// Redondea al medio milímetro.
fn al_medio_mm(v: f64) -> f64 {
    (v * 2.0).round() / 2.0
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

impl TipoMaterial {
    /// Las semiduras cuentan como duras: el pre-agujero va por densidad, y en el catálogo
    /// las semiduras están más cerca de las duras que de las blandas. Sin material, dura.
    pub fn de(categoria: Option<Categoria>) -> Self {
        match categoria {
            Some(Categoria::Tablero) => TipoMaterial::Tablero,
            Some(Categoria::Blanda) => TipoMaterial::MaderaBlanda,
            Some(Categoria::Dura | Categoria::Semidura) | None => TipoMaterial::MaderaDura,
        }
    }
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
    /// Largo del contacto (mm): el alto de la puerta para las bisagras, la profundidad
    /// del costado para las correderas.
    pub largo_contacto: f64,
    /// Cuánto cubre la puerta el canto del lateral (mm); negativo si la puerta va adentro
    /// (la luz entre los dos, con signo menos).
    pub cubre: f64,
    /// En un encastre, cuánto entra una pieza en la otra (mm); 0 en los demás.
    pub profundidad: f64,
}

/// Vacío si no se pudieron leer los archivos (la app avisa y sigue sin propuestas).
#[derive(Clone, Debug, Default)]
pub struct DatosHerrajes {
    pub tarugos: Vec<Tarugo>,
    pub tornillos: Vec<Tornillo>,
    pub sistema_32: Sistema32,
    pub minifix: Minifix,
    pub soporte_estante: SoporteEstante,
    pub bisagra_cazoleta: BisagraCazoleta,
    pub correderas: Correderas,
    /// Modelos de tirador (solo los que tienen todas las medidas sirven para poner).
    pub tiradores: Vec<ModeloTirador>,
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
            bisagra_cazoleta: h.bisagra_cazoleta,
            correderas: h.correderas,
            tiradores: h.tiradores,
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
    /// Una regla de un ensamble de `data/ensambles.json`, si es un número con fuente.
    pub fn regla(&self, ensamble: &str, regla: &str) -> Option<Dato> {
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
            TipoUnion::Bisagras => self.propuesta_bisagras(piezas),
            TipoUnion::Correderas => self.propuesta_correderas(piezas),
            TipoUnion::CajaEspigaCiega => self.propuesta_caja_espiga(piezas, false),
            TipoUnion::CajaEspigaPasante => self.propuesta_caja_espiga(piezas, true),
            TipoUnion::MediaMaderaEsquina => self.propuesta_media_madera(FormaMediaMadera::Esquina),
            TipoUnion::MediaMaderaT => self.propuesta_media_madera(FormaMediaMadera::T),
            TipoUnion::MediaMaderaCruz => self.propuesta_media_madera(FormaMediaMadera::Cruz),
            TipoUnion::ATopeEncolado => Some(Parametros::Encolado),
            // Como la ranura del fondo: la canaleta sale de dónde está el estante.
            TipoUnion::RanuraEstante => Some(Parametros::RanuraEstante { holgura: 0.0 }),
            TipoUnion::RanuraLengueta => self.propuesta_ranura_lengueta(piezas),
            TipoUnion::LenguetaSuelta => self.propuesta_lengueta_suelta(piezas),
            TipoUnion::Galletas => self.propuesta_galletas(piezas),
            TipoUnion::Horquilla => self.propuesta_horquilla(piezas),
            TipoUnion::UnionDedos => self.propuesta_dedos(piezas),
            TipoUnion::ColaMilanoPasante => self.propuesta_cola_milano(piezas, false),
            TipoUnion::ColaMilanoCiega => self.propuesta_cola_milano(piezas, true),
            TipoUnion::ColaMilanoDeslizante => self.propuesta_cola_deslizante(piezas),
            TipoUnion::IngleteSimple => Some(Parametros::IngleteSimple),
            TipoUnion::IngleteLengueta => self.propuesta_inglete_lengueta(piezas),
            TipoUnion::IngleteEstaquillas => self.propuesta_inglete_estaquillas(piezas),
        }
    }

    /// Ranura y lengüeta: lengüeta de un tercio del espesor (Popular Woodworking), al medio
    /// mm, y la ranura con la holgura de fondo de la caja y espiga.
    fn propuesta_ranura_lengueta(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let fraccion = self
            .regla("ranura_lengueta", "lengueta_espesor_fraccion")?
            .valor?;
        Some(Parametros::RanuraLengueta {
            espesor_lengueta: al_medio_mm(piezas.espesor_entrante * fraccion),
            holgura_fondo: self
                .regla("caja_espiga_ciega", "holgura_fondo_caja_mm")?
                .min?,
        })
    }

    /// Lengüeta suelta: de un tercio del espesor de la entrante (Rodriguez) y del ancho de
    /// Fairham (22,2 mm), pero sin entrar en la cara de la base más que los 2/3 de su
    /// espesor (la regla de los tarugos).
    fn propuesta_lengueta_suelta(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let id = "lengueta_suelta";
        let espesor = al_medio_mm(
            piezas.espesor_entrante * self.regla(id, "lengueta_espesor_fraccion")?.valor?,
        );
        let tope_cara = piezas.espesor_base
            * self
                .regla("tarugos", "profundidad_max_en_cara_fraccion_espesor")?
                .valor?;
        let ancho = self
            .regla(id, "ancho_lengueta_fairham_mm")?
            .valor?
            .min(2.0 * tope_cara);
        Some(Parametros::LenguetaSuelta {
            espesor,
            ancho: (ancho * 2.0).floor() / 2.0,
        })
    }

    /// Galletas Lamello: la más grande que admite el espesor de la entrante (unidas a tope);
    /// las de las puntas a 51 mm del extremo y las demás a no más de 254 mm entre sí
    /// (DeWalt).
    fn propuesta_galletas(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let reglas = &self.ensamble("galletas")?.reglas;
        let tamanos: Vec<TamanoGalleta> =
            serde_json::from_value(reglas.get("tamanos")?.clone()).ok()?;
        let (medidas, profundidad) = tamanos
            .iter()
            .filter(|t| {
                t.espesor_min_a_tope_mm
                    .valor
                    .is_some_and(|e| e <= piezas.espesor_entrante)
            })
            .filter_map(|t| Some((t.medidas()?, t.profundidad_ranura_mm.valor?)))
            .max_by(|a, b| a.0[0].total_cmp(&b.0[0]))?;
        let ancho_ranura = self.regla("galletas", "ancho_ranura_mm")?.valor?;
        let margen = self.regla("galletas", "distancia_al_extremo_mm")?.min?;
        let separacion = self.regla("galletas", "separacion_mm")?.max?;
        let entre_puntas = piezas.largo_contacto - 2.0 * margen;
        let cantidad = if entre_puntas <= 0.0 {
            1
        } else {
            (entre_puntas / separacion).ceil() as u32 + 1
        };
        Some(Parametros::Galletas {
            cantidad,
            margen,
            largo: medidas[0],
            ancho: medidas[1],
            espesor: ancho_ranura.max(medidas[2]),
            profundidad,
        })
    }

    /// Horquilla: la espiga de un tercio del espesor (Fairham), al medio mm.
    fn propuesta_horquilla(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let fraccion = self.regla("horquilla", "espiga_espesor_fraccion")?.min?;
        Some(Parametros::Horquilla {
            espesor_espiga: al_medio_mm(piezas.espesor_entrante * fraccion),
            invertir: false,
        })
    }

    /// Dedos de la mitad del espesor (Rodriguez).
    fn propuesta_dedos(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let fraccion = self
            .regla("union_dedos", "dedo_ancho_fraccion_espesor")?
            .valor?;
        Some(Parametros::Dedos {
            ancho_dedo: al_medio_mm(piezas.espesor_base.max(piezas.espesor_entrante) * fraccion),
            invertir: false,
        })
    }

    /// Cola de milano: pendiente de 1 en 8 (Fairham) y, en la ciega, el solape de 1/4"
    /// (Fairham). Cuántas colas y el ancho de los pines no tienen dato: criterio del
    /// proyecto, una cola cada tres espesores de la tabla de las colas y pines de medio
    /// espesor en su lado angosto.
    fn propuesta_cola_milano(&self, piezas: &PiezasDeLaUnion, ciega: bool) -> Option<Parametros> {
        let id = if ciega {
            "cola_milano_ciega"
        } else {
            "cola_milano_pasante"
        };
        let pendiente = self.regla(id, "pendiente")?.min?;
        let solape = if ciega {
            self.regla(id, "solape_frente_mm")?.valor?
        } else {
            0.0
        };
        let espesor = piezas.espesor_base;
        let cantidad =
            ((piezas.largo_contacto / (espesor * COLAS_CADA_ESPESORES)).round() as u32).max(1);
        Some(Parametros::ColaMilano {
            ciega,
            pendiente,
            cantidad,
            ancho_pin: al_medio_mm(espesor / 2.0),
            solape,
            invertir: false,
        })
    }

    /// Cola deslizante: pendiente de 1 en 8 (Fairham). La profundidad sale de cuánto está
    /// metido el estante; la boca, para que en el fondo la cola tenga todo el espesor del
    /// estante (criterio del proyecto).
    fn propuesta_cola_deslizante(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let pendiente = self.regla("cola_milano_deslizante", "pendiente")?.min?;
        let boca = piezas.espesor_entrante - 2.0 * piezas.profundidad * pendiente;
        (boca > 0.0).then(|| Parametros::ColaDeslizante {
            pendiente,
            boca: (boca * 10.0).round() / 10.0,
        })
    }

    /// Inglete con lengüeta: de un tercio del espesor (Rodriguez) y tan ancha como el
    /// espesor (Rodriguez: no más ancha que eso).
    fn propuesta_inglete_lengueta(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let e = piezas.espesor_entrante;
        let fraccion = self
            .regla("inglete_lengueta", "lengueta_espesor_fraccion")?
            .valor?;
        let ancho = self
            .regla("lengueta_suelta", "lengueta_ancho_max_fraccion_espesor")?
            .valor?;
        Some(Parametros::IngleteLengueta {
            espesor: al_medio_mm(e * fraccion),
            ancho: al_medio_mm(e * ancho),
        })
    }

    /// Estaquillas de 1/8" (Woodsmith), con el corte hasta 1/8" de la esquina de adentro
    /// (Woodcraft). Cuántas y dónde no tiene dato: criterio del proyecto, dos, a un
    /// espesor de cada punta.
    fn propuesta_inglete_estaquillas(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        Some(Parametros::IngleteEstaquillas {
            cantidad: CANTIDAD_INICIAL,
            margen: piezas.espesor_entrante,
            espesor: self
                .regla("inglete_estaquillas", "espesor_estaquilla_mm")?
                .valor?,
            al_interior: self
                .regla("inglete_estaquillas", "distancia_al_interior_mm")?
                .valor?,
        })
    }

    /// Profundidad de un agujero del sistema 32: el dato, o lo que entra el perno soporte.
    fn profundidad_sistema_32(&self) -> Option<f64> {
        self.sistema_32
            .profundidad_mm
            .valor
            .or(self.soporte_estante.perno_largo_mm.valor)
    }

    /// El codo y la cota C para lo que cubre la puerta (Blum, con placa de altura 0):
    /// el codo cuyo rango de solape incluye `cubre`, y C = cubre − distancia fija. Si
    /// ninguno lo incluye, el de rango más cercano, con C dentro de lo que admite.
    pub fn codo_para(&self, cubre: f64) -> Option<(u32, f64)> {
        let b = &self.bisagra_cazoleta;
        let rango_c = &b.distancia_c_canto_a_cazoleta_mm;
        let (c_min, c_max) = (rango_c.min?, rango_c.max?);
        let fuera = |codo: &Codo| -> Option<f64> {
            let (min, max) = (codo.cubre_canto_mm.min?, codo.cubre_canto_mm.max?);
            Some(if cubre < min {
                min - cubre
            } else if cubre > max {
                cubre - max
            } else {
                0.0
            })
        };
        let codo = b
            .codos
            .iter()
            .filter_map(|c| Some((c, fuera(c)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        let grados = codo.id.strip_prefix("codo_")?.parse().ok()?;
        let c = (cubre - codo.distancia_fija_mm.valor?).clamp(c_min, c_max);
        Some((grados, c))
    }

    /// Bisagras de cazoleta (Blum):
    /// - el codo y la cota C según lo que cubre la puerta (ver [`Self::codo_para`]);
    /// - la cantidad según el alto de la puerta («Hinges per door»);
    /// - cazoleta de Ø 35 × 13; la base en dos agujeros del sistema 32, a 37 mm del frente
    ///   y a 32 mm entre sí;
    /// - las de las puntas a 100 mm de los extremos: criterio del proyecto, Blum no da un
    ///   número (solo que la distancia entre las de las puntas no sea menor que el ancho).
    fn propuesta_bisagras(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let b = &self.bisagra_cazoleta;
        let (codo, distancia_c) = self.codo_para(piezas.cubre)?;
        let filas: Vec<(f64, u32)> = b
            .cantidad_por_alto
            .iter()
            .filter_map(|f| Some((f.hasta_mm.max.or(f.hasta_mm.valor)?, f.cantidad)))
            .collect();
        let cantidad = filas
            .iter()
            .find(|(hasta, _)| piezas.largo_contacto <= *hasta)
            .or(filas.last())
            .map(|(_, n)| *n)?;
        Some(Parametros::Bisagras {
            cantidad,
            margen: MARGEN_BISAGRAS_MM,
            codo,
            distancia_c,
            diametro_cazoleta: b.cazoleta_diametro_mm.valor?,
            profundidad_cazoleta: b.cazoleta_profundidad_mm.valor?,
            diametro_base: b.base.diametro_agujero_mm.valor?,
            profundidad_base: self.profundidad_sistema_32()?,
            retiro_base: b.base.retiro_desde_frente_mm.valor?,
            separacion_base: b.base.separacion_agujeros_mm.valor?,
            apertura: self.apertura_propuesta().map(f64::to_radians),
        })
    }

    /// El peso máximo de una puerta (kg) con `cantidad` bisagras, según «Hinges per door»
    /// de Blum: el de la fila con más bisagras que no pase de `cantidad`. `None` sin datos
    /// (o con menos bisagras que la primera fila).
    pub fn peso_max_puerta_kg(&self, cantidad: u32) -> Option<f64> {
        self.bisagra_cazoleta
            .cantidad_por_alto
            .iter()
            .filter(|f| f.cantidad <= cantidad)
            .filter_map(|f| Some((f.cantidad, f.peso_max_kg.valor_o_centro()?)))
            .max_by_key(|(n, _)| *n)
            .map(|(_, kg)| kg)
    }

    /// La carga que aguanta un par de correderas telescópicas (kg), según el fabricante.
    pub fn carga_correderas_kg(&self) -> Option<f64> {
        self.correderas.telescopicas.carga_kg.valor_o_centro()
    }

    /// Los ángulos de apertura de bisagra que hay en los datos (grados, de menor a mayor).
    pub fn aperturas_bisagra(&self) -> Vec<f64> {
        let mut v: Vec<f64> = self
            .bisagra_cazoleta
            .aperturas_grados
            .iter()
            .filter_map(|d| d.valor)
            .collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    }

    /// La apertura que se propone: 110° si está en los datos (la bisagra estándar de la
    /// línea CLIP top de Blum), si no la más chica (criterio del proyecto: abrir de menos
    /// es lo que menos choca). `None` si no hay datos.
    pub fn apertura_propuesta(&self) -> Option<f64> {
        let v = self.aperturas_bisagra();
        v.iter()
            .copied()
            .find(|a| (*a - 110.0).abs() < 1e-9)
            .or_else(|| v.first().copied())
    }

    /// Corredera telescópica (Accuride 3832): el largo comercial más largo que entra en
    /// el costado, el alto de la corredera y 3,2 mm de retroceso. Los tornillos van en
    /// agujeros del sistema 32 del lateral (tornillos Euro de 6 mm en Ø 5), el primero a
    /// 37 mm del frente y después cada 32.
    fn propuesta_correderas(&self, piezas: &PiezasDeLaUnion) -> Option<Parametros> {
        let t = &self.correderas.telescopicas;
        let retroceso = t.retroceso_frente_interior_mm.valor?;
        let largo = t
            .largos_mm
            .iter()
            .filter_map(|l| l.valor)
            .filter(|l| *l + retroceso <= piezas.largo_contacto)
            .max_by(f64::total_cmp)?;
        Some(Parametros::Correderas {
            largo,
            alto: t.alto_mm.valor?,
            retroceso,
            diametro: self.sistema_32.diametro_mm.valor?,
            profundidad: self.profundidad_sistema_32()?,
            retiro_primer: self.sistema_32.retiro_desde_frente_mm.valor?,
            paso: self.sistema_32.paso_mm.valor?,
        })
    }

    /// Caja y espiga: la espiga de 1/3 del espesor de la pieza que entra (redondeada al
    /// medio milímetro) y, en la ciega, la caja 1,6 mm más profunda que la espiga
    /// (el mínimo de la holgura del fondo).
    fn propuesta_caja_espiga(&self, piezas: &PiezasDeLaUnion, pasante: bool) -> Option<Parametros> {
        let id = if pasante {
            "caja_espiga_pasante"
        } else {
            "caja_espiga_ciega"
        };
        let fraccion = self.regla(id, "espiga_espesor_fraccion")?.valor?;
        let espesor_espiga = (piezas.espesor_entrante * fraccion * 2.0).round() / 2.0;
        let holgura_fondo = if pasante {
            0.0
        } else {
            self.regla(id, "holgura_fondo_caja_mm")?.min?
        };
        Some(Parametros::CajaEspiga {
            pasante,
            espesor_espiga,
            holgura_fondo,
        })
    }

    /// Media madera: a cada pieza se le saca la mitad del espesor en el cruce.
    fn propuesta_media_madera(&self, forma: FormaMediaMadera) -> Option<Parametros> {
        let id = match forma {
            FormaMediaMadera::Esquina => "media_madera_esquina",
            FormaMediaMadera::T => "media_madera_t",
            FormaMediaMadera::Cruz => "media_madera_cruz",
        };
        Some(Parametros::MediaMadera {
            forma,
            fraccion: self.regla(id, "rebaje_fraccion_espesor")?.valor?,
            invertir: false,
        })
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

    /// El agujero que deja el cuerpo del confirmat en la pieza que atraviesa (mm). Una pieza
    /// más fina que eso no lo puede llevar.
    pub fn cuerpo_confirmat_mm(&self) -> Option<f64> {
        self.tornillos
            .iter()
            .find(|t| t.tipo == "confirmat")?
            .mecha_escalonada
            .as_ref()?
            .cuerpo_mm
            .valor
    }

    fn propuesta_confirmat(&self, piezas: &PiezasDeLaUnion, margen: f64) -> Option<Parametros> {
        let t = self.tornillos.iter().find(|t| t.tipo == "confirmat")?;
        let mecha = t.mecha_escalonada.as_ref()?;
        let largo = t.largo_mm.valor?;
        if largo <= piezas.espesor_base {
            return None;
        }
        // Criterio del proyecto (no es un dato de fábrica): el confirmat es para unir
        // placas. Una pieza más fina que el agujero de su cuerpo (por ejemplo, un fondo
        // de 3 mm) no tiene dónde alojar la cabeza: va con tornillos comunes.
        if piezas.espesor_base < self.cuerpo_confirmat_mm()? {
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
            largo_contacto: 700.0,
            cubre: 0.0,
            profundidad: 0.0,
        }
    }

    #[test]
    fn codo_segun_lo_que_cubre_la_puerta() {
        // Blum: solape = distancia fija + C (placa 0). Codo 0: fija 11, cubre 14–18;
        // codo 9: fija 1,5, cubre 4,5–8,5; codo 18: fija −7, cubre −4–0.
        let d = datos();
        // Puerta que cubre 18 (todo el canto de un lateral de 18): codo 0, C = 18 − 11 = 7.
        assert_eq!(d.codo_para(18.0), Some((0, 7.0)));
        // Dos puertas sobre un lateral de 18, 8 cada una: codo 9, C = 8 − 1,5 = 6,5.
        assert_eq!(d.codo_para(8.0), Some((9, 6.5)));
        // Puerta interior con 2 de luz (cubre −2): codo 18, C = −2 + 7 = 5.
        assert_eq!(d.codo_para(-2.0), Some((18, 5.0)));
        // 25 no entra en ningún codo: el más cercano es el 0, con C en su tope de 7.
        assert_eq!(d.codo_para(25.0), Some((0, 7.0)));
    }

    #[test]
    fn bisagras_segun_el_alto_de_la_puerta() {
        // «Hinges per door» de Blum: hasta 1016 mm, 2; hasta 1524, 3.
        let d = datos();
        let cantidad = |alto: f64| {
            let piezas = PiezasDeLaUnion {
                largo_contacto: alto,
                cubre: 18.0,
                ..placas(18.0, TipoMaterial::Tablero)
            };
            match d.propuesta(TipoUnion::Bisagras, &piezas) {
                Some(Parametros::Bisagras { cantidad, .. }) => cantidad,
                otra => panic!("{otra:?}"),
            }
        };
        assert_eq!(cantidad(700.0), 2);
        assert_eq!(cantidad(1016.0), 2);
        assert_eq!(cantidad(1200.0), 3);
        // El peso que aguantan: 2 bisagras, 6,8 kg (15 lb); 3, 13,6; con 1 no hay dato.
        assert_eq!(d.peso_max_puerta_kg(2), Some(6.8));
        assert_eq!(d.peso_max_puerta_kg(3), Some(13.6));
        assert_eq!(d.peso_max_puerta_kg(9), Some(27.2));
        assert_eq!(d.peso_max_puerta_kg(1), None);
        // Accuride 3832: 100 lb (45,5 kg) el par.
        assert_eq!(d.carga_correderas_kg(), Some(45.5));
        let piezas = PiezasDeLaUnion {
            cubre: 18.0,
            ..placas(18.0, TipoMaterial::Tablero)
        };
        let Some(Parametros::Bisagras {
            codo,
            distancia_c,
            diametro_cazoleta,
            profundidad_cazoleta,
            retiro_base,
            separacion_base,
            diametro_base,
            ..
        }) = d.propuesta(TipoUnion::Bisagras, &piezas)
        else {
            panic!("hay propuesta")
        };
        assert_eq!((codo, distancia_c), (0, 7.0));
        assert_eq!((diametro_cazoleta, profundidad_cazoleta), (35.0, 13.0));
        assert_eq!(
            (retiro_base, separacion_base, diametro_base),
            (37.0, 32.0, 5.0)
        );
    }

    #[test]
    fn corredera_del_largo_que_entra() {
        // Costado de 380: entra la de 350 (350 + 3,2 de retroceso ≤ 380), no la de 400.
        let piezas = PiezasDeLaUnion {
            largo_contacto: 380.0,
            ..placas(18.0, TipoMaterial::Tablero)
        };
        let Some(Parametros::Correderas {
            largo,
            alto,
            retroceso,
            diametro,
            retiro_primer,
            paso,
            ..
        }) = datos().propuesta(TipoUnion::Correderas, &piezas)
        else {
            panic!("hay propuesta")
        };
        assert_eq!((largo, alto, retroceso), (350.0, 45.7, 3.2));
        assert_eq!((diametro, retiro_primer, paso), (5.0, 37.0, 32.0));
    }

    #[test]
    fn espiga_de_un_tercio() {
        // Travesaño de 22: espiga de 22 × 0,333 = 7,33, redondeada al medio mm: 7,5;
        // la caja ciega 1,6 más honda que la espiga, la pasante sin holgura.
        let d = datos();
        let p = placas(22.0, TipoMaterial::MaderaDura);
        assert!(matches!(
            d.propuesta(TipoUnion::CajaEspigaCiega, &p),
            Some(Parametros::CajaEspiga { pasante: false, espesor_espiga, holgura_fondo })
                if espesor_espiga == 7.5 && holgura_fondo == 1.6
        ));
        assert!(matches!(
            d.propuesta(TipoUnion::CajaEspigaPasante, &p),
            Some(Parametros::CajaEspiga { pasante: true, holgura_fondo, .. })
                if holgura_fondo == 0.0
        ));
        assert!(matches!(
            d.propuesta(TipoUnion::MediaMaderaCruz, &p),
            Some(Parametros::MediaMadera { forma: FormaMediaMadera::Cruz, fraccion, invertir: false })
                if fraccion == 0.5
        ));
    }

    #[test]
    fn galletas_segun_el_espesor_y_el_largo() {
        // Placa de 18: entra la 20 (espesor mínimo 15), 56 × 23 × 4 en ranura de 12,3.
        // Contacto de 700: puntas a 51, quedan 598 entre ellas; cada 254 como mucho:
        // 598 / 254 = 2,35 → 3 espacios → 4 galletas.
        let d = datos();
        let p = placas(18.0, TipoMaterial::Tablero);
        assert!(matches!(
            d.propuesta(TipoUnion::Galletas, &p),
            Some(Parametros::Galletas { cantidad: 4, margen, largo, ancho, espesor, profundidad })
                if margen == 51.0 && largo == 56.0 && ancho == 23.0 && espesor == 4.0
                    && profundidad == 12.3
        ));
        // Placa de 10: solo la 0 (espesor mínimo 9).
        let p = placas(10.0, TipoMaterial::Tablero);
        assert!(matches!(
            d.propuesta(TipoUnion::Galletas, &p),
            Some(Parametros::Galletas { largo, profundidad, .. }) if largo == 47.0 && profundidad == 8.0
        ));
        // Placa de 6: ninguna.
        assert!(
            d.propuesta(TipoUnion::Galletas, &placas(6.0, TipoMaterial::Tablero))
                .is_none()
        );
    }

    #[test]
    fn ensambles_de_macizo_de_22() {
        let d = datos();
        let p = placas(22.0, TipoMaterial::MaderaDura);
        // Lengüeta: 22 / 3 = 7,33 → 7,5, con 1,6 de holgura de fondo.
        assert!(matches!(
            d.propuesta(TipoUnion::RanuraLengueta, &p),
            Some(Parametros::RanuraLengueta { espesor_lengueta, holgura_fondo })
                if espesor_lengueta == 7.5 && holgura_fondo == 1.6
        ));
        // Lengüeta suelta: 7,5 de espesor; Fairham 22,2, y en la cara hasta 2/3 de 22 =
        // 14,67 (ancho 29,3): queda 22,2 → 22 al medio mm para abajo.
        assert!(matches!(
            d.propuesta(TipoUnion::LenguetaSuelta, &p),
            Some(Parametros::LenguetaSuelta { espesor, ancho }) if espesor == 7.5 && ancho == 22.0
        ));
        // Horquilla: espiga de 7,5. Dedos: 11.
        assert!(matches!(
            d.propuesta(TipoUnion::Horquilla, &p),
            Some(Parametros::Horquilla { espesor_espiga, invertir: false }) if espesor_espiga == 7.5
        ));
        assert!(matches!(
            d.propuesta(TipoUnion::UnionDedos, &p),
            Some(Parametros::Dedos { ancho_dedo, .. }) if ancho_dedo == 11.0
        ));
        // Cola de milano en un contacto de 700: 700 / (3 × 22) = 10,6 → 11 colas, pines
        // de 11, pendiente 1:8; la ciega con solape de 6,35.
        assert!(matches!(
            d.propuesta(TipoUnion::ColaMilanoPasante, &p),
            Some(Parametros::ColaMilano { ciega: false, pendiente, cantidad: 11, ancho_pin, solape, .. })
                if pendiente == 0.125 && ancho_pin == 11.0 && solape == 0.0
        ));
        assert!(matches!(
            d.propuesta(TipoUnion::ColaMilanoCiega, &p),
            Some(Parametros::ColaMilano { ciega: true, solape, .. }) if solape == 6.35
        ));
        // Deslizante metida 7 mm: boca = 22 − 2 × 7 × 0,125 = 20,25 → 20,3.
        let metida = PiezasDeLaUnion {
            profundidad: 7.0,
            ..p
        };
        assert!(matches!(
            d.propuesta(TipoUnion::ColaMilanoDeslizante, &metida),
            Some(Parametros::ColaDeslizante { pendiente, boca }) if pendiente == 0.125 && boca == 20.3
        ));
        // Inglete con lengüeta: 7,5 × 22. Con estaquillas: dos de 3,2, a 22 de las puntas.
        assert!(matches!(
            d.propuesta(TipoUnion::IngleteLengueta, &p),
            Some(Parametros::IngleteLengueta { espesor, ancho }) if espesor == 7.5 && ancho == 22.0
        ));
        assert!(matches!(
            d.propuesta(TipoUnion::IngleteEstaquillas, &p),
            Some(Parametros::IngleteEstaquillas { cantidad: 2, margen, espesor, al_interior })
                if margen == 22.0 && espesor == 3.2 && al_interior == 3.2
        ));
    }

    #[test]
    fn todas_las_uniones_tienen_datos_y_propuesta() {
        let d = datos();
        let p = placas(18.0, TipoMaterial::MaderaDura);
        for tipo in TipoUnion::TODAS {
            assert!(d.ensamble(tipo.clave()).is_some(), "{tipo:?} sin datos");
            if let Some(par) = d.propuesta(tipo, &p) {
                assert_eq!(par.tipo(), tipo);
                assert!(par.son_validos(), "{tipo:?}: {par:?}");
            }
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
