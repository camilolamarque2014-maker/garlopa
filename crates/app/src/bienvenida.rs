//! Primer uso: un saludo, el perfil de taller y un tour corto por la interfaz. El tour se
//! puede volver a ver desde Ayuda → Tour de la app.
//!
//! El tour oscurece la ventana menos la zona de la que habla, y muestra un globo con el
//! texto y los botones. Mientras está abierto, el resto de la interfaz no recibe clics.

use egui::{Color32, Id, Order, Pos2, Rect, RichText, Sense, Stroke, UiBuilder, Vec2};
use nucleo::herrajes::DatosHerrajes;
use nucleo::taller::Taller;

use crate::asistente_taller::{AsistenteTaller, Resultado as ResultadoTaller};
use crate::cadenas as t;
use crate::tema::Paleta;

const ANCHO_GLOBO: f32 = 360.0;
/// Alto aproximado del globo, para elegir dónde ponerlo antes de dibujarlo.
const ALTO_GLOBO: f32 = 190.0;
const SEPARACION: f32 = 12.0;

/// Dónde está cada parte de la interfaz en este cuadro (la app la anota al dibujarla).
#[derive(Clone, Copy, Debug)]
pub struct Zonas {
    pub menu: Rect,
    pub herramientas: Rect,
    pub visor: Rect,
    pub paneles: Rect,
    pub estado: Rect,
}

impl Default for Zonas {
    fn default() -> Self {
        Self {
            menu: Rect::NOTHING,
            herramientas: Rect::NOTHING,
            visor: Rect::NOTHING,
            paneles: Rect::NOTHING,
            estado: Rect::NOTHING,
        }
    }
}

#[derive(Clone, Copy)]
enum Zona {
    Visor,
    Herramientas,
    Paneles,
    Estado,
    Menu,
    /// Sin resaltar nada: el globo va al medio.
    Ninguna,
}

struct Paso {
    zona: Zona,
    titulo: &'static str,
    texto: &'static str,
}

const PASOS: [Paso; 6] = [
    Paso {
        zona: Zona::Visor,
        titulo: t::TOUR_VISOR,
        texto: t::TOUR_VISOR_TEXTO,
    },
    Paso {
        zona: Zona::Herramientas,
        titulo: t::TOUR_HERRAMIENTAS,
        texto: t::TOUR_HERRAMIENTAS_TEXTO,
    },
    Paso {
        zona: Zona::Paneles,
        titulo: t::TOUR_PANELES,
        texto: t::TOUR_PANELES_TEXTO,
    },
    Paso {
        zona: Zona::Estado,
        titulo: t::TOUR_ESTADO,
        texto: t::TOUR_ESTADO_TEXTO,
    },
    Paso {
        zona: Zona::Menu,
        titulo: t::TOUR_MENU,
        texto: t::TOUR_MENU_TEXTO,
    },
    Paso {
        zona: Zona::Ninguna,
        titulo: t::TOUR_LISTO,
        texto: t::TOUR_LISTO_TEXTO,
    },
];

enum Etapa {
    Saludo,
    Taller(AsistenteTaller),
    Tour(usize),
}

pub struct Bienvenida {
    etapa: Etapa,
}

pub enum Evento {
    Nada,
    /// El usuario guardó su perfil de taller (la bienvenida sigue con el tour).
    GuardarTaller(Taller),
    Cerrar,
}

impl Bienvenida {
    /// Saludo, perfil de taller y tour: la primera vez que se abre la app.
    pub fn primer_uso() -> Self {
        Self {
            etapa: Etapa::Saludo,
        }
    }

    /// Solo el tour (Ayuda → Tour de la app).
    pub fn tour() -> Self {
        Self::tour_desde(0)
    }

    pub fn tour_desde(paso: usize) -> Self {
        Self {
            etapa: Etapa::Tour(paso.min(PASOS.len() - 1)),
        }
    }

    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        zonas: &Zonas,
        datos: &DatosHerrajes,
        taller: &Taller,
        paleta: &Paleta,
    ) -> Evento {
        match &mut self.etapa {
            Etapa::Saludo => match saludo(ctx, paleta) {
                Some(true) => {
                    self.etapa = Etapa::Taller(AsistenteTaller::new(taller, true));
                    Evento::Nada
                }
                Some(false) => Evento::Cerrar,
                None => Evento::Nada,
            },
            Etapa::Taller(asistente) => match asistente.mostrar(ctx, datos, paleta) {
                ResultadoTaller::Sigue => Evento::Nada,
                ResultadoTaller::Guardar(taller) => {
                    self.etapa = Etapa::Tour(0);
                    Evento::GuardarTaller(taller)
                }
                ResultadoTaller::Cerrar => {
                    self.etapa = Etapa::Tour(0);
                    Evento::Nada
                }
            },
            Etapa::Tour(i) => match tour(ctx, *i, zonas, paleta) {
                Some(siguiente) => {
                    *i = siguiente;
                    Evento::Nada
                }
                None => Evento::Cerrar,
            },
        }
    }
}

/// El saludo. `Some(true)`: empezar; `Some(false)`: ahora no.
fn saludo(ctx: &egui::Context, paleta: &Paleta) -> Option<bool> {
    let mut eleccion = None;
    egui::Modal::new(Id::unique("bienvenida_saludo")).show(ctx, |ui| {
        ui.set_width(480.0);
        ui.add_space(4.0);
        ui.label(RichText::new(t::BIENVENIDA_TITULO).size(22.0).strong());
        ui.add_space(8.0);
        ui.label(t::BIENVENIDA_TEXTO);
        ui.add_space(8.0);
        ui.label(RichText::new(t::BIENVENIDA_PASOS).strong());
        for paso in [t::BIENVENIDA_PASO_TALLER, t::BIENVENIDA_PASO_TOUR] {
            ui.label(format!("  •  {paso}"));
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let empezar = egui::Button::new(
                RichText::new(t::BIENVENIDA_EMPEZAR)
                    .strong()
                    .color(paleta.fondo_ventana),
            )
            .fill(paleta.acento);
            if ui.add(empezar).clicked() {
                eleccion = Some(true);
            }
            if ui.button(t::BIENVENIDA_AHORA_NO).clicked() {
                eleccion = Some(false);
            }
        });
        ui.add_space(4.0);
        ui.label(RichText::new(t::BIENVENIDA_DESPUES).color(paleta.texto_tenue));
    });
    eleccion
}

/// Un paso del tour. Devuelve el paso que sigue, o `None` si se cierra.
fn tour(ctx: &egui::Context, i: usize, zonas: &Zonas, paleta: &Paleta) -> Option<usize> {
    let ultimo = PASOS.len() - 1;
    let i = i.min(ultimo);
    let paso = &PASOS[i];
    let pantalla = ctx.content_rect();
    let hueco = match paso.zona {
        Zona::Visor => Some(zonas.visor),
        Zona::Herramientas => Some(zonas.herramientas),
        Zona::Paneles => Some(zonas.paneles),
        Zona::Estado => Some(zonas.estado),
        Zona::Menu => Some(zonas.menu),
        Zona::Ninguna => None,
    }
    .filter(|r| r.is_positive())
    .map(|r| r.shrink(1.0));

    // Teclado: flechas para avanzar y volver, Esc para salir.
    let (adelante, atras, salir) = ctx.input_mut(|e| {
        (
            e.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
                || e.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            e.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
            e.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
        )
    });
    let mut resultado = Some(i);
    if adelante {
        resultado = (i < ultimo).then_some(i + 1);
    } else if atras {
        resultado = Some(i.saturating_sub(1));
    } else if salir {
        resultado = None;
    }

    egui::Area::new(Id::unique("tour"))
        .order(Order::Foreground)
        .fixed_pos(pantalla.min)
        .show(ctx, |ui| {
            // Tapa toda la ventana para que nada de abajo reciba clics.
            ui.allocate_rect(pantalla, Sense::click_and_drag());
            oscurecer(ui.painter(), pantalla, hueco, paleta);
            let globo = lugar_del_globo(pantalla, hueco);
            ui.scope_builder(UiBuilder::new().max_rect(globo), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(ANCHO_GLOBO);
                    ui.label(
                        RichText::new(format!(
                            "{} {} {} {}",
                            t::TOUR_PASO,
                            i + 1,
                            t::TOUR_DE,
                            PASOS.len()
                        ))
                        .small()
                        .color(paleta.texto_tenue),
                    );
                    ui.label(RichText::new(paso.titulo).size(16.0).strong());
                    ui.add_space(4.0);
                    ui.label(paso.texto);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if i > 0 && ui.button(t::TOUR_ANTERIOR).clicked() {
                            resultado = Some(i - 1);
                        }
                        let texto = if i == ultimo {
                            t::TOUR_TERMINAR
                        } else {
                            t::TOUR_SIGUIENTE
                        };
                        let boton = egui::Button::new(
                            RichText::new(texto).strong().color(paleta.fondo_ventana),
                        )
                        .fill(paleta.acento);
                        if ui.add(boton).clicked() {
                            resultado = (i < ultimo).then_some(i + 1);
                        }
                        if i < ultimo {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(t::TOUR_SALTEAR).clicked() {
                                        resultado = None;
                                    }
                                },
                            );
                        }
                    });
                });
            });
        });
    resultado
}

/// Oscurece la ventana menos el hueco, y lo marca con un borde.
fn oscurecer(painter: &egui::Painter, pantalla: Rect, hueco: Option<Rect>, paleta: &Paleta) {
    let sombra = Color32::from_black_alpha(150);
    let Some(h) = hueco else {
        painter.rect_filled(pantalla, 0.0, sombra);
        return;
    };
    // Cuatro franjas alrededor del hueco.
    for r in [
        Rect::from_min_max(pantalla.min, Pos2::new(pantalla.max.x, h.min.y)),
        Rect::from_min_max(Pos2::new(pantalla.min.x, h.max.y), pantalla.max),
        Rect::from_min_max(
            Pos2::new(pantalla.min.x, h.min.y),
            Pos2::new(h.min.x, h.max.y),
        ),
        Rect::from_min_max(
            Pos2::new(h.max.x, h.min.y),
            Pos2::new(pantalla.max.x, h.max.y),
        ),
    ] {
        if r.is_positive() {
            painter.rect_filled(r, 0.0, sombra);
        }
    }
    painter.rect_stroke(
        h,
        4.0,
        Stroke::new(2.0, paleta.acento),
        egui::StrokeKind::Inside,
    );
}

/// Dónde va el globo: debajo, arriba, a la derecha o a la izquierda del hueco, lo primero
/// que entre en la ventana. Si no entra en ninguno (el hueco es muy grande), adentro del
/// hueco, abajo a la izquierda; sin hueco, al medio.
fn lugar_del_globo(pantalla: Rect, hueco: Option<Rect>) -> Rect {
    let tam = Vec2::new(ANCHO_GLOBO + 16.0, ALTO_GLOBO);
    let Some(h) = hueco else {
        return Rect::from_center_size(pantalla.center(), tam);
    };
    let candidatos = [
        Pos2::new(h.min.x + SEPARACION, h.max.y + SEPARACION),
        Pos2::new(h.min.x + SEPARACION, h.min.y - SEPARACION - tam.y),
        Pos2::new(h.max.x + SEPARACION, h.min.y + SEPARACION),
        Pos2::new(h.min.x - SEPARACION - tam.x, h.min.y + SEPARACION),
    ];
    let entra = |r: &Rect| pantalla.contains_rect(*r);
    candidatos
        .into_iter()
        .map(|p| Rect::from_min_size(p, tam))
        .find(entra)
        .unwrap_or_else(|| {
            Rect::from_min_size(
                Pos2::new(
                    h.min.x + 3.0 * SEPARACION,
                    h.max.y - 3.0 * SEPARACION - tam.y,
                ),
                tam,
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_globo_siempre_entra_en_la_ventana() {
        let pantalla = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
        // La barra de herramientas, arriba: el globo va debajo.
        let barra = Rect::from_min_max(Pos2::new(0.0, 25.0), Pos2::new(1280.0, 60.0));
        let g = lugar_del_globo(pantalla, Some(barra));
        assert!(pantalla.contains_rect(g) && g.min.y > barra.max.y);
        // La barra de estado, abajo: el globo va arriba.
        let estado = Rect::from_min_max(Pos2::new(0.0, 775.0), Pos2::new(1280.0, 800.0));
        let g = lugar_del_globo(pantalla, Some(estado));
        assert!(pantalla.contains_rect(g) && g.max.y < estado.min.y);
        // Los paneles, a la derecha y de alto entero: el globo va a la izquierda.
        let paneles = Rect::from_min_max(Pos2::new(900.0, 60.0), Pos2::new(1280.0, 775.0));
        let g = lugar_del_globo(pantalla, Some(paneles));
        assert!(pantalla.contains_rect(g) && g.max.x < paneles.min.x);
        // Sin hueco, al medio.
        let g = lugar_del_globo(pantalla, None);
        assert!((g.center() - pantalla.center()).length() < 1e-3);
    }
}
