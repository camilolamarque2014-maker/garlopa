//! El cartel de «Hay una versión nueva»: la versión, sus cambios y arreglos, y el botón
//! para actualizar. La búsqueda, la descarga y la instalación están en `actualizacion.rs`.
//!
//! La búsqueda automática (al abrir) no muestra nada mientras busca, ni si no hay nada
//! nuevo, ni si falla. La manual (Ayuda → Buscar actualizaciones) muestra todo.

use std::path::PathBuf;

use egui::RichText;

use crate::actualizacion::{self, Busqueda, Datos, Descarga, Forma};
use crate::cadenas as t;
use crate::tema::Paleta;

enum Estado {
    Buscando(Busqueda),
    AlDia,
    ErrorBusqueda(String),
    Disponible {
        datos: Datos,
        error: Option<String>,
    },
    Bajando {
        datos: Datos,
        descarga: Descarga,
    },
    /// El `.deb` quedó bajado: falta instalarlo a mano.
    DebListo(PathBuf),
}

/// Lo que la app tiene que hacer después de mostrar el cartel.
#[derive(Default)]
pub struct Pedidos {
    /// El cartel se cerró.
    pub cerrada: bool,
    /// No volver a avisar de esta versión al abrir.
    pub saltear: Option<String>,
    /// El instalador ya está corriendo: cerrar la app.
    pub cerrar_app: bool,
}

pub struct VentanaActualizacion {
    estado: Estado,
    manual: bool,
    forma: Forma,
    /// La versión que el usuario pidió no avisar (solo cuenta en la búsqueda automática).
    salteada: Option<String>,
}

impl VentanaActualizacion {
    pub fn buscar(manual: bool, salteada: Option<String>, ctx: &egui::Context) -> Self {
        Self {
            estado: Estado::Buscando(Busqueda::empezar(ctx)),
            manual,
            forma: Forma::detectar(),
            salteada,
        }
    }

    /// Muestra el cartel (si corresponde). `hay_cambios`: el proyecto tiene cambios sin
    /// guardar, y entonces no se deja instalar (la app se cierra al hacerlo).
    pub fn mostrar(&mut self, ctx: &egui::Context, paleta: &Paleta, hay_cambios: bool) -> Pedidos {
        let mut pedidos = Pedidos::default();
        self.avanzar(hay_cambios, &mut pedidos);
        if pedidos.cerrada || pedidos.cerrar_app {
            return pedidos;
        }
        if matches!(self.estado, Estado::Buscando(_)) && !self.manual {
            return pedidos;
        }
        let titulo = match self.estado {
            Estado::Disponible { .. } | Estado::Bajando { .. } | Estado::DebListo(_) => {
                t::ACTUALIZAR_TITULO
            }
            _ => t::AYUDA_BUSCAR_ACTUALIZACIONES,
        };
        egui::Window::new(titulo)
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_max_width(440.0);
                self.contenido(ui, paleta, hay_cambios, &mut pedidos);
            });
        pedidos
    }

    /// Recibe lo que terminó en los hilos.
    fn avanzar(&mut self, hay_cambios: bool, pedidos: &mut Pedidos) {
        match &mut self.estado {
            Estado::Buscando(b) => match b.resultado() {
                None => {}
                Some(Ok(datos)) => {
                    let nueva = datos.es_mas_nueva_que(actualizacion::version_actual());
                    let salteada =
                        !self.manual && self.salteada.as_deref() == Some(datos.version.as_str());
                    if nueva && !salteada {
                        self.estado = Estado::Disponible { datos, error: None };
                    } else if self.manual {
                        self.estado = Estado::AlDia;
                    } else {
                        pedidos.cerrada = true;
                    }
                }
                Some(Err(e)) => {
                    log::info!("actualización: {e}");
                    if self.manual {
                        self.estado = Estado::ErrorBusqueda(e);
                    } else {
                        pedidos.cerrada = true;
                    }
                }
            },
            Estado::Bajando { datos, descarga } => match descarga.resultado() {
                None => {}
                Some(Err(e)) => {
                    let datos = datos.clone();
                    self.estado = Estado::Disponible {
                        datos,
                        error: Some(e),
                    };
                }
                Some(Ok(ruta)) => {
                    let datos = datos.clone();
                    if self.forma == Forma::Deb {
                        self.estado = Estado::DebListo(ruta);
                    } else if hay_cambios {
                        // Se editó durante la descarga: que guarde primero.
                        self.estado = Estado::Disponible {
                            datos,
                            error: Some(t::ACTUALIZAR_GUARDAR_ANTES.into()),
                        };
                    } else {
                        match actualizacion::instalar(&self.forma, &ruta) {
                            Ok(()) => pedidos.cerrar_app = true,
                            Err(e) => {
                                self.estado = Estado::Disponible {
                                    datos,
                                    error: Some(e),
                                }
                            }
                        }
                    }
                }
            },
            _ => {}
        }
    }

    fn contenido(
        &mut self,
        ui: &mut egui::Ui,
        paleta: &Paleta,
        hay_cambios: bool,
        pedidos: &mut Pedidos,
    ) {
        let mut nuevo = None;
        match &self.estado {
            Estado::Buscando(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t::ACTUALIZAR_BUSCANDO);
                });
            }
            Estado::AlDia => {
                ui.label(t::ACTUALIZAR_AL_DIA);
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        t::ACERCA_DE_VERSION,
                        actualizacion::version_actual()
                    ))
                    .color(paleta.texto_tenue),
                );
                ui.add_space(6.0);
                if ui.button(t::BOTON_CERRAR).clicked() {
                    pedidos.cerrada = true;
                }
            }
            Estado::ErrorBusqueda(e) => {
                ui.label(RichText::new(e.as_str()).color(paleta.error));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(t::ACTUALIZAR_PAGINA).clicked() {
                        abrir_pagina(ui.ctx());
                    }
                    if ui.button(t::BOTON_CERRAR).clicked() {
                        pedidos.cerrada = true;
                    }
                });
            }
            Estado::Disponible { datos, error } => {
                encabezado(ui, paleta, datos);
                ui.add_space(8.0);
                let archivo = datos.archivo_para(&self.forma);
                match (&self.forma, archivo) {
                    (_, None) => {
                        let texto = if self.forma == Forma::Manual {
                            t::ACTUALIZAR_MANUAL
                        } else {
                            t::ACTUALIZAR_SIN_ARCHIVO
                        };
                        ui.label(RichText::new(texto).color(paleta.texto_tenue));
                        if ui.button(t::ACTUALIZAR_PAGINA).clicked() {
                            abrir_pagina(ui.ctx());
                        }
                    }
                    (forma, Some(archivo)) => {
                        let sola = forma.se_instala_sola();
                        if sola && hay_cambios {
                            ui.label(
                                RichText::new(t::ACTUALIZAR_GUARDAR_ANTES).color(paleta.aviso),
                            );
                        }
                        let (texto, ayuda) = if sola {
                            (t::ACTUALIZAR_AHORA, t::ACTUALIZAR_AHORA_AYUDA)
                        } else {
                            (t::ACTUALIZAR_BAJAR_DEB, t::ACTUALIZAR_DEB_LISTO)
                        };
                        let boton =
                            egui::Button::new(RichText::new(texto).strong()).fill(paleta.acento);
                        if ui
                            .add_enabled(!(sola && hay_cambios), boton)
                            .on_hover_text(ayuda)
                            .clicked()
                        {
                            nuevo = Some(match actualizacion::destino(forma, archivo) {
                                Ok(destino) => Estado::Bajando {
                                    datos: datos.clone(),
                                    descarga: Descarga::empezar(archivo, destino, ui.ctx()),
                                },
                                Err(e) => Estado::Disponible {
                                    datos: datos.clone(),
                                    error: Some(e),
                                },
                            });
                        }
                    }
                }
                if let Some(e) = error {
                    ui.label(RichText::new(t::actualizar_error(e)).color(paleta.error));
                }
                ui.add_space(6.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(t::ACTUALIZAR_MAS_TARDE).clicked() {
                        pedidos.cerrada = true;
                    }
                    if ui
                        .button(t::ACTUALIZAR_SALTEAR)
                        .on_hover_text(t::ACTUALIZAR_SALTEAR_AYUDA)
                        .clicked()
                    {
                        pedidos.saltear = Some(datos.version.clone());
                        pedidos.cerrada = true;
                    }
                });
            }
            Estado::Bajando { datos, descarga } => {
                encabezado(ui, paleta, datos);
                ui.add_space(8.0);
                ui.label(t::ACTUALIZAR_BAJANDO);
                let mb = |b: f32| b / (1024.0 * 1024.0);
                let total = descarga.total as f32;
                ui.add(
                    egui::ProgressBar::new(descarga.avance()).text(t::actualizar_bajado(
                        mb(total * descarga.avance()),
                        mb(total),
                    )),
                );
                if self.forma.se_instala_sola() {
                    ui.label(
                        RichText::new(t::ACTUALIZAR_INSTALANDO)
                            .small()
                            .color(paleta.texto_tenue),
                    );
                }
                if ui.button(t::BOTON_CANCELAR).clicked() {
                    descarga.cancelar();
                }
            }
            Estado::DebListo(ruta) => {
                ui.label(t::ACTUALIZAR_DEB_LISTO);
                ui.add_space(4.0);
                ui.label(t::actualizar_deb_en(&ruta.display().to_string()));
                let comando = format!("sudo apt install \"{}\"", ruta.display());
                ui.label(RichText::new(&comando).monospace());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(t::ACTUALIZAR_COPIAR_COMANDO).clicked() {
                        ui.ctx().copy_text(comando.clone());
                    }
                    if ui.button(t::BOTON_CERRAR).clicked() {
                        pedidos.cerrada = true;
                    }
                });
            }
        }
        if let Some(e) = nuevo {
            self.estado = e;
        }
    }
}

/// La versión, la fecha y la lista de cambios y arreglos.
fn encabezado(ui: &mut egui::Ui, paleta: &Paleta, datos: &Datos) {
    ui.label(
        RichText::new(t::actualizar_versiones(
            &datos.version,
            actualizacion::version_actual(),
        ))
        .strong(),
    );
    if !datos.fecha.is_empty() {
        ui.label(
            RichText::new(t::actualizar_publicada(&actualizacion::fecha_local(
                &datos.fecha,
            )))
            .small()
            .color(paleta.texto_tenue),
        );
    }
    let (arreglos, cambios): (Vec<&str>, Vec<&str>) = datos
        .cambios
        .iter()
        .map(String::as_str)
        .partition(|c| actualizacion::es_arreglo(c).is_some());
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (titulo, lista) in [
                (t::ACTUALIZAR_CAMBIOS, cambios),
                (t::ACTUALIZAR_ARREGLOS, arreglos),
            ] {
                if lista.is_empty() {
                    continue;
                }
                ui.add_space(6.0);
                ui.label(RichText::new(titulo).strong());
                for c in lista {
                    ui.label(format!("•  {}", actualizacion::texto_del_cambio(c)));
                }
            }
        });
}

fn abrir_pagina(ctx: &egui::Context) {
    ctx.open_url(egui::OpenUrl::new_tab(actualizacion::URL_PAGINA));
}
