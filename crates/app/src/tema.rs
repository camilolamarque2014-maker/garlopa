//! Paleta central de colores y temas de la interfaz.
//!
//! Todo el color de la app sale de una [`Paleta`]. No hay colores sueltos en el resto del
//! código: si hace falta uno nuevo, se agrega acá. Los temas Oscuro y Oscuro tipo Blender
//! llegan en la Fase 6.

use egui::{Color32, CornerRadius, Stroke, Visuals};

/// Todos los colores que usa la app, de la interfaz y del visor 3D.
#[derive(Clone, Debug, PartialEq)]
pub struct Paleta {
    // --- Interfaz ---
    pub fondo_panel: Color32,
    pub fondo_ventana: Color32,
    pub fondo_campo: Color32,
    pub fondo_tenue: Color32,
    pub borde: Color32,
    pub texto: Color32,
    pub texto_tenue: Color32,
    pub boton: Color32,
    pub boton_hover: Color32,
    pub boton_activo: Color32,
    pub seleccion: Color32,
    pub seleccion_borde: Color32,
    pub enlace: Color32,
    pub aviso: Color32,
    pub error: Color32,

    // --- Visor 3D ---
    pub fondo_visor: Color32,
    pub grilla_menor: Color32,
    pub grilla_mayor: Color32,
    pub eje_x: Color32,
    pub eje_y: Color32,
    pub eje_z: Color32,
    pub aristas: Color32,
    pub cara_prueba: Color32,
}

impl Paleta {
    /// Tema claro inspirado en SketchUp: paneles gris claro, fondo de visor casi blanco,
    /// selección azul y ejes rojo/verde/azul.
    pub fn claro_sketchup() -> Self {
        Self {
            fondo_panel: Color32::from_rgb(240, 240, 240),
            fondo_ventana: Color32::from_rgb(250, 250, 250),
            fondo_campo: Color32::WHITE,
            fondo_tenue: Color32::from_rgb(232, 232, 232),
            borde: Color32::from_rgb(196, 196, 196),
            texto: Color32::from_rgb(30, 30, 30),
            texto_tenue: Color32::from_rgb(110, 110, 110),
            boton: Color32::from_rgb(228, 228, 228),
            boton_hover: Color32::from_rgb(214, 228, 245),
            boton_activo: Color32::from_rgb(190, 213, 240),
            seleccion: Color32::from_rgb(170, 205, 245),
            seleccion_borde: Color32::from_rgb(0, 100, 200),
            enlace: Color32::from_rgb(0, 100, 200),
            aviso: Color32::from_rgb(200, 120, 0),
            error: Color32::from_rgb(200, 30, 30),

            fondo_visor: Color32::from_rgb(248, 248, 246),
            grilla_menor: Color32::from_rgb(222, 222, 220),
            grilla_mayor: Color32::from_rgb(190, 190, 188),
            eje_x: Color32::from_rgb(210, 30, 30),
            eje_y: Color32::from_rgb(30, 160, 30),
            eje_z: Color32::from_rgb(30, 60, 210),
            aristas: Color32::from_rgb(20, 20, 20),
            cara_prueba: Color32::from_rgb(222, 196, 150),
        }
    }

    /// Arma los [`Visuals`] de egui a partir de la paleta.
    pub fn visuals(&self) -> Visuals {
        let mut v = Visuals::light();
        let radio = CornerRadius::same(3);

        v.override_text_color = Some(self.texto);
        v.weak_text_color = Some(self.texto_tenue);
        v.panel_fill = self.fondo_panel;
        v.window_fill = self.fondo_ventana;
        v.window_stroke = Stroke::new(1.0, self.borde);
        v.extreme_bg_color = self.fondo_campo;
        v.faint_bg_color = self.fondo_tenue;
        v.hyperlink_color = self.enlace;
        v.warn_fg_color = self.aviso;
        v.error_fg_color = self.error;
        v.selection.bg_fill = self.seleccion;
        v.selection.stroke = Stroke::new(1.0, self.seleccion_borde);

        let w = &mut v.widgets;
        w.noninteractive.bg_fill = self.fondo_panel;
        w.noninteractive.weak_bg_fill = self.fondo_panel;
        w.noninteractive.bg_stroke = Stroke::new(1.0, self.borde);
        w.noninteractive.fg_stroke = Stroke::new(1.0, self.texto);

        w.inactive.bg_fill = self.boton;
        w.inactive.weak_bg_fill = self.boton;
        w.inactive.fg_stroke = Stroke::new(1.0, self.texto);
        w.inactive.corner_radius = radio;

        w.hovered.bg_fill = self.boton_hover;
        w.hovered.weak_bg_fill = self.boton_hover;
        w.hovered.bg_stroke = Stroke::new(1.0, self.seleccion_borde);
        w.hovered.fg_stroke = Stroke::new(1.5, self.texto);
        w.hovered.corner_radius = radio;

        w.active.bg_fill = self.boton_activo;
        w.active.weak_bg_fill = self.boton_activo;
        w.active.bg_stroke = Stroke::new(1.0, self.seleccion_borde);
        w.active.fg_stroke = Stroke::new(2.0, self.texto);
        w.active.corner_radius = radio;

        w.open.bg_fill = self.boton_activo;
        w.open.weak_bg_fill = self.boton_activo;
        w.open.fg_stroke = Stroke::new(1.0, self.texto);
        w.open.corner_radius = radio;

        v
    }
}

/// Aplica la paleta a egui. Por ahora la app usa siempre el tema claro.
pub fn aplicar(ctx: &egui::Context, paleta: &Paleta) {
    ctx.set_theme(egui::Theme::Light);
    ctx.set_visuals_of(egui::Theme::Light, paleta.visuals());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_tema_claro_es_claro() {
        let v = Paleta::claro_sketchup().visuals();
        assert!(!v.dark_mode);
    }

    #[test]
    fn los_ejes_respetan_rojo_verde_azul() {
        // Convención de CLAUDE.md: X rojo, Y verde, Z azul.
        let p = Paleta::claro_sketchup();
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
        assert_eq!(dominante(p.eje_x), 'r');
        assert_eq!(dominante(p.eje_y), 'g');
        assert_eq!(dominante(p.eje_z), 'b');
    }
}
