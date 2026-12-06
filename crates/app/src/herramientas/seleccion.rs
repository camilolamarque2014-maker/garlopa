//! Seleccionar: clic, Ctrl/Shift + clic, y rectángulo de ventana o de cruce (como AutoCAD:
//! de izquierda a derecha selecciona lo que queda entero adentro; de derecha a izquierda,
//! todo lo que toca).

use std::collections::BTreeSet;

use egui::{Painter, Pos2, Rect, Stroke};
use geometria::picking::{self, ModoRectangulo, Rectangulo};
use glam::DVec2;
use nucleo::IdPieza;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::{AjustesEscena, EntradaVisor};
use crate::tema::Paleta;

#[derive(Default)]
pub struct Seleccion {
    /// Rectángulo en curso: desde dónde y hasta dónde.
    rectangulo: Option<(Pos2, Pos2)>,
    /// La pieza (o el grupo entero) bajo el mouse, para resaltarla.
    resaltadas: BTreeSet<IdPieza>,
    version: u64,
}

impl Seleccion {
    pub fn instruccion(&self) -> &'static str {
        match self.rectangulo {
            None => t::INSTRUCCION_SELECCIONAR,
            Some((a, b)) if b.x >= a.x => t::INSTRUCCION_VENTANA,
            Some(_) => t::INSTRUCCION_CRUCE,
        }
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn ajustes_escena(&self) -> AjustesEscena {
        AjustesEscena {
            resaltadas: self.resaltadas.clone(),
            ..AjustesEscena::default()
        }
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        let agregar = e.ctrl || e.shift;
        // Resaltar lo que está bajo el mouse (mientras no se arrastra un rectángulo).
        let resaltadas: BTreeSet<IdPieza> = if self.rectangulo.is_some() {
            BTreeSet::new()
        } else {
            e.rayo
                .and_then(|r| picking::pieza_bajo_rayo(&r, doc.piezas_elegibles(), &e.mallas))
                .map(|(id, _)| doc.unidad(id).into_iter().collect())
                .unwrap_or_default()
        };
        if resaltadas != self.resaltadas {
            self.resaltadas = resaltadas;
            self.version += 1;
        }

        if e.doble_clic {
            // Doble clic en un grupo: entrar a editarlo.
            if let Some((id, _)) = e
                .rayo
                .and_then(|r| picking::pieza_bajo_rayo(&r, doc.piezas_elegibles(), &e.mallas))
                && doc.grupo_abierto().is_none_or(|g| !g.contiene(id))
                && doc.abrir_grupo_de(id)
            {
                return;
            }
        }
        if e.clic {
            // Una cota o una guía bajo el mouse gana sobre las piezas.
            if !agregar
                && let Some(p) = e.puntero
                && let Some(a) = crate::anotaciones::bajo_puntero(&e.proyector, p, doc)
            {
                doc.elegir_anotacion(Some(a));
                return;
            }
            let tocada = e
                .rayo
                .and_then(|r| picking::pieza_bajo_rayo(&r, doc.piezas_elegibles(), &e.mallas));
            // Con un grupo abierto, un clic afuera de él sale del grupo.
            if tocada.is_none()
                && doc.grupo_abierto().is_some()
                && let Some(afuera) = e.rayo.and_then(|r| {
                    picking::pieza_bajo_rayo(&r, doc.proyecto.piezas_visibles(), &e.mallas)
                })
            {
                doc.cerrar_grupo();
                doc.seleccionar([afuera.0], false);
                return;
            }
            match (tocada, agregar) {
                (Some((id, _)), true) => doc.alternar_seleccion(id),
                (Some((id, _)), false) => doc.seleccionar([id], false),
                (None, false) => {
                    // Clic en el vacío: sale del grupo abierto (si hay) y deselecciona.
                    doc.cerrar_grupo();
                    doc.deseleccionar_todo();
                }
                (None, true) => {}
            }
        }
        if let Some(inicio) = e.inicio_arrastre {
            self.rectangulo = Some((inicio, inicio));
        }
        if let (Some((inicio, _)), Some(p)) = (self.rectangulo, e.puntero)
            && e.arrastrando
        {
            self.rectangulo = Some((inicio, p));
        }
        if e.fin_arrastre
            && let Some((a, b)) = self.rectangulo.take()
        {
            let modo = if b.x >= a.x {
                ModoRectangulo::Ventana
            } else {
                ModoRectangulo::Cruce
            };
            let rect = Rectangulo::desde_puntos(d2(a), d2(b));
            let proyector = e.proyector;
            let mut ids =
                picking::seleccion_por_rectangulo(doc.piezas_elegibles(), rect, modo, |p| {
                    proyector.a_pantalla_d(p)
                });
            // Con ventana, un grupo entra solo si queda entero adentro; con cruce, alcanza
            // con tocar una de sus piezas.
            if modo == ModoRectangulo::Ventana {
                let adentro: BTreeSet<IdPieza> = ids.iter().copied().collect();
                ids.retain(|id| doc.unidad(*id).iter().all(|u| adentro.contains(u)));
            }
            doc.seleccionar(ids, agregar);
        }
    }

    pub fn cancelar(&mut self) -> bool {
        self.rectangulo.take().is_some()
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta) {
        let Some((a, b)) = self.rectangulo else {
            return;
        };
        let rect = Rect::from_two_pos(a, b);
        let trazo = Stroke::new(1.0, paleta.acento);
        painter.rect_filled(rect, 0.0, paleta.acento.gamma_multiply(0.08));
        if b.x >= a.x {
            // Ventana: línea continua.
            painter.rect_stroke(rect, 0.0, trazo, egui::StrokeKind::Inside);
        } else {
            // Cruce: línea de trazos, como AutoCAD.
            let esquinas = [
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
                rect.left_top(),
            ];
            painter.extend(egui::Shape::dashed_line(&esquinas, trazo, 6.0, 4.0));
        }
    }
}

fn d2(p: Pos2) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.y))
}

#[cfg(test)]
mod tests {
    use egui::vec2;
    use geometria::picking::Rayo;
    use glam::{DVec3, Mat4, Vec3};
    use nucleo::{Catalogo, Comando, IdMaterial, IdPieza, Pieza};

    use super::*;
    use crate::herramientas::Proyector;

    /// Vista desde arriba: el modelo de 0 a 1000 mm ocupa la pantalla de 0 a 1000 puntos
    /// (con Y de pantalla hacia abajo).
    fn proyector() -> Proyector {
        let m = Mat4::from_translation(Vec3::new(-1.0, -1.0, 0.0))
            * Mat4::from_scale(Vec3::new(0.002, 0.002, 0.0));
        Proyector::new(m, Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 1000.0)))
    }

    fn documento_con_dos_piezas() -> Documento {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        let mut piezas = Vec::new();
        for x in [100.0, 600.0] {
            let id = doc.proyecto.reservar_id();
            piezas.extend(Pieza::desde_caja(
                id,
                DVec3::new(x, 100.0, 0.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [200.0, 100.0, 18.0],
                IdMaterial::from("pino_elliottii_taeda"),
            ));
        }
        assert!(doc.ejecutar(Comando::CrearPiezas(piezas), "prueba"));
        doc
    }

    fn entrada() -> EntradaVisor {
        EntradaVisor {
            rayo: None,
            puntero: None,
            clic: false,
            inicio_arrastre: None,
            rayo_inicio_arrastre: None,
            arrastrando: false,
            fin_arrastre: false,
            ctrl: false,
            shift: false,
            doble_clic: false,
            tecla_eje: None,
            proyector: proyector(),
            mallas: Default::default(),
        }
    }

    fn clic_en(x: f64, y: f64, ctrl: bool) -> EntradaVisor {
        EntradaVisor {
            rayo: Some(Rayo::nuevo(DVec3::new(x, y, 1000.0), DVec3::NEG_Z)),
            clic: true,
            ctrl,
            ..entrada()
        }
    }

    /// Arrastra de `a` a `b` (puntos de pantalla) en tres cuadros.
    fn arrastrar(s: &mut Seleccion, doc: &mut Documento, a: Pos2, b: Pos2) {
        s.manejar(
            &EntradaVisor {
                inicio_arrastre: Some(a),
                puntero: Some(a),
                arrastrando: true,
                ..entrada()
            },
            doc,
        );
        s.manejar(
            &EntradaVisor {
                puntero: Some(b),
                arrastrando: true,
                ..entrada()
            },
            doc,
        );
        s.manejar(
            &EntradaVisor {
                puntero: Some(b),
                fin_arrastre: true,
                ..entrada()
            },
            doc,
        );
    }

    #[test]
    fn clic_selecciona_y_ctrl_clic_suma_y_saca() {
        let mut doc = documento_con_dos_piezas();
        let mut s = Seleccion::default();
        s.manejar(&clic_en(150.0, 150.0, false), &mut doc);
        assert_eq!(
            doc.seleccion().iter().copied().collect::<Vec<_>>(),
            [IdPieza(1)]
        );
        s.manejar(&clic_en(650.0, 150.0, true), &mut doc);
        assert_eq!(doc.seleccion().len(), 2);
        s.manejar(&clic_en(150.0, 150.0, true), &mut doc);
        assert_eq!(
            doc.seleccion().iter().copied().collect::<Vec<_>>(),
            [IdPieza(2)]
        );
        // Clic en el vacío deselecciona.
        s.manejar(&clic_en(450.0, 800.0, false), &mut doc);
        assert!(doc.seleccion().is_empty());
    }

    #[test]
    fn ventana_hacia_la_derecha_y_cruce_hacia_la_izquierda() {
        // En pantalla, la pieza 1 va de x 100 a 300 y la 2 de 600 a 800; las dos de y 800
        // a 900. Un rectángulo de x 50 a 700 tiene entera a la 1 y toca a la 2.
        let mut doc = documento_con_dos_piezas();
        let mut s = Seleccion::default();
        arrastrar(
            &mut s,
            &mut doc,
            Pos2::new(50.0, 750.0),
            Pos2::new(700.0, 950.0),
        );
        assert_eq!(
            doc.seleccion().iter().copied().collect::<Vec<_>>(),
            [IdPieza(1)]
        );
        arrastrar(
            &mut s,
            &mut doc,
            Pos2::new(700.0, 950.0),
            Pos2::new(50.0, 750.0),
        );
        assert_eq!(doc.seleccion().len(), 2);
    }
}
