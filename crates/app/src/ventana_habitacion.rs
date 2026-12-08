//! Ventana Ver → Habitación…: crear la habitación alrededor del mueble y editar sus paredes,
//! piso, zócalo, puertas y ventanas.
//!
//! Se edita una copia (borrador) y se pasa al modelo con un comando cuando se suelta el
//! campo (fin del arrastre o del texto), así cada cambio es un solo paso de deshacer.

use egui::{DragValue, RichText};
use nucleo::habitacion::{Abertura, Lado, TipoAbertura};
use nucleo::{Comando, Habitacion};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

/// Margen con que se proponen las puertas y ventanas nuevas: de las esquinas y entre sí.
const MARGEN_ABERTURA: f64 = 200.0;

#[derive(Default)]
pub struct VentanaHabitacion {
    borrador: Option<Habitacion>,
    /// Hay cambios en el borrador que todavía no pasaron al modelo.
    pendiente: bool,
    /// Aviso de la última puerta o ventana que no entró.
    aviso: Option<&'static str>,
}

impl VentanaHabitacion {
    /// Muestra la ventana. Devuelve `false` cuando se cierra.
    pub fn mostrar(&mut self, ctx: &egui::Context, doc: &mut Documento, paleta: &Paleta) -> bool {
        // Sin cambios propios, el borrador sigue al modelo (deshacer, abrir otro archivo…).
        if !self.pendiente {
            self.borrador.clone_from(&doc.proyecto.habitacion);
        }
        let mut abierta = true;
        let mut cerrar = false;
        let mut comando: Option<(Option<Habitacion>, &str)> = None;
        egui::Window::new(t::HAB_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .show(ctx, |ui| {
                let Some(h) = &mut self.borrador else {
                    ui.label(RichText::new(t::HAB_SIN).color(paleta.texto_tenue));
                    ui.add_space(6.0);
                    if ui.button(t::HAB_CREAR).clicked() {
                        let h = Habitacion::alrededor(doc.proyecto.caja_envolvente());
                        comando = Some((Some(h), t::ACCION_HABITACION_CREAR));
                    }
                    ui.add_space(6.0);
                    if ui.button(t::BOTON_CERRAR).clicked() {
                        cerrar = true;
                    }
                    return;
                };
                let mut cambio = editar(ui, h, paleta, &mut self.aviso);
                ui.add_space(8.0);
                if !h.es_valida() {
                    ui.label(RichText::new(t::HAB_INVALIDA).color(paleta.error));
                }
                if let Some(aviso) = self.aviso {
                    ui.label(RichText::new(aviso).color(paleta.aviso));
                }
                ui.horizontal(|ui| {
                    if ui
                        .button(t::HAB_AL_FONDO)
                        .on_hover_text(t::HAB_AL_FONDO_AYUDA)
                        .clicked()
                        && let Some(caja) = doc.proyecto.caja_envolvente()
                    {
                        h.contra_el_fondo(caja);
                        cambio = true;
                    }
                    if ui.button(t::HAB_QUITAR).clicked() {
                        comando = Some((None, t::ACCION_HABITACION_QUITAR));
                    }
                    if ui.button(t::BOTON_CERRAR).clicked() {
                        cerrar = true;
                    }
                });
                if cambio {
                    self.pendiente = true;
                }
            });

        // Pasa el borrador al modelo cuando ya no se está arrastrando ni escribiendo.
        let quieto = ctx.dragged_id().is_none() && ctx.memory(|m| m.focused().is_none());
        if comando.is_none() && self.pendiente && (quieto || cerrar || !abierta) {
            // Inválida, se queda en el borrador (con el aviso) hasta que se arregle.
            if let Some(h) = self.borrador.clone().filter(Habitacion::es_valida) {
                comando = Some((Some(h), t::ACCION_HABITACION));
            }
        }
        if let Some((h, descripcion)) = comando {
            if h.as_ref() != doc.proyecto.habitacion.as_ref() {
                doc.ejecutar(Comando::CambiarHabitacion(h.map(Box::new)), descripcion);
            }
            self.pendiente = false;
        }
        let sigue = abierta && !cerrar;
        if !sigue {
            self.pendiente = false;
        }
        sigue
    }
}

/// Los campos de la habitación. Devuelve si cambió algo.
fn editar(
    ui: &mut egui::Ui,
    h: &mut Habitacion,
    paleta: &Paleta,
    aviso: &mut Option<&'static str>,
) -> bool {
    let mut cambio = false;
    cambio |= ui.checkbox(&mut h.visible, t::HAB_VISIBLE).changed();
    ui.add_space(4.0);

    egui::Grid::new("habitacion_medidas")
        .num_columns(4)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t::HAB_ANCHO);
            cambio |= mm(ui, &mut h.ancho);
            ui.label(t::HAB_PROFUNDIDAD);
            cambio |= mm(ui, &mut h.profundidad);
            ui.end_row();
            ui.label(t::HAB_ALTO);
            cambio |= mm(ui, &mut h.alto);
            ui.label(t::HAB_ESPESOR);
            cambio |= mm(ui, &mut h.espesor);
            ui.end_row();
            ui.label(t::HAB_ESQUINA_X)
                .on_hover_text(t::HAB_ESQUINA_AYUDA);
            cambio |= coordenada(ui, &mut h.origen[0]);
            ui.label(t::HAB_ESQUINA_Y)
                .on_hover_text(t::HAB_ESQUINA_AYUDA);
            cambio |= coordenada(ui, &mut h.origen[1]);
            ui.end_row();
        });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(t::HAB_PAREDES);
        for lado in Lado::TODOS {
            cambio |= ui
                .checkbox(&mut h.paredes[lado as usize], nombre_lado(lado))
                .changed();
        }
    });
    ui.horizontal(|ui| {
        cambio |= ui.checkbox(&mut h.piso, t::HAB_PISO).changed();
        ui.separator();
        ui.label(t::HAB_ZOCALO).on_hover_text(t::HAB_ZOCALO_AYUDA);
        cambio |= mm(ui, &mut h.zocalo_alto);
        ui.label(t::HAB_ZOCALO_ESPESOR);
        cambio |= mm(ui, &mut h.zocalo_espesor);
    });

    ui.add_space(8.0);
    ui.label(RichText::new(t::HAB_ABERTURAS).strong());
    ui.label(
        RichText::new(t::HAB_ABERTURAS_AYUDA)
            .small()
            .color(paleta.texto_tenue),
    );
    let mut borrar = None;
    egui::Grid::new("habitacion_aberturas")
        .num_columns(7)
        .spacing([8.0, 4.0])
        .striped(true)
        .show(ui, |ui| {
            for rotulo in [
                "",
                t::HAB_PARED,
                t::HAB_DESDE,
                t::HAB_ANCHO_ABERTURA,
                t::HAB_ALTO_ABERTURA,
                t::HAB_ANTEPECHO,
                "",
            ] {
                ui.label(RichText::new(rotulo).small().color(paleta.texto_tenue));
            }
            ui.end_row();
            for (i, a) in h.aberturas.iter_mut().enumerate() {
                ui.label(match a.tipo {
                    TipoAbertura::Puerta => t::HAB_PUERTA,
                    TipoAbertura::Ventana => t::HAB_VENTANA,
                });
                let antes = a.lado;
                egui::ComboBox::from_id_salt(("lado_abertura", i))
                    .selected_text(nombre_lado(a.lado))
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for lado in Lado::TODOS {
                            ui.selectable_value(&mut a.lado, lado, nombre_lado(lado));
                        }
                    });
                cambio |= a.lado != antes;
                cambio |= mm(ui, &mut a.desde);
                cambio |= mm(ui, &mut a.ancho);
                cambio |= mm(ui, &mut a.alto);
                if a.tipo == TipoAbertura::Ventana {
                    cambio |= mm(ui, &mut a.antepecho);
                } else {
                    ui.label("");
                }
                if ui
                    .small_button(t::ETIQUETAS_BORRAR)
                    .on_hover_text(t::HAB_BORRAR_ABERTURA)
                    .clicked()
                {
                    borrar = Some(i);
                }
                ui.end_row();
            }
        });
    if let Some(i) = borrar {
        h.aberturas.remove(i);
        cambio = true;
    }
    ui.horizontal(|ui| {
        for (tipo, texto, ancho, alto, antepecho) in [
            (
                TipoAbertura::Puerta,
                t::HAB_AGREGAR_PUERTA,
                800.0_f64,
                2000.0_f64,
                0.0_f64,
            ),
            (
                TipoAbertura::Ventana,
                t::HAB_AGREGAR_VENTANA,
                1200.0,
                1100.0,
                900.0,
            ),
        ] {
            if ui.button(texto).clicked() {
                // En la primera pared donde entre.
                let lugar = Lado::TODOS
                    .into_iter()
                    .filter(|l| h.tiene(*l))
                    .find_map(|l| h.lugar_libre(l, ancho, MARGEN_ABERTURA).map(|d| (l, d)));
                match lugar {
                    Some((lado, desde)) => {
                        h.aberturas.push(Abertura {
                            tipo,
                            lado,
                            desde,
                            ancho,
                            alto: alto.min(h.alto - antepecho),
                            antepecho,
                        });
                        cambio = true;
                        *aviso = None;
                    }
                    None => *aviso = Some(t::HAB_NO_ENTRA),
                }
            }
        }
    });
    cambio
}

/// Un campo de medida en mm (positiva).
fn mm(ui: &mut egui::Ui, v: &mut f64) -> bool {
    ui.add(
        DragValue::new(v)
            .speed(5.0)
            .range(0.0..=100_000.0)
            .max_decimals(1)
            .suffix(t::UNIDAD_MM),
    )
    .changed()
}

/// Una coordenada en mm (puede ser negativa).
fn coordenada(ui: &mut egui::Ui, v: &mut f64) -> bool {
    ui.add(
        DragValue::new(v)
            .speed(5.0)
            .max_decimals(1)
            .suffix(t::UNIDAD_MM),
    )
    .changed()
}

pub fn nombre_lado(l: Lado) -> &'static str {
    match l {
        Lado::Fondo => t::HAB_FONDO,
        Lado::Izquierda => t::HAB_IZQUIERDA,
        Lado::Derecha => t::HAB_DERECHA,
        Lado::Frente => t::HAB_FRENTE,
    }
}
