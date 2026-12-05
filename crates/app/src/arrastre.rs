//! Arrastre continuo para orbitar y desplazar la cámara sin que el mouse se trabe en el borde.
//!
//! Hay dos estrategias, según lo que permita el sistema:
//!
//! - **Teletransporte** (Windows, X11): cuando el cursor sale del visor por un borde, se lo
//!   mueve al borde contrario y el arrastre sigue. El salto no cuenta como movimiento.
//! - **Bloqueo** (Wayland): Wayland no deja mover el cursor por programa. En su lugar se lo
//!   bloquea donde está (como hace Blender) y se usa el movimiento crudo del mouse, que no
//!   tiene límites. Al soltar el botón, el cursor queda donde empezó.

use egui::{Pos2, Rect, Vec2};

/// Distancia al borde (en puntos) a la que reaparece el cursor después de dar la vuelta.
const MARGEN_REAPARICION: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estrategia {
    Teletransporte,
    Bloqueo,
}

impl Estrategia {
    fn del_sistema() -> Self {
        // winit usa Wayland cuando existe WAYLAND_DISPLAY; si no, X11.
        if cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some() {
            Estrategia::Bloqueo
        } else {
            Estrategia::Teletransporte
        }
    }
}

pub struct ArrastreContinuo {
    estrategia: Estrategia,
    activo: bool,
    ultima_pos: Option<Pos2>,
}

impl Default for ArrastreContinuo {
    fn default() -> Self {
        Self {
            estrategia: Estrategia::del_sistema(),
            activo: false,
            ultima_pos: None,
        }
    }
}

impl ArrastreContinuo {
    /// Se llama en cada cuadro mientras dura el arrastre. Devuelve cuánto se movió el mouse,
    /// en puntos de la interfaz.
    pub fn actualizar(&mut self, ctx: &egui::Context, rect: Rect) -> Vec2 {
        let (pos, crudo, ppp) = ctx.input(|i| {
            let crudo = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::MouseMoved(d) => Some(*d),
                    _ => None,
                })
                .fold(Vec2::ZERO, |total, d| total + d);
            (i.pointer.latest_pos(), crudo, i.pixels_per_point())
        });

        if !self.activo {
            self.activo = true;
            self.ultima_pos = pos;
            if self.estrategia == Estrategia::Bloqueo {
                ctx.send_viewport_cmd(egui::ViewportCommand::CursorGrab(
                    egui::viewport::CursorGrab::Locked,
                ));
            }
            return Vec2::ZERO;
        }

        let delta_pos = match (pos, self.ultima_pos) {
            (Some(p), Some(u)) => p - u,
            _ => Vec2::ZERO,
        };

        match self.estrategia {
            Estrategia::Bloqueo => {
                self.ultima_pos = pos;
                // El movimiento crudo viene en píxeles físicos. Si no llega (el compositor no
                // tiene el protocolo de movimiento relativo), se usa el del cursor.
                elegir_delta(crudo / ppp.max(0.1), delta_pos)
            }
            Estrategia::Teletransporte => {
                let Some(p) = pos else {
                    return Vec2::ZERO;
                };
                let delta = filtrar_salto(delta_pos, rect);
                match envolver(p, rect) {
                    Some(nueva) => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::CursorPosition(nueva));
                        self.ultima_pos = Some(nueva);
                    }
                    None => self.ultima_pos = Some(p),
                }
                delta
            }
        }
    }

    /// Se llama cuando se suelta el botón.
    pub fn terminar(&mut self, ctx: &egui::Context) {
        if !self.activo {
            return;
        }
        self.activo = false;
        self.ultima_pos = None;
        if self.estrategia == Estrategia::Bloqueo {
            ctx.send_viewport_cmd(egui::ViewportCommand::CursorGrab(
                egui::viewport::CursorGrab::None,
            ));
        }
    }

    pub fn activo(&self) -> bool {
        self.activo
    }
}

/// Si el cursor salió del rectángulo, devuelve dónde tiene que reaparecer: del otro lado,
/// cerca del borde contrario. Si sigue adentro, `None`.
fn envolver(pos: Pos2, rect: Rect) -> Option<Pos2> {
    let m = MARGEN_REAPARICION;
    let mut nueva = pos;
    if pos.x <= rect.left() {
        nueva.x = rect.right() - m;
    } else if pos.x >= rect.right() {
        nueva.x = rect.left() + m;
    }
    if pos.y <= rect.top() {
        nueva.y = rect.bottom() - m;
    } else if pos.y >= rect.bottom() {
        nueva.y = rect.top() + m;
    }
    (nueva != pos).then_some(nueva)
}

/// Descarta saltos imposibles para un movimiento de mano: pasa cuando llega un evento viejo
/// justo después de teletransportar el cursor.
fn filtrar_salto(delta: Vec2, rect: Rect) -> Vec2 {
    let limite = rect.size().min_elem() * 0.5;
    if delta.length() > limite {
        Vec2::ZERO
    } else {
        delta
    }
}

/// Con el cursor bloqueado, el movimiento útil es el crudo. Si no hay crudo, el del cursor.
fn elegir_delta(crudo: Vec2, delta_pos: Vec2) -> Vec2 {
    if crudo != Vec2::ZERO {
        crudo
    } else {
        delta_pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visor() -> Rect {
        Rect::from_min_max(Pos2::new(0.0, 60.0), Pos2::new(900.0, 760.0))
    }

    #[test]
    fn adentro_del_visor_no_se_teletransporta() {
        assert_eq!(envolver(Pos2::new(450.0, 400.0), visor()), None);
    }

    #[test]
    fn al_salir_por_un_borde_reaparece_por_el_contrario() {
        let r = visor();
        let m = MARGEN_REAPARICION;
        assert_eq!(
            envolver(Pos2::new(905.0, 300.0), r),
            Some(Pos2::new(r.left() + m, 300.0))
        );
        assert_eq!(
            envolver(Pos2::new(-3.0, 300.0), r),
            Some(Pos2::new(r.right() - m, 300.0))
        );
        assert_eq!(
            envolver(Pos2::new(200.0, 50.0), r),
            Some(Pos2::new(200.0, r.bottom() - m))
        );
        assert_eq!(
            envolver(Pos2::new(200.0, 800.0), r),
            Some(Pos2::new(200.0, r.top() + m))
        );
    }

    #[test]
    fn en_una_esquina_da_la_vuelta_en_los_dos_ejes() {
        let r = visor();
        let m = MARGEN_REAPARICION;
        assert_eq!(
            envolver(Pos2::new(910.0, 770.0), r),
            Some(Pos2::new(r.left() + m, r.top() + m))
        );
    }

    #[test]
    fn el_lugar_de_reaparicion_queda_adentro_y_no_vuelve_a_saltar() {
        let r = visor();
        for p in [
            Pos2::new(905.0, 300.0),
            Pos2::new(-3.0, 300.0),
            Pos2::new(200.0, 50.0),
            Pos2::new(910.0, 770.0),
        ] {
            let Some(nueva) = envolver(p, r) else {
                panic!("{p:?} debería dar la vuelta");
            };
            assert!(r.contains(nueva));
            assert_eq!(envolver(nueva, r), None);
        }
    }

    #[test]
    fn un_salto_del_tamano_del_visor_no_cuenta_como_movimiento() {
        let r = visor();
        assert_eq!(filtrar_salto(Vec2::new(-896.0, 0.0), r), Vec2::ZERO);
        assert_eq!(
            filtrar_salto(Vec2::new(12.0, -5.0), r),
            Vec2::new(12.0, -5.0)
        );
    }

    #[test]
    fn con_bloqueo_se_prefiere_el_movimiento_crudo() {
        assert_eq!(
            elegir_delta(Vec2::new(3.0, 1.0), Vec2::ZERO),
            Vec2::new(3.0, 1.0)
        );
        assert_eq!(
            elegir_delta(Vec2::ZERO, Vec2::new(-2.0, 4.0)),
            Vec2::new(-2.0, 4.0)
        );
    }
}
