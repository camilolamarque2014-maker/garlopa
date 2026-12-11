//! Menú Archivo: Nuevo, Abrir, Guardar y Guardar como; la pregunta antes de perder
//! cambios; la miniatura del visor; el título de la ventana; el guardado automático y la
//! recuperación después de un cierre inesperado.
//!
//! Recuperación: cada instancia de la app tiene en la carpeta de recuperación un candado
//! `<pid>.lock` (bloqueado mientras corre), su copia automática `<pid>.garlopa` y
//! `<pid>.txt` con la ruta original del proyecto. Al cerrar bien se borran. Si al arrancar
//! hay un candado que nadie tiene bloqueado, esa instancia se cerró mal: si dejó copia, se
//! ofrece recuperarla.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use egui::{Rect, RichText, ViewportCommand};
use exportar::archivo::{self, EXTENSION, Manifiesto};
use nucleo::Proyecto;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::ventana_plantilla::{self, Eleccion};

/// Cada cuánto se guarda la copia automática si hay cambios.
const INTERVALO_AUTOGUARDADO: Duration = Duration::from_secs(5 * 60);
/// Lado mayor de la miniatura, en píxeles.
const LADO_MINIATURA: u32 = 256;
/// Si la captura del visor no llega en este tiempo, se guarda sin miniatura.
const ESPERA_MINIATURA: Duration = Duration::from_secs(2);

/// Lo que pidió el usuario desde el menú o con un atajo.
#[derive(Clone, Debug, PartialEq)]
pub enum Pedido {
    Nuevo,
    /// Proyecto nuevo con un mueble armado desde una plantilla.
    NuevoDesde(Box<Eleccion>),
    Abrir,
    AbrirRuta(PathBuf),
    Guardar,
    GuardarComo,
    Salir,
}

#[derive(Clone, Copy)]
enum Respuesta {
    Guardar,
    NoGuardar,
    Cancelar,
}

/// Un guardado en curso: espera la captura del visor para la miniatura.
struct Guardado {
    ruta: PathBuf,
    /// Lo que hay que hacer después (por ejemplo, abrir otro archivo).
    luego: Option<Pedido>,
    /// `None` mientras no llegó la captura; `Some(None)` si llegó y no sirvió.
    miniatura: Arc<Mutex<Option<Option<Vec<u8>>>>>,
    captura_pedida: bool,
    desde: Instant,
}

pub struct Archivo {
    pedido: Option<Pedido>,
    /// Pedido que espera la respuesta a "¿Guardar los cambios?".
    pregunta: Option<Pedido>,
    guardando: Option<Guardado>,
    error: Option<String>,
    salir_confirmado: bool,
    titulo: String,
    recuperacion: Recuperacion,
    /// Los últimos archivos abiertos o guardados, el más nuevo primero (preferencia).
    recientes: Vec<PathBuf>,
}

/// Cuántos archivos recientes se recuerdan.
pub const MAX_RECIENTES: usize = 8;

/// Pone `ruta` primera en la lista, sin repetirla, y corta la lista en [`MAX_RECIENTES`].
fn sumar_a_recientes(lista: &mut Vec<PathBuf>, ruta: &Path) {
    lista.retain(|r| r != ruta);
    lista.insert(0, ruta.to_path_buf());
    lista.truncate(MAX_RECIENTES);
}

impl Archivo {
    /// `inicial`: un archivo pasado por la línea de comandos (doble clic en el
    /// explorador de archivos).
    pub fn new(inicial: Option<PathBuf>) -> Self {
        let carpeta = eframe::storage_dir("garlopa").map(|d| d.join("recuperacion"));
        Self {
            pedido: inicial.map(Pedido::AbrirRuta),
            pregunta: None,
            guardando: None,
            error: None,
            salir_confirmado: false,
            titulo: String::new(),
            recuperacion: Recuperacion::iniciar(carpeta),
            recientes: Vec::new(),
        }
    }

    pub fn recientes(&self) -> &[PathBuf] {
        &self.recientes
    }

    /// La lista guardada en las preferencias.
    pub fn poner_recientes(&mut self, mut lista: Vec<PathBuf>) {
        lista.dedup();
        lista.truncate(MAX_RECIENTES);
        self.recientes = lista;
    }

    pub fn limpiar_recientes(&mut self) {
        self.recientes.clear();
    }

    pub fn intervalo_autoguardado(&self) -> Duration {
        self.recuperacion.intervalo
    }

    /// Cambia cada cuánto se hace la copia de recuperación (Preferencias).
    pub fn poner_intervalo_autoguardado(&mut self, intervalo: Duration) {
        self.recuperacion.intervalo = intervalo;
    }

    pub fn pedir(&mut self, pedido: Pedido) {
        self.pedido = Some(pedido);
    }

    /// Hay un diálogo abierto: los atajos de teclado no deben tocar el modelo.
    pub fn ocupado(&self) -> bool {
        self.pregunta.is_some()
            || self.guardando.is_some()
            || self.error.is_some()
            || !self.recuperacion.encontradas.is_empty()
    }

    /// Para la captura de desarrollo: cerrar sin preguntar.
    pub fn salir_sin_preguntar(&mut self) {
        self.salir_confirmado = true;
    }

    /// Al cerrar la app bien: borra la copia automática y el candado.
    pub fn al_salir(&mut self) {
        self.recuperacion.cerrar();
    }

    /// Una vez por cuadro. Devuelve `true` si cambió el proyecto entero (para que la app
    /// cancele la herramienta y encuadre las piezas).
    pub fn cuadro(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: &mut Documento,
        rect_visor: Option<Rect>,
    ) -> bool {
        let mut reemplazado = false;

        // Cerrar la ventana con cambios sin guardar: primero se pregunta.
        if ctx.input(|i| i.viewport().close_requested())
            && !self.salir_confirmado
            && (doc.hay_cambios() || self.guardando.is_some())
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.guardando.is_none() && self.pregunta.is_none() {
                self.pregunta = Some(Pedido::Salir);
            }
        }

        self.avanzar_guardado(ctx, frame, doc, rect_visor, &mut reemplazado);

        if !self.ocupado()
            && let Some(p) = self.pedido.take()
        {
            self.atender(p, ctx, frame, doc, &mut reemplazado);
        }

        self.dialogo_pregunta(ctx, frame, doc, &mut reemplazado);
        self.dialogo_error(ctx);
        self.dialogo_recuperar(ctx, doc, &mut reemplazado);

        self.recuperacion.tal_vez_autoguardar(ctx, doc);
        self.actualizar_titulo(ctx, doc);
        reemplazado
    }

    fn atender(
        &mut self,
        pedido: Pedido,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: &mut Documento,
        reemplazado: &mut bool,
    ) {
        match pedido {
            Pedido::Guardar => match doc.ruta() {
                Some(r) => self.empezar_guardado(ctx, r.to_path_buf(), None),
                None => self.atender(Pedido::GuardarComo, ctx, frame, doc, reemplazado),
            },
            Pedido::GuardarComo => {
                if let Some(r) = dialogo_guardar(frame, doc) {
                    self.empezar_guardado(ctx, r, None);
                }
            }
            otro => {
                if doc.hay_cambios() {
                    self.pregunta = Some(otro);
                } else {
                    self.ejecutar(otro, ctx, frame, doc, reemplazado);
                }
            }
        }
    }

    /// Hace un pedido que puede perder cambios, ya confirmado.
    fn ejecutar(
        &mut self,
        pedido: Pedido,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: &mut Documento,
        reemplazado: &mut bool,
    ) {
        match pedido {
            Pedido::Nuevo => {
                doc.reemplazar(
                    Proyecto::nuevo(),
                    None,
                    Manifiesto::nuevo(env!("CARGO_PKG_VERSION")),
                    false,
                );
                *reemplazado = true;
            }
            Pedido::NuevoDesde(e) => {
                doc.reemplazar(
                    Proyecto::nuevo(),
                    None,
                    Manifiesto::nuevo(env!("CARGO_PKG_VERSION")),
                    false,
                );
                if let Err(error) = doc.insertar_plantilla(&e.plantilla, &e.valores, &e.material) {
                    doc.avisar_error(ventana_plantilla::mensaje_error(&e.plantilla, &error));
                }
                *reemplazado = true;
            }
            Pedido::Abrir => {
                let mut dialogo = rfd::FileDialog::new()
                    .set_title(t::ARCHIVO_TITULO_ABRIR)
                    .add_filter(t::ARCHIVO_FILTRO, &[EXTENSION])
                    .set_parent(frame);
                if let Some(dir) = doc.ruta().and_then(Path::parent) {
                    dialogo = dialogo.set_directory(dir);
                }
                if let Some(ruta) = dialogo.pick_file() {
                    *reemplazado |= self.abrir_ruta(ruta, doc);
                }
            }
            Pedido::AbrirRuta(ruta) => *reemplazado |= self.abrir_ruta(ruta, doc),
            Pedido::Salir => {
                self.salir_confirmado = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Pedido::Guardar | Pedido::GuardarComo => {
                self.atender(pedido, ctx, frame, doc, reemplazado);
            }
        }
    }

    fn abrir_ruta(&mut self, ruta: PathBuf, doc: &mut Documento) -> bool {
        match archivo::abrir(&ruta) {
            Ok(abierto) => {
                sumar_a_recientes(&mut self.recientes, &ruta);
                let migrado = abierto.migrado_desde.is_some();
                doc.reemplazar(abierto.proyecto, Some(ruta), abierto.manifiesto, false);
                doc.versiones = abierto.versiones;
                if migrado {
                    doc.avisar(t::MENSAJE_MIGRADO.to_owned());
                } else {
                    doc.avisar(format!("{} {}", t::MENSAJE_ABIERTO, doc.nombre_visible()));
                }
                true
            }
            Err(e) => {
                self.error = Some(format!("{} «{}»: {e}.", t::ERROR_ABRIR, ruta.display()));
                // Si ya no existe (se borró o se movió), sale de los recientes.
                if !ruta.exists() {
                    self.recientes.retain(|r| r != &ruta);
                }
                false
            }
        }
    }

    fn empezar_guardado(&mut self, ctx: &egui::Context, ruta: PathBuf, luego: Option<Pedido>) {
        self.guardando = Some(Guardado {
            ruta,
            luego,
            miniatura: Arc::new(Mutex::new(None)),
            captura_pedida: false,
            desde: Instant::now(),
        });
        // La captura se pide en el próximo cuadro, cuando ya no se dibuja el diálogo que
        // llevó hasta acá.
        ctx.request_repaint();
    }

    fn avanzar_guardado(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: &mut Documento,
        rect_visor: Option<Rect>,
        reemplazado: &mut bool,
    ) {
        let Some(g) = &mut self.guardando else {
            return;
        };
        if !g.captura_pedida {
            g.captura_pedida = true;
            let destino = Arc::clone(&g.miniatura);
            let ppp = ctx.pixels_per_point();
            let ctx_hilo = ctx.clone();
            ctx.request_screenshot(move |imagen| {
                let png = miniatura_de(&imagen, rect_visor, ppp);
                if let Ok(mut m) = destino.lock() {
                    *m = Some(png);
                }
                ctx_hilo.request_repaint();
            });
            return;
        }
        let llegada = g.miniatura.lock().ok().and_then(|mut m| m.take());
        if llegada.is_none() && g.desde.elapsed() < ESPERA_MINIATURA {
            ctx.request_repaint_after(Duration::from_millis(50));
            return;
        }
        let Some(g) = self.guardando.take() else {
            return;
        };
        let png = llegada.flatten();
        doc.manifiesto.al_guardar(env!("CARGO_PKG_VERSION"));
        // Cada guardado con cambios deja una versión automática (se conservan las últimas).
        if let Err(e) =
            doc.versiones
                .agregar(&doc.proyecto, "", true, doc.manifiesto.modificado.clone())
        {
            log::warn!("no se pudo guardar la versión automática: {e}");
        }
        match archivo::guardar(
            &g.ruta,
            &doc.proyecto,
            &doc.manifiesto,
            png.as_deref(),
            &doc.versiones,
        ) {
            Ok(()) => {
                doc.avisar(format!("{} {}", t::MENSAJE_GUARDADO, g.ruta.display()));
                sumar_a_recientes(&mut self.recientes, &g.ruta);
                doc.marcar_guardado(g.ruta);
                if let Some(luego) = g.luego {
                    self.ejecutar(luego, ctx, frame, doc, reemplazado);
                }
            }
            Err(e) => {
                self.error = Some(format!("{} «{}»: {e}.", t::ERROR_GUARDAR, g.ruta.display()));
            }
        }
    }

    fn dialogo_pregunta(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: &mut Documento,
        reemplazado: &mut bool,
    ) {
        let Some(pedido) = self.pregunta.clone() else {
            return;
        };
        let mut respuesta = None;
        let modal = egui::Modal::new(egui::Id::unique("pregunta_guardar")).show(ctx, |ui| {
            ui.set_max_width(400.0);
            ui.heading(t::PREGUNTA_GUARDAR_TITULO);
            ui.add_space(6.0);
            ui.label(t::pregunta_guardar(&doc.nombre_visible()));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .button(RichText::new(t::BOTON_GUARDAR).strong())
                    .clicked()
                {
                    respuesta = Some(Respuesta::Guardar);
                }
                if ui.button(t::BOTON_NO_GUARDAR).clicked() {
                    respuesta = Some(Respuesta::NoGuardar);
                }
                if ui.button(t::BOTON_CANCELAR).clicked() {
                    respuesta = Some(Respuesta::Cancelar);
                }
            });
        });
        if respuesta.is_none() && modal.should_close() {
            respuesta = Some(Respuesta::Cancelar);
        }
        match respuesta {
            None => {}
            Some(Respuesta::Cancelar) => self.pregunta = None,
            Some(Respuesta::NoGuardar) => {
                self.pregunta = None;
                self.ejecutar(pedido, ctx, frame, doc, reemplazado);
            }
            Some(Respuesta::Guardar) => {
                self.pregunta = None;
                let ruta = doc
                    .ruta()
                    .map(Path::to_path_buf)
                    .or_else(|| dialogo_guardar(frame, doc));
                if let Some(r) = ruta {
                    self.empezar_guardado(ctx, r, Some(pedido));
                }
            }
        }
    }

    fn dialogo_error(&mut self, ctx: &egui::Context) {
        let Some(texto) = &self.error else {
            return;
        };
        let mut cerrar = false;
        let modal = egui::Modal::new(egui::Id::unique("error_archivo")).show(ctx, |ui| {
            ui.set_max_width(440.0);
            ui.heading(t::ERROR_TITULO_ARCHIVO);
            ui.add_space(6.0);
            ui.label(texto.as_str());
            ui.add_space(10.0);
            if ui.button(t::BOTON_ACEPTAR).clicked() {
                cerrar = true;
            }
        });
        if cerrar || modal.should_close() {
            self.error = None;
        }
    }

    fn dialogo_recuperar(
        &mut self,
        ctx: &egui::Context,
        doc: &mut Documento,
        reemplazado: &mut bool,
    ) {
        let Some(r) = self.recuperacion.encontradas.first() else {
            return;
        };
        let texto = t::texto_recuperar(&r.nombre, r.antiguedad);
        let mut respuesta = None;
        egui::Modal::new(egui::Id::unique("recuperar")).show(ctx, |ui| {
            ui.set_max_width(440.0);
            ui.heading(t::RECUPERAR_TITULO);
            ui.add_space(6.0);
            ui.label(texto);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .button(RichText::new(t::BOTON_RECUPERAR).strong())
                    .clicked()
                {
                    respuesta = Some(true);
                }
                if ui.button(t::BOTON_DESCARTAR).clicked() {
                    respuesta = Some(false);
                }
            });
        });
        // Este diálogo no se cierra con Esc ni con un clic afuera: hay que elegir.
        let Some(recuperar) = respuesta else {
            return;
        };
        let r = self.recuperacion.encontradas.remove(0);
        if recuperar {
            match archivo::abrir(&r.copia) {
                Ok(abierto) => {
                    doc.reemplazar(
                        abierto.proyecto,
                        r.ruta_original.clone(),
                        abierto.manifiesto,
                        true,
                    );
                    doc.versiones = abierto.versiones;
                    doc.avisar(t::MENSAJE_RECUPERADO.to_owned());
                    *reemplazado = true;
                    // La copia propia se hace ya, antes de borrar la vieja.
                    self.recuperacion.autoguardar(doc);
                }
                Err(e) => {
                    self.error = Some(format!("{} «{}»: {e}.", t::ERROR_ABRIR, r.nombre));
                    // Se deja la copia en la carpeta, por si alguien la puede rescatar.
                    return;
                }
            }
        }
        self.recuperacion.borrar_restos(&r.id);
    }

    fn actualizar_titulo(&mut self, ctx: &egui::Context, doc: &Documento) {
        let marca = if doc.hay_cambios() { " •" } else { "" };
        let guardando = if self.guardando.is_some() {
            format!(" ({})", t::MENSAJE_GUARDANDO)
        } else {
            String::new()
        };
        let titulo = format!(
            "{}{marca}{guardando} — {}",
            doc.nombre_visible(),
            t::NOMBRE_APP
        );
        if titulo != self.titulo {
            ctx.send_viewport_cmd(ViewportCommand::Title(titulo.clone()));
            self.titulo = titulo;
        }
    }
}

/// Diálogo nativo "Guardar como". Agrega la extensión si falta.
fn dialogo_guardar(frame: &eframe::Frame, doc: &Documento) -> Option<PathBuf> {
    let mut dialogo = rfd::FileDialog::new()
        .set_title(t::ARCHIVO_TITULO_GUARDAR)
        .add_filter(t::ARCHIVO_FILTRO, &[EXTENSION])
        .set_file_name(format!("{}.{EXTENSION}", doc.nombre_visible()))
        .set_can_create_directories(true)
        .set_parent(frame);
    if let Some(dir) = doc.ruta().and_then(Path::parent) {
        dialogo = dialogo.set_directory(dir);
    }
    dialogo.save_file().map(con_extension)
}

fn con_extension(ruta: PathBuf) -> PathBuf {
    let tiene = ruta
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION));
    if tiene {
        ruta
    } else {
        let mut s = ruta.into_os_string();
        s.push(".");
        s.push(EXTENSION);
        PathBuf::from(s)
    }
}

/// Recorta la captura de la ventana al visor y la codifica como PNG chico.
fn miniatura_de(imagen: &egui::ColorImage, rect: Option<Rect>, ppp: f32) -> Option<Vec<u8>> {
    let [ancho, alto] = imagen.resolution();
    let (x0, y0, x1, y1) = match rect {
        Some(r) => (
            ((r.left() * ppp).round().max(0.0) as usize).min(ancho),
            ((r.top() * ppp).round().max(0.0) as usize).min(alto),
            ((r.right() * ppp).round().max(0.0) as usize).min(ancho),
            ((r.bottom() * ppp).round().max(0.0) as usize).min(alto),
        ),
        None => (0, 0, ancho, alto),
    };
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let pixeles = imagen.pixels();
    let mut rgba = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
    for y in y0..y1 {
        for p in &pixeles[y * ancho + x0..y * ancho + x1] {
            rgba.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
        }
    }
    archivo::miniatura_png(&rgba, (x1 - x0) as u32, (y1 - y0) as u32, LADO_MINIATURA)
        .map_err(|e| log::warn!("{e}"))
        .ok()
}

// ---------------------------------------------------------------------------------------
// Guardado automático y recuperación
// ---------------------------------------------------------------------------------------

/// Una copia automática que dejó una instancia que se cerró mal.
struct Recuperable {
    /// El pid de esa instancia: nombre de sus archivos.
    id: String,
    copia: PathBuf,
    nombre: String,
    ruta_original: Option<PathBuf>,
    antiguedad: Duration,
}

struct Recuperacion {
    carpeta: Option<PathBuf>,
    id: String,
    /// Abierto y bloqueado mientras la app corre.
    candado: Option<fs::File>,
    intervalo: Duration,
    ultimo: Instant,
    /// Revisión del documento en la última copia (`None`: no hay copia).
    revision_copiada: Option<u64>,
    encontradas: Vec<Recuperable>,
    error_avisado: bool,
}

impl Recuperacion {
    fn iniciar(carpeta: Option<PathBuf>) -> Self {
        // `GARLOPA_AUTOGUARDADO=<segundos>` acorta el intervalo, para probar.
        let intervalo = std::env::var("GARLOPA_AUTOGUARDADO")
            .ok()
            .and_then(|s| s.parse().ok())
            .map_or(INTERVALO_AUTOGUARDADO, Duration::from_secs);
        let mut r = Self {
            carpeta: None,
            id: std::process::id().to_string(),
            candado: None,
            intervalo,
            ultimo: Instant::now(),
            revision_copiada: None,
            encontradas: Vec::new(),
            error_avisado: false,
        };
        let Some(carpeta) = carpeta else {
            log::warn!("No hay carpeta de datos: sin guardado automático.");
            return r;
        };
        if let Err(e) = fs::create_dir_all(&carpeta) {
            log::warn!("No se pudo crear {}: {e}", carpeta.display());
            return r;
        }
        r.encontradas = buscar_recuperables(&carpeta);
        let ruta_candado = carpeta.join(format!("{}.lock", r.id));
        match fs::File::create(&ruta_candado) {
            Ok(f) => {
                if let Err(e) = f.try_lock() {
                    log::warn!("No se pudo bloquear {}: {e}", ruta_candado.display());
                }
                r.candado = Some(f);
            }
            Err(e) => log::warn!("No se pudo crear {}: {e}", ruta_candado.display()),
        }
        r.carpeta = Some(carpeta);
        r
    }

    fn ruta(&self, id: &str, extension: &str) -> Option<PathBuf> {
        self.carpeta
            .as_ref()
            .map(|c| c.join(format!("{id}.{extension}")))
    }

    fn tal_vez_autoguardar(&mut self, ctx: &egui::Context, doc: &Documento) {
        if self.carpeta.is_none() {
            return;
        }
        if !doc.hay_cambios() {
            // Recién guardado (o sin tocar): la copia vieja ya no sirve.
            if self.revision_copiada.is_some() {
                self.borrar_copia_propia();
            }
            return;
        }
        if self.revision_copiada == Some(doc.revision()) {
            return;
        }
        let pasado = self.ultimo.elapsed();
        if pasado >= self.intervalo {
            self.autoguardar(doc);
        } else {
            // Para que la copia se haga a tiempo aunque nadie toque nada.
            ctx.request_repaint_after(self.intervalo - pasado);
        }
    }

    fn autoguardar(&mut self, doc: &Documento) {
        self.ultimo = Instant::now();
        let (Some(copia), Some(info)) =
            (self.ruta(&self.id, EXTENSION), self.ruta(&self.id, "txt"))
        else {
            return;
        };
        let ruta_original = doc
            .ruta()
            .map(|r| r.display().to_string())
            .unwrap_or_default();
        let resultado =
            archivo::guardar(&copia, &doc.proyecto, &doc.manifiesto, None, &doc.versiones)
                .map_err(|e| e.to_string())
                .and_then(|()| {
                    fs::write(
                        &info,
                        format!("{ruta_original}\n{}\n", doc.nombre_visible()),
                    )
                    .map_err(|e| e.to_string())
                });
        match resultado {
            Ok(()) => {
                self.revision_copiada = Some(doc.revision());
                log::info!("Copia automática en {}", copia.display());
            }
            Err(e) => {
                // Se avisa una vez por sesión, para no molestar cada 5 minutos.
                if !self.error_avisado {
                    self.error_avisado = true;
                    log::warn!("{} {e}", t::ERROR_AUTOGUARDADO);
                }
            }
        }
    }

    fn borrar_copia_propia(&mut self) {
        for ext in [EXTENSION, "txt"] {
            if let Some(r) = self.ruta(&self.id, ext) {
                let _ = fs::remove_file(r);
            }
        }
        self.revision_copiada = None;
    }

    /// Borra la copia, el candado y la información de otra instancia ya resuelta.
    fn borrar_restos(&self, id: &str) {
        for ext in [EXTENSION, "txt", "lock"] {
            if let Some(r) = self.ruta(id, ext) {
                let _ = fs::remove_file(r);
            }
        }
    }

    fn cerrar(&mut self) {
        self.borrar_copia_propia();
        // Se suelta el candado antes de borrarlo (en Windows no se puede borrar abierto).
        self.candado = None;
        if let Some(r) = self.ruta(&self.id, "lock") {
            let _ = fs::remove_file(r);
        }
    }
}

/// Busca candados que nadie tiene bloqueados: son de instancias que se cerraron mal.
fn buscar_recuperables(carpeta: &Path) -> Vec<Recuperable> {
    let mut v = Vec::new();
    let Ok(entradas) = fs::read_dir(carpeta) else {
        return v;
    };
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        if ruta.extension().is_none_or(|e| e != "lock") {
            continue;
        }
        let Some(id) = ruta.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
            continue;
        };
        let libre = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&ruta)
            .is_ok_and(|f| f.try_lock().is_ok());
        if !libre {
            // Otra ventana de Garlopa abierta ahora mismo.
            continue;
        }
        let copia = carpeta.join(format!("{id}.{EXTENSION}"));
        if !copia.exists() {
            // Se cerró mal pero sin cambios para recuperar.
            for ext in ["txt", "lock"] {
                let _ = fs::remove_file(carpeta.join(format!("{id}.{ext}")));
            }
            continue;
        }
        let info = fs::read_to_string(carpeta.join(format!("{id}.txt"))).unwrap_or_default();
        let mut lineas = info.lines();
        let ruta_original = lineas.next().filter(|l| !l.is_empty()).map(PathBuf::from);
        let nombre = lineas
            .next()
            .filter(|l| !l.is_empty())
            .unwrap_or(t::SIN_TITULO)
            .to_owned();
        let antiguedad = fs::metadata(&copia)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| SystemTime::now().duration_since(m).ok())
            .unwrap_or_default();
        v.push(Recuperable {
            id,
            copia,
            nombre,
            ruta_original,
            antiguedad,
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_recientes_no_se_repiten_y_tienen_tope() {
        let mut lista = Vec::new();
        for i in 0..12 {
            sumar_a_recientes(&mut lista, Path::new(&format!("/tmp/p{i}.garlopa")));
        }
        assert_eq!(lista.len(), MAX_RECIENTES);
        assert_eq!(lista[0], PathBuf::from("/tmp/p11.garlopa"));
        // Volver a abrir uno lo sube al principio sin duplicarlo.
        sumar_a_recientes(&mut lista, Path::new("/tmp/p8.garlopa"));
        assert_eq!(lista[0], PathBuf::from("/tmp/p8.garlopa"));
        assert_eq!(lista.len(), MAX_RECIENTES);
        assert_eq!(
            lista.iter().filter(|r| r.ends_with("p8.garlopa")).count(),
            1
        );
    }

    #[test]
    fn agrega_la_extension_si_falta() {
        assert_eq!(
            con_extension(PathBuf::from("/tmp/mesa")),
            PathBuf::from("/tmp/mesa.garlopa")
        );
        assert_eq!(
            con_extension(PathBuf::from("/tmp/mesa.GARLOPA")),
            PathBuf::from("/tmp/mesa.GARLOPA")
        );
        assert_eq!(
            con_extension(PathBuf::from("/tmp/mesa.v2")),
            PathBuf::from("/tmp/mesa.v2.garlopa")
        );
    }

    #[test]
    fn encuentra_la_copia_de_una_instancia_muerta_y_no_la_de_una_viva() {
        let carpeta =
            std::env::temp_dir().join(format!("garlopa_recuperacion_{}", std::process::id()));
        let _ = fs::remove_dir_all(&carpeta);
        fs::create_dir_all(&carpeta).unwrap_or_else(|e| panic!("{e}"));
        // Muerta: candado sin bloquear, con copia e información.
        fs::write(carpeta.join("111.lock"), "").unwrap_or_else(|e| panic!("{e}"));
        fs::write(carpeta.join("111.garlopa"), "zip").unwrap_or_else(|e| panic!("{e}"));
        fs::write(carpeta.join("111.txt"), "/home/x/mesa.garlopa\nmesa\n")
            .unwrap_or_else(|e| panic!("{e}"));
        // Muerta sin copia: se limpia sola.
        fs::write(carpeta.join("222.lock"), "").unwrap_or_else(|e| panic!("{e}"));
        // Viva: candado bloqueado por este proceso.
        let viva = fs::File::create(carpeta.join("333.lock")).unwrap_or_else(|e| panic!("{e}"));
        viva.try_lock().unwrap_or_else(|e| panic!("{e}"));
        fs::write(carpeta.join("333.garlopa"), "zip").unwrap_or_else(|e| panic!("{e}"));

        let v = buscar_recuperables(&carpeta);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].id, "111");
        assert_eq!(v[0].nombre, "mesa");
        assert_eq!(
            v[0].ruta_original,
            Some(PathBuf::from("/home/x/mesa.garlopa"))
        );
        assert!(!carpeta.join("222.lock").exists());
        drop(viva);
        let _ = fs::remove_dir_all(&carpeta);
    }
}
