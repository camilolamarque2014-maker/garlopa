//! Actualizaciones: al abrir, la app se fija en las Releases de GitHub si hay una versión
//! nueva y, si la hay, muestra un cartel con sus cambios (ver `ventana_actualizacion.rs`).
//!
//! Cada Release trae `actualizacion.json` (lo arma `empaquetado/datos_actualizacion.py`):
//! la versión, la lista de cambios de `CAMBIOS.md` y, de cada instalador, su dirección y
//! su SHA-256. Se lee de `releases/latest/download/…`, que GitHub redirige a la última
//! Release sin pasar por su API (que limita los pedidos por IP: una escuela entera sale
//! por la misma).
//!
//! Cómo se instala depende de cómo se instaló la app ([`Forma`]):
//! - **Windows (instalador `.exe`):** se baja el instalador nuevo, se verifica y se corre
//!   en modo pasivo (`/P`, solo una barra de progreso) y con `/R`, que vuelve a abrir la
//!   app al terminar. La app se cierra para dejarlo reemplazar el programa.
//! - **AppImage:** se baja el AppImage nuevo al lado del actual, se verifica y lo reemplaza;
//!   después se abre el nuevo.
//! - **`.deb`:** instalarlo pide la contraseña de administrador, así que se baja a la
//!   carpeta de descargas y se explica cómo instalarlo.
//! - **Otra (por ejemplo, compilada a mano):** solo el aviso y la página de descarga.
//!
//! Todo lo que usa la red corre en un hilo aparte: sin conexión o detrás de un proxy que
//! no deja pasar, la búsqueda automática falla en silencio y la app sigue igual.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::cadenas as t;

/// Los datos de la última versión publicada.
pub const URL_DATOS: &str = "https://github.com/camilolamarque2014-maker/garlopa/releases/latest/download/actualizacion.json";

/// La página de la última versión, para bajarla a mano.
pub const URL_PAGINA: &str = "https://github.com/camilolamarque2014-maker/garlopa/releases/latest";

/// Para probar sin publicar: la ruta de un `actualizacion.json` local. Con ella, los
/// instaladores también pueden ser rutas locales.
const ENV_DATOS: &str = "GARLOPA_ACTUALIZACION";

/// Un instalador no pesa más que esto (hoy, unos 15 MB): si dice más, algo anda mal.
const MAX_BYTES: u64 = 500 * 1024 * 1024;

/// La versión de esta app.
pub fn version_actual() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Una versión `X.Y.Z`, comparable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64, pub u64, pub u64);

impl Version {
    /// Lee `1.2.3` o `v1.2.3`. Lo que siga a un `-` o un `+` (por ejemplo `-beta`) no cuenta.
    pub fn leer(texto: &str) -> Option<Self> {
        let texto = texto.trim();
        let texto = texto.strip_prefix('v').unwrap_or(texto);
        let numeros = texto.split(['-', '+']).next()?;
        let mut partes = numeros.split('.').map(|p| p.parse::<u64>().ok());
        let v = Version(partes.next()??, partes.next()??, partes.next()??);
        partes.next().is_none().then_some(v)
    }
}

/// Lo que dice `actualizacion.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Datos {
    pub version: String,
    #[serde(default)]
    pub fecha: String,
    #[serde(default)]
    pub cambios: Vec<String>,
    #[serde(default)]
    pub archivos: Vec<Archivo>,
}

/// Un instalador de la versión.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Archivo {
    /// `windows`, `appimage` o `deb`.
    pub plataforma: String,
    pub nombre: String,
    pub url: String,
    pub tamano: u64,
    pub sha256: String,
}

impl Datos {
    /// Si es más nueva que `actual`.
    pub fn es_mas_nueva_que(&self, actual: &str) -> bool {
        match (Version::leer(&self.version), Version::leer(actual)) {
            (Some(nueva), Some(actual)) => nueva > actual,
            _ => false,
        }
    }

    /// El instalador que sirve para esta forma de instalación.
    pub fn archivo_para(&self, forma: &Forma) -> Option<&Archivo> {
        let plataforma = match forma {
            Forma::Instalador(_) => "windows",
            Forma::AppImage(_) => "appimage",
            Forma::Deb => "deb",
            Forma::Manual => return None,
        };
        self.archivos.iter().find(|a| a.plataforma == plataforma)
    }
}

/// Un cambio de la lista: si empieza con «Arreglo:», es un arreglo.
pub fn es_arreglo(cambio: &str) -> Option<&str> {
    cambio
        .strip_prefix("Arreglo:")
        .or_else(|| cambio.strip_prefix("arreglo:"))
        .map(str::trim)
}

/// Un cambio como se muestra: sin el «Arreglo:» y con mayúscula.
pub fn texto_del_cambio(cambio: &str) -> String {
    let texto = es_arreglo(cambio).unwrap_or(cambio.trim());
    let mut letras = texto.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
        None => String::new(),
    }
}

/// `AAAA-MM-DD` como `DD/MM/AAAA` (si no tiene esa forma, tal cual).
pub fn fecha_local(fecha: &str) -> String {
    match fecha.split('-').collect::<Vec<_>>()[..] {
        [a, m, d] if a.len() == 4 && m.len() == 2 && d.len() == 2 => format!("{d}/{m}/{a}"),
        _ => fecha.to_owned(),
    }
}

/// Cómo está instalada esta copia de la app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Forma {
    /// Con el instalador de Windows (al lado del programa está su desinstalador).
    Instalador(PathBuf),
    /// Un AppImage (la ruta del archivo `.AppImage`).
    AppImage(PathBuf),
    /// Con el `.deb` (el programa está en `/usr`).
    Deb,
    /// De otra forma: solo se avisa.
    Manual,
}

impl Forma {
    pub fn detectar() -> Self {
        // El runtime de AppImage avisa la ruta del archivo en APPIMAGE.
        if let Some(ruta) = std::env::var_os("APPIMAGE").filter(|r| !r.is_empty()) {
            return Forma::AppImage(PathBuf::from(ruta));
        }
        let Ok(exe) = std::env::current_exe() else {
            return Forma::Manual;
        };
        if cfg!(windows)
            && let Some(carpeta) = exe.parent()
            && carpeta.join("uninstall.exe").is_file()
        {
            return Forma::Instalador(carpeta.to_path_buf());
        }
        if cfg!(target_os = "linux") && exe.starts_with("/usr") {
            return Forma::Deb;
        }
        Forma::Manual
    }

    /// Si la app se puede actualizar sola (sin pasos a mano).
    pub fn se_instala_sola(&self) -> bool {
        matches!(self, Forma::Instalador(_) | Forma::AppImage(_))
    }
}

/// Una búsqueda en curso, en un hilo aparte.
pub struct Busqueda {
    rx: mpsc::Receiver<Result<Datos, String>>,
}

impl Busqueda {
    pub fn empezar(ctx: &egui::Context) -> Self {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(obtener_datos());
            ctx.request_repaint();
        });
        Self { rx }
    }

    /// El resultado, si ya llegó.
    pub fn resultado(&self) -> Option<Result<Datos, String>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(t::ACTUALIZAR_ERROR_INTERNO.into())),
        }
    }
}

/// Una descarga en curso, en un hilo aparte.
pub struct Descarga {
    rx: mpsc::Receiver<Result<PathBuf, String>>,
    bajados: Arc<AtomicU64>,
    cancelar: Arc<AtomicBool>,
    pub total: u64,
}

impl Descarga {
    pub fn empezar(archivo: &Archivo, destino: PathBuf, ctx: &egui::Context) -> Self {
        let (tx, rx) = mpsc::channel();
        let bajados = Arc::new(AtomicU64::new(0));
        let cancelar = Arc::new(AtomicBool::new(false));
        let (b, c, a, ctx) = (
            bajados.clone(),
            cancelar.clone(),
            archivo.clone(),
            ctx.clone(),
        );
        std::thread::spawn(move || {
            let local = std::env::var_os(ENV_DATOS).is_some();
            let r = descargar(&a, &destino, local, &b, &c, &ctx);
            if r.is_err() {
                let _ = std::fs::remove_file(&destino);
            }
            let _ = tx.send(r.map(|()| destino));
            ctx.request_repaint();
        });
        Self {
            rx,
            bajados,
            cancelar,
            total: archivo.tamano,
        }
    }

    /// Lo bajado, de 0 a 1.
    pub fn avance(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        (self.bajados.load(Ordering::Relaxed) as f64 / self.total as f64).clamp(0.0, 1.0) as f32
    }

    pub fn cancelar(&self) {
        self.cancelar.store(true, Ordering::Relaxed);
    }

    /// El archivo bajado y verificado, si ya terminó.
    pub fn resultado(&self) -> Option<Result<PathBuf, String>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(t::ACTUALIZAR_ERROR_INTERNO.into())),
        }
    }
}

/// Dónde bajar el instalador para esta forma de instalación.
pub fn destino(forma: &Forma, archivo: &Archivo) -> Result<PathBuf, String> {
    // Solo el nombre: que el JSON no pueda elegir otra carpeta.
    let nombre = Path::new(&archivo.nombre)
        .file_name()
        .ok_or_else(|| t::ACTUALIZAR_ERROR_DATOS.to_owned())?;
    match forma {
        Forma::Instalador(_) | Forma::Manual => {
            let carpeta = std::env::temp_dir().join("garlopa_actualizacion");
            std::fs::create_dir_all(&carpeta).map_err(|e| error_disco(&e))?;
            Ok(carpeta.join(nombre))
        }
        // Al lado del AppImage, para reemplazarlo con un renombrado.
        Forma::AppImage(actual) => {
            let carpeta = actual.parent().unwrap_or(Path::new("."));
            let mut oculto = std::ffi::OsString::from(".");
            oculto.push(nombre);
            oculto.push(".descargando");
            Ok(carpeta.join(oculto))
        }
        Forma::Deb => Ok(carpeta_descargas().join(nombre)),
    }
}

/// La carpeta de descargas del usuario (o su carpeta personal).
fn carpeta_descargas() -> PathBuf {
    let casa = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    ["Descargas", "Downloads"]
        .iter()
        .map(|c| casa.join(c))
        .find(|c| c.is_dir())
        .unwrap_or(casa)
}

/// Pone en marcha la instalación del archivo bajado. Si devuelve `Ok`, la app se tiene
/// que cerrar (el instalador, o el AppImage nuevo, ya está corriendo).
pub fn instalar(forma: &Forma, bajado: &Path) -> Result<(), String> {
    match forma {
        Forma::Instalador(_) => std::process::Command::new(bajado)
            .args(["/P", "/R"])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("{} ({e})", t::ACTUALIZAR_ERROR_INSTALAR)),
        Forma::AppImage(actual) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(bajado, std::fs::Permissions::from_mode(0o755))
                    .map_err(|e| error_disco(&e))?;
            }
            std::fs::rename(bajado, actual).map_err(|e| error_disco(&e))?;
            std::process::Command::new(actual)
                .spawn()
                .map(|_| ())
                .map_err(|e| format!("{} ({e})", t::ACTUALIZAR_ERROR_INSTALAR))
        }
        // El .deb se instala a mano (pide la contraseña de administrador).
        Forma::Deb | Forma::Manual => Ok(()),
    }
}

fn error_disco(e: &std::io::Error) -> String {
    format!("{} ({e})", t::ACTUALIZAR_ERROR_DISCO)
}

/// `cuerpo`: el tiempo máximo para recibir todo el contenido (para el instalador, sin
/// límite: en una conexión lenta tarda, y se puede cancelar).
// `ring` está marcado como obsoleto en rustls 0.23.48 solo porque no trae los algoritmos
// post-cuánticos; para bajar un instalador público y verificado con SHA-256 alcanza, y
// evita aws-lc, que en Windows pide NASM y CMake para compilar.
#[allow(deprecated)]
fn agente(cuerpo: Option<Duration>) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        // Los certificados del sistema: anda también detrás de los proxies de escuela que
        // revisan el HTTPS con su propio certificado instalado en las PCs.
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .user_agent(format!("garlopa/{}", version_actual()))
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(cuerpo)
        .build()
        .new_agent()
}

/// Los datos de la última versión (de GitHub, o del archivo de [`ENV_DATOS`]).
fn obtener_datos() -> Result<Datos, String> {
    let texto = match std::env::var_os(ENV_DATOS) {
        Some(ruta) => std::fs::read_to_string(&ruta).map_err(|e| error_disco(&e))?,
        None => {
            let respuesta = agente(Some(Duration::from_secs(30)))
                .get(URL_DATOS)
                .call()
                .map_err(|e| error_red(&e))?;
            respuesta
                .into_body()
                .with_config()
                .limit(1024 * 1024)
                .read_to_string()
                .map_err(|e| error_red(&e))?
        }
    };
    leer_datos(&texto)
}

/// Lee y revisa `actualizacion.json`.
pub fn leer_datos(texto: &str) -> Result<Datos, String> {
    let datos: Datos =
        serde_json::from_str(texto).map_err(|_| t::ACTUALIZAR_ERROR_DATOS.to_owned())?;
    if Version::leer(&datos.version).is_none() {
        return Err(t::ACTUALIZAR_ERROR_DATOS.into());
    }
    Ok(datos)
}

fn error_red(e: &ureq::Error) -> String {
    log::info!("actualización: {e}");
    match e {
        ureq::Error::StatusCode(404) => t::ACTUALIZAR_ERROR_SIN_PUBLICAR.into(),
        ureq::Error::StatusCode(c) => format!("{} (HTTP {c})", t::ACTUALIZAR_ERROR_RED),
        ureq::Error::Timeout(_) => t::ACTUALIZAR_ERROR_TIEMPO.into(),
        _ => format!("{} ({e})", t::ACTUALIZAR_ERROR_RED),
    }
}

/// Baja `archivo` a `destino`, contando lo bajado, y verifica tamaño y SHA-256.
/// Con `local_permitido` (solo al probar con [`ENV_DATOS`]), la dirección puede ser una ruta.
fn descargar(
    archivo: &Archivo,
    destino: &Path,
    local_permitido: bool,
    bajados: &AtomicU64,
    cancelar: &AtomicBool,
    ctx: &egui::Context,
) -> Result<(), String> {
    if archivo.tamano == 0 || archivo.tamano > MAX_BYTES {
        return Err(t::ACTUALIZAR_ERROR_DATOS.into());
    }
    let local = local_permitido && !archivo.url.starts_with("https://");
    if !local && !archivo.url.starts_with("https://") {
        return Err(t::ACTUALIZAR_ERROR_DATOS.into());
    }
    let mut lector: Box<dyn Read> = if local {
        Box::new(std::fs::File::open(&archivo.url).map_err(|e| error_disco(&e))?)
    } else {
        let respuesta = agente(None)
            .get(&archivo.url)
            .call()
            .map_err(|e| error_red(&e))?;
        Box::new(
            respuesta
                .into_body()
                .into_with_config()
                .limit(MAX_BYTES)
                .reader(),
        )
    };
    let mut salida = std::fs::File::create(destino).map_err(|e| error_disco(&e))?;
    let mut hash = Sha256::new();
    let mut total = 0u64;
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        if cancelar.load(Ordering::Relaxed) {
            return Err(t::ACTUALIZAR_CANCELADA.into());
        }
        let n = match lector.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("{} ({e})", t::ACTUALIZAR_ERROR_RED)),
        };
        total += n as u64;
        if total > archivo.tamano {
            return Err(t::ACTUALIZAR_ERROR_VERIFICAR.into());
        }
        hash.update(&buffer[..n]);
        salida
            .write_all(&buffer[..n])
            .map_err(|e| error_disco(&e))?;
        bajados.store(total, Ordering::Relaxed);
        ctx.request_repaint();
    }
    salida.sync_all().map_err(|e| error_disco(&e))?;
    if total != archivo.tamano || !mismo_hash(&hash.finalize(), &archivo.sha256) {
        return Err(t::ACTUALIZAR_ERROR_VERIFICAR.into());
    }
    Ok(())
}

/// Si el SHA-256 calculado es el que dice el JSON (en hexadecimal).
fn mismo_hash(calculado: &[u8], esperado: &str) -> bool {
    let hex: String = calculado.iter().map(|b| format!("{b:02x}")).collect();
    hex.eq_ignore_ascii_case(esperado.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versiones() {
        assert_eq!(Version::leer("v0.1.0"), Some(Version(0, 1, 0)));
        assert_eq!(Version::leer("1.10.2-beta"), Some(Version(1, 10, 2)));
        assert_eq!(Version::leer("1.2"), None);
        assert_eq!(Version::leer("1.2.3.4"), None);
        assert_eq!(Version::leer("uno"), None);
        // 0.10 es más nueva que 0.9 (no es orden alfabético).
        assert!(Version(0, 10, 0) > Version(0, 9, 5));
    }

    /// El JSON tal como lo arma `empaquetado/datos_actualizacion.py`.
    const EJEMPLO: &str = r#"{
  "version": "0.2.0",
  "fecha": "2027-01-10",
  "cambios": ["Cajones con correderas ocultas", "Arreglo: el PDF de planos cortaba las cotas"],
  "archivos": [
    {"plataforma": "deb", "nombre": "garlopa_0.2.0_amd64.deb", "url": "https://github.com/x/y/releases/download/v0.2.0/garlopa_0.2.0_amd64.deb", "tamano": 2, "sha256": "ab"},
    {"plataforma": "windows", "nombre": "garlopa_0.2.0_x64-setup.exe", "url": "https://github.com/x/y/releases/download/v0.2.0/garlopa_0.2.0_x64-setup.exe", "tamano": 1, "sha256": "cd"}
  ]
}"#;

    #[test]
    fn lee_los_datos_y_elige_el_instalador() {
        let d = leer_datos(EJEMPLO).unwrap_or_else(|e| panic!("{e}"));
        assert!(d.es_mas_nueva_que("0.1.0"));
        assert!(!d.es_mas_nueva_que("0.2.0"));
        assert!(!d.es_mas_nueva_que("0.3.0"));
        let exe = d.archivo_para(&Forma::Instalador(PathBuf::new()));
        assert_eq!(exe.map(|a| a.tamano), Some(1));
        assert_eq!(
            d.archivo_para(&Forma::Deb).map(|a| a.plataforma.as_str()),
            Some("deb")
        );
        assert!(d.archivo_para(&Forma::AppImage(PathBuf::new())).is_none());
        assert!(d.archivo_para(&Forma::Manual).is_none());
        assert_eq!(
            es_arreglo(&d.cambios[1]),
            Some("el PDF de planos cortaba las cotas")
        );
        assert_eq!(es_arreglo(&d.cambios[0]), None);
        assert_eq!(
            texto_del_cambio(&d.cambios[1]),
            "El PDF de planos cortaba las cotas"
        );
        assert_eq!(fecha_local(&d.fecha), "10/01/2027");
        assert_eq!(fecha_local("pronto"), "pronto");
        assert!(leer_datos("{\"version\": \"nueva\"}").is_err());
        assert!(leer_datos("no es json").is_err());
    }

    #[test]
    fn el_nombre_no_elige_la_carpeta() {
        let mut a = leer_datos(EJEMPLO)
            .unwrap_or_else(|e| panic!("{e}"))
            .archivos
            .remove(1);
        a.nombre = "../../malo.exe".into();
        let d = destino(&Forma::Manual, &a).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(d.file_name().and_then(|n| n.to_str()), Some("malo.exe"));
        assert!(d.starts_with(std::env::temp_dir()));
    }

    #[test]
    fn verifica_el_hash() {
        // SHA-256 de «abc» (FIPS 180-2, ejemplo B.1).
        let h = Sha256::digest(b"abc");
        assert!(mismo_hash(
            &h,
            "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        ));
        assert!(!mismo_hash(&h, "00"));
    }

    /// Baja un archivo local, verifica tamaño y SHA-256, y rechaza uno que no coincide.
    #[test]
    fn descarga_y_verifica() {
        let dir = std::env::temp_dir().join(format!("garlopa_descarga_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let origen = dir.join("origen.exe");
        std::fs::write(&origen, b"abc").unwrap_or_else(|e| panic!("{e}"));
        let mut archivo = Archivo {
            plataforma: "windows".into(),
            nombre: "origen.exe".into(),
            url: origen.display().to_string(),
            tamano: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
        };
        let (bajados, cancelar, ctx) = (
            AtomicU64::new(0),
            AtomicBool::new(false),
            egui::Context::default(),
        );
        let destino = dir.join("bajado.exe");
        let bajar = |a: &Archivo, local| descargar(a, &destino, local, &bajados, &cancelar, &ctx);
        assert_eq!(bajar(&archivo, true), Ok(()));
        assert_eq!(std::fs::read(&destino).ok().as_deref(), Some(&b"abc"[..]));
        assert_eq!(bajados.load(Ordering::Relaxed), 3);
        // Sin permiso para rutas locales (los datos de GitHub), solo https.
        assert!(bajar(&archivo, false).is_err());
        // Otro contenido con el mismo tamaño: no pasa la verificación.
        archivo.sha256 = "00".repeat(32);
        assert_eq!(
            bajar(&archivo, true),
            Err(t::ACTUALIZAR_ERROR_VERIFICAR.to_owned())
        );
        // Más largo de lo anunciado.
        archivo.tamano = 2;
        assert_eq!(
            bajar(&archivo, true),
            Err(t::ACTUALIZAR_ERROR_VERIFICAR.to_owned())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Contra GitHub de verdad (usa la red: `cargo test -p garlopa -- --ignored red_real`).
    /// Prueba la conexión segura (rustls con los certificados del sistema). Sin versiones
    /// publicadas, GitHub contesta 404; con alguna, llegan sus datos.
    #[test]
    #[ignore = "usa la red"]
    fn red_real() {
        match obtener_datos() {
            Ok(d) => assert!(Version::leer(&d.version).is_some()),
            Err(e) => assert_eq!(e, t::ACTUALIZAR_ERROR_SIN_PUBLICAR),
        }
    }

    /// Cada versión tiene que tener su sección en CAMBIOS.md: el CI no la publica si falta.
    #[test]
    fn cambios_tiene_la_version_actual() {
        let cambios = include_str!("../../../CAMBIOS.md");
        let encabezado = format!("## {} (", version_actual());
        assert!(
            cambios.lines().any(|l| l.starts_with(&encabezado)),
            "Falta «{encabezado}AAAA-MM-DD)» en CAMBIOS.md"
        );
    }
}
