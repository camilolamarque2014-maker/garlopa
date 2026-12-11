//! Lo que comparten las herramientas que apuntan puntos (Pieza nueva, Mover, Rotar): buscar
//! el snap, bloquear a un eje, dibujar la marca y el rótulo, y corregir o repetir lo último
//! que se hizo escribiendo en la caja de medidas.

use std::collections::BTreeSet;

use egui::{Align2, Color32, FontId, Painter, Pos2, Stroke, vec2};
use geometria::picking::{self, MallasPiezas, Rayo};
use geometria::snaps::{self, Consulta, Snap, TipoSnap};
use glam::{DVec2, DVec3};
use nucleo::{IdPieza, Movimiento};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::{EntradaVisor, Proyector, TeclaEje};
use crate::tema::Paleta;

/// Distancia en la pantalla (puntos) a la que un punto o una línea atrapa al mouse.
pub const TOLERANCIA_SNAP: f64 = 10.0;

/// Busca el snap bajo el puntero, sin contar las piezas de `excluir` (las que se están
/// moviendo). Sin puntero (en los tests) no hay snaps de puntos: solo cara o piso.
pub fn buscar(
    e: &EntradaVisor,
    rayo: &Rayo,
    puntero: Option<Pos2>,
    doc: &Documento,
    excluir: &BTreeSet<IdPieza>,
    desde: Option<DVec3>,
    referencia: Option<DVec3>,
) -> Option<Snap> {
    let proyector = e.proyector;
    let proyectar = move |p: DVec3| proyector.a_pantalla_d(p);
    let guias: Vec<(DVec3, DVec3)> = doc
        .proyecto
        .guias
        .values()
        .map(|g| (g.punto, g.direccion))
        .collect();
    let vertices: Vec<DVec3> = doc
        .proyecto
        .referencias
        .iter()
        .filter(|r| r.visible)
        .flat_map(|r| {
            r.malla
                .vertices
                .iter()
                .map(move |v| r.origen + glam::Vec3::from_array(*v).as_dvec3())
        })
        .collect();
    let consulta = Consulta {
        rayo: *rayo,
        puntero: puntero.map_or(DVec2::ZERO, d2),
        proyectar: &proyectar,
        tolerancia: if puntero.is_some() {
            TOLERANCIA_SNAP
        } else {
            0.0
        },
        desde,
        referencia,
        guias: &guias,
        vertices: &vertices,
    };
    snaps::buscar(
        &consulta,
        doc.proyecto
            .piezas
            .values()
            .filter(|p| doc.proyecto.se_ve(p) && !excluir.contains(&p.id)),
    )
}

/// El rayo y el puntero de un "pulso" (clic, o principio o fin de un arrastre): las
/// herramientas de puntos aceptan las dos formas, como SketchUp.
pub fn pulso(e: &EntradaVisor) -> Option<(Rayo, Option<Pos2>)> {
    if e.clic || e.fin_arrastre {
        e.rayo.map(|r| (r, e.puntero))
    } else if e.inicio_arrastre.is_some() {
        e.rayo_inicio_arrastre.map(|r| (r, e.inicio_arrastre))
    } else {
        None
    }
}

/// Lo que se va a mover o rotar: la selección o, si no hay, lo que está bajo el mouse.
pub fn objetivo(doc: &Documento, bajo_mouse: &BTreeSet<IdPieza>) -> Vec<IdPieza> {
    if doc.seleccion().is_empty() {
        bajo_mouse.iter().copied().collect()
    } else {
        doc.seleccion().iter().copied().collect()
    }
}

/// La unidad (pieza o grupo entero) bajo el mouse, si no hay nada seleccionado.
pub fn bajo_mouse(
    rayo: Option<&Rayo>,
    doc: &Documento,
    mallas: &MallasPiezas,
) -> BTreeSet<IdPieza> {
    if !doc.seleccion().is_empty() {
        return BTreeSet::new();
    }
    rayo.and_then(|r| picking::pieza_bajo_rayo(r, doc.piezas_elegibles(), mallas))
        .map(|(id, _)| doc.unidad(id).into_iter().collect())
        .unwrap_or_default()
}

/// Aplica una flecha al bloqueo de eje actual. Devuelve si cambió.
pub fn cambiar_bloqueo(
    bloqueo: &mut Option<usize>,
    tecla: Option<TeclaEje>,
    doc: &mut Documento,
) -> bool {
    let nuevo = match tecla {
        None => return false,
        Some(TeclaEje::Libre) => None,
        Some(TeclaEje::Eje(i)) if *bloqueo == Some(i) => None,
        Some(TeclaEje::Eje(i)) => Some(i),
    };
    *bloqueo = nuevo;
    match nuevo {
        Some(i) => doc.avisar(format!("{} {}.", t::MENSAJE_EJE_BLOQUEADO, nombre_eje(i))),
        None => doc.avisar(t::MENSAJE_EJE_LIBRE.to_owned()),
    }
    true
}

fn nombre_eje(i: usize) -> &'static str {
    match i {
        0 => t::SNAP_EJE_ROJO,
        1 => t::SNAP_EJE_VERDE,
        _ => t::SNAP_EJE_AZUL,
    }
}

/// El punto sobre la recta `desde + s·eje` que corresponde al mouse: si el snap es un punto
/// (una esquina, por ejemplo), su proyección sobre la recta; si no, lo más cercano al rayo.
pub fn sobre_eje(rayo: &Rayo, desde: DVec3, eje: DVec3, snap: Option<&Snap>) -> DVec3 {
    if let Some(s) = snap.filter(|s| s.tipo.es_punto()) {
        return desde + eje * (s.punto - desde).dot(eje);
    }
    let s = rayo
        .parametro_mas_cercano_en_recta(desde, eje)
        .unwrap_or(0.0);
    desde + eje * s
}

/// Color de un eje (0 = X rojo, 1 = Y verde, 2 = Z azul).
pub fn color_eje(paleta: &Paleta, i: usize) -> Color32 {
    match i {
        0 => paleta.eje_x,
        1 => paleta.eje_y,
        _ => paleta.eje_z,
    }
}

/// Si una dirección coincide con un eje del modelo, cuál.
pub fn eje_de(direccion: DVec3) -> Option<usize> {
    let d = direccion.try_normalize()?;
    (0..3).find(|i| d[*i].abs() > 0.9999)
}

/// Rótulo del snap, como el de SketchUp.
pub fn rotulo(snap: &Snap) -> &'static str {
    match snap.tipo {
        TipoSnap::PuntoFinal => t::SNAP_PUNTO_FINAL,
        TipoSnap::PuntoMedio => t::SNAP_PUNTO_MEDIO,
        TipoSnap::CentroCara => t::SNAP_CENTRO_CARA,
        TipoSnap::EnEje(i) => nombre_eje(i),
        TipoSnap::Paralelo => t::SNAP_PARALELO,
        TipoSnap::EnArista => t::SNAP_EN_ARISTA,
        TipoSnap::EnGuia => t::SNAP_EN_GUIA,
        TipoSnap::Cruce => t::SNAP_CRUCE,
        TipoSnap::EnCara => t::SNAP_EN_CARA,
        TipoSnap::EnPiso => t::SNAP_EN_PISO,
    }
}

/// Dibuja la línea desde el punto de partida (con el color del eje si va sobre uno), la
/// marca del snap y su rótulo.
pub struct DibujoSnap<'a> {
    pub snap: Option<&'a Snap>,
    /// Punto final de verdad (puede no ser el del snap si hay bloqueo o encastre).
    pub punto: Option<DVec3>,
    pub desde: Option<DVec3>,
    pub bloqueo: Option<usize>,
    pub encastre: bool,
}

impl DibujoSnap<'_> {
    pub fn dibujar(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        let Some(punto) = self.punto.or(self.snap.map(|s| s.punto)) else {
            return;
        };
        let Some(p) = proyector.a_pantalla(punto) else {
            return;
        };
        let tipo = self.snap.map(|s| s.tipo);
        if let Some(desde) = self.desde
            && let Some(a) = proyector.a_pantalla(desde)
        {
            let color = match (self.bloqueo, tipo) {
                (Some(i), _) | (None, Some(TipoSnap::EnEje(i))) => color_eje(paleta, i),
                (None, Some(TipoSnap::Paralelo)) => paleta.snap_paralelo,
                _ => paleta.texto_tenue,
            };
            let ancho = if self.bloqueo.is_some() { 3.0 } else { 1.5 };
            painter.line_segment([a, p], Stroke::new(ancho, color));
        }
        let borde = Stroke::new(1.0, Color32::from_black_alpha(160));
        match tipo {
            Some(TipoSnap::PuntoFinal) => {
                painter.circle(p, 5.0, paleta.snap_punto_final, borde);
            }
            Some(TipoSnap::PuntoMedio) => {
                painter.circle(p, 5.0, paleta.snap_punto_medio, borde);
            }
            Some(TipoSnap::CentroCara) => {
                painter.circle(p, 5.0, paleta.snap_cara, borde);
            }
            Some(TipoSnap::Cruce) => {
                let s = Stroke::new(2.0, paleta.snap_punto_final);
                painter.line_segment([p + vec2(-5.0, -5.0), p + vec2(5.0, 5.0)], s);
                painter.line_segment([p + vec2(-5.0, 5.0), p + vec2(5.0, -5.0)], s);
            }
            Some(TipoSnap::EnGuia) => {
                painter.circle(p, 4.0, paleta.guia, borde);
            }
            Some(TipoSnap::EnArista) => {
                let r = egui::Rect::from_center_size(p, vec2(8.0, 8.0));
                painter.rect(r, 0.0, paleta.snap_arista, borde, egui::StrokeKind::Middle);
            }
            Some(TipoSnap::EnCara) => {
                let d = 5.0;
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        p + vec2(0.0, -d),
                        p + vec2(d, 0.0),
                        p + vec2(0.0, d),
                        p + vec2(-d, 0.0),
                    ],
                    paleta.snap_cara,
                    borde,
                ));
            }
            Some(TipoSnap::EnEje(i)) => {
                painter.circle_filled(p, 3.5, color_eje(paleta, i));
            }
            Some(TipoSnap::Paralelo) => {
                painter.circle_filled(p, 3.5, paleta.snap_paralelo);
            }
            Some(TipoSnap::EnPiso) | None => {
                let s = Stroke::new(1.5, paleta.texto_tenue);
                painter.line_segment([p + vec2(-5.0, 0.0), p + vec2(5.0, 0.0)], s);
                painter.line_segment([p + vec2(0.0, -5.0), p + vec2(0.0, 5.0)], s);
            }
        }
        let mut texto = String::new();
        if self.encastre {
            texto.push_str(t::SNAP_ENCASTRE);
        } else if let Some(s) = self.snap {
            texto.push_str(rotulo(s));
        }
        if let Some(i) = self.bloqueo {
            texto = format!("{} {}", nombre_eje(i), t::SNAP_BLOQUEADO);
        }
        if !texto.is_empty() {
            dibujar_rotulo(painter, paleta, p + vec2(14.0, 14.0), &texto);
        }
    }
}

/// Rótulo con fondo claro junto al mouse.
pub fn dibujar_rotulo(painter: &Painter, paleta: &Paleta, pos: Pos2, texto: &str) {
    let galley = painter.layout_no_wrap(
        texto.to_owned(),
        FontId::proportional(12.0),
        paleta.rotulo_texto,
    );
    let rect = Align2::LEFT_TOP
        .anchor_size(pos, galley.size())
        .expand2(vec2(5.0, 2.0));
    painter.rect(
        rect,
        3.0,
        paleta.rotulo_fondo,
        Stroke::new(1.0, Color32::from_black_alpha(120)),
        egui::StrokeKind::Outside,
    );
    painter.galley(pos, galley, paleta.rotulo_texto);
}

/// La dirección de la arista de un snap, para inferir paralelas después.
pub fn referencia_de(snap: Option<&Snap>) -> Option<DVec3> {
    snap.and_then(|s| s.arista)
        .map(|(a, b)| b - a)
        .filter(|d| eje_de(*d).is_none())
}

fn d2(p: Pos2) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.y))
}

/// Lo último que hizo Mover o Rotar, para corregirlo escribiendo otra distancia o ángulo, o
/// para convertir una copia en un arreglo (x4, /4).
#[derive(Clone, Debug)]
pub struct Hecha {
    pub ids: Vec<IdPieza>,
    /// Un paso: de las piezas originales a la primera copia (o al lugar movido).
    pub paso: Movimiento,
    pub copia: bool,
    /// Copias hechas y si están repartidas en el paso (/N) o seguidas (xN).
    pub cantidad: u32,
    pub repartidas: bool,
    /// Revisión del historial justo después de hacerla: si cambió, ya no se puede corregir.
    pub revision: u64,
}

impl Hecha {
    pub fn nueva(ids: Vec<IdPieza>, paso: Movimiento, copia: bool) -> Self {
        Self {
            ids,
            paso,
            copia,
            cantidad: 1,
            repartidas: false,
            revision: 0,
        }
    }

    pub fn vigente(&self, doc: &Documento) -> bool {
        doc.revision() == self.revision
    }

    /// Los movimientos de cada copia.
    fn movimientos(&self) -> Vec<Movimiento> {
        let n = self.cantidad.max(1);
        (1..=n)
            .map(|k| {
                if self.repartidas {
                    self.paso.fraccion(f64::from(k) / f64::from(n))
                } else {
                    self.paso.repetido(k)
                }
            })
            .collect()
    }

    /// La hace en el modelo. Devuelve `false` si no se pudo.
    pub fn ejecutar(&mut self, doc: &mut Documento, accion_mover: &str) -> bool {
        let hecho = if self.copia {
            let accion = if self.cantidad > 1 {
                t::ACCION_ARREGLO
            } else {
                t::ACCION_COPIAR
            };
            match doc.copiar(&self.ids, &self.movimientos(), accion) {
                Some(nuevas) => {
                    doc.seleccionar(nuevas, false);
                    true
                }
                None => false,
            }
        } else if doc.avisar_si_bloqueadas(&self.ids) {
            false
        } else {
            doc.mover(&self.ids, &self.paso, accion_mover)
        };
        self.revision = doc.revision();
        hecho
    }

    /// Deshace lo último y lo vuelve a hacer cambiado.
    pub fn rehacer(
        &mut self,
        doc: &mut Documento,
        accion_mover: &str,
        cambio: impl FnOnce(&mut Hecha),
    ) -> bool {
        if !self.vigente(doc) {
            doc.avisar_error(t::ERROR_YA_NO_SE_PUEDE_CORREGIR.to_owned());
            return false;
        }
        doc.deshacer();
        cambio(self);
        self.ejecutar(doc, accion_mover)
    }

    /// x N o / N después de una copia.
    pub fn arreglo(&mut self, doc: &mut Documento, accion_mover: &str, n: u32, repartidas: bool) {
        if !self.copia {
            doc.avisar_error(t::MENSAJE_ARREGLO_SIN_COPIA.to_owned());
            return;
        }
        if self.rehacer(doc, accion_mover, |h| {
            h.cantidad = n;
            h.repartidas = repartidas;
        }) {
            doc.avisar(format!("{} {n}", t::MENSAJE_ARREGLO));
        }
    }
}
