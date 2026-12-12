//! Plantillas (ESPECIFICACION 3.4): muebles ya hechos que se arman con unas pocas medidas.
//!
//! Cada plantilla es un JSON en `data/plantillas/` con sus medidas (valor por defecto,
//! rango y fuente). La geometría la arma el código de cada una ([`armar`]): piezas
//! normales y editables, con sus uniones y herrajes ya puestos. No queda nada paramétrico
//! en vivo: después de armado, el mueble se edita como cualquier otro.
//!
//! Ningún valor se inventa: si un dato no tiene fuente, el JSON lo trae en `null` y el
//! asistente le pide la medida al usuario.

mod macizo;
mod placa;

use std::collections::BTreeMap;

use glam::DVec3;
use serde::Deserialize;

use crate::carga::Anclaje;
use crate::herrajes::{DatosHerrajes, ErrorDatos, PiezasDeLaUnion};
use crate::material::IdMaterial;
use crate::pieza::{IdPieza, Pieza};
use crate::proyecto::Proyecto;
use crate::union::{Parametros, TipoUnion, Union};

/// Los archivos de `data/plantillas/` incluidos en la app, en el orden del menú: los de
/// placa y después los de macizo.
const ARCHIVOS: &[(&str, &str)] = &[
    (
        "bajo_mesada.json",
        include_str!("../../../../data/plantillas/bajo_mesada.json"),
    ),
    (
        "alacena.json",
        include_str!("../../../../data/plantillas/alacena.json"),
    ),
    (
        "cajonera.json",
        include_str!("../../../../data/plantillas/cajonera.json"),
    ),
    (
        "placard.json",
        include_str!("../../../../data/plantillas/placard.json"),
    ),
    (
        "rack_tv.json",
        include_str!("../../../../data/plantillas/rack_tv.json"),
    ),
    (
        "escritorio.json",
        include_str!("../../../../data/plantillas/escritorio.json"),
    ),
    (
        "cama_una_plaza.json",
        include_str!("../../../../data/plantillas/cama_una_plaza.json"),
    ),
    (
        "mesa.json",
        include_str!("../../../../data/plantillas/mesa.json"),
    ),
    (
        "banco.json",
        include_str!("../../../../data/plantillas/banco.json"),
    ),
    (
        "taburete.json",
        include_str!("../../../../data/plantillas/taburete.json"),
    ),
    (
        "silla_simple.json",
        include_str!("../../../../data/plantillas/silla_simple.json"),
    ),
    (
        "mesa_de_luz.json",
        include_str!("../../../../data/plantillas/mesa_de_luz.json"),
    ),
    (
        "biblioteca.json",
        include_str!("../../../../data/plantillas/biblioteca.json"),
    ),
    (
        "escalera_3_peldanos.json",
        include_str!("../../../../data/plantillas/escalera_3_peldanos.json"),
    ),
    (
        "caja_con_tapa.json",
        include_str!("../../../../data/plantillas/caja_con_tapa.json"),
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPlantilla {
    Placa,
    Macizo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Unidad {
    #[serde(rename = "mm")]
    Mm,
    #[serde(rename = "cantidad")]
    Cantidad,
    #[serde(rename = "grados")]
    Grados,
}

/// Una medida de la plantilla, con su fuente.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Parametro {
    pub id: String,
    pub nombre: String,
    pub valor: Option<f64>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    pub unidad: Unidad,
    #[serde(default)]
    pub fuente: Option<String>,
    #[serde(default)]
    pub tipo_fuente: Option<String>,
    #[serde(default)]
    pub nota: Option<String>,
    /// Se puede dejar vacía: la plantilla arma otra cosa sin ella (por ejemplo, el fondo
    /// atornillado atrás en vez de en ranura).
    #[serde(default)]
    pub opcional: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Plantilla {
    pub id: String,
    pub nombre: String,
    pub tipo: TipoPlantilla,
    #[serde(default)]
    pub descripcion: String,
    pub parametros: Vec<Parametro>,
}

#[derive(Deserialize)]
struct ArchivoPlantilla {
    version_esquema: u32,
    #[serde(flatten)]
    plantilla: Plantilla,
}

/// Las medidas elegidas, por id de parámetro.
pub type Valores = BTreeMap<String, f64>;

/// Por qué no se pudo armar.
#[derive(Clone, Debug, PartialEq)]
pub enum ErrorPlantilla {
    /// Falta el valor de un parámetro (no tiene valor por defecto y no se escribió).
    Falta(String),
    /// Fuera del rango del JSON.
    FueraDeRango {
        id: String,
        min: Option<f64>,
        max: Option<f64>,
    },
    /// Una cantidad que no es un entero (o es negativa).
    NoEntero(String),
    /// Las medidas no dejan lugar para las piezas (por ejemplo, el zócalo más alto que el
    /// mueble). Dice qué no entra.
    NoEntra(NoEntra),
    /// Faltan datos de herrajes para proponer una unión.
    SinHerraje(TipoUnion),
    /// No hay código para esa plantilla.
    SinArmar(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoEntra {
    /// El ancho no deja lugar entre los laterales.
    Ancho,
    /// El alto no deja lugar entre el zócalo y el techo.
    Alto,
    /// La profundidad no deja lugar para el fondo.
    Profundidad,
    /// Las puertas quedan sin ancho con esa luz.
    Puertas,
    /// Harían falta más de dos puertas: hay que dividirlo en dos módulos.
    DemasiadoAncho,
    /// Los cajones quedan más bajos que la corredera, o sin lugar.
    Cajones,
    /// El barral queda fuera del hueco entre el piso y el techo.
    Barral,
    /// La cabecera queda más baja que el borde de los laterales.
    Cabecera,
    /// La espiga no entra en la pata: el retiro y el espesor del faldón (o del
    /// travesaño) se comen la pata, o la tabla es muy fina para la caja.
    Espiga,
    /// Los estantes no entran entre la base y el techo con esa separación.
    Estantes,
}

impl Plantilla {
    pub fn desde_json(texto: &str, archivo: &'static str) -> Result<Self, ErrorDatos> {
        let a: ArchivoPlantilla = serde_json::from_str(texto).map_err(|e| ErrorDatos::Formato {
            archivo,
            detalle: e.to_string(),
        })?;
        if a.version_esquema != 1 {
            return Err(ErrorDatos::Version {
                archivo,
                version: a.version_esquema,
            });
        }
        Ok(a.plantilla)
    }

    pub fn parametro(&self, id: &str) -> Option<&Parametro> {
        self.parametros.iter().find(|p| p.id == id)
    }

    /// Los valores por defecto (los que tienen fuente).
    pub fn valores_por_defecto(&self) -> Valores {
        self.parametros
            .iter()
            .filter_map(|p| p.valor.map(|v| (p.id.clone(), v)))
            .collect()
    }

    /// Revisa que estén todas las medidas, dentro de su rango, y las cantidades enteras.
    pub fn validar(&self, valores: &Valores) -> Result<(), ErrorPlantilla> {
        for p in &self.parametros {
            let Some(&v) = valores.get(&p.id) else {
                if p.opcional {
                    continue;
                }
                return Err(ErrorPlantilla::Falta(p.id.clone()));
            };
            if !v.is_finite() {
                return Err(ErrorPlantilla::Falta(p.id.clone()));
            }
            if p.unidad == Unidad::Cantidad && (v.fract() != 0.0 || v < 0.0) {
                return Err(ErrorPlantilla::NoEntero(p.id.clone()));
            }
            if p.min.is_some_and(|m| v < m) || p.max.is_some_and(|m| v > m) {
                return Err(ErrorPlantilla::FueraDeRango {
                    id: p.id.clone(),
                    min: p.min,
                    max: p.max,
                });
            }
        }
        Ok(())
    }
}

/// Todas las plantillas incluidas. Si un archivo está roto, el error dice cuál.
pub fn incluidas() -> Result<Vec<Plantilla>, ErrorDatos> {
    ARCHIVOS
        .iter()
        .map(|(archivo, texto)| Plantilla::desde_json(texto, archivo))
        .collect()
}

/// Un mueble armado, listo para entrar al proyecto: piezas con ids ya reservados, sus
/// uniones, los frentes (para ponerles tiradores) y el nombre del grupo.
#[derive(Clone, Debug)]
pub struct Mueble {
    pub nombre: String,
    pub piezas: Vec<Pieza>,
    pub uniones: Vec<Union>,
    pub frentes: Vec<IdPieza>,
    /// Los fondos (placa fina): la app les pone el material de fondos si lo hay.
    pub fondos: Vec<IdPieza>,
    /// Anclajes a la pared (una alacena va colgada).
    pub anclajes: Vec<Anclaje>,
}

/// Arma el mueble de la plantilla con estas medidas, con su esquina de abajo, adelante y a
/// la izquierda en `origen`. Reserva los ids en el proyecto (sin cambiarlo).
pub fn armar(
    plantilla: &Plantilla,
    valores: &Valores,
    material: &IdMaterial,
    herrajes: &DatosHerrajes,
    proyecto: &mut Proyecto,
    origen: DVec3,
) -> Result<Mueble, ErrorPlantilla> {
    plantilla.validar(valores)?;
    let v = |id: &str| valores.get(id).copied().unwrap_or(f64::NAN);
    let mut armado = match plantilla.id.as_str() {
        "bajo_mesada" => placa::bajo_mesada(&v, herrajes)?,
        "alacena" => placa::alacena(&v, herrajes)?,
        "cajonera" => placa::cajonera(&v, herrajes)?,
        "placard" => placa::placard(&v, herrajes)?,
        "rack_tv" => placa::rack_tv(&v, herrajes)?,
        "escritorio" => placa::escritorio(&v, herrajes)?,
        "cama_una_plaza" => placa::cama_una_plaza(&v, herrajes)?,
        "mesa" => macizo::mesa(&v, herrajes)?,
        "banco" => macizo::banco(&v, herrajes)?,
        "taburete" => macizo::taburete(&v, herrajes)?,
        "silla_simple" => macizo::silla(&v, herrajes)?,
        "mesa_de_luz" => macizo::mesa_de_luz(&v, herrajes)?,
        "biblioteca" => macizo::biblioteca(&v, herrajes)?,
        "escalera_3_peldanos" => macizo::escalera(&v, herrajes)?,
        "caja_con_tapa" => macizo::caja_con_tapa(&v, herrajes)?,
        otro => return Err(ErrorPlantilla::SinArmar(otro.to_owned())),
    };
    // Las piezas con su id y en su lugar; las uniones, con los ids nuevos.
    let mut ids = Vec::new();
    let mut piezas = Vec::new();
    for c in &armado.cajas {
        let id = proyecto.reservar_id();
        ids.push(id);
        let mut p = Pieza::desde_caja(
            id,
            origen + c.origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            c.tam,
            material.clone(),
        )
        .ok_or(ErrorPlantilla::NoEntra(c.si_no_entra))?;
        p.nombre = c.nombre.clone();
        piezas.push(p);
    }
    let mut uniones = Vec::new();
    for (a, b, parametros) in armado.uniones.drain(..) {
        let (Some(&a), Some(&b)) = (ids.get(a), ids.get(b)) else {
            continue;
        };
        uniones.push(Union {
            id: proyecto.reservar_id_union(),
            piezas: [a, b],
            parametros,
            posiciones: None,
        });
    }
    let con_id = |indices: &[usize]| {
        indices
            .iter()
            .filter_map(|i| ids.get(*i).copied())
            .collect()
    };
    let anclajes = armado
        .anclajes
        .iter()
        .filter_map(|(i, punto)| {
            let pieza = piezas.get(*i)?;
            let caja = armado.cajas.get(*i)?;
            Some(Anclaje {
                id: proyecto.reservar_id_anclaje(),
                pieza: *ids.get(*i)?,
                local: pieza.transformacion.invertir(origen + caja.origen + *punto),
            })
        })
        .collect();
    Ok(Mueble {
        nombre: plantilla.nombre.clone(),
        piezas,
        uniones,
        frentes: con_id(&armado.frentes),
        fondos: con_id(&armado.fondos),
        anclajes,
    })
}

/// Una pieza de la plantilla, antes de tener id: caja alineada con los ejes.
struct Caja {
    nombre: String,
    origen: DVec3,
    tam: [f64; 3],
    /// Qué decir si la caja no se puede crear (alguna medida nula o negativa).
    si_no_entra: NoEntra,
}

/// Lo que arma cada plantilla: cajas, uniones entre índices de cajas, frentes, fondos y
/// anclajes (índice de la caja y el punto desde su esquina, en los ejes del mundo).
#[derive(Default)]
struct Armado {
    cajas: Vec<Caja>,
    uniones: Vec<(usize, usize, Parametros)>,
    frentes: Vec<usize>,
    fondos: Vec<usize>,
    anclajes: Vec<(usize, DVec3)>,
}

fn propuesta(
    herrajes: &DatosHerrajes,
    tipo: TipoUnion,
    piezas: &PiezasDeLaUnion,
) -> Result<Parametros, ErrorPlantilla> {
    herrajes
        .propuesta(tipo, piezas)
        .ok_or(ErrorPlantilla::SinHerraje(tipo))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una plantilla de prueba con valores redondos (no son los datos con fuentes).
    pub(crate) const BAJO_MESADA_PRUEBA: &str = r#"{
        "version_esquema": 1,
        "id": "bajo_mesada",
        "nombre": "Módulo bajo mesada",
        "tipo": "placa",
        "descripcion": "Prueba",
        "parametros": [
            {"id": "ancho", "nombre": "Ancho", "valor": 800, "min": 300, "max": 1200, "unidad": "mm"},
            {"id": "alto", "nombre": "Alto", "valor": 720, "unidad": "mm"},
            {"id": "profundidad", "nombre": "Profundidad", "valor": 560, "unidad": "mm"},
            {"id": "alto_zocalo", "nombre": "Zócalo", "valor": 100, "unidad": "mm"},
            {"id": "alto_mesada_total", "nombre": "Mesada", "valor": 900, "unidad": "mm"},
            {"id": "espesor_placa", "nombre": "Placa", "valor": 18, "unidad": "mm"},
            {"id": "espesor_fondo", "nombre": "Fondo", "valor": 3, "unidad": "mm"},
            {"id": "luz_puertas", "nombre": "Luz", "valor": 2, "unidad": "mm"},
            {"id": "estantes", "nombre": "Estantes", "valor": 1, "unidad": "cantidad"},
            {"id": "ancho_maximo_puerta", "nombre": "Puerta máx.", "valor": 600, "unidad": "mm"},
            {"id": "profundidad_ranura_fondo", "nombre": "Ranura", "valor": null, "unidad": "mm", "opcional": true},
            {"id": "retiro_fondo", "nombre": "Retiro", "valor": null, "unidad": "mm", "opcional": true}
        ]
    }"#;

    fn plantilla() -> Plantilla {
        Plantilla::desde_json(BAJO_MESADA_PRUEBA, "prueba").unwrap_or_else(|e| panic!("{e:?}"))
    }

    /// Con el fondo en ranura (valores de prueba, no son datos).
    fn valores_ranura() -> Valores {
        let mut v = plantilla().valores_por_defecto();
        v.insert("profundidad_ranura_fondo".into(), 8.0);
        v.insert("retiro_fondo".into(), 10.0);
        v
    }

    fn armar_con(v: &Valores) -> Result<Mueble, ErrorPlantilla> {
        armar(
            &plantilla(),
            v,
            &IdMaterial::from("melamina"),
            &herrajes(),
            &mut Proyecto::nuevo(),
            DVec3::ZERO,
        )
    }

    fn caja(m: &Mueble, nombre: &str) -> (DVec3, DVec3) {
        m.piezas
            .iter()
            .find(|p| p.nombre == nombre)
            .map(Pieza::caja_envolvente)
            .unwrap_or_else(|| panic!("falta {nombre}"))
    }

    fn cerca(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} ≠ {b}");
    }

    fn herrajes() -> DatosHerrajes {
        DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e:?}"))
    }

    /// Todos los archivos de `data/plantillas/` se leen (también los que todavía no tienen
    /// código), y cada medida con valor tiene fuente o una nota que explique de dónde sale.
    #[test]
    fn se_leen_todas_las_plantillas_de_los_datos() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/plantillas");
        let mut n = 0;
        for entrada in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{e}")) {
            let ruta = entrada.unwrap_or_else(|e| panic!("{e}")).path();
            let texto = std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("{e}"));
            let p = Plantilla::desde_json(&texto, "prueba")
                .unwrap_or_else(|e| panic!("{}: {e:?}", ruta.display()));
            for q in &p.parametros {
                assert!(
                    q.valor.is_none() || q.fuente.is_some() || q.nota.is_some(),
                    "{}: {} sin fuente ni nota",
                    p.id,
                    q.id
                );
            }
            n += 1;
        }
        assert_eq!(n, 15);
        assert!(incluidas().is_ok_and(|v| v.iter().any(|p| p.id == "bajo_mesada")));
    }

    #[test]
    fn sin_valor_falta_y_fuera_de_rango_no_se_arma() {
        let p = plantilla();
        let mut v = p.valores_por_defecto();
        // La ranura y el retiro son opcionales: sin ellos se arma igual.
        assert_eq!(p.validar(&v), Ok(()));
        v.remove("ancho");
        assert_eq!(p.validar(&v), Err(ErrorPlantilla::Falta("ancho".into())));
        // Una sola de las dos medidas del fondo en ranura no alcanza.
        let mut v = p.valores_por_defecto();
        v.insert("profundidad_ranura_fondo".into(), 8.0);
        assert_eq!(
            armar_con(&v).err(),
            Some(ErrorPlantilla::Falta("retiro_fondo".into()))
        );
        v.insert("ancho".into(), 2000.0);
        assert!(matches!(
            p.validar(&v),
            Err(ErrorPlantilla::FueraDeRango { .. })
        ));
        v.insert("ancho".into(), 800.0);
        v.insert("estantes".into(), 1.5);
        assert_eq!(
            p.validar(&v),
            Err(ErrorPlantilla::NoEntero("estantes".into()))
        );
    }

    /// Por defecto el fondo va atornillado atrás: el cuerpo llega a 560 − 3 = 557 y el
    /// fondo tapa de 557 a 560, todo el ancho (0 a 800) y del piso (100) al techo (720).
    /// Cuatro uniones de tornillos 3,5 × 30: atraviesan los 3 del fondo y entran 27 en el
    /// canto, al menos 7 diámetros (24,5); el de 25 deja 22 y no alcanza.
    #[test]
    fn por_defecto_el_fondo_va_atornillado_atras() {
        let m = armar_con(&plantilla().valores_por_defecto()).unwrap_or_else(|e| panic!("{e:?}"));
        let caja = |nombre: &str| caja(&m, nombre);
        cerca(caja("Lateral izquierdo").1.y, 557.0);
        cerca(caja("Piso").1.y, 557.0);
        cerca(caja("Estante").1.y, 557.0);
        let (min, max) = caja("Fondo");
        cerca(min.y, 557.0);
        cerca(max.y, 560.0);
        cerca(min.x, 0.0);
        cerca(max.x, 800.0);
        cerca(min.z, 100.0);
        cerca(max.z, 720.0);
        assert_eq!(m.fondos.len(), 1);
        let tornillos: Vec<_> = m
            .uniones
            .iter()
            .filter(|u| u.tipo() == TipoUnion::Tornillos)
            .collect();
        assert_eq!(tornillos.len(), 4);
        assert!(matches!(
            tornillos[0].parametros,
            Parametros::Tornillos { diametro, largo, .. } if diametro == 3.5 && largo == 30.0
        ));
        assert_eq!(m.uniones.len(), 14);
    }

    #[test]
    fn el_bajo_mesada_de_80_tiene_dos_puertas_y_todo_en_su_lugar() {
        let m = armar_con(&valores_ranura()).unwrap_or_else(|e| panic!("{e:?}"));
        let caja = |nombre: &str| caja(&m, nombre);
        // 2 laterales, piso, techo, zócalo, fondo, 1 estante y 2 puertas (800 > 600).
        assert_eq!(m.piezas.len(), 9);
        assert_eq!(m.frentes.len(), 2);
        // El piso apoya sobre el zócalo (100) y el techo llega a 720.
        cerca(caja("Piso").0.z, 100.0);
        cerca(caja("Techo").1.z, 720.0);
        // Entre el piso (arriba en 118) y el techo (abajo en 702) quedan 584; menos el
        // estante de 18, 566 libres: dos huecos de 283.
        cerca(caja("Estante").0.z, 118.0 + 283.0);
        // Fondo de 3 a 10 del borde de atrás (y de 547 a 550), 8 mm adentro de cada ranura.
        let (min, max) = caja("Fondo");
        cerca(min.y, 547.0);
        cerca(max.y, 550.0);
        cerca(min.x, 10.0);
        cerca(max.x, 790.0);
        // El estante llega hasta la cara del fondo.
        cerca(caja("Estante").1.y, 547.0);
        // Puertas: (800 − 2·2) / 2 = 398 cada una, a 1 mm de los bordes de afuera y con
        // 2 mm entre ellas; de 100 a 718 (2 mm bajo la mesada).
        let (min, max) = caja("Puerta izquierda");
        cerca(min.x, 1.0);
        cerca(max.x, 399.0);
        cerca(min.z, 100.0);
        cerca(max.z, 718.0);
        cerca(caja("Puerta derecha").0.x, 401.0);
        // Las uniones: 4 tarugos, 2 minifix, 4 ranuras, 2 del estante y 2 bisagras.
        assert_eq!(m.uniones.len(), 14);
    }

    #[test]
    fn angosto_lleva_una_puerta_y_sin_lugar_avisa() {
        let mut v = plantilla().valores_por_defecto();
        v.insert("ancho".into(), 450.0);
        let m = armar_con(&v).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(m.frentes.len(), 1);
        v.insert("alto_zocalo".into(), 700.0);
        assert_eq!(
            armar_con(&v).err(),
            Some(ErrorPlantilla::NoEntra(NoEntra::Alto))
        );
    }
}
