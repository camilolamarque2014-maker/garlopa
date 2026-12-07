//! Ventana Editar → Atajos de teclado…: elegir el perfil, reasignar teclas (con los
//! conflictos marcados), y duplicar, restaurar, importar y exportar perfiles.

use egui::RichText;

use crate::atajos::{Accion, Atajos, Grupo, Perfil, Tecla};
use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

#[derive(Default)]
pub struct EditorAtajos {
    /// La acción a la que se le está por asignar una tecla.
    capturando: Option<Accion>,
    /// Aviso de la última tecla que no se pudo asignar.
    aviso: Option<String>,
    /// El nombre del perfil mientras se escribe, y de qué perfil es.
    nombre: String,
    nombre_de: Option<usize>,
}

impl EditorAtajos {
    /// Si está esperando una tecla: mientras tanto no corren los atajos.
    pub fn capturando(&self) -> bool {
        self.capturando.is_some()
    }

    /// Toma la primera tecla apretada para la acción que espera. Esc cancela.
    pub fn capturar(&mut self, ctx: &egui::Context, atajos: &mut Atajos) {
        let Some(accion) = self.capturando else {
            return;
        };
        let apretada = ctx.input_mut(|i| {
            let mut apretada = None;
            i.events.retain(|e| match e {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if apretada.is_none() => {
                    apretada = Some(Tecla::desde_evento(*key, *modifiers));
                    false
                }
                // Que la tecla tampoco escriba en ningún lado.
                egui::Event::Key { .. } | egui::Event::Text(_) => false,
                _ => true,
            });
            apretada
        });
        let Some(tecla) = apretada else {
            return;
        };
        self.capturando = None;
        if tecla.tecla == egui::Key::Escape && !tecla.ctrl && !tecla.shift && !tecla.alt {
            self.aviso = None;
        } else if tecla.reservada() {
            self.aviso = Some(t::ATAJOS_RESERVADA.to_owned());
        } else {
            self.aviso = None;
            atajos.activo_mut().agregar(accion, tecla);
        }
    }

    /// Muestra la ventana. Devuelve `false` cuando se cierra.
    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        atajos: &mut Atajos,
        doc: &mut Documento,
        paleta: &Paleta,
        frame: &eframe::Frame,
    ) -> bool {
        let mut abierta = true;
        let mut cerrar = false;
        egui::Window::new(t::ATAJOS_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .show(ctx, |ui| {
                self.cabecera(ui, atajos, doc, frame);
                ui.separator();
                self.tabla(ui, atajos.activo_mut(), paleta);
                ui.separator();
                if !atajos.activo().conflictos().is_empty() {
                    ui.label(RichText::new(t::ATAJOS_HAY_CONFLICTOS).color(paleta.error));
                }
                if let Some(aviso) = &self.aviso {
                    ui.label(RichText::new(aviso).color(paleta.aviso));
                }
                ui.label(RichText::new(t::ATAJOS_FIJOS).color(paleta.texto_tenue));
                ui.add_space(4.0);
                if ui.button(t::BOTON_CERRAR).clicked() {
                    cerrar = true;
                }
            });
        let sigue = abierta && !cerrar;
        if !sigue {
            self.capturando = None;
            self.aviso = None;
        }
        sigue
    }

    fn cabecera(
        &mut self,
        ui: &mut egui::Ui,
        atajos: &mut Atajos,
        doc: &mut Documento,
        frame: &eframe::Frame,
    ) {
        ui.horizontal(|ui| {
            ui.label(t::ATAJOS_PERFIL);
            let mut elegido = atajos.indice_activo();
            egui::ComboBox::from_id_salt("perfil_atajos")
                .selected_text(atajos.activo().nombre.clone())
                .width(220.0)
                .show_ui(ui, |ui| {
                    for (i, p) in atajos.perfiles().iter().enumerate() {
                        ui.selectable_value(&mut elegido, i, &p.nombre);
                    }
                });
            if elegido != atajos.indice_activo() {
                atajos.elegir(elegido);
                self.capturando = None;
            }
            if ui
                .button(t::ATAJOS_DUPLICAR)
                .on_hover_text(t::ATAJOS_DUPLICAR_AYUDA)
                .clicked()
            {
                atajos.duplicar();
            }
            if ui
                .button(t::ATAJOS_RESTAURAR)
                .on_hover_text(t::ATAJOS_RESTAURAR_AYUDA)
                .clicked()
            {
                atajos.activo_mut().restaurar();
            }
            let de_fabrica = atajos.activo().es_de_fabrica();
            if ui
                .add_enabled(!de_fabrica, egui::Button::new(t::ATAJOS_BORRAR))
                .clicked()
            {
                atajos.borrar();
            }
        });
        ui.horizontal(|ui| {
            if self.nombre_de != Some(atajos.indice_activo()) {
                self.nombre = atajos.activo().nombre.clone();
                self.nombre_de = Some(atajos.indice_activo());
            }
            if !atajos.activo().es_de_fabrica() {
                ui.label(t::ATAJOS_RENOMBRAR);
                let r = ui.text_edit_singleline(&mut self.nombre);
                if r.lost_focus() && !atajos.renombrar(&self.nombre) {
                    self.nombre = atajos.activo().nombre.clone();
                }
            }
            if ui.button(t::ATAJOS_IMPORTAR).clicked() {
                importar(atajos, doc, frame);
                self.nombre_de = None;
            }
            if ui.button(t::ATAJOS_EXPORTAR).clicked() {
                exportar(atajos.activo(), doc, frame);
            }
        });
        ui.checkbox(&mut atajos.activo_mut().linea_comandos, t::ATAJOS_LINEA)
            .on_hover_text(t::ATAJOS_LINEA_AYUDA);
    }

    fn tabla(&mut self, ui: &mut egui::Ui, perfil: &mut Perfil, paleta: &Paleta) {
        let mut quitar = None;
        egui::ScrollArea::vertical()
            .max_height(380.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for grupo in Grupo::TODOS {
                    ui.add_space(4.0);
                    ui.strong(grupo.nombre());
                    egui::Grid::new(("atajos", grupo.nombre()))
                        .num_columns(2)
                        .spacing([16.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for accion in Accion::TODAS.into_iter().filter(|a| a.grupo() == grupo) {
                                ui.label(accion.nombre());
                                ui.horizontal(|ui| {
                                    for tecla in perfil.teclas(accion).to_vec() {
                                        if boton_tecla(ui, perfil, tecla, accion, paleta) {
                                            quitar = Some((accion, tecla));
                                        }
                                    }
                                    if self.capturando == Some(accion) {
                                        ui.label(
                                            RichText::new(t::ATAJOS_APRETA).color(paleta.acento),
                                        );
                                    } else if ui
                                        .small_button(t::ATAJOS_AGREGAR)
                                        .on_hover_text(t::ATAJOS_AGREGAR_AYUDA)
                                        .clicked()
                                    {
                                        self.capturando = Some(accion);
                                        self.aviso = None;
                                    }
                                });
                                ui.end_row();
                            }
                        });
                }
            });
        if let Some((accion, tecla)) = quitar {
            perfil.quitar(accion, tecla);
        }
    }
}

/// Una tecla asignada: en rojo si la comparte otra acción, en amarillo si la tapa la línea
/// de comandos. Devuelve si se hizo clic (para quitarla).
fn boton_tecla(
    ui: &mut egui::Ui,
    perfil: &Perfil,
    tecla: Tecla,
    accion: Accion,
    paleta: &Paleta,
) -> bool {
    let otras: Vec<&str> = perfil
        .quien_usa(tecla)
        .into_iter()
        .filter(|a| *a != accion)
        .map(Accion::nombre)
        .collect();
    let tapada = perfil.tapada_por_linea(tecla);
    let mut texto = RichText::new(tecla.mostrar()).monospace();
    let mut ayuda = t::ATAJOS_QUITAR_AYUDA.to_owned();
    if !otras.is_empty() {
        texto = texto.color(paleta.error);
        ayuda = format!("{} {}\n{ayuda}", t::ATAJOS_CONFLICTO, otras.join(", "));
    } else if tapada {
        texto = texto.color(paleta.aviso);
        ayuda = format!("{}\n{ayuda}", t::ATAJOS_TAPADA);
    }
    ui.small_button(texto).on_hover_text(ayuda).clicked()
}

fn importar(atajos: &mut Atajos, doc: &mut Documento, frame: &eframe::Frame) {
    let Some(ruta) = rfd::FileDialog::new()
        .set_title(t::ATAJOS_TITULO_IMPORTAR)
        .add_filter(t::ATAJOS_FILTRO, &["json"])
        .set_parent(frame)
        .pick_file()
    else {
        return;
    };
    let leido = std::fs::read_to_string(&ruta)
        .map_err(|e| format!("{} {e}", t::ATAJOS_ERROR_LEER))
        .and_then(|json| Perfil::importar(&json));
    match leido {
        Ok((perfil, ignoradas)) => {
            let mut texto = format!("{} {}.", t::ATAJOS_IMPORTADO, perfil.nombre);
            if ignoradas > 0 {
                texto.push(' ');
                texto.push_str(&t::ATAJOS_IGNORADAS.replace("{}", &ignoradas.to_string()));
            }
            atajos.sumar(perfil);
            doc.avisar(texto);
        }
        Err(e) => doc.avisar_error(e),
    }
}

fn exportar(perfil: &Perfil, doc: &mut Documento, frame: &eframe::Frame) {
    // Un nombre de archivo sin caracteres raros.
    let nombre: String = perfil
        .nombre
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    let Some(ruta) = rfd::FileDialog::new()
        .set_title(t::ATAJOS_TITULO_EXPORTAR)
        .add_filter(t::ATAJOS_FILTRO, &["json"])
        .set_file_name(format!("atajos_{nombre}.json"))
        .set_parent(frame)
        .save_file()
    else {
        return;
    };
    let escrito = perfil
        .exportar()
        .and_then(|json| std::fs::write(&ruta, json).map_err(|e| e.to_string()));
    match escrito {
        Ok(()) => doc.avisar(format!("{} {}", t::ATAJOS_EXPORTADO, ruta.display())),
        Err(e) => doc.avisar_error(format!("{} {e}", t::ATAJOS_ERROR_ESCRIBIR)),
    }
}
