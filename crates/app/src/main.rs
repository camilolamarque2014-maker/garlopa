//! Garlopa: app de escritorio para diseñar muebles de carpintería.

// En Windows, la versión final no abre una consola junto a la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anotaciones;
mod app;
mod archivo;
mod arrastre;
mod asistente_taller;
mod atajos;
mod biblioteca;
mod bienvenida;
mod cadenas;
mod caja_medidas;
mod captura;
mod dialogo_datos;
mod dialogo_planos;
mod dialogo_versiones;
mod dibujo_cargas;
mod disposicion;
mod documento;
mod editor_atajos;
mod editor_union;
mod escena_modelo;
mod escena_simulacion;
mod exportaciones;
mod herramientas;
mod informe_despiece;
mod linea_comandos;
mod paneles;
mod paquete;
mod preferencias;
mod seccion;
mod simulador;
mod tema;
mod ventana_habitacion;
mod ventana_plantilla;
mod ventana_referencias;
mod visor;

use cadenas as t;

/// Ícono de la ventana: el mismo de la app y de los archivos `.garlopa`.
const ICONO: &[u8] = include_bytes!("../../../empaquetado/icono/garlopa-256.png");

fn main() -> std::process::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let mut ventana = egui::ViewportBuilder::default()
        .with_title(t::TITULO_VENTANA)
        .with_app_id(id_de_la_app())
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([800.0, 500.0]);
    // Ícono provisorio (empaquetado/icono). En Wayland manda el del archivo .desktop.
    match eframe::icon_data::from_png_bytes(ICONO) {
        Ok(icono) => ventana = ventana.with_icon(icono),
        Err(e) => log::warn!("No se pudo cargar el ícono de la ventana: {e}"),
    }

    let opciones = eframe::NativeOptions {
        viewport: ventana,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    let resultado = eframe::run_native(
        t::NOMBRE_APP,
        opciones,
        Box::new(|cc| Ok(Box::new(app::AppGarlopa::new(cc)))),
    );

    match resultado {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", t::ERROR_ARRANQUE);
            eprintln!("{}", t::ERROR_ARRANQUE_AYUDA);
            eprintln!("{} {error}", t::ERROR_DETALLE);
            log::error!("{error:?}");
            // En Windows la versión instalada no tiene consola: el mensaje va también en
            // un cuadro de diálogo del sistema.
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title(t::NOMBRE_APP)
                .set_description(format!(
                    "{}\n\n{}\n\n{} {error}",
                    t::ERROR_ARRANQUE,
                    t::ERROR_ARRANQUE_AYUDA,
                    t::ERROR_DETALLE
                ))
                .set_buttons(rfd::MessageButtons::Ok)
                .show();
            std::process::ExitCode::FAILURE
        }
    }
}

/// El id de la ventana: en Linux, el escritorio busca el `.desktop` con este nombre para
/// el ícono y el nombre. En el Flatpak es el id de la app (`FLATPAK_ID`, que pone
/// Flatpak); en el `.deb` y al compilar, `garlopa` (`garlopa.desktop`).
fn id_de_la_app() -> String {
    std::env::var("FLATPAK_ID")
        .ok()
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| "garlopa".to_owned())
}
