//! Formato de proyecto `.garlopa` (especificación 9.1): un ZIP con
//!
//! - `manifiesto.json`: versión del formato, versión de la app, autor y fechas;
//! - `proyecto.json`: piezas, grupos y etiquetas (sin los materiales propios);
//! - `materiales/<id>.json`: un archivo por material propio;
//! - `miniatura.png`: captura del visor (opcional).
//! - `historial/`: versiones guardadas (`indice.json` y un `NNNN.json` por versión).
//! - `referencias/NNN.stl`: la malla de cada referencia importada (STL binario, en mm).
//!
//! Cada cambio de esquema sube [`VERSION_FORMATO`] y agrega un paso a [`MIGRACIONES`],
//! que trabaja sobre el JSON crudo. Así un archivo viejo se abre siempre.

use std::fs;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use nucleo::referencia::MallaReferencia;
use nucleo::{Material, Proyecto};

use crate::historial::{self, Version, Versiones};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Versión del esquema que escribe esta app.
pub const VERSION_FORMATO: u32 = 10;
/// Extensión de los archivos de proyecto, sin el punto.
pub const EXTENSION: &str = "garlopa";

const MANIFIESTO: &str = "manifiesto.json";
const PROYECTO: &str = "proyecto.json";
const CARPETA_MATERIALES: &str = "materiales/";
const MINIATURA: &str = "miniatura.png";
const CARPETA_REFERENCIAS: &str = "referencias/";

/// Tamaño máximo que se acepta para cada parte del ZIP al abrir (protege de archivos
/// dañados o armados para llenar la memoria).
const LIMITE_PARTE: u64 = 256 * 1024 * 1024;

/// Datos del archivo que no son el modelo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifiesto {
    pub version_formato: u32,
    #[serde(default)]
    pub version_app: String,
    #[serde(default)]
    pub autor: String,
    #[serde(default)]
    pub escuela: String,
    /// Fecha y hora UTC en ISO 8601 (`2026-12-05T14:03:00Z`).
    #[serde(default)]
    pub creado: String,
    #[serde(default)]
    pub modificado: String,
}

impl Manifiesto {
    /// Un manifiesto para un proyecto que se crea ahora.
    pub fn nuevo(version_app: &str) -> Self {
        let ahora = fecha_iso(SystemTime::now());
        Self {
            version_formato: VERSION_FORMATO,
            version_app: version_app.to_owned(),
            autor: String::new(),
            escuela: String::new(),
            creado: ahora.clone(),
            modificado: ahora,
        }
    }

    /// Marca el manifiesto como guardado ahora por esta versión de la app.
    pub fn al_guardar(&mut self, version_app: &str) {
        self.version_formato = VERSION_FORMATO;
        self.version_app = version_app.to_owned();
        self.modificado = fecha_iso(SystemTime::now());
        if self.creado.is_empty() {
            self.creado = self.modificado.clone();
        }
    }
}

/// Lo que se lee de un archivo.
#[derive(Clone, Debug)]
pub struct ArchivoAbierto {
    pub proyecto: Proyecto,
    pub manifiesto: Manifiesto,
    pub miniatura: Option<Vec<u8>>,
    /// Las versiones guardadas (historial).
    pub versiones: Versiones,
    /// Si el archivo era de un formato anterior, cuál (se migró al abrirlo).
    pub migrado_desde: Option<u32>,
}

/// Errores de archivo, con el texto que ve el usuario.
#[derive(Debug, thiserror::Error)]
pub enum ErrorArchivo {
    #[error("no se pudo leer o escribir el archivo ({0})")]
    Io(#[from] io::Error),
    #[error("no es un proyecto de Garlopa o está dañado ({0})")]
    NoEsProyecto(String),
    #[error("al archivo le falta «{0}», puede estar incompleto")]
    Falta(String),
    #[error("«{archivo}» está dañado: {detalle}")]
    Dañado { archivo: String, detalle: String },
    #[error(
        "el archivo es de una versión más nueva de Garlopa (formato {0}); actualizá la app para abrirlo"
    )]
    MasNuevo(u32),
    #[error("no se pudo armar la miniatura ({0})")]
    Miniatura(String),
}

impl From<zip::result::ZipError> for ErrorArchivo {
    fn from(e: zip::result::ZipError) -> Self {
        match e {
            zip::result::ZipError::Io(io) => ErrorArchivo::Io(io),
            otro => ErrorArchivo::NoEsProyecto(otro.to_string()),
        }
    }
}

fn dañado(archivo: &str, e: impl std::fmt::Display) -> ErrorArchivo {
    ErrorArchivo::Dañado {
        archivo: archivo.to_owned(),
        detalle: e.to_string(),
    }
}

// ---------------------------------------------------------------------------------------
// Guardar
// ---------------------------------------------------------------------------------------

/// Arma el `.garlopa` en memoria.
pub fn a_bytes(
    proyecto: &Proyecto,
    manifiesto: &Manifiesto,
    miniatura: Option<&[u8]>,
    versiones: &Versiones,
) -> Result<Vec<u8>, ErrorArchivo> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let comprimido = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    // El PNG ya viene comprimido: se guarda tal cual.
    let tal_cual = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    let manifiesto_json =
        serde_json::to_vec_pretty(manifiesto).map_err(|e| dañado(MANIFIESTO, e))?;
    zip.start_file(MANIFIESTO, comprimido)?;
    zip.write_all(&manifiesto_json)?;

    // Los materiales propios van aparte, uno por archivo.
    let mut valor = serde_json::to_value(proyecto).map_err(|e| dañado(PROYECTO, e))?;
    if let Value::Object(mapa) = &mut valor {
        mapa.remove("materiales_propios");
    }
    let proyecto_json = serde_json::to_vec_pretty(&valor).map_err(|e| dañado(PROYECTO, e))?;
    zip.start_file(PROYECTO, comprimido)?;
    zip.write_all(&proyecto_json)?;

    for (n, material) in proyecto.materiales_propios.values().enumerate() {
        let nombre = format!(
            "{CARPETA_MATERIALES}{:03}_{}.json",
            n + 1,
            nombre_seguro(&material.id().0)
        );
        let json = serde_json::to_vec_pretty(material).map_err(|e| dañado(&nombre, e))?;
        zip.start_file(nombre, comprimido)?;
        zip.write_all(&json)?;
    }

    // La malla de cada referencia, en el orden de la lista.
    for (i, r) in proyecto.referencias.iter().enumerate() {
        zip.start_file(format!("{CARPETA_REFERENCIAS}{:03}.stl", i + 1), comprimido)?;
        zip.write_all(&crate::importar::a_stl(&r.malla))?;
    }

    if let Some(png) = miniatura {
        zip.start_file(MINIATURA, tal_cual)?;
        zip.write_all(png)?;
    }

    // Historial de versiones: el índice y un archivo por versión.
    if !versiones.lista.is_empty() {
        let indice = serde_json::to_vec_pretty(&versiones.lista)
            .map_err(|e| dañado(historial::INDICE, e))?;
        zip.start_file(historial::INDICE, comprimido)?;
        zip.write_all(&indice)?;
        for v in &versiones.lista {
            zip.start_file(v.nombre_archivo(), comprimido)?;
            zip.write_all(&v.datos)?;
        }
    }

    Ok(zip.finish()?.into_inner())
}

/// Guarda el proyecto en `ruta`. Escribe primero un archivo temporal al lado y después lo
/// renombra: si algo falla a mitad de camino, el archivo anterior queda intacto.
pub fn guardar(
    ruta: &Path,
    proyecto: &Proyecto,
    manifiesto: &Manifiesto,
    miniatura: Option<&[u8]>,
    versiones: &Versiones,
) -> Result<(), ErrorArchivo> {
    let bytes = a_bytes(proyecto, manifiesto, miniatura, versiones)?;
    escribir_seguro(ruta, &bytes)
}

/// Escribe `bytes` en `ruta` pasando por un temporal al lado. Si no se puede crear el
/// temporal o renombrarlo, escribe directo sobre `ruta`: es lo que pasa en el Flatpak con
/// un archivo que se abrió por el portal de documentos, que da permiso solo para ese
/// archivo (y no para crear otro en su carpeta).
fn escribir_seguro(ruta: &Path, bytes: &[u8]) -> Result<(), ErrorArchivo> {
    let temporal = ruta_temporal(ruta);
    let con_temporal = (|| -> io::Result<()> {
        let mut f = fs::File::create(&temporal)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        fs::rename(&temporal, ruta)
    })();
    if con_temporal.is_ok() {
        return Ok(());
    }
    let _ = fs::remove_file(&temporal);
    let mut f = fs::File::create(ruta)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}

fn ruta_temporal(ruta: &Path) -> PathBuf {
    let mut nombre = ruta.file_name().unwrap_or_default().to_os_string();
    nombre.push(".guardando");
    ruta.with_file_name(nombre)
}

/// Un nombre de archivo sin caracteres raros (los id de material ya lo son; por las dudas).
fn nombre_seguro(id: &str) -> String {
    let s: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(60)
        .collect();
    if s.is_empty() { "material".into() } else { s }
}

// ---------------------------------------------------------------------------------------
// Abrir
// ---------------------------------------------------------------------------------------

/// Abre un `.garlopa` desde el disco.
pub fn abrir(ruta: &Path) -> Result<ArchivoAbierto, ErrorArchivo> {
    let bytes = fs::read(ruta)?;
    desde_bytes(&bytes)
}

/// Lee un `.garlopa` desde memoria, migrándolo si es de un formato anterior.
pub fn desde_bytes(bytes: &[u8]) -> Result<ArchivoAbierto, ErrorArchivo> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))?;

    // Un archivo sin manifiesto es del formato 0 (el primer prototipo).
    let mut manifiesto_valor = match leer_parte(&mut zip, MANIFIESTO)? {
        Some(b) => serde_json::from_slice::<Value>(&b).map_err(|e| dañado(MANIFIESTO, e))?,
        None => Value::Object(Map::new()),
    };
    let version = manifiesto_valor
        .get("version_formato")
        .and_then(Value::as_u64)
        .map_or(0, |v| u32::try_from(v).unwrap_or(u32::MAX));
    if version > VERSION_FORMATO {
        return Err(ErrorArchivo::MasNuevo(version));
    }

    let proyecto_bytes =
        leer_parte(&mut zip, PROYECTO)?.ok_or_else(|| ErrorArchivo::Falta(PROYECTO.into()))?;
    let mut proyecto_valor =
        serde_json::from_slice::<Value>(&proyecto_bytes).map_err(|e| dañado(PROYECTO, e))?;

    migrar(version, &mut proyecto_valor)?;
    if let Value::Object(m) = &mut manifiesto_valor {
        m.insert("version_formato".into(), VERSION_FORMATO.into());
    }

    let manifiesto: Manifiesto =
        serde_json::from_value(manifiesto_valor).map_err(|e| dañado(MANIFIESTO, e))?;
    let mut proyecto: Proyecto =
        serde_json::from_value(proyecto_valor).map_err(|e| dañado(PROYECTO, e))?;

    // Materiales propios: uno por archivo en materiales/.
    let nombres: Vec<String> = zip
        .file_names()
        .filter_map(Result::ok)
        .filter(|n| n.starts_with(CARPETA_MATERIALES) && n.ends_with(".json"))
        .map(|n| n.into_owned())
        .collect();
    for nombre in nombres {
        let Some(b) = leer_parte(&mut zip, &nombre)? else {
            continue;
        };
        let material: Material = serde_json::from_slice(&b).map_err(|e| dañado(&nombre, e))?;
        proyecto
            .materiales_propios
            .insert(material.id().clone(), material);
    }

    // Las mallas de las referencias. Una que falta o está dañada se deja afuera: el
    // proyecto abre igual.
    let mut mallas = Vec::new();
    for i in 0..proyecto.referencias.len() {
        let nombre = format!("{CARPETA_REFERENCIAS}{:03}.stl", i + 1);
        let malla = leer_parte(&mut zip, &nombre)?
            .and_then(|b| crate::importar::leer_stl(&b).ok())
            .and_then(|t| MallaReferencia::nueva(&t, 1.0, false));
        mallas.push(malla);
    }
    let mut mallas = mallas.into_iter();
    proyecto
        .referencias
        .retain_mut(|r| match mallas.next().flatten() {
            Some(m) => {
                r.malla = Arc::new(m);
                true
            }
            None => false,
        });

    let miniatura = leer_parte(&mut zip, MINIATURA)?;

    // Historial: si el índice falta o está dañado, el proyecto abre igual, sin versiones.
    let mut versiones = Versiones::default();
    if let Some(b) = leer_parte(&mut zip, historial::INDICE)? {
        let lista: Vec<Version> = serde_json::from_slice(&b).unwrap_or_default();
        for mut v in lista {
            if let Some(datos) = leer_parte(&mut zip, &v.nombre_archivo())? {
                v.datos = datos;
                versiones.lista.push(v);
            }
        }
    }

    Ok(ArchivoAbierto {
        proyecto,
        manifiesto,
        miniatura,
        versiones,
        migrado_desde: (version < VERSION_FORMATO).then_some(version),
    })
}

/// Lee una parte del ZIP, o `None` si no está.
fn leer_parte(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    nombre: &str,
) -> Result<Option<Vec<u8>>, ErrorArchivo> {
    let parte = match zip.by_name(nombre) {
        Ok(p) => p,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if parte.size() > LIMITE_PARTE {
        return Err(dañado(nombre, "es demasiado grande"));
    }
    let mut datos = Vec::new();
    parte
        .take(LIMITE_PARTE + 1)
        .read_to_end(&mut datos)
        .map_err(|e| dañado(nombre, e))?;
    if datos.len() as u64 > LIMITE_PARTE {
        return Err(dañado(nombre, "es demasiado grande"));
    }
    Ok(Some(datos))
}

// ---------------------------------------------------------------------------------------
// Migraciones
// ---------------------------------------------------------------------------------------

type Migracion = fn(&mut Value) -> Result<(), String>;

/// `MIGRACIONES[n]` lleva `proyecto.json` del formato `n` al `n + 1`.
const MIGRACIONES: [Migracion; VERSION_FORMATO as usize] = [
    de_0_a_1, de_1_a_2, de_2_a_3, de_3_a_4, de_4_a_5, de_5_a_6, de_6_a_7, de_7_a_8, de_8_a_9,
    de_9_a_10,
];

pub(crate) fn migrar(desde: u32, proyecto: &mut Value) -> Result<(), ErrorArchivo> {
    for paso in MIGRACIONES.iter().skip(desde as usize) {
        paso(proyecto).map_err(|e| dañado(PROYECTO, e))?;
    }
    Ok(())
}

/// Formato 0 (primer prototipo): `piezas`, `grupos` y `etiquetas` eran listas. Desde el
/// formato 1 son mapas por id, que conservan el orden de creación y se buscan rápido.
fn de_0_a_1(proyecto: &mut Value) -> Result<(), String> {
    let Value::Object(mapa) = proyecto else {
        return Err("no es un objeto JSON".into());
    };
    for clave in ["piezas", "grupos", "etiquetas"] {
        let Some(Value::Array(lista)) = mapa.get_mut(clave) else {
            continue;
        };
        let mut por_id = Map::new();
        for elemento in lista.drain(..) {
            let id = match elemento.get("id") {
                Some(Value::Number(n)) => n.to_string(),
                _ => return Err(format!("un elemento de «{clave}» no tiene id")),
            };
            por_id.insert(id, elemento);
        }
        mapa.insert(clave.into(), Value::Object(por_id));
    }
    Ok(())
}

/// Formato 2: el proyecto suma `uniones` (ensambles y herrajes). Un archivo del formato 1
/// no tiene, y al leerlo quedan vacías: no hay nada que convertir. El número sube igual
/// para que una versión vieja de la app rechace el archivo nuevo con un aviso, en vez de
/// abrirlo y perder las uniones sin decir nada.
fn de_1_a_2(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 3: el proyecto suma `opciones_despiece` (sobremedidas y hoja de sierra). Un
/// archivo del formato 2 no las tiene y quedan las de los datos. Sube por lo mismo que
/// el 2: que una app vieja avise en vez de perderlas.
fn de_2_a_3(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 4: el proyecto suma `cotas` y `guias` (Acotar y Cinta métrica). Un archivo del
/// formato 3 no las tiene y quedan vacías. Sube para que una app vieja avise en vez de
/// abrirlo y perderlas.
fn de_3_a_4(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 5: el proyecto suma `planos` (rótulo, formato y escala). Un archivo del
/// formato 4 no los tiene y quedan los de siempre (A3, escala automática, rótulo vacío).
fn de_4_a_5(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 6: el proyecto suma `cargas` y `anclajes` (simulación). Un archivo del formato
/// 5 no los tiene y quedan vacíos.
fn de_5_a_6(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 7: el proyecto suma `tiradores` y las bisagras, su `apertura`. Un archivo del
/// formato 6 no los tiene: sin tiradores, y las bisagras se abren a 90°.
fn de_6_a_7(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 8: el proyecto suma `habitacion` (opcional). Un archivo del formato 7 no la
/// tiene: sin habitación.
fn de_7_a_8(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Formato 9: piezas bloqueadas (`bloqueada`, falso si no está). No hay que tocar nada.
/// Formato 10: el proyecto suma `instrucciones` (pasos de armado). Sin migración: si falta,
/// no hay pasos.
fn de_9_a_10(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

fn de_8_a_9(_proyecto: &mut Value) -> Result<(), String> {
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Miniatura y fechas
// ---------------------------------------------------------------------------------------

/// Codifica una imagen RGBA como PNG, achicada para que el lado mayor no pase de
/// `lado_max` (promedia bloques de píxeles).
pub fn miniatura_png(
    rgba: &[u8],
    ancho: u32,
    alto: u32,
    lado_max: u32,
) -> Result<Vec<u8>, ErrorArchivo> {
    let (w, h) = (ancho as usize, alto as usize);
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return Err(ErrorArchivo::Miniatura("imagen vacía".into()));
    }
    let paso = (ancho.max(alto)).div_ceil(lado_max.max(1)).max(1) as usize;
    let (nw, nh) = (w.div_ceil(paso), h.div_ceil(paso));
    let mut chica = Vec::with_capacity(nw * nh * 3);
    for y in 0..nh {
        for x in 0..nw {
            let mut suma = [0u32; 3];
            let mut n = 0u32;
            for yy in (y * paso)..((y + 1) * paso).min(h) {
                for xx in (x * paso)..((x + 1) * paso).min(w) {
                    let i = (yy * w + xx) * 4;
                    for c in 0..3 {
                        suma[c] += u32::from(rgba[i + c]);
                    }
                    n += 1;
                }
            }
            for s in suma {
                chica.push((s / n.max(1)) as u8);
            }
        }
    }
    let mut salida = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut salida, nw as u32, nh as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc
            .write_header()
            .map_err(|e| ErrorArchivo::Miniatura(e.to_string()))?;
        w.write_image_data(&chica)
            .map_err(|e| ErrorArchivo::Miniatura(e.to_string()))?;
        w.finish()
            .map_err(|e| ErrorArchivo::Miniatura(e.to_string()))?;
    }
    Ok(salida)
}

/// Fecha y hora UTC en ISO 8601, sin depender de crates de fechas.
pub fn fecha_iso(t: SystemTime) -> String {
    let segundos = t
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let (dias, resto) = (segundos.div_euclid(86_400), segundos.rem_euclid(86_400));
    let (a, m, d) = civil_desde_dias(dias);
    format!(
        "{a:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

/// Días desde 1970-01-01 a (año, mes, día) del calendario gregoriano.
/// Algoritmo `civil_from_days` de Howard Hinnant (dominio público).
fn civil_desde_dias(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let a = yoe + era * 400 + i64::from(m <= 2);
    (a, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;
    use nucleo::comando::Comando;
    use nucleo::{IdMaterial, Pieza};
    use std::time::Duration;

    /// Dos versiones (una automática y una con comentario) se guardan y vuelven igual, y la
    /// primera se restaura con su modelo de entonces.
    /// Una referencia vuelve con la misma malla (un STL binario adentro del ZIP).
    #[test]
    fn la_referencia_viaja_en_el_archivo() {
        let mut p = proyecto_de_prueba();
        let t = [[0.0, 0.0, 0.0], [600.0, 0.0, 0.0], [0.0, 400.0, 750.0]];
        let malla = MallaReferencia::nueva(&[t], 1.0, false).unwrap_or_else(|| panic!("malla"));
        p.referencias.push(nucleo::referencia::Referencia {
            nombre: "silla.stl".into(),
            origen: DVec3::new(1000.0, 0.0, 0.0),
            visible: false,
            malla: Arc::new(malla.clone()),
        });
        let bytes = a_bytes(&p, &Manifiesto::nuevo("0.1.0"), None, &Versiones::default())
            .unwrap_or_else(|e| panic!("{e}"));
        let abierto = desde_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"));
        let r = &abierto.proyecto.referencias[0];
        assert_eq!(
            (r.nombre.as_str(), r.origen, r.visible),
            ("silla.stl", p.referencias[0].origen, false)
        );
        assert_eq!(*r.malla, malla);
    }

    #[test]
    fn el_historial_viaja_en_el_archivo() {
        let mut p = proyecto_de_prueba();
        let mut versiones = Versiones::default();
        versiones
            .agregar(&Proyecto::nuevo(), "", true, "2026-12-11T10:00:00Z".into())
            .unwrap_or_else(|e| panic!("{e}"));
        versiones
            .agregar(&p, "Para entregar", false, "2026-12-11T11:00:00Z".into())
            .unwrap_or_else(|e| panic!("{e}"));
        p.nombre = "Cambiado".into();
        let bytes = a_bytes(&p, &Manifiesto::nuevo("0.1.0"), None, &versiones)
            .unwrap_or_else(|e| panic!("{e}"));
        let abierto = desde_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abierto.versiones, versiones);
        let primera = abierto
            .versiones
            .proyecto(1)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(primera.piezas.is_empty());
        assert_eq!(abierto.versiones.lista[1].comentario, "Para entregar");
    }

    fn proyecto_de_prueba() -> Proyecto {
        let catalogo = nucleo::material::Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let mut p = Proyecto::nuevo();
        p.nombre = "Mesa ratona".into();
        for (i, x) in [0.0, 500.0].into_iter().enumerate() {
            let id = p.reservar_id();
            let mut pieza = Pieza::desde_caja(
                id,
                DVec3::new(x, 0.0, 0.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [45.0, 45.0, 450.0],
                IdMaterial::from(nucleo::material::MATERIAL_POR_DEFECTO),
            )
            .unwrap_or_else(|| panic!("medidas válidas"));
            pieza.nombre = format!("Pata {}", i + 1);
            Comando::CrearPiezas(vec![pieza])
                .aplicar(&mut p)
                .unwrap_or_else(|e| panic!("{e}"));
        }
        let patas: Vec<nucleo::IdPieza> = p.piezas.keys().copied().collect();
        let union = nucleo::Union {
            id: p.reservar_id_union(),
            piezas: [patas[0], patas[1]],
            parametros: nucleo::union::Parametros::Tarugos {
                cantidad: 2,
                diametro: 8.0,
                largo: 35.0,
                margen: 10.0,
                profundidad_base: 12.0,
                holgura: 1.0,
            },
            posiciones: None,
        };
        Comando::CrearUniones(vec![union])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        let base = catalogo
            .get(&IdMaterial::from("melamina"))
            .unwrap_or_else(|| panic!("melamina existe"));
        let propio = base.renombrado(IdMaterial::from("propio_1"), "Melamina gris".into());
        Comando::PonerMaterialPropio {
            id: propio.id().clone(),
            material: Some(propio),
        }
        .aplicar(&mut p)
        .unwrap_or_else(|e| panic!("{e}"));
        // Una cota anclada a una pata y una guía.
        let cota = nucleo::Cota {
            id: p.reservar_id_cota(),
            a: nucleo::Ancla::EnPieza {
                pieza: patas[0],
                local: DVec3::ZERO,
            },
            b: nucleo::Ancla::Libre(DVec3::new(545.0, 0.0, 0.0)),
            desplazamiento: DVec3::new(0.0, -60.0, 0.0),
        };
        let guia = nucleo::Guia::nueva(p.reservar_id_guia(), DVec3::new(0.0, 0.0, 340.0), DVec3::X)
            .unwrap_or_else(|| panic!("guía válida"));
        Comando::Lote(vec![
            Comando::CrearCotas(vec![cota]),
            Comando::CrearGuias(vec![guia]),
            Comando::CambiarHabitacion(Some(Box::new(nucleo::Habitacion::alrededor(None)))),
        ])
        .aplicar(&mut p)
        .unwrap_or_else(|e| panic!("{e}"));
        p
    }

    #[test]
    fn guardar_y_abrir_deja_el_proyecto_igual() {
        let p = proyecto_de_prueba();
        let m = Manifiesto::nuevo("0.1.0");
        let bytes = a_bytes(&p, &m, Some(b"png falso"), &Versiones::default())
            .unwrap_or_else(|e| panic!("{e}"));
        let abierto = desde_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abierto.proyecto, p);
        assert_eq!(abierto.manifiesto, m);
        assert_eq!(abierto.miniatura.as_deref(), Some(&b"png falso"[..]));
        assert_eq!(abierto.migrado_desde, None);
    }

    #[test]
    fn el_zip_tiene_las_partes_del_formato() {
        let p = proyecto_de_prueba();
        let bytes = a_bytes(&p, &Manifiesto::nuevo("0.1.0"), None, &Versiones::default())
            .unwrap_or_else(|e| panic!("{e}"));
        let zip = ZipArchive::new(Cursor::new(&bytes[..])).unwrap_or_else(|e| panic!("{e}"));
        let nombres: Vec<String> = zip
            .file_names()
            .filter_map(Result::ok)
            .map(|n| n.into_owned())
            .collect();
        assert!(nombres.contains(&"manifiesto.json".to_owned()));
        assert!(nombres.contains(&"proyecto.json".to_owned()));
        assert!(nombres.contains(&"materiales/001_propio_1.json".to_owned()));
        assert!(!nombres.contains(&"miniatura.png".to_owned()));
    }

    /// Un archivo del formato 0, escrito a mano: sin manifiesto y con las piezas en una
    /// lista. Tiene que abrir con la misma pieza que el formato actual.
    #[test]
    fn abre_y_migra_un_archivo_del_formato_0() {
        let proyecto_v0 = r#"{
            "nombre": "Banquito",
            "piezas": [
                {
                    "id": 7,
                    "nombre": "Asiento",
                    "tipo": "tabla",
                    "medidas": { "largo": 400.0, "ancho": 300.0, "espesor": 22.0 },
                    "material": "pino_elliottii_taeda",
                    "transformacion": { "posicion": [0.0, 0.0, 450.0], "rotacion": [0.0, 0.0, 0.0, 1.0] }
                }
            ],
            "grupos": [],
            "etiquetas": []
        }"#;
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("proyecto.json", SimpleFileOptions::default())
            .unwrap_or_else(|e| panic!("{e}"));
        zip.write_all(proyecto_v0.as_bytes())
            .unwrap_or_else(|e| panic!("{e}"));
        let bytes = zip.finish().unwrap_or_else(|e| panic!("{e}")).into_inner();

        let abierto = desde_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abierto.migrado_desde, Some(0));
        assert_eq!(abierto.manifiesto.version_formato, VERSION_FORMATO);
        let p = &abierto.proyecto;
        assert_eq!(p.nombre, "Banquito");
        assert_eq!(p.piezas.len(), 1);
        let asiento = p
            .pieza(nucleo::IdPieza(7))
            .unwrap_or_else(|| panic!("la pieza 7 existe"));
        assert_eq!(asiento.nombre, "Asiento");
        assert_eq!(asiento.medidas.espesor, 22.0);
        assert_eq!(asiento.transformacion.posicion, DVec3::new(0.0, 0.0, 450.0));
        // Sin opciones del despiece (formato 3): quedan las de los datos.
        assert_eq!(
            p.opciones_despiece,
            nucleo::despiece::OpcionesDespiece::default()
        );
        // Ni cotas ni guías (formato 4), ni datos de los planos (formato 5).
        assert_eq!(p.planos, nucleo::dibujo::Planos::default());
        assert!(p.cotas.is_empty() && p.guias.is_empty());
        // El contador de ids sigue después de la pieza 7.
        let mut p = abierto.proyecto;
        assert_eq!(p.reservar_id(), nucleo::IdPieza(8));
    }

    /// Un archivo del formato 1 (sin uniones) abre igual, con las uniones vacías.
    #[test]
    fn abre_un_archivo_del_formato_1_sin_uniones() {
        let mut p = proyecto_de_prueba();
        p.uniones.clear();
        let mut m = Manifiesto::nuevo("0.1.0");
        m.version_formato = 1;
        let bytes = a_bytes(&p, &m, None, &Versiones::default()).unwrap_or_else(|e| panic!("{e}"));
        // Lo que escribía la versión 1: el proyecto sin la clave `uniones`.
        let mut zip = ZipArchive::new(Cursor::new(&bytes[..])).unwrap_or_else(|e| panic!("{e}"));
        let mut salida = ZipWriter::new(Cursor::new(Vec::new()));
        for i in 0..zip.len() {
            let mut parte = zip.by_index(i).unwrap_or_else(|e| panic!("{e}"));
            let nombre = parte
                .name()
                .map(|n| n.into_owned())
                .unwrap_or_else(|e| panic!("{e}"));
            let mut contenido = Vec::new();
            parte
                .read_to_end(&mut contenido)
                .unwrap_or_else(|e| panic!("{e}"));
            if nombre == "proyecto.json" {
                let mut v: Value =
                    serde_json::from_slice(&contenido).unwrap_or_else(|e| panic!("{e}"));
                if let Value::Object(mapa) = &mut v {
                    mapa.remove("uniones");
                    mapa.remove("siguiente_id_union");
                }
                contenido = serde_json::to_vec(&v).unwrap_or_else(|e| panic!("{e}"));
            }
            salida
                .start_file(nombre, SimpleFileOptions::default())
                .unwrap_or_else(|e| panic!("{e}"));
            salida
                .write_all(&contenido)
                .unwrap_or_else(|e| panic!("{e}"));
        }
        let bytes = salida
            .finish()
            .unwrap_or_else(|e| panic!("{e}"))
            .into_inner();
        let abierto = desde_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abierto.migrado_desde, Some(1));
        assert!(abierto.proyecto.uniones.is_empty());
        assert_eq!(abierto.proyecto.piezas, p.piezas);
    }

    #[test]
    fn rechaza_un_archivo_de_una_version_mas_nueva() {
        let p = Proyecto::nuevo();
        let mut m = Manifiesto::nuevo("9.0.0");
        m.version_formato = VERSION_FORMATO + 1;
        let bytes = a_bytes(&p, &m, None, &Versiones::default()).unwrap_or_else(|e| panic!("{e}"));
        assert!(matches!(
            desde_bytes(&bytes),
            Err(ErrorArchivo::MasNuevo(v)) if v == VERSION_FORMATO + 1
        ));
    }

    #[test]
    fn rechaza_lo_que_no_es_un_zip_con_un_mensaje_claro() {
        let e = desde_bytes(b"esto no es un zip").err();
        assert!(matches!(e, Some(ErrorArchivo::NoEsProyecto(_))));
        let texto = e.map(|e| e.to_string()).unwrap_or_default();
        assert!(texto.starts_with("no es un proyecto de Garlopa"));
    }

    #[test]
    fn guardar_en_disco_reemplaza_sin_dejar_temporales() {
        let dir = std::env::temp_dir().join(format!("garlopa_test_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let ruta = dir.join("mesa.garlopa");
        let p = proyecto_de_prueba();
        let m = Manifiesto::nuevo("0.1.0");
        guardar(&ruta, &p, &m, None, &Versiones::default()).unwrap_or_else(|e| panic!("{e}"));
        guardar(&ruta, &p, &m, None, &Versiones::default()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abrir(&ruta).unwrap_or_else(|e| panic!("{e}")).proyecto, p);
        assert!(!ruta_temporal(&ruta).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Si el temporal no se puede crear (acá, porque en su lugar hay una carpeta; en el
    /// Flatpak, porque el portal solo deja tocar el archivo abierto), se guarda directo.
    #[test]
    fn sin_temporal_guarda_directo() {
        let dir = std::env::temp_dir().join(format!("garlopa_directo_{}", std::process::id()));
        let ruta = dir.join("mesa.garlopa");
        fs::create_dir_all(ruta_temporal(&ruta)).unwrap_or_else(|e| panic!("{e}"));
        let p = proyecto_de_prueba();
        guardar(
            &ruta,
            &p,
            &Manifiesto::nuevo("0.1.0"),
            None,
            &Versiones::default(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abrir(&ruta).unwrap_or_else(|e| panic!("{e}")).proyecto, p);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn miniatura_achica_y_es_png() {
        // 4 × 2 píxeles rojos, achicados a lado 2: queda de 2 × 1.
        let rgba: Vec<u8> = [255u8, 0, 0, 255].repeat(8);
        let png = miniatura_png(&rgba, 4, 2, 2).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(&png[1..4], b"PNG");
        let dec = png::Decoder::new(Cursor::new(png));
        let lector = dec.read_info().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((lector.info().width, lector.info().height), (2, 1));
    }

    #[test]
    fn fechas_iso_resueltas_a_mano() {
        // 0 s = 1970-01-01. 951 782 400 s = 29/02/2000 (año bisiesto de siglo).
        assert_eq!(fecha_iso(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        let bisiesto = UNIX_EPOCH + Duration::from_secs(951_782_400 + 3_723);
        assert_eq!(fecha_iso(bisiesto), "2000-02-29T01:02:03Z");
    }
}
