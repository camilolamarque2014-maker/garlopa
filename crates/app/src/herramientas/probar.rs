//! Probar (A): abrir y cerrar cajones y puertas con el mouse (especificación 6.3).
//!
//! - Arrastrar un cajón lo saca o lo mete sobre su corredera; arrastrar una puerta la gira
//!   sobre sus bisagras, hasta la apertura de la bisagra.
//! - Clic en un cajón o una puerta: lo abre del todo, o lo cierra si estaba abierto.
//! - Si al abrirse choca con una pieza o un tirador, se frena ahí: lo que choca se pinta de
//!   rojo y el rótulo dice con qué y a cuántos grados o mm.
//!
//! Lo abierto es un estado de la interfaz (como la selección): no cambia el modelo.

use std::collections::BTreeSet;

use egui::{Painter, Pos2};
use geometria::picking::{self, MallasPiezas, Rayo};
use glam::DVec3;
use nucleo::IdPieza;
use simulacion::choques::Choque;
use simulacion::cinematica::{Movil, Tipo};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::{AjustesEscena, EntradaVisor, apuntar, mm};
use crate::tema::Paleta;

/// Un cajón o una puerta agarrado con el mouse.
struct Agarre {
    movil: Movil,
    /// La apertura al agarrarlo.
    inicio: f64,
    /// El punto agarrado (en el modelo, en su lugar de ese momento).
    punto: DVec3,
    /// El primer choque al abrirlo (con los demás como están), si no está ya pasado: no
    /// se abre más allá.
    choque: Option<Choque>,
}

#[derive(Default)]
pub struct Probar {
    agarre: Option<Agarre>,
    /// Las piezas del cajón o la puerta bajo el mouse, para resaltarlas.
    resaltadas: BTreeSet<IdPieza>,
    /// Cuánto está abierto lo agarrado, y dónde escribirlo.
    rotulo: Option<(Pos2, String)>,
    version: u64,
}

impl Probar {
    pub fn instruccion(&self) -> &'static str {
        if self.agarre.is_some() {
            t::INSTRUCCION_PROBAR_ARRASTRANDO
        } else {
            t::INSTRUCCION_PROBAR
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        (t::ESTADO_MEDIDAS, String::new())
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

    pub fn cancelar(&mut self) -> bool {
        let habia = self.agarre.take().is_some();
        if habia {
            self.rotulo = None;
            self.version += 1;
        }
        habia
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        // Lo que está bajo el mouse (mientras no se arrastra).
        if self.agarre.is_none() {
            let bajo = e.rayo.and_then(|r| movil_bajo_rayo(&r, doc, &e.mallas));
            let resaltadas: BTreeSet<IdPieza> = bajo
                .as_ref()
                .map(|(m, _)| m.piezas.iter().copied().collect())
                .unwrap_or_default();
            if resaltadas != self.resaltadas {
                self.resaltadas = resaltadas;
                self.version += 1;
            }
        }

        if e.clic {
            if let Some((m, _)) = e.rayo.and_then(|r| movil_bajo_rayo(&r, doc, &e.mallas)) {
                let f = if doc.apertura(m.union) > 0.0 {
                    0.0
                } else {
                    doc.choque_de(m.union).map_or(1.0, |c| c.fraccion)
                };
                doc.abrir(m.union, f);
            }
            return;
        }
        if e.inicio_arrastre.is_some() {
            let rayo = e.rayo_inicio_arrastre.or(e.rayo);
            self.agarre =
                rayo.and_then(|r| movil_bajo_rayo(&r, doc, &e.mallas))
                    .map(|(movil, punto)| {
                        let inicio = doc.apertura(movil.union);
                        let choque = doc
                            .choque_de(movil.union)
                            .filter(|c| c.fraccion > inicio + 1e-9);
                        Agarre {
                            inicio,
                            movil,
                            punto,
                            choque,
                        }
                    });
            self.version += 1;
        }
        if let Some(a) = &self.agarre {
            if e.arrastrando
                && let Some(r) = e.rayo
                && let Some(f) = apertura_arrastrada(a, &r)
            {
                let tope = a.choque.as_ref().map_or(1.0, |c| c.fraccion);
                doc.abrir(a.movil.union, f.min(tope));
            }
            let f = doc.apertura(a.movil.union);
            let mut texto = texto_apertura(&a.movil, f);
            if let Some(c) = a.choque.as_ref().filter(|c| f >= c.fraccion - 1e-9) {
                texto = doc.mensaje_choque(c);
            }
            self.rotulo = e.puntero.map(|p| (p, texto));
        }
        if e.fin_arrastre && self.agarre.take().is_some() {
            self.rotulo = None;
            self.version += 1;
        }
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta) {
        if let Some((pos, texto)) = &self.rotulo {
            apuntar::dibujar_rotulo(painter, paleta, *pos + egui::vec2(16.0, 16.0), texto);
        }
    }
}

/// El cajón o la puerta más cercano bajo el rayo, con el punto tocado. Las piezas abiertas
/// se prueban en su lugar abierto; si lo primero que toca el rayo no se mueve (el cuerpo),
/// no hay nada.
fn movil_bajo_rayo(rayo: &Rayo, doc: &Documento, mallas: &MallasPiezas) -> Option<(Movil, DVec3)> {
    let abiertas = doc.piezas_abiertas();
    let ids: BTreeSet<IdPieza> = abiertas.iter().map(|p| p.id).collect();
    let cerrada = picking::pieza_bajo_rayo(
        rayo,
        doc.piezas_elegibles().filter(|p| !ids.contains(&p.id)),
        mallas,
    );
    let abierta = abiertas
        .iter()
        .filter_map(|p| picking::intersecar_pieza(rayo, p).map(|i| (p.id, i)))
        .min_by(|a, b| a.1.distancia.total_cmp(&b.1.distancia));
    let (id, impacto) = match (cerrada, abierta) {
        (Some(c), Some(a)) => {
            if a.1.distancia < c.1.distancia {
                a
            } else {
                c
            }
        }
        (c, a) => c.or(a)?,
    };
    doc.movil_de(id).cloned().map(|m| (m, impacto.punto))
}

/// La apertura (0 a 1) a la que lleva el mouse lo agarrado.
fn apertura_arrastrada(a: &Agarre, rayo: &Rayo) -> Option<f64> {
    let recorrido = a.movil.recorrido();
    if recorrido <= 0.0 {
        return None;
    }
    match a.movil.tipo {
        Tipo::Cajon { .. } => {
            let s = rayo.parametro_mas_cercano_en_recta(a.punto, a.movil.afuera)?;
            Some(a.inicio + s / recorrido)
        }
        Tipo::Puerta {
            pivote, eje, signo, ..
        } => {
            let q = rayo.cortar_plano(a.punto, eje)?;
            let plano = |v: DVec3| v - eje * v.dot(eje);
            let (u, w) = (plano(a.punto - pivote), plano(q - pivote));
            if u.length() < 1e-6 || w.length() < 1e-6 {
                return None;
            }
            let giro = eje.dot(u.cross(w)).atan2(u.dot(w));
            Some(a.inicio + signo * giro / recorrido)
        }
    }
}

/// «120 mm» para un cajón, «45°» para una puerta.
fn texto_apertura(m: &Movil, f: f64) -> String {
    let f = f.clamp(0.0, 1.0);
    match m.tipo {
        Tipo::Cajon { recorrido } => format!("{} mm", mm(recorrido * f)),
        Tipo::Puerta { apertura, .. } => format!("{}°", mm(apertura.to_degrees() * f)),
    }
}
