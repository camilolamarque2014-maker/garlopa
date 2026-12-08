//! Plano de sección (ESPECIFICACION 3.2): un corte en vivo para ver el interior del mueble.
//!
//! Es un estado de la vista, como los rayos X: no cambia el modelo ni entra al historial.
//! El plano es perpendicular a un eje del modelo; por defecto se saca lo que queda del lado
//! negativo del eje (adelante en Y, a la izquierda en X, abajo en Z), que es el lado que mira
//! la cámara iso. «Dar vuelta» saca el otro lado.

use egui::{Button, DragValue};
use glam::{DVec3, Vec3};
use render::Seccion;

use crate::cadenas as t;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanoSeccion {
    pub activo: bool,
    /// 0 = X, 1 = Y, 2 = Z.
    pub eje: usize,
    /// Dónde corta, en mm sobre el eje.
    pub posicion: f64,
    /// Saca el lado positivo del eje en lugar del negativo.
    pub invertido: bool,
}

impl Default for PlanoSeccion {
    fn default() -> Self {
        Self {
            activo: false,
            eje: 1,
            posicion: 0.0,
            invertido: false,
        }
    }
}

impl PlanoSeccion {
    /// El plano para el renderer: se descarta lo que cumple `normal · p > distancia`.
    pub fn para_render(&self) -> Option<Seccion> {
        if !self.activo {
            return None;
        }
        let mut normal = Vec3::ZERO;
        let signo = if self.invertido { 1.0 } else { -1.0 };
        normal[self.eje] = signo;
        Some(Seccion {
            normal,
            distancia: signo * self.posicion as f32,
        })
    }

    /// Prende el plano y, si estaba apagado, lo pone en el medio del mueble.
    pub fn alternar(&mut self, caja: Option<(DVec3, DVec3)>) {
        self.activo = !self.activo;
        if self.activo {
            self.centrar(caja);
        }
    }

    fn centrar(&mut self, caja: Option<(DVec3, DVec3)>) {
        if let Some((min, max)) = caja {
            self.posicion = ((min[self.eje] + max[self.eje]) * 0.5).round();
        }
    }

    /// Los controles de la barra de herramientas, con el plano prendido: eje, posición y
    /// dar vuelta.
    pub fn controles(&mut self, ui: &mut egui::Ui, caja: Option<(DVec3, DVec3)>) {
        for (eje, nombre, ayuda) in [
            (0, "X", t::SECCION_EJE_X),
            (1, "Y", t::SECCION_EJE_Y),
            (2, "Z", t::SECCION_EJE_Z),
        ] {
            if ui
                .add(Button::selectable(self.eje == eje, nombre))
                .on_hover_text(ayuda)
                .clicked()
                && self.eje != eje
            {
                self.eje = eje;
                self.centrar(caja);
            }
        }
        // Se puede arrastrar de punta a punta del mueble (con un margen) o escribir.
        let (desde, hasta) = caja.map_or((-5_000.0, 5_000.0), |(min, max)| {
            (min[self.eje] - 50.0, max[self.eje] + 50.0)
        });
        let rango = (hasta - desde).max(1.0);
        ui.add(
            DragValue::new(&mut self.posicion)
                .speed(rango / 400.0)
                .range(desde..=hasta)
                .max_decimals(1)
                .suffix(t::UNIDAD_MM),
        )
        .on_hover_text(t::SECCION_POSICION_AYUDA);
        if ui
            .add(Button::selectable(self.invertido, t::SECCION_DAR_VUELTA))
            .on_hover_text(t::SECCION_DAR_VUELTA_AYUDA)
            .clicked()
        {
            self.invertido = !self.invertido;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Si el renderer dibuja un punto con este plano.
    fn se_ve(s: Option<Seccion>, p: Vec3) -> bool {
        s.is_none_or(|s| s.normal.dot(p) <= s.distancia)
    }

    #[test]
    fn por_defecto_saca_el_lado_de_adelante() {
        let mut plano = PlanoSeccion::default();
        assert!(plano.para_render().is_none(), "apagado no corta");
        // Un mueble de 600 de profundidad (y de 0 a 600): corta en el medio.
        plano.alternar(Some((DVec3::ZERO, DVec3::new(800.0, 600.0, 900.0))));
        assert_eq!(plano.posicion, 300.0);
        let s = plano.para_render();
        assert!(
            !se_ve(s, Vec3::new(100.0, 100.0, 100.0)),
            "adelante se saca"
        );
        assert!(se_ve(s, Vec3::new(100.0, 500.0, 100.0)), "atrás se ve");
        plano.invertido = true;
        let s = plano.para_render();
        assert!(se_ve(s, Vec3::new(100.0, 100.0, 100.0)));
        assert!(!se_ve(s, Vec3::new(100.0, 500.0, 100.0)));
    }
}
