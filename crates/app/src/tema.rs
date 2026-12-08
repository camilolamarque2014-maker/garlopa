//! Paleta central de colores y temas de la interfaz.
//!
//! Todo el color de la app sale de una [`Paleta`]. No hay colores sueltos en el resto del
//! código: si hace falta uno nuevo, se agrega acá.

use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Visuals};

use crate::cadenas as t;

/// Los temas que el usuario puede elegir en Ver → Tema.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tema {
    /// Oscuro elegante: grafito neutro con acento miel. Es el tema por defecto.
    #[default]
    Oscuro,
    /// Claro inspirado en SketchUp, para quien viene de ahí.
    ClaroSketchup,
    /// Oscuro inspirado en Blender: grises medios, campos hundidos y acento azul.
    OscuroBlender,
}

impl Tema {
    pub const TODOS: [Tema; 3] = [Tema::Oscuro, Tema::ClaroSketchup, Tema::OscuroBlender];

    pub fn nombre(self) -> &'static str {
        match self {
            Tema::Oscuro => t::TEMA_OSCURO,
            Tema::ClaroSketchup => t::TEMA_CLARO_SKETCHUP,
            Tema::OscuroBlender => t::TEMA_OSCURO_BLENDER,
        }
    }

    /// Clave estable para guardar la preferencia entre sesiones. No traducir.
    pub fn clave(self) -> &'static str {
        match self {
            Tema::Oscuro => "oscuro",
            Tema::ClaroSketchup => "claro_sketchup",
            Tema::OscuroBlender => "oscuro_blender",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|tema| tema.clave() == clave)
    }

    pub fn paleta(self) -> Paleta {
        match self {
            Tema::Oscuro => Paleta::oscuro(),
            Tema::ClaroSketchup => Paleta::claro_sketchup(),
            Tema::OscuroBlender => Paleta::oscuro_blender(),
        }
    }
}

/// Todos los colores que usa la app, de la interfaz y del visor 3D.
#[derive(Clone, Debug, PartialEq)]
pub struct Paleta {
    pub oscuro: bool,

    // --- Interfaz ---
    pub fondo_panel: Color32,
    pub fondo_ventana: Color32,
    pub fondo_campo: Color32,
    pub fondo_tenue: Color32,
    /// Zonas "hundidas": barra de pestañas y separadores entre paneles.
    pub fondo_hundido: Color32,
    pub borde: Color32,
    pub texto: Color32,
    pub texto_tenue: Color32,
    pub boton: Color32,
    pub boton_hover: Color32,
    pub boton_activo: Color32,
    /// Color de acento: foco, selección, elementos activos.
    pub acento: Color32,
    pub seleccion: Color32,
    pub enlace: Color32,
    pub aviso: Color32,
    pub error: Color32,
    /// Algo que está bien o se puede hacer («Lo podés hacer»).
    pub bien: Color32,
    pub sombra: Color32,

    // --- Visor 3D ---
    pub fondo_visor: Color32,
    pub grilla_menor: Color32,
    pub grilla_mayor: Color32,
    pub eje_x: Color32,
    pub eje_y: Color32,
    pub eje_z: Color32,
    pub aristas: Color32,
    /// Aristas (y tinte de caras) de las piezas seleccionadas.
    pub seleccion_visor: Color32,
    /// Marcas de snap, con los colores de SketchUp: punto final verde, punto medio cian,
    /// en arista rojo, en cara azul. Paralelo, magenta.
    pub snap_punto_final: Color32,
    pub snap_punto_medio: Color32,
    pub snap_arista: Color32,
    pub snap_cara: Color32,
    pub snap_paralelo: Color32,
    /// Guías de la Cinta métrica (punteadas) y cotas del modelo.
    pub guia: Color32,
    pub cota: Color32,
    /// Flechas de las cargas de la simulación.
    pub carga: Color32,
    /// Fondo del rótulo del snap junto al mouse.
    pub rotulo_fondo: Color32,
    pub rotulo_texto: Color32,
}

impl Paleta {
    /// Oscuro elegante: grafito con un tinte frío muy leve, bordes sutiles y un único
    /// acento cálido (miel), que recuerda a la madera sin teñir toda la interfaz.
    pub fn oscuro() -> Self {
        Self {
            oscuro: true,

            fondo_panel: Color32::from_rgb(30, 31, 34),
            fondo_ventana: Color32::from_rgb(37, 38, 42),
            fondo_campo: Color32::from_rgb(21, 22, 24),
            fondo_tenue: Color32::from_rgb(25, 26, 29),
            fondo_hundido: Color32::from_rgb(21, 22, 24),
            borde: Color32::from_rgb(52, 54, 59),
            texto: Color32::from_rgb(222, 222, 218),
            texto_tenue: Color32::from_rgb(146, 148, 152),
            boton: Color32::from_rgb(44, 46, 50),
            boton_hover: Color32::from_rgb(56, 58, 63),
            boton_activo: Color32::from_rgb(84, 68, 44),
            acento: Color32::from_rgb(226, 172, 96),
            seleccion: Color32::from_rgb(92, 72, 44),
            enlace: Color32::from_rgb(232, 186, 118),
            aviso: Color32::from_rgb(232, 176, 64),
            error: Color32::from_rgb(236, 100, 92),
            bien: Color32::from_rgb(120, 200, 120),
            sombra: Color32::from_black_alpha(90),

            fondo_visor: Color32::from_rgb(40, 42, 46),
            grilla_menor: Color32::from_rgb(52, 54, 59),
            grilla_mayor: Color32::from_rgb(72, 74, 80),
            eje_x: Color32::from_rgb(232, 90, 84),
            eje_y: Color32::from_rgb(120, 200, 96),
            eje_z: Color32::from_rgb(96, 148, 240),
            aristas: Color32::from_rgb(14, 14, 16),
            seleccion_visor: Color32::from_rgb(86, 168, 255),
            snap_punto_final: Color32::from_rgb(70, 200, 90),
            snap_punto_medio: Color32::from_rgb(60, 200, 220),
            snap_arista: Color32::from_rgb(235, 70, 60),
            snap_cara: Color32::from_rgb(90, 130, 255),
            snap_paralelo: Color32::from_rgb(220, 80, 220),
            guia: Color32::from_rgb(170, 172, 182),
            cota: Color32::from_rgb(232, 232, 226),
            carga: Color32::from_rgb(236, 112, 214),
            rotulo_fondo: Color32::from_rgb(250, 248, 225),
            rotulo_texto: Color32::from_rgb(30, 30, 30),
        }
    }

    /// Claro inspirado en SketchUp: paneles gris claro, fondo de visor casi blanco,
    /// selección azul y ejes rojo/verde/azul.
    pub fn claro_sketchup() -> Self {
        Self {
            oscuro: false,

            fondo_panel: Color32::from_rgb(240, 240, 240),
            fondo_ventana: Color32::from_rgb(250, 250, 250),
            fondo_campo: Color32::WHITE,
            fondo_tenue: Color32::from_rgb(228, 228, 228),
            fondo_hundido: Color32::from_rgb(222, 222, 222),
            borde: Color32::from_rgb(196, 196, 196),
            texto: Color32::from_rgb(30, 30, 30),
            texto_tenue: Color32::from_rgb(96, 96, 96),
            boton: Color32::from_rgb(228, 228, 228),
            boton_hover: Color32::from_rgb(214, 228, 245),
            boton_activo: Color32::from_rgb(190, 213, 240),
            acento: Color32::from_rgb(0, 100, 200),
            seleccion: Color32::from_rgb(170, 205, 245),
            enlace: Color32::from_rgb(0, 100, 200),
            aviso: Color32::from_rgb(170, 100, 0),
            error: Color32::from_rgb(200, 30, 30),
            bien: Color32::from_rgb(20, 130, 50),
            sombra: Color32::from_black_alpha(30),

            fondo_visor: Color32::from_rgb(248, 248, 246),
            grilla_menor: Color32::from_rgb(222, 222, 220),
            grilla_mayor: Color32::from_rgb(190, 190, 188),
            eje_x: Color32::from_rgb(210, 30, 30),
            eje_y: Color32::from_rgb(30, 160, 30),
            eje_z: Color32::from_rgb(30, 60, 210),
            aristas: Color32::from_rgb(20, 20, 20),
            seleccion_visor: Color32::from_rgb(0, 92, 230),
            snap_punto_final: Color32::from_rgb(0, 160, 40),
            snap_punto_medio: Color32::from_rgb(0, 160, 190),
            snap_arista: Color32::from_rgb(210, 30, 20),
            snap_cara: Color32::from_rgb(30, 70, 230),
            snap_paralelo: Color32::from_rgb(200, 0, 200),
            guia: Color32::from_rgb(80, 80, 88),
            cota: Color32::from_rgb(20, 20, 20),
            carga: Color32::from_rgb(176, 32, 150),
            rotulo_fondo: Color32::from_rgb(255, 253, 225),
            rotulo_texto: Color32::from_rgb(30, 30, 30),
        }
    }

    /// Oscuro inspirado en Blender: grises medios (más claros que el Oscuro elegante),
    /// campos de texto hundidos casi negros, selección y foco en azul, y el naranja de
    /// Blender para lo seleccionado en el visor.
    pub fn oscuro_blender() -> Self {
        Self {
            oscuro: true,

            fondo_panel: Color32::from_rgb(48, 48, 48),
            fondo_ventana: Color32::from_rgb(40, 40, 40),
            fondo_campo: Color32::from_rgb(29, 29, 29),
            fondo_tenue: Color32::from_rgb(43, 43, 43),
            fondo_hundido: Color32::from_rgb(35, 35, 35),
            borde: Color32::from_rgb(26, 26, 26),
            texto: Color32::from_rgb(230, 230, 230),
            texto_tenue: Color32::from_rgb(165, 165, 165),
            boton: Color32::from_rgb(84, 84, 84),
            boton_hover: Color32::from_rgb(100, 100, 100),
            boton_activo: Color32::from_rgb(71, 114, 179),
            acento: Color32::from_rgb(86, 140, 220),
            seleccion: Color32::from_rgb(56, 90, 140),
            enlace: Color32::from_rgb(120, 170, 240),
            aviso: Color32::from_rgb(240, 180, 70),
            error: Color32::from_rgb(240, 110, 100),
            bien: Color32::from_rgb(130, 205, 120),
            sombra: Color32::from_black_alpha(110),

            fondo_visor: Color32::from_rgb(61, 61, 61),
            grilla_menor: Color32::from_rgb(72, 72, 72),
            grilla_mayor: Color32::from_rgb(92, 92, 92),
            eje_x: Color32::from_rgb(230, 80, 90),
            eje_y: Color32::from_rgb(130, 200, 60),
            eje_z: Color32::from_rgb(80, 140, 240),
            aristas: Color32::from_rgb(10, 10, 10),
            seleccion_visor: Color32::from_rgb(255, 160, 40),
            snap_punto_final: Color32::from_rgb(70, 200, 90),
            snap_punto_medio: Color32::from_rgb(60, 200, 220),
            snap_arista: Color32::from_rgb(235, 70, 60),
            snap_cara: Color32::from_rgb(90, 130, 255),
            snap_paralelo: Color32::from_rgb(220, 80, 220),
            guia: Color32::from_rgb(180, 180, 186),
            cota: Color32::from_rgb(235, 235, 235),
            carga: Color32::from_rgb(236, 112, 214),
            rotulo_fondo: Color32::from_rgb(250, 248, 225),
            rotulo_texto: Color32::from_rgb(30, 30, 30),
        }
    }

    /// Arma los [`Visuals`] de egui a partir de la paleta.
    pub fn visuals(&self) -> Visuals {
        let mut v = if self.oscuro {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        let radio = CornerRadius::same(4);

        v.override_text_color = Some(self.texto);
        v.weak_text_color = Some(self.texto_tenue);
        v.panel_fill = self.fondo_panel;
        v.window_fill = self.fondo_ventana;
        v.window_stroke = Stroke::new(1.0, self.borde);
        v.window_corner_radius = CornerRadius::same(8);
        v.menu_corner_radius = CornerRadius::same(6);
        v.window_shadow = Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: self.sombra,
        };
        v.popup_shadow = Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: self.sombra,
        };
        v.extreme_bg_color = self.fondo_campo;
        v.faint_bg_color = self.fondo_tenue;
        v.hyperlink_color = self.enlace;
        v.warn_fg_color = self.aviso;
        v.error_fg_color = self.error;
        v.selection.bg_fill = self.seleccion;
        v.selection.stroke = Stroke::new(1.0, self.acento);
        v.text_cursor.stroke = Stroke::new(2.0, self.acento);

        let w = &mut v.widgets;
        w.noninteractive.bg_fill = self.fondo_panel;
        w.noninteractive.weak_bg_fill = self.fondo_panel;
        w.noninteractive.bg_stroke = Stroke::new(1.0, self.borde);
        w.noninteractive.fg_stroke = Stroke::new(1.0, self.texto);
        w.noninteractive.corner_radius = radio;

        w.inactive.bg_fill = self.boton;
        w.inactive.weak_bg_fill = self.boton;
        w.inactive.bg_stroke = Stroke::NONE;
        w.inactive.fg_stroke = Stroke::new(1.0, self.texto);
        w.inactive.corner_radius = radio;

        w.hovered.bg_fill = self.boton_hover;
        w.hovered.weak_bg_fill = self.boton_hover;
        w.hovered.bg_stroke = Stroke::new(1.0, self.borde);
        w.hovered.fg_stroke = Stroke::new(1.5, self.texto);
        w.hovered.corner_radius = radio;
        w.hovered.expansion = 0.0;

        w.active.bg_fill = self.boton_activo;
        w.active.weak_bg_fill = self.boton_activo;
        w.active.bg_stroke = Stroke::new(1.0, self.acento);
        w.active.fg_stroke = Stroke::new(2.0, self.texto);
        w.active.corner_radius = radio;
        w.active.expansion = 0.0;

        w.open.bg_fill = self.boton_hover;
        w.open.weak_bg_fill = self.boton_hover;
        w.open.bg_stroke = Stroke::new(1.0, self.borde);
        w.open.fg_stroke = Stroke::new(1.0, self.texto);
        w.open.corner_radius = radio;

        v
    }

    /// Estilo de las pestañas acoplables (egui_dock), coherente con la paleta.
    pub fn estilo_dock(&self, estilo_egui: &egui::Style) -> egui_dock::Style {
        let mut s = egui_dock::Style::from_egui(estilo_egui);
        let radio_pestana = CornerRadius {
            nw: 4,
            ne: 4,
            sw: 0,
            se: 0,
        };

        // Barra de pestañas hundida; las pestañas inactivas son solo texto y la activa
        // "sale" del mismo color que su panel, así se lee sin recargar.
        s.tab_bar.bg_fill = self.fondo_hundido;
        s.tab_bar.hline_color = self.borde;
        s.tab_bar.corner_radius = CornerRadius::ZERO;

        for (interaccion, fondo, texto) in [
            (&mut s.tab.active, self.fondo_panel, self.texto),
            (&mut s.tab.focused, self.fondo_panel, self.texto),
            (&mut s.tab.hovered, self.boton, self.texto),
            (&mut s.tab.inactive, self.fondo_hundido, self.texto_tenue),
            (
                &mut s.tab.active_with_kb_focus,
                self.fondo_panel,
                self.texto,
            ),
            (
                &mut s.tab.focused_with_kb_focus,
                self.fondo_panel,
                self.texto,
            ),
            (
                &mut s.tab.inactive_with_kb_focus,
                self.fondo_hundido,
                self.texto,
            ),
        ] {
            interaccion.bg_fill = fondo;
            interaccion.text_color = texto;
            interaccion.outline_color = self.borde;
            interaccion.corner_radius = radio_pestana;
        }
        s.tab.inactive.outline_color = Color32::TRANSPARENT;
        s.tab.hovered.outline_color = Color32::TRANSPARENT;
        // La pestaña con foco se distingue por el acento, sin recargar las demás.
        s.tab.focused.outline_color = self.acento;
        s.tab.focused_with_kb_focus.outline_color = self.acento;

        s.tab.tab_body.bg_fill = self.fondo_panel;
        s.tab.tab_body.stroke = Stroke::NONE;
        // Sin margen: el visor ocupa todo su panel. Los demás paneles ponen su propio margen
        // (ver `MARGEN_PANEL`).
        s.tab.tab_body.inner_margin = Margin::ZERO;

        s.separator.color_idle = self.fondo_hundido;
        s.separator.color_hovered = self.borde;
        s.separator.color_dragged = self.acento;

        s.overlay.selection_color = self.acento.gamma_multiply(0.35);
        s.main_surface_border_stroke = Stroke::NONE;
        s
    }
}

/// Colores de identificación que se le pueden poner a una pieza (Propiedades → Color). Son
/// datos del modelo, no de la interfaz: se ven igual con cualquier tema. Ocho tonos bien
/// distintos entre sí, que se separan de los colores habituales de la madera.
pub const COLORES_IDENTIFICACION: [[u8; 3]; 8] = [
    [214, 69, 65],
    [235, 140, 52],
    [240, 205, 70],
    [92, 176, 82],
    [56, 168, 180],
    [66, 112, 214],
    [146, 92, 196],
    [220, 110, 170],
];

/// Margen interior de los paneles laterales (Propiedades, Árbol, Materiales).
pub const MARGEN_PANEL: Margin = Margin::same(10);

/// Aplica un tema a toda la interfaz (colores y espaciado).
pub fn aplicar(ctx: &egui::Context, paleta: &Paleta) {
    let tema_egui = if paleta.oscuro {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_visuals_of(tema_egui, paleta.visuals());
    ctx.set_theme(tema_egui);
    ctx.all_styles_mut(|estilo| {
        let e = &mut estilo.spacing;
        e.item_spacing = egui::vec2(8.0, 6.0);
        e.button_padding = egui::vec2(10.0, 4.0);
        e.menu_margin = Margin::same(6);
        e.window_margin = Margin::same(12);
        e.interact_size.y = 22.0;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Relación de contraste según WCAG 2.x (de 1 a 21).
    fn contraste(a: Color32, b: Color32) -> f32 {
        fn luminancia(c: Color32) -> f32 {
            let canal = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.040_45 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            let [r, g, b, _] = c.to_array();
            0.2126 * canal(r) + 0.7152 * canal(g) + 0.0722 * canal(b)
        }
        let (la, lb) = (luminancia(a), luminancia(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn el_tema_por_defecto_es_el_oscuro() {
        assert_eq!(Tema::default(), Tema::Oscuro);
        assert!(Tema::default().paleta().visuals().dark_mode);
        assert!(!Tema::ClaroSketchup.paleta().visuals().dark_mode);
        assert!(Tema::OscuroBlender.paleta().visuals().dark_mode);
    }

    #[test]
    fn la_clave_del_tema_va_y_vuelve() {
        for tema in Tema::TODOS {
            assert_eq!(Tema::desde_clave(tema.clave()), Some(tema));
        }
        assert_eq!(Tema::desde_clave("inexistente"), None);
    }

    #[test]
    fn el_texto_se_lee_bien_en_todos_los_temas() {
        // WCAG AA pide 4,5:1 para texto normal; al texto principal le pedimos 7:1 (AAA).
        for tema in Tema::TODOS {
            let p = tema.paleta();
            for fondo in [p.fondo_panel, p.fondo_ventana, p.fondo_campo] {
                let c = contraste(p.texto, fondo);
                assert!(c >= 7.0, "{tema:?}: texto con contraste {c:.1}");
            }
            let c = contraste(p.texto_tenue, p.fondo_panel);
            assert!(c >= 4.5, "{tema:?}: texto tenue con contraste {c:.1}");
        }
    }

    #[test]
    fn los_ejes_respetan_rojo_verde_azul() {
        // Convención de CLAUDE.md: X rojo, Y verde, Z azul.
        let dominante = |c: Color32| {
            let [r, g, b, _] = c.to_array();
            if r > g && r > b {
                'r'
            } else if g > r && g > b {
                'g'
            } else {
                'b'
            }
        };
        for tema in Tema::TODOS {
            let p = tema.paleta();
            assert_eq!(dominante(p.eje_x), 'r', "{tema:?}");
            assert_eq!(dominante(p.eje_y), 'g', "{tema:?}");
            assert_eq!(dominante(p.eje_z), 'b', "{tema:?}");
        }
    }
}
