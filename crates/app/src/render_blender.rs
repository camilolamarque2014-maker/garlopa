//! Ver → Render con Blender (Cycles): una imagen fotorrealista del mueble con el Blender
//! que tenga instalado el usuario (ESPECIFICACION 7.4.1, DECISIONES 2026-12-05).
//!
//! Garlopa arma la escena (`exportar::blender`): las piezas con sus cortes, los herrajes,
//! la madera de cada pieza y la cámara del visor. Blender corre en segundo plano con el
//! script que arma los materiales y renderiza con Cycles; acá se sigue el avance leyendo
//! lo que imprime, y al final se muestra la imagen y se puede guardar.
//!
//! Todo lo pesado (las mallas con los cortes y Blender) corre en un hilo aparte.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use exportar::blender::{Camara, Escena, Fondo, Material, Objeto, Opciones};
use geometria::csg::pieza_con_cortes;
use geometria::mecanizados::mecanizados;
use nucleo::{IdPieza, Proyecto};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

/// Para usar un Blender que no se encuentra solo: la ruta de su programa.
const ENV_BLENDER: &str = "GARLOPA_BLENDER";
pub const URL_BLENDER: &str = "https://www.blender.org/download/";

/// Tamaños de la imagen: (texto, ancho, alto).
const TAMANOS: [(&str, u32, u32); 4] = [
    (t::RENDER_TAMANO_HD, 1280, 720),
    (t::RENDER_TAMANO_FULL_HD, 1920, 1080),
    (t::RENDER_TAMANO_CUADRADA, 1080, 1080),
    (t::RENDER_TAMANO_4K, 3840, 2160),
];

/// Calidades: (texto, muestras de Cycles por píxel).
const CALIDADES: [(&str, u32); 3] = [
    (t::RENDER_CALIDAD_BORRADOR, 32),
    (t::RENDER_CALIDAD_NORMAL, 128),
    (t::RENDER_CALIDAD_ALTA, 512),
];

/// Lo que se recuerda entre una vez y otra (mientras la app está abierta).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elegido {
    tamano: usize,
    calidad: usize,
    fondo: Fondo,
}

impl Default for Elegido {
    fn default() -> Self {
        Self {
            tamano: 0,
            calidad: 1,
            fondo: Fondo::Blanco,
        }
    }
}

impl Elegido {
    pub fn opciones(&self) -> Opciones {
        let (_, ancho, alto) = TAMANOS[self.tamano.min(TAMANOS.len() - 1)];
        let (_, muestras) = CALIDADES[self.calidad.min(CALIDADES.len() - 1)];
        Opciones {
            ancho,
            alto,
            muestras,
            fondo: self.fondo,
        }
    }
}

// --- Buscar Blender ---

/// El programa de Blender, si está instalado.
pub fn buscar_blender() -> Option<PathBuf> {
    if let Some(r) = std::env::var_os(ENV_BLENDER).map(PathBuf::from) {
        return r.is_file().then_some(r);
    }
    let nombre = if cfg!(windows) {
        "blender.exe"
    } else {
        "blender"
    };
    if let Some(r) = std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .map(|d| d.join(nombre))
        .find(|r| r.is_file())
    {
        return Some(r);
    }
    candidatos().into_iter().find(|r| r.is_file())
}

/// Donde lo dejan los instaladores de cada sistema.
fn candidatos() -> Vec<PathBuf> {
    let mut lista = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA"] {
            let Some(base) = std::env::var_os(var).map(PathBuf::from) else {
                continue;
            };
            for carpeta in [
                base.join("Blender Foundation"),
                base.join("Programs").join("Blender Foundation"),
            ] {
                // «Blender 4.5», «Blender 5.0»…: la más nueva primero.
                let mut versiones: Vec<PathBuf> = std::fs::read_dir(&carpeta)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path().join("blender.exe"))
                    .collect();
                versiones.sort();
                lista.extend(versiones.into_iter().rev());
            }
        }
        // Blender de Steam: en la carpeta de Steam o en otra de sus bibliotecas (otro disco).
        if let Some(base) = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from) {
            let steam = base.join("Steam");
            let vdf = std::fs::read_to_string(steam.join(r"steamapps\libraryfolders.vdf"))
                .unwrap_or_default();
            for biblioteca in std::iter::once(steam).chain(bibliotecas_de_steam(&vdf)) {
                lista.push(biblioteca.join(r"steamapps\common\Blender\blender.exe"));
            }
        }
    } else {
        lista.push(PathBuf::from("/snap/bin/blender"));
        lista.push(PathBuf::from(
            "/var/lib/flatpak/exports/bin/org.blender.Blender",
        ));
        if let Some(casa) = std::env::var_os("HOME").map(PathBuf::from) {
            lista.push(casa.join(".local/share/flatpak/exports/bin/org.blender.Blender"));
        }
        lista.push(PathBuf::from("/opt/blender/blender"));
    }
    lista
}

/// Las carpetas de las bibliotecas de Steam, de `libraryfolders.vdf` (líneas
/// `"path"  "D:\\SteamLibrary"`, separados por tabulaciones).
fn bibliotecas_de_steam(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|l| {
            let resto = l.trim().strip_prefix("\"path\"")?.trim();
            let valor = resto.strip_prefix('"')?.strip_suffix('"')?;
            Some(PathBuf::from(valor.replace("\\\\", "\\")))
        })
        .collect()
}

// --- La escena ---

/// El material de cada pieza visible, con los datos del catálogo (que quedan en el
/// documento). Se arma en el hilo de la interfaz; las mallas, en el del render.
fn materiales(doc: &Documento) -> HashMap<IdPieza, Material> {
    doc.proyecto
        .piezas_visibles()
        .map(|p| {
            let nombre = doc
                .material(&p.material)
                .map_or_else(|| p.material.to_string(), |m| m.nombre().to_owned());
            let madera = crate::escena_modelo::veta_de(doc, p).and_then(|veta| {
                let nucleo::Material::Madera(m) = doc.material(&p.material)? else {
                    return None;
                };
                Some(Material::Madera {
                    nombre: nombre.clone(),
                    color_base: nucleo::material::color_desde_hex(&m.color_base)?,
                    color_veta: nucleo::material::color_desde_hex(m.color_veta.as_deref()?)?,
                    escala_veta_mm: f64::from(veta.escala_mm),
                    a_lo_ancho: veta.a_lo_ancho,
                    figura: m.figura.clone().unwrap_or_default(),
                    semilla: veta.semilla,
                })
            });
            let material = madera.unwrap_or_else(|| Material::Liso {
                nombre,
                color: doc.color_de_pieza(p),
                metal: false,
            });
            (p.id, material)
        })
        .collect()
}

fn camara(c: &render::Camara) -> Camara {
    let b = c.base();
    let a = |v: glam::Vec3| v.as_dvec3().to_array();
    Camara {
        ojo: a(c.ojo()),
        adelante: a(b.adelante),
        arriba: a(b.arriba),
        perspectiva: c.proyeccion == render::camara::Proyeccion::Perspectiva,
        fov_vertical: f64::from(render::camara::FOV_VERTICAL),
        alto_visible: f64::from(c.alto_visible()),
    }
}

/// Las piezas (con los cortes de sus uniones) y los herrajes, como objetos de Blender.
fn objetos(proyecto: &Proyecto, materiales: &HashMap<IdPieza, Material>) -> Vec<Objeto> {
    let m = mecanizados(proyecto);
    let mut objetos = Vec::new();
    for p in proyecto.piezas_visibles() {
        let ops = m.operaciones.get(&p.id).map_or(&[][..], Vec::as_slice);
        let malla = pieza_con_cortes(&p.medidas, ops);
        let material = materiales
            .get(&p.id)
            .cloned()
            .unwrap_or_else(|| Material::Liso {
                nombre: p.material.to_string(),
                color: [200, 200, 200],
                metal: false,
            });
        let q = p.transformacion.rotacion;
        objetos.push(Objeto {
            nombre: p.nombre.clone(),
            vertices: malla.vertices.iter().flatten().map(|&v| v as f32).collect(),
            triangulos: malla.triangulos.iter().flatten().copied().collect(),
            posicion: p.transformacion.posicion.to_array(),
            rotacion: [q.x, q.y, q.z, q.w],
            material,
        });
    }
    for s in crate::exportaciones::sueltos_visibles(proyecto, &m.herrajes) {
        let metal = s.material != t::MATERIAL_HERRAJE_MADERA;
        objetos.push(Objeto {
            vertices: s
                .triangulos
                .iter()
                .flatten()
                .flat_map(|v| v.as_vec3().to_array())
                .collect(),
            triangulos: (0..s.triangulos.len() as u32 * 3).collect(),
            posicion: [0.0; 3],
            rotacion: [0.0, 0.0, 0.0, 1.0],
            material: Material::Liso {
                nombre: s.material.clone(),
                color: s.color,
                metal,
            },
            nombre: s.nombre,
        });
    }
    objetos
}

/// Lo que hace falta para armar la escena en otro hilo.
struct Pedido {
    proyecto: Proyecto,
    materiales: HashMap<IdPieza, Material>,
    camara: Camara,
    opciones: Opciones,
}

impl Pedido {
    fn new(doc: &Documento, c: &render::Camara, opciones: Opciones) -> Self {
        Self {
            proyecto: doc.proyecto.clone(),
            materiales: materiales(doc),
            camara: camara(c),
            opciones,
        }
    }

    fn escena(self) -> Escena {
        Escena {
            objetos: objetos(&self.proyecto, &self.materiales),
            camara: self.camara,
            opciones: self.opciones,
        }
    }
}

/// Una carpeta de trabajo para el render. En Linux, en la caché del usuario y no en /tmp:
/// el Blender de Flatpak no ve el /tmp del sistema.
fn carpeta_de_trabajo() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::temp_dir()
    } else {
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(std::env::temp_dir)
    };
    base.join("garlopa").join("render")
}

// --- Correr Blender ---

enum Mensaje {
    Avance(f32),
    Dispositivo(String),
    Linea(String),
    Fin(Result<PathBuf, String>),
}

/// El avance de Cycles en una línea de Blender: «Sample 12/128» (o «12 / 128 samples»).
fn avance_de(linea: &str) -> Option<f32> {
    let minusculas = linea.to_ascii_lowercase();
    if !minusculas.contains("sample") {
        return None;
    }
    let mut resultado = None;
    for (i, _) in minusculas.match_indices('/') {
        let antes = minusculas[..i].trim_end();
        let hecho: String = antes
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let despues = minusculas[i + 1..].trim_start();
        let total: String = despues.chars().take_while(char::is_ascii_digit).collect();
        if let (Ok(a), Ok(b)) = (hecho.parse::<f32>(), total.parse::<f32>())
            && b > 0.0
            && a <= b
        {
            resultado = Some(a / b);
        }
    }
    resultado
}

/// Corre Blender con la escena y manda lo que va pasando.
fn correr(
    pedido: Pedido,
    blender: PathBuf,
    hijo: Arc<Mutex<Option<Child>>>,
    cancelado: Arc<AtomicBool>,
    tx: mpsc::Sender<Mensaje>,
    ctx: egui::Context,
) {
    let fin = |r: Result<PathBuf, String>| {
        let _ = tx.send(Mensaje::Fin(r));
        ctx.request_repaint();
    };
    let carpeta = carpeta_de_trabajo().join(format!("{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&carpeta);
    if let Err(e) = pedido.escena().escribir_carpeta(&carpeta) {
        return fin(Err(format!("{} ({e})", t::RENDER_ERROR_ESCENA)));
    }
    let salida = carpeta.join("render.png");
    let mut comando = Command::new(&blender);
    comando
        .arg("--background")
        .arg("--factory-startup")
        .arg("--python-exit-code")
        .arg("1")
        .arg("--python")
        .arg(carpeta.join(exportar::blender::NOMBRE_SCRIPT))
        .arg("--")
        .arg(carpeta.join(exportar::blender::NOMBRE_ESCENA))
        .arg("render")
        .arg(&salida)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Desde el AppImage, que Blender no herede sus bibliotecas ni su Python.
    if std::env::var_os("APPIMAGE").is_some() {
        for v in ["LD_LIBRARY_PATH", "PYTHONHOME", "PYTHONPATH", "LD_PRELOAD"] {
            comando.env_remove(v);
        }
    }
    #[cfg(windows)]
    {
        // Sin ventana de consola.
        use std::os::windows::process::CommandExt;
        comando.creation_flags(0x0800_0000);
    }
    if cancelado.load(Ordering::Relaxed) {
        return fin(Err(t::RENDER_CANCELADO.into()));
    }
    let mut proceso = match comando.spawn() {
        Ok(p) => p,
        Err(e) => return fin(Err(format!("{} ({e})", t::RENDER_ERROR_ABRIR))),
    };
    let stdout = proceso.stdout.take();
    let stderr = proceso.stderr.take();
    if let Ok(mut h) = hijo.lock() {
        *h = Some(proceso);
    }
    // Los errores, en otro hilo (si no, Blender se puede trabar escribiendo).
    let tx_error = tx.clone();
    let lector_errores = std::thread::spawn(move || {
        if let Some(e) = stderr {
            for linea in BufReader::new(e).lines().map_while(Result::ok) {
                let _ = tx_error.send(Mensaje::Linea(linea));
            }
        }
    });
    if let Some(s) = stdout {
        for linea in BufReader::new(s).lines().map_while(Result::ok) {
            if let Some(a) = avance_de(&linea) {
                let _ = tx.send(Mensaje::Avance(a));
            }
            if let Some(d) = linea.strip_prefix("GARLOPA DISPOSITIVO ") {
                let _ = tx.send(Mensaje::Dispositivo(d.trim().to_owned()));
            }
            let _ = tx.send(Mensaje::Linea(linea));
            ctx.request_repaint();
        }
    }
    let _ = lector_errores.join();
    let estado = hijo
        .lock()
        .ok()
        .and_then(|mut h| h.take())
        .map(|mut p| p.wait());
    if cancelado.load(Ordering::Relaxed) {
        return fin(Err(t::RENDER_CANCELADO.into()));
    }
    match estado {
        Some(Ok(e)) if e.success() && salida.is_file() => fin(Ok(salida)),
        Some(Ok(e)) => fin(Err(format!("{} ({e})", t::RENDER_ERROR_BLENDER))),
        Some(Err(e)) => fin(Err(format!("{} ({e})", t::RENDER_ERROR_BLENDER))),
        None => fin(Err(t::RENDER_ERROR_BLENDER.into())),
    }
}

// --- La ventana ---

enum Estado {
    Opciones,
    Renderizando {
        rx: mpsc::Receiver<Mensaje>,
        hijo: Arc<Mutex<Option<Child>>>,
        cancelado: Arc<AtomicBool>,
        inicio: Instant,
        avance: f32,
        dispositivo: Option<String>,
    },
    Listo {
        ruta: PathBuf,
        textura: egui::TextureHandle,
        segundos: u64,
    },
    Error(String),
}

pub struct VentanaRender {
    estado: Estado,
    blender: Option<PathBuf>,
    pub elegido: Elegido,
    /// Las últimas líneas de Blender, para mostrar si algo falla.
    ultimas: VecDeque<String>,
}

/// Lo que la ventana le pide a la app.
pub enum PedidoVentana {
    /// Exportar la escena para abrirla en Blender, con estas opciones.
    Exportar(Opciones),
}

impl VentanaRender {
    pub fn new(elegido: Elegido) -> Self {
        Self {
            estado: Estado::Opciones,
            blender: buscar_blender(),
            elegido,
            ultimas: VecDeque::new(),
        }
    }

    /// Muestra la ventana. Devuelve si sigue abierta y lo que se pidió.
    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        doc: &Documento,
        camara_visor: &render::Camara,
        paleta: &Paleta,
        frame: &eframe::Frame,
    ) -> (bool, Option<PedidoVentana>) {
        self.recibir(ctx);
        let mut abierta = true;
        let mut cerrar = false;
        let mut pedido = None;
        egui::Window::new(t::RENDER_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                ui.set_max_width(600.0);
                let mut nuevo = None;
                match &self.estado {
                    Estado::Opciones => {
                        self.opciones(ui, paleta, doc, camara_visor, &mut nuevo, &mut pedido);
                    }
                    Estado::Renderizando {
                        inicio,
                        avance,
                        dispositivo,
                        cancelado,
                        hijo,
                        ..
                    } => {
                        ui.label(t::RENDER_TRABAJANDO);
                        ui.add(
                            egui::ProgressBar::new(*avance)
                                .show_percentage()
                                .animate(*avance <= 0.0),
                        );
                        let texto = match dispositivo.as_deref() {
                            None => t::RENDER_PREPARANDO.to_owned(),
                            Some("CPU") => t::RENDER_CON_PROCESADOR.to_owned(),
                            Some(placa) => t::render_con_placa(placa),
                        };
                        ui.label(egui::RichText::new(texto).color(paleta.texto_tenue));
                        ui.label(
                            egui::RichText::new(t::render_tiempo(inicio.elapsed().as_secs()))
                                .small()
                                .color(paleta.texto_tenue),
                        );
                        if ui.button(t::BOTON_CANCELAR).clicked() {
                            cancelado.store(true, Ordering::Relaxed);
                            if let Ok(mut h) = hijo.lock()
                                && let Some(p) = h.as_mut()
                            {
                                let _ = p.kill();
                            }
                        }
                        ctx.request_repaint_after(Duration::from_millis(500));
                    }
                    Estado::Listo {
                        ruta,
                        textura,
                        segundos,
                    } => {
                        let tamano = textura.resolution_vec2();
                        let ancho = tamano.x.min(560.0);
                        let alto = ancho * tamano.y / tamano.x.max(1.0);
                        ui.image((textura.id(), egui::vec2(ancho, alto)));
                        ui.label(
                            egui::RichText::new(t::render_listo(*segundos))
                                .small()
                                .color(paleta.texto_tenue),
                        );
                        ui.horizontal(|ui| {
                            if ui.button(t::RENDER_GUARDAR).clicked() {
                                guardar_imagen(ruta, doc, frame, &mut nuevo);
                            }
                            if ui.button(t::RENDER_OTRA_VEZ).clicked() {
                                nuevo = Some(Estado::Opciones);
                            }
                        });
                    }
                    Estado::Error(e) => {
                        ui.label(egui::RichText::new(e.as_str()).color(paleta.error));
                        if !self.ultimas.is_empty() {
                            egui::CollapsingHeader::new(t::RENDER_DETALLE).show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(200.0)
                                    .show(ui, |ui| {
                                        for l in &self.ultimas {
                                            ui.label(egui::RichText::new(l).monospace().small());
                                        }
                                    });
                            });
                        }
                        if ui.button(t::RENDER_VOLVER).clicked() {
                            nuevo = Some(Estado::Opciones);
                        }
                    }
                }
                if let Some(e) = nuevo {
                    self.estado = e;
                }
                ui.add_space(4.0);
                if !matches!(self.estado, Estado::Renderizando { .. })
                    && ui.button(t::BOTON_CERRAR).clicked()
                {
                    cerrar = true;
                }
            });
        if !abierta || cerrar {
            self.cancelar();
        }
        (abierta && !cerrar, pedido)
    }

    fn opciones(
        &mut self,
        ui: &mut egui::Ui,
        paleta: &Paleta,
        doc: &Documento,
        camara_visor: &render::Camara,
        nuevo: &mut Option<Estado>,
        pedido: &mut Option<PedidoVentana>,
    ) {
        ui.label(t::RENDER_EXPLICACION);
        ui.add_space(6.0);
        match &self.blender {
            Some(r) => {
                ui.label(
                    egui::RichText::new(t::render_blender_en(&r.display().to_string()))
                        .small()
                        .color(paleta.texto_tenue),
                );
            }
            None => {
                ui.label(egui::RichText::new(t::RENDER_SIN_BLENDER).color(paleta.aviso));
                ui.horizontal(|ui| {
                    if ui.button(t::RENDER_BAJAR_BLENDER).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(URL_BLENDER));
                    }
                    if ui.button(t::RENDER_BUSCAR_OTRA_VEZ).clicked() {
                        self.blender = buscar_blender();
                    }
                });
            }
        }
        ui.add_space(6.0);
        egui::Grid::new("render_opciones")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label(t::RENDER_TAMANO);
                egui::ComboBox::from_id_salt("render_tamano")
                    .selected_text(TAMANOS[self.elegido.tamano].0)
                    .show_ui(ui, |ui| {
                        for (i, (texto, _, _)) in TAMANOS.iter().enumerate() {
                            ui.selectable_value(&mut self.elegido.tamano, i, *texto);
                        }
                    });
                ui.end_row();
                ui.label(t::RENDER_CALIDAD);
                ui.horizontal(|ui| {
                    for (i, (texto, _)) in CALIDADES.iter().enumerate() {
                        ui.radio_value(&mut self.elegido.calidad, i, *texto);
                    }
                })
                .response
                .on_hover_text(t::RENDER_CALIDAD_AYUDA);
                ui.end_row();
                ui.label(t::RENDER_FONDO);
                ui.horizontal(|ui| {
                    for (fondo, texto) in [
                        (Fondo::Blanco, t::RENDER_FONDO_BLANCO),
                        (Fondo::Gris, t::RENDER_FONDO_GRIS),
                        (Fondo::Transparente, t::RENDER_FONDO_TRANSPARENTE),
                    ] {
                        ui.radio_value(&mut self.elegido.fondo, fondo, texto);
                    }
                });
                ui.end_row();
            });
        ui.label(
            egui::RichText::new(t::RENDER_CAMARA)
                .small()
                .color(paleta.texto_tenue),
        );
        ui.add_space(6.0);
        let hay_piezas = doc.proyecto.piezas_visibles().next().is_some();
        if !hay_piezas {
            ui.label(egui::RichText::new(t::EXPORTAR_SIN_PIEZAS).color(paleta.aviso));
        }
        ui.horizontal(|ui| {
            let boton = egui::Button::new(egui::RichText::new(t::RENDER_RENDERIZAR).strong())
                .fill(paleta.acento);
            if ui
                .add_enabled(self.blender.is_some() && hay_piezas, boton)
                .clicked()
                && let Some(blender) = self.blender.clone()
            {
                *nuevo = Some(self.empezar(doc, camara_visor, blender, ui.ctx()));
            }
            if ui
                .add_enabled(hay_piezas, egui::Button::new(t::RENDER_EXPORTAR))
                .on_hover_text(t::RENDER_EXPORTAR_AYUDA)
                .clicked()
            {
                *pedido = Some(PedidoVentana::Exportar(self.elegido.opciones()));
            }
        });
    }

    fn empezar(
        &mut self,
        doc: &Documento,
        camara_visor: &render::Camara,
        blender: PathBuf,
        ctx: &egui::Context,
    ) -> Estado {
        self.ultimas.clear();
        let pedido = Pedido::new(doc, camara_visor, self.elegido.opciones());
        let (tx, rx) = mpsc::channel();
        let hijo = Arc::new(Mutex::new(None));
        let cancelado = Arc::new(AtomicBool::new(false));
        let (h, c, contexto) = (hijo.clone(), cancelado.clone(), ctx.clone());
        let hilo = std::thread::Builder::new()
            .name("render_blender".into())
            .spawn(move || correr(pedido, blender, h, c, tx, contexto));
        match hilo {
            Ok(_) => Estado::Renderizando {
                rx,
                hijo,
                cancelado,
                inicio: Instant::now(),
                avance: 0.0,
                dispositivo: None,
            },
            Err(e) => Estado::Error(format!("{} ({e})", t::RENDER_ERROR_ABRIR)),
        }
    }

    /// Lo que llegó del hilo del render.
    fn recibir(&mut self, ctx: &egui::Context) {
        let Estado::Renderizando {
            rx,
            avance,
            dispositivo,
            inicio,
            ..
        } = &mut self.estado
        else {
            return;
        };
        let mut fin = None;
        while let Ok(m) = rx.try_recv() {
            match m {
                Mensaje::Avance(a) => *avance = a,
                Mensaje::Dispositivo(d) => *dispositivo = Some(d),
                Mensaje::Linea(l) => {
                    self.ultimas.push_back(l);
                    while self.ultimas.len() > 40 {
                        self.ultimas.pop_front();
                    }
                }
                Mensaje::Fin(r) => fin = Some(r),
            }
        }
        let segundos = inicio.elapsed().as_secs();
        match fin {
            None => {}
            Some(Err(e)) => self.estado = Estado::Error(e),
            Some(Ok(ruta)) => {
                self.estado = match cargar_textura(ctx, &ruta) {
                    Ok(textura) => Estado::Listo {
                        ruta,
                        textura,
                        segundos,
                    },
                    Err(e) => Estado::Error(e),
                }
            }
        }
    }

    /// Corta un render en curso (al cerrar la ventana).
    fn cancelar(&mut self) {
        if let Estado::Renderizando {
            hijo, cancelado, ..
        } = &self.estado
        {
            cancelado.store(true, Ordering::Relaxed);
            if let Ok(mut h) = hijo.lock()
                && let Some(p) = h.as_mut()
            {
                let _ = p.kill();
            }
        }
    }
}

impl Drop for VentanaRender {
    fn drop(&mut self) {
        self.cancelar();
    }
}

fn cargar_textura(ctx: &egui::Context, ruta: &Path) -> Result<egui::TextureHandle, String> {
    let bytes = std::fs::read(ruta).map_err(|e| format!("{} ({e})", t::RENDER_ERROR_IMAGEN))?;
    let (ancho, alto, rgba) = exportar::blender::leer_png(&bytes)
        .map_err(|e| format!("{} ({e})", t::RENDER_ERROR_IMAGEN))?;
    let imagen = egui::ColorImage::from_rgba_unmultiplied([ancho as usize, alto as usize], &rgba);
    Ok(ctx.load_texture("render_blender", imagen, egui::TextureOptions::LINEAR))
}

fn guardar_imagen(ruta: &Path, doc: &Documento, frame: &eframe::Frame, nuevo: &mut Option<Estado>) {
    let mut d = rfd::FileDialog::new()
        .set_title(t::RENDER_GUARDAR)
        .add_filter(t::FILTRO_PNG, &["png"])
        .set_file_name(format!(
            "{}.png",
            crate::exportaciones::nombre_de_archivo(&doc.nombre_visible())
        ))
        .set_parent(frame);
    if let Some(dir) = doc.ruta().and_then(Path::parent) {
        d = d.set_directory(dir);
    }
    let Some(mut destino) = d.save_file() else {
        return;
    };
    if destino.extension().is_none() {
        destino.set_extension("png");
    }
    if let Err(e) = std::fs::copy(ruta, &destino) {
        *nuevo = Some(Estado::Error(format!("{} ({e})", t::RENDER_ERROR_GUARDAR)));
    }
}

/// «Exportar para Blender»: escribe la escena, el script y las instrucciones en una carpeta
/// nueva dentro de `carpeta`. Devuelve el aviso para el usuario.
pub fn exportar_escena(
    doc: &Documento,
    camara_visor: &render::Camara,
    opciones: Opciones,
) -> impl FnOnce(PathBuf) -> Result<String, String> + Send + 'static + use<> {
    let pedido = Pedido::new(doc, camara_visor, opciones);
    let nombre = format!(
        "{} - Blender",
        crate::exportaciones::nombre_de_archivo(&doc.nombre_visible())
    );
    move |carpeta: PathBuf| {
        let destino = carpeta.join(nombre);
        pedido
            .escena()
            .escribir_carpeta(&destino)
            .map_err(|e| e.to_string())?;
        Ok(t::exportado_en(&destino.display().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avance_de_cycles() {
        // Blender 3.x y 4.x.
        let l = "Fra:1 Mem:41.2M (Peak 52M) | Time:00:02.13 | Remaining:00:09.21 | Mem:12M, Peak:14M | Scene, ViewLayer | Sample 32/128";
        assert_eq!(avance_de(l), Some(0.25));
        assert_eq!(avance_de("Rendered 64 / 128 samples"), Some(0.5));
        // Rutas con barras pero sin «sample»: nada.
        assert_eq!(avance_de("Read blend: /home/a/b/1/2"), None);
        assert_eq!(avance_de("Sample 0/0"), None);
    }

    /// La mesa de pino de la demostración: cada pieza con su malla y su madera, y la cámara.
    /// `GARLOPA_ESCENA_BLENDER=carpeta` deja la escena escrita, para abrirla en Blender.
    #[test]
    fn escena_de_una_mesa() {
        use nucleo::material::Catalogo;
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.herrajes =
            nucleo::herrajes::DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        // La mesa de pino de la demostración (`GARLOPA_DEMO`).
        crate::app::cargar_demo(&mut doc);
        let mut camara = render::Camara::default();
        camara.encuadrar(
            glam::Vec3::ZERO,
            glam::Vec3::new(1200.0, 800.0, 750.0),
            16.0 / 9.0,
        );
        let escena = Pedido::new(&doc, &camara, Elegido::default().opciones()).escena();
        let piezas = doc.proyecto.piezas_visibles().count();
        assert!(piezas >= 5, "la mesa tiene {piezas} piezas");
        assert!(escena.objetos.len() >= piezas);
        let maderas = escena
            .objetos
            .iter()
            .filter(|o| matches!(o.material, Material::Madera { .. }))
            .count();
        assert!(maderas >= 5, "{maderas} piezas con veta");
        for o in &escena.objetos {
            assert_eq!(o.vertices.len() % 3, 0);
            assert_eq!(o.triangulos.len() % 3, 0);
            let n = (o.vertices.len() / 3) as u32;
            assert!(o.triangulos.iter().all(|&i| i < n), "{}", o.nombre);
        }
        assert!(escena.camara.perspectiva);
        if let Some(dir) = std::env::var_os("GARLOPA_ESCENA_BLENDER") {
            escena
                .escribir_carpeta(Path::new(&dir))
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }

    #[test]
    fn bibliotecas_steam() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(
            bibliotecas_de_steam(vdf),
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\SteamLibrary")
            ]
        );
    }

    #[test]
    fn opciones_elegidas() {
        let o = Elegido {
            tamano: 1,
            calidad: 2,
            fondo: Fondo::Gris,
        }
        .opciones();
        assert_eq!((o.ancho, o.alto, o.muestras), (1920, 1080, 512));
        assert_eq!(o.fondo, Fondo::Gris);
    }
}
