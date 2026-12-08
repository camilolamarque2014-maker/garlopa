//! Rotar (Q), con transportador como en SketchUp:
//!
//! 1. Clic en el centro de giro. El giro es sobre el plano de la cara apuntada (o el piso);
//!    las flechas fijan el eje (→ rojo, ← verde, ↑ azul, ↓ libera).
//! 2. Clic en un punto de referencia (desde dónde se mide el ángulo).
//! 3. Clic para girar (salta cada 15°), o escribir el ángulo en grados y Enter.
//!
//! Ctrl alterna copiar; después de una copia, `x6` hace 6 copias giradas (arreglo polar) y
//! `/6` reparte 6 en el ángulo. Escribir otro ángulo corrige lo último.

use std::collections::BTreeSet;
use std::f64::consts::TAU;

use egui::{Painter, Pos2, Stroke};
use geometria::picking::Rayo;
use geometria::snaps::Snap;
use glam::DVec3;
use nucleo::medida::{self, Entrada};
use nucleo::{IdPieza, Movimiento};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::apuntar::{self, DibujoSnap, Hecha};
use crate::herramientas::mover::previa_movida;
use crate::herramientas::{AjustesEscena, EntradaVisor, Proyector};
use crate::tema::Paleta;

/// Con el mouse, el ángulo salta a múltiplos de 15° cuando queda a menos de esto.
const SALTO_GRADOS: f64 = 15.0;
const ATRACCION_GRADOS: f64 = 3.0;
/// Radio del transportador en la pantalla (puntos).
const RADIO_TRANSPORTADOR: f64 = 70.0;

#[derive(Clone, Debug, PartialEq)]
enum Paso {
    Centro {
        eje: DVec3,
    },
    Referencia {
        ids: Vec<IdPieza>,
        centro: DVec3,
        eje: DVec3,
        punto: DVec3,
    },
    Angulo {
        ids: Vec<IdPieza>,
        centro: DVec3,
        eje: DVec3,
        /// Dirección de referencia (unitaria, sobre el plano).
        referencia: DVec3,
        /// Ángulo actual, en radianes (positivo: antihorario mirando desde la punta del eje).
        angulo: f64,
    },
}

#[derive(Default)]
pub struct Rotar {
    paso: Option<Paso>,
    version: u64,
    copia: bool,
    ctrl_antes: bool,
    bloqueo: Option<usize>,
    bajo_mouse: BTreeSet<IdPieza>,
    snap: Option<Snap>,
    ultima: Option<Hecha>,
}

impl Rotar {
    fn paso(&self) -> Paso {
        self.paso.clone().unwrap_or(Paso::Centro { eje: DVec3::Z })
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    fn tocar(&mut self) {
        self.version += 1;
    }

    fn poner(&mut self, paso: Paso) {
        if Some(&paso) != self.paso.as_ref() {
            self.paso = Some(paso);
            self.tocar();
        }
    }

    pub fn instruccion(&self) -> &'static str {
        match self.paso() {
            Paso::Centro { .. } => t::INSTRUCCION_ROTAR_CENTRO,
            Paso::Referencia { .. } => t::INSTRUCCION_ROTAR_REFERENCIA,
            Paso::Angulo { .. } => t::INSTRUCCION_ROTAR_ANGULO,
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        match (self.paso(), &self.ultima) {
            (Paso::Angulo { angulo, .. }, _) => (t::MEDIDAS_ANGULO, grados(angulo)),
            (Paso::Centro { .. }, Some(h)) if h.copia => (t::MEDIDAS_COPIAS, String::new()),
            (Paso::Centro { .. }, Some(h)) => {
                (t::MEDIDAS_ANGULO, grados(angulo_con_signo(&h.paso)))
            }
            _ => (t::MEDIDAS_ANGULO, String::new()),
        }
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        if e.ctrl && !self.ctrl_antes {
            self.copia = !self.copia;
            self.tocar();
        }
        self.ctrl_antes = e.ctrl;
        if apuntar::cambiar_bloqueo(&mut self.bloqueo, e.tecla_eje, doc) {
            // Cambiar el eje durante el giro vuelve a empezar desde el centro elegido.
            if let Paso::Referencia { ids, centro, .. } | Paso::Angulo { ids, centro, .. } =
                self.paso()
                && let Some(i) = self.bloqueo
            {
                self.poner(Paso::Referencia {
                    ids,
                    centro,
                    eje: DVec3::AXES[i],
                    punto: centro,
                });
            }
            self.tocar();
        }
        if let Some(rayo) = e.rayo {
            self.seguir_mouse(e, &rayo, e.puntero, doc);
        }
        if let Some((rayo, puntero)) = apuntar::pulso(e) {
            self.seguir_mouse(e, &rayo, puntero, doc);
            self.avanzar(doc);
        }
    }

    fn seguir_mouse(
        &mut self,
        e: &EntradaVisor,
        rayo: &Rayo,
        puntero: Option<Pos2>,
        doc: &Documento,
    ) {
        match self.paso() {
            Paso::Centro { .. } => {
                let bajo = apuntar::bajo_mouse(Some(rayo), doc, &e.mallas);
                if bajo != self.bajo_mouse {
                    self.bajo_mouse = bajo;
                    self.tocar();
                }
                self.snap = apuntar::buscar(e, rayo, puntero, doc, &BTreeSet::new(), None, None);
                let eje = match self.bloqueo {
                    Some(i) => DVec3::AXES[i],
                    None => self.snap.and_then(|s| s.normal).unwrap_or(DVec3::Z),
                };
                self.poner(Paso::Centro { eje });
            }
            Paso::Referencia {
                ids,
                centro,
                eje,
                punto,
            } => {
                let excluir = ids.iter().copied().collect();
                self.snap = apuntar::buscar(e, rayo, puntero, doc, &excluir, Some(centro), None);
                let nuevo = sobre_plano(rayo, self.snap.as_ref(), centro, eje).unwrap_or(punto);
                self.poner(Paso::Referencia {
                    ids,
                    centro,
                    eje,
                    punto: nuevo,
                });
            }
            Paso::Angulo {
                ids,
                centro,
                eje,
                referencia,
                angulo,
            } => {
                let excluir = ids.iter().copied().collect();
                self.snap = apuntar::buscar(e, rayo, puntero, doc, &excluir, Some(centro), None);
                let exacto = self.snap.is_some_and(|s| s.tipo.es_punto());
                let nuevo = sobre_plano(rayo, self.snap.as_ref(), centro, eje)
                    .and_then(|p| angulo_entre(referencia, p - centro, eje))
                    .map_or(angulo, |a| if exacto { a } else { redondear_angulo(a) });
                self.poner(Paso::Angulo {
                    ids,
                    centro,
                    eje,
                    referencia,
                    angulo: nuevo,
                });
            }
        }
    }

    fn avanzar(&mut self, doc: &mut Documento) {
        match self.paso() {
            Paso::Centro { eje } => {
                let Some(snap) = self.snap else {
                    return;
                };
                let ids = apuntar::objetivo(doc, &self.bajo_mouse);
                if ids.is_empty() {
                    doc.avisar(t::MENSAJE_NADA_PARA_MOVER.to_owned());
                    return;
                }
                // Lo bloqueado no se gira (copiarlo girado, sí).
                if !self.copia && doc.avisar_si_bloqueadas(&ids) {
                    return;
                }
                if doc.seleccion().is_empty() {
                    doc.seleccionar(ids.iter().copied(), false);
                }
                self.bajo_mouse.clear();
                self.poner(Paso::Referencia {
                    ids,
                    centro: snap.punto,
                    eje,
                    punto: snap.punto,
                });
            }
            Paso::Referencia {
                ids,
                centro,
                eje,
                punto,
            } => {
                let d = punto - centro;
                let Some(referencia) = (d - eje * d.dot(eje)).try_normalize() else {
                    doc.avisar(t::ERROR_GIRO_NULO.to_owned());
                    return;
                };
                self.poner(Paso::Angulo {
                    ids,
                    centro,
                    eje,
                    referencia,
                    angulo: 0.0,
                });
            }
            Paso::Angulo {
                ids,
                centro,
                eje,
                angulo,
                ..
            } => {
                if angulo.abs() < 1e-9 {
                    return;
                }
                self.terminar(doc, ids, Movimiento::rotacion(centro, eje, angulo));
            }
        }
    }

    fn terminar(&mut self, doc: &mut Documento, ids: Vec<IdPieza>, mov: Movimiento) {
        let angulo = angulo_con_signo(&mov);
        let mut hecha = Hecha::nueva(ids, mov, self.copia);
        if hecha.ejecutar(doc, t::ACCION_ROTAR) {
            if hecha.copia {
                doc.avisar(t::MENSAJE_COPIADO.to_owned());
            } else {
                doc.avisar(format!(
                    "{} {}. {}",
                    t::MENSAJE_ROTADO,
                    grados(angulo),
                    t::MENSAJE_CORREGIR_ANGULO
                ));
            }
            self.ultima = Some(hecha);
        }
        self.paso = None;
        self.tocar();
    }

    pub fn aplicar_medida(&mut self, entrada: &Entrada, doc: &mut Documento) {
        match (self.paso(), entrada) {
            (
                Paso::Angulo {
                    ids,
                    centro,
                    eje,
                    angulo,
                    ..
                },
                Entrada::Valores(v),
            ) => {
                let [g] = **v else {
                    doc.avisar_error(t::ERROR_ANGULO.to_owned());
                    return;
                };
                // Como las medidas: el valor escrito toma el sentido del mouse.
                let a = g.to_radians() * if angulo < 0.0 { -1.0 } else { 1.0 };
                self.terminar(doc, ids, Movimiento::rotacion(centro, eje, a));
            }
            (Paso::Centro { .. }, Entrada::Valores(v)) => {
                let Some(ultima) = &mut self.ultima else {
                    doc.avisar(t::INSTRUCCION_ROTAR_CENTRO.to_owned());
                    return;
                };
                let [g] = **v else {
                    doc.avisar_error(t::ERROR_ANGULO.to_owned());
                    return;
                };
                let (eje, anterior) = ultima.paso.rotacion.to_axis_angle();
                let signo = if anterior < 0.0 { -1.0 } else { 1.0 };
                let centro = ultima.paso.centro;
                ultima.rehacer(doc, t::ACCION_ROTAR, |h| {
                    h.paso = Movimiento::rotacion(centro, eje, g.to_radians() * signo);
                });
                self.tocar();
            }
            (Paso::Centro { .. }, Entrada::Multiplicar(n) | Entrada::Dividir(n)) => {
                let repartidas = matches!(entrada, Entrada::Dividir(_));
                match &mut self.ultima {
                    Some(ultima) => ultima.arreglo(doc, t::ACCION_ROTAR, *n, repartidas),
                    None => doc.avisar_error(t::MENSAJE_ARREGLO_SIN_COPIA.to_owned()),
                }
                self.tocar();
            }
            (Paso::Referencia { .. }, _) => doc.avisar(t::INSTRUCCION_ROTAR_REFERENCIA.to_owned()),
            (_, _) => doc.avisar_error(t::MENSAJE_ARREGLO_SIN_COPIA.to_owned()),
        }
    }

    pub fn cancelar(&mut self) -> bool {
        let habia = !matches!(self.paso(), Paso::Centro { .. });
        self.paso = None;
        self.tocar();
        habia
    }

    pub fn ajustes_escena(&self, doc: &Documento) -> AjustesEscena {
        match self.paso() {
            Paso::Centro { .. } => AjustesEscena {
                resaltadas: self.bajo_mouse.clone(),
                ..AjustesEscena::default()
            },
            Paso::Referencia { ids, .. } => previa_movida(doc, &ids, &Movimiento::default(), true),
            Paso::Angulo {
                ids,
                centro,
                eje,
                angulo,
                ..
            } => previa_movida(
                doc,
                &ids,
                &Movimiento::rotacion(centro, eje, angulo),
                self.copia,
            ),
        }
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        let paso = self.paso();
        let (centro, eje) = match &paso {
            Paso::Centro { eje } => (self.snap.map(|s| s.punto), *eje),
            Paso::Referencia { centro, eje, .. } | Paso::Angulo { centro, eje, .. } => {
                (Some(*centro), *eje)
            }
        };
        let Some(centro) = centro else {
            return;
        };
        let color = apuntar::eje_de(eje).map_or(paleta.acento, |i| apuntar::color_eje(paleta, i));
        let radio = RADIO_TRANSPORTADOR * proyector.mm_por_punto(centro);
        let (u, v) = base_del_plano(eje);
        let en_pantalla =
            |a: f64, r: f64| proyector.a_pantalla(centro + (u * a.cos() + v * a.sin()) * r);

        // Transportador: círculo con marcas cada 15°.
        let circulo: Vec<Pos2> = (0..=72)
            .filter_map(|k| en_pantalla(f64::from(k) / 72.0 * TAU, radio))
            .collect();
        painter.add(egui::Shape::line(circulo, Stroke::new(1.5, color)));
        for k in 0..24 {
            let a = f64::from(k) / 24.0 * TAU;
            let largo = if k % 6 == 0 { 0.8 } else { 0.9 };
            if let (Some(p), Some(q)) = (en_pantalla(a, radio * largo), en_pantalla(a, radio)) {
                painter.line_segment([p, q], Stroke::new(1.0, color));
            }
        }
        let c = proyector.a_pantalla(centro);
        match paso {
            Paso::Centro { .. } => {}
            Paso::Referencia { punto, .. } => {
                if let (Some(c), Some(p)) = (c, proyector.a_pantalla(punto)) {
                    painter.line_segment([c, p], Stroke::new(1.5, paleta.texto_tenue));
                }
            }
            Paso::Angulo {
                referencia, angulo, ..
            } => {
                let fin = Movimiento::rotacion(DVec3::ZERO, eje, angulo).aplicar_punto(referencia);
                for d in [referencia, fin] {
                    if let (Some(c), Some(p)) = (c, proyector.a_pantalla(centro + d * radio * 1.3))
                    {
                        painter.line_segment([c, p], Stroke::new(1.5, paleta.texto_tenue));
                    }
                }
                if let Some(p) = proyector.a_pantalla(centro + fin * radio * 1.3) {
                    apuntar::dibujar_rotulo(
                        painter,
                        paleta,
                        p + egui::vec2(8.0, 8.0),
                        &grados(angulo),
                    );
                }
            }
        }
        if !matches!(paso, Paso::Angulo { .. }) {
            DibujoSnap {
                snap: self.snap.as_ref(),
                punto: None,
                desde: None,
                bloqueo: self.bloqueo,
                encastre: false,
            }
            .dibujar(painter, paleta, proyector);
        }
    }
}

/// El punto del plano (centro, eje) que marca el mouse: el snap proyectado si es un punto o
/// una arista; si no, donde el rayo corta el plano.
fn sobre_plano(rayo: &Rayo, snap: Option<&Snap>, centro: DVec3, eje: DVec3) -> Option<DVec3> {
    let proyectar = |p: DVec3| p - eje * (p - centro).dot(eje);
    match snap {
        Some(s) if s.tipo.es_punto() || s.arista.is_some() => Some(proyectar(s.punto)),
        _ => rayo
            .cortar_plano(centro, eje)
            .or_else(|| snap.map(|s| proyectar(s.punto))),
    }
}

/// Ángulo con signo de `a` a `b` alrededor de `eje` (radianes, -π a π).
fn angulo_entre(a: DVec3, b: DVec3, eje: DVec3) -> Option<f64> {
    let b = (b - eje * b.dot(eje)).try_normalize()?;
    Some(a.cross(b).dot(eje).atan2(a.dot(b)))
}

/// Redondea a 1° y salta a múltiplos de 15° si está cerca.
fn redondear_angulo(a: f64) -> f64 {
    let g = a.to_degrees();
    let salto = (g / SALTO_GRADOS).round() * SALTO_GRADOS;
    let g = if (g - salto).abs() <= ATRACCION_GRADOS {
        salto
    } else {
        g.round()
    };
    g.to_radians()
}

/// Dos direcciones perpendiculares sobre el plano de normal `eje`.
fn base_del_plano(eje: DVec3) -> (DVec3, DVec3) {
    let otro = if eje.x.abs() < 0.9 {
        DVec3::X
    } else {
        DVec3::Y
    };
    let u = (otro - eje * otro.dot(eje)).normalize_or(DVec3::X);
    (u, eje.cross(u))
}

/// El ángulo de un giro con el signo según su eje (para mostrarlo).
fn angulo_con_signo(mov: &Movimiento) -> f64 {
    let (eje, a) = mov.rotacion.to_axis_angle();
    let a = if a > std::f64::consts::PI { a - TAU } else { a };
    if eje.x + eje.y + eje.z < 0.0 { -a } else { a }
}

fn grados(radianes: f64) -> String {
    format!("{}°", medida::formatear(radianes.to_degrees(), 1))
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use egui::Rect;
    use glam::Mat4;
    use nucleo::{Catalogo, Pieza};

    use super::*;

    fn entrada(x: f64, y: f64, clic: bool) -> EntradaVisor {
        EntradaVisor {
            rayo: Some(Rayo::nuevo(DVec3::new(x, y, 5000.0), DVec3::NEG_Z)),
            puntero: None,
            clic,
            inicio_arrastre: None,
            rayo_inicio_arrastre: None,
            arrastrando: false,
            fin_arrastre: false,
            ctrl: false,
            shift: false,
            doble_clic: false,
            tecla_eje: None,
            proyector: Proyector::new(
                Mat4::IDENTITY,
                Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 100.0)),
            ),
            mallas: Default::default(),
        }
    }

    #[test]
    fn angulos_y_redondeo() {
        assert!(
            (angulo_entre(DVec3::X, DVec3::Y, DVec3::Z).unwrap_or(0.0) - FRAC_PI_2).abs() < 1e-12
        );
        assert!(
            (angulo_entre(DVec3::X, -DVec3::Y, DVec3::Z).unwrap_or(0.0) + FRAC_PI_2).abs() < 1e-12
        );
        assert_eq!(
            redondear_angulo(47.4_f64.to_radians()).to_degrees().round(),
            45.0
        );
        assert_eq!(
            redondear_angulo(52.4_f64.to_radians()).to_degrees().round(),
            52.0
        );
    }

    #[test]
    fn rotar_una_tabla_90_grados_sobre_el_piso() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        let id = doc.proyecto.reservar_id();
        let p = Pieza::desde_caja(
            id,
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.crear_piezas(vec![p], "Tabla"));
        doc.seleccionar([id], false);
        let mut r = Rotar::default();
        // Centro en (-100, 0) sobre el piso, referencia hacia +X, mouse hacia +Y (≈ 88°).
        r.manejar(&entrada(-100.0, 0.0, true), &mut doc);
        r.manejar(&entrada(500.0, 0.0, true), &mut doc);
        r.manejar(&entrada(-79.0, 600.0, false), &mut doc);
        assert_eq!(r.medidas().1, "90°", "salta a 90° desde 88°");
        r.manejar(&entrada(-79.0, 600.0, true), &mut doc);
        let (min, max) = doc
            .proyecto
            .pieza(id)
            .map(Pieza::caja_envolvente)
            .unwrap_or_else(|| panic!("existe"));
        assert!(
            (min - DVec3::new(-500.0, 100.0, 0.0)).length() < 1e-9,
            "{min:?}"
        );
        assert!(
            (max - DVec3::new(-100.0, 700.0, 18.0)).length() < 1e-9,
            "{max:?}"
        );
        // Corregir escribiendo 45.
        r.aplicar_medida(&Entrada::Valores(vec![45.0]), &mut doc);
        assert_eq!(r.medidas().1, "45°");
        doc.deshacer();
        let pos = doc.proyecto.pieza(id).map(|p| p.transformacion.posicion);
        assert_eq!(pos, Some(DVec3::ZERO));
    }
}
