//! Captura de pantalla para desarrollo.
//!
//! Si la variable de entorno `GARLOPA_CAPTURA` tiene una ruta, la app espera unos cuadros,
//! guarda una imagen de la ventana en esa ruta (formato PPM, sin dependencias extra) y se
//! cierra. Sirve para revisar la interfaz de forma automática sin tocar la pantalla.
//!
//! ```text
//! GARLOPA_CAPTURA=/tmp/garlopa.ppm cargo run -p garlopa
//! ```

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Cuadros que se esperan antes de capturar, para que la interfaz termine de acomodarse.
/// `GARLOPA_CAPTURA_CUADROS` cambia la espera (por ejemplo, para medir con todo cortado).
const CUADROS_DE_ESPERA: u32 = 10;

pub struct Captura {
    ruta: PathBuf,
    cuadros: u32,
    espera: u32,
    pedida: bool,
    terminada: Arc<AtomicBool>,
}

impl Captura {
    pub fn desde_entorno() -> Option<Self> {
        let ruta = std::env::var_os("GARLOPA_CAPTURA")?;
        Some(Self {
            ruta: PathBuf::from(ruta),
            cuadros: 0,
            espera: std::env::var("GARLOPA_CAPTURA_CUADROS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(CUADROS_DE_ESPERA),
            pedida: false,
            terminada: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Se llama una vez por cuadro.
    pub fn cuadro(&mut self, ctx: &egui::Context) {
        if self.terminada.load(Ordering::Acquire) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.cuadros += 1;
        if !self.pedida && self.cuadros >= self.espera {
            self.pedida = true;
            let ruta = self.ruta.clone();
            let terminada = Arc::clone(&self.terminada);
            let ctx_hilo = ctx.clone();
            ctx.request_screenshot(move |imagen| {
                match guardar(&ruta, &imagen) {
                    Ok(()) => log::info!("Captura guardada en {}", ruta.display()),
                    Err(e) => log::error!("No se pudo guardar la captura: {e}"),
                }
                terminada.store(true, Ordering::Release);
                ctx_hilo.request_repaint();
            });
        }
        ctx.request_repaint();
    }
}

fn guardar_ppm(ruta: &std::path::Path, imagen: &egui::ColorImage) -> std::io::Result<()> {
    let [ancho, alto] = imagen.resolution();
    let mut archivo = std::io::BufWriter::new(std::fs::File::create(ruta)?);
    write!(archivo, "P6\n{ancho} {alto}\n255\n")?;
    for pixel in imagen.pixels() {
        archivo.write_all(&[pixel.r(), pixel.g(), pixel.b()])?;
    }
    archivo.flush()
}

/// PNG si la ruta termina en `.png` (para las capturas del README o de la página de
/// descarga); si no,
/// PPM.
fn guardar(ruta: &std::path::Path, imagen: &egui::ColorImage) -> std::io::Result<()> {
    let es_png = ruta
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if !es_png {
        return guardar_ppm(ruta, imagen);
    }
    let [ancho, alto] = imagen.resolution();
    let rgba: Vec<u8> = imagen
        .pixels()
        .iter()
        .flat_map(|p| [p.r(), p.g(), p.b(), 255])
        .collect();
    let (w, h) = (ancho as u32, alto as u32);
    let png = exportar::archivo::miniatura_png(&rgba, w, h, w.max(h))
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    std::fs::write(ruta, png)
}
