//! Cinta métrica (T), como en SketchUp:
//!
//! - Clic en un punto y clic en otro: muestra la distancia (en la caja de medidas y en la
//!   barra de estado).
//! - Si el primer clic cae en una arista (o en una guía), deja una guía paralela a esa
//!   arista, por donde se haga el segundo clic. También se puede escribir la distancia y
//!   Enter: la guía queda a esa distancia, del lado del mouse.
//! - Ctrl alterna entre dejar guía y medir solo.
//! - Después de dejar una guía, escribir otra distancia la corrige.
//! - Las flechas bloquean a un eje (→ rojo, ← verde, ↑ azul, ↓ libera).

use std::collections::BTreeSet;

use egui::{Painter, Stroke};
use geometria::picking::Rayo;
use geometria::snaps::{Snap, TipoSnap};
use glam::DVec3;
use nucleo::cota::perpendicular;
use nucleo::medida::Entrada;

use crate::anotaciones;
use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::apuntar::{self, DibujoSnap};
use crate::herramientas::{EntradaVisor, Proyector, mm, valores};
use crate::tema::Paleta;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Paso {
    Inicio,
    Midiendo {
        desde: DVec3,
        /// Dirección de la arista (o guía) donde empezó: la guía nueva le es paralela.
        arista: Option<DVec3>,
        hasta: DVec3,
    },
}

/// La última guía que dejó la Cinta, para corregir su distancia escribiendo otra.
#[derive(Clone, Copy, Debug)]
struct GuiaHecha {
    desde: DVec3,
    /// Hacia dónde se corrió (de largo 1, perpendicular a la arista).
    lado: DVec3,
    direccion: DVec3,
    revision: u64,
}

pub struct Cinta {
    paso: Paso,
    /// Dejar guía (si se empezó en una arista) o medir solo. Ctrl lo alterna.
    guia: bool,
    ctrl_antes: bool,
    bloqueo: Option<usize>,
    snap: Option<Snap>,
    /// Lo último que se midió, para mostrarlo en la caja de medidas.
    ultima_medida: Option<f64>,
    ultima_guia: Option<GuiaHecha>,
}

impl Default for Cinta {
    fn default() -> Self {
        Self {
            paso: Paso::Inicio,
            guia: true,
            ctrl_antes: false,
            bloqueo: None,
            snap: None,
            ultima_medida: None,
            ultima_guia: None,
        }
    }
}

impl Cinta {
    /// Si en este momento la Cinta va a dejar una guía, paralela a qué dirección.
    fn direccion_guia(&self) -> Option<DVec3> {
        match self.paso {
            Paso::Midiendo {
                arista: Some(d), ..
            } if self.guia => Some(d),
            _ => None,
        }
    }

    /// El punto por donde pasaría la guía y su distancia a la arista.
    fn guia_previa(&self) -> Option<(DVec3, DVec3, f64)> {
        let Paso::Midiendo { desde, hasta, .. } = self.paso else {
            return None;
        };
        let d = self.direccion_guia()?;
        let v = perpendicular(hasta - desde, d);
        Some((desde + v, d, v.length()))
    }

    pub fn instruccion(&self) -> &'static str {
        match (self.paso, self.direccion_guia()) {
            (Paso::Inicio, _) if self.guia => t::INSTRUCCION_CINTA_INICIO,
            (Paso::Inicio, _) => t::INSTRUCCION_CINTA_INICIO_MEDIR,
            (Paso::Midiendo { .. }, Some(_)) => t::INSTRUCCION_CINTA_GUIA,
            (Paso::Midiendo { .. }, None) => t::INSTRUCCION_CINTA_MEDIR,
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        let valor = match self.paso {
            Paso::Midiendo { desde, hasta, .. } => Some(
                self.guia_previa()
                    .map_or_else(|| desde.distance(hasta), |(_, _, d)| d),
            ),
            Paso::Inicio => self.ultima_medida,
        };
        (t::MEDIDAS_DISTANCIA, valor.map(mm).unwrap_or_default())
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        if e.ctrl && !self.ctrl_antes {
            self.guia = !self.guia;
            doc.avisar(
                if self.guia {
                    t::MENSAJE_CINTA_GUIA
                } else {
                    t::MENSAJE_CINTA_MEDIR
                }
                .to_owned(),
            );
        }
        self.ctrl_antes = e.ctrl;
        apuntar::cambiar_bloqueo(&mut self.bloqueo, e.tecla_eje, doc);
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
        puntero: Option<egui::Pos2>,
        doc: &Documento,
    ) {
        let desde = match self.paso {
            Paso::Inicio => None,
            Paso::Midiendo { desde, .. } => Some(desde),
        };
        let snap = apuntar::buscar(e, rayo, puntero, doc, &BTreeSet::new(), desde, None);
        if let Paso::Midiendo { desde, arista, .. } = self.paso {
            let hasta = match (self.bloqueo, &snap) {
                (Some(i), _) => apuntar::sobre_eje(rayo, desde, DVec3::AXES[i], snap.as_ref()),
                (None, Some(s)) => s.punto,
                (None, None) => desde,
            };
            self.paso = Paso::Midiendo {
                desde,
                arista,
                hasta,
            };
        }
        self.snap = snap;
    }

    fn avanzar(&mut self, doc: &mut Documento) {
        match self.paso {
            Paso::Inicio => {
                if let Some(s) = self.snap {
                    self.empezar(&s);
                }
            }
            Paso::Midiendo { desde, hasta, .. } => {
                if desde.distance(hasta) < 1e-9 {
                    return;
                }
                match self.guia_previa() {
                    Some((punto, direccion, distancia)) => {
                        if distancia < 1e-6 {
                            doc.avisar(t::MENSAJE_GUIA_SOBRE_ARISTA.to_owned());
                            return;
                        }
                        let lado = (punto - desde) / distancia;
                        self.dejar_guia(doc, desde, lado, direccion, distancia);
                    }
                    None => {
                        let d = desde.distance(hasta);
                        self.ultima_medida = Some(d);
                        doc.avisar(format!("{} {} mm.", t::MENSAJE_DISTANCIA, mm(d)));
                    }
                }
                self.paso = Paso::Inicio;
            }
        }
    }

    /// Primer clic: desde dónde se mide y, si cayó en una arista o en una guía, su
    /// dirección.
    fn empezar(&mut self, s: &Snap) {
        let arista = match s.tipo {
            TipoSnap::EnArista | TipoSnap::PuntoMedio | TipoSnap::EnGuia => {
                s.arista.and_then(|(a, b)| (b - a).try_normalize())
            }
            _ => None,
        };
        self.paso = Paso::Midiendo {
            desde: s.punto,
            arista,
            hasta: s.punto,
        };
    }

    fn dejar_guia(
        &mut self,
        doc: &mut Documento,
        desde: DVec3,
        lado: DVec3,
        direccion: DVec3,
        distancia: f64,
    ) {
        if doc.crear_guia(desde + lado * distancia, direccion) {
            self.ultima_medida = Some(distancia);
            self.ultima_guia = Some(GuiaHecha {
                desde,
                lado,
                direccion,
                revision: doc.revision(),
            });
            doc.avisar(format!(
                "{} {} mm. {}",
                t::MENSAJE_GUIA_A,
                mm(distancia),
                t::MENSAJE_CORREGIR_DISTANCIA
            ));
        }
    }

    pub fn aplicar_medida(&mut self, entrada: &Entrada, doc: &mut Documento) {
        let Some(v) = valores(entrada, doc) else {
            return;
        };
        let [d] = *v else {
            doc.avisar_error(t::ERROR_UNA_DISTANCIA.to_owned());
            return;
        };
        if d <= 0.0 {
            doc.avisar_error(t::ERROR_DISTANCIA_POSITIVA.to_owned());
            return;
        }
        match self.paso {
            Paso::Midiendo { desde, .. } => {
                let Some((punto, direccion, distancia)) = self.guia_previa() else {
                    doc.avisar_error(t::ERROR_CINTA_SOLO_MIDE.to_owned());
                    return;
                };
                if distancia < 1e-6 {
                    doc.avisar_error(t::MENSAJE_SIN_DIRECCION.to_owned());
                    return;
                }
                let lado = (punto - desde) / distancia;
                self.dejar_guia(doc, desde, lado, direccion, d);
                self.paso = Paso::Inicio;
            }
            Paso::Inicio => {
                // Corregir la última guía: se deshace y se vuelve a dejar a la distancia
                // nueva.
                match self.ultima_guia {
                    Some(g) if doc.revision() == g.revision => {
                        doc.deshacer();
                        self.dejar_guia(doc, g.desde, g.lado, g.direccion, d);
                    }
                    Some(_) => doc.avisar_error(t::ERROR_YA_NO_SE_PUEDE_CORREGIR.to_owned()),
                    None => doc.avisar(self.instruccion().to_owned()),
                }
            }
        }
    }

    pub fn cancelar(&mut self) -> bool {
        let habia = matches!(self.paso, Paso::Midiendo { .. });
        self.paso = Paso::Inicio;
        habia
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        let (desde, punto) = match self.paso {
            Paso::Inicio => (None, None),
            Paso::Midiendo { desde, hasta, .. } => (Some(desde), Some(hasta)),
        };
        if let Some((pie, direccion, _)) = self.guia_previa() {
            // La guía que va a quedar, y la distancia perpendicular desde la arista.
            anotaciones::dibujar_guia(painter, proyector, pie, direccion, paleta.acento);
            if let (Some(desde), Some(a), Some(b)) = (
                desde,
                desde.and_then(|d| proyector.a_pantalla(d)),
                proyector.a_pantalla(pie),
            ) && desde.distance(pie) > 1e-9
            {
                painter.line_segment([a, b], Stroke::new(1.5, paleta.acento));
            }
            DibujoSnap {
                snap: self.snap.as_ref(),
                punto,
                desde: None,
                bloqueo: self.bloqueo,
                encastre: false,
            }
            .dibujar(painter, paleta, proyector);
            return;
        }
        DibujoSnap {
            snap: self.snap.as_ref(),
            punto,
            desde,
            bloqueo: self.bloqueo,
            encastre: false,
        }
        .dibujar(painter, paleta, proyector);
    }
}

#[cfg(test)]
mod tests {
    use nucleo::Catalogo;

    use super::*;

    fn documento() -> Documento {
        Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")))
    }

    /// Un snap sobre la arista de abajo de un lateral, a lo largo de X, en el piso.
    fn en_arista(x: f64) -> Snap {
        Snap {
            punto: DVec3::new(x, 0.0, 0.0),
            tipo: TipoSnap::EnArista,
            pieza: None,
            cara: None,
            normal: None,
            arista: Some((DVec3::ZERO, DVec3::new(564.0, 0.0, 0.0))),
        }
    }

    fn midiendo_hacia(c: &mut Cinta, hasta: DVec3) {
        if let Paso::Midiendo { desde, arista, .. } = c.paso {
            c.paso = Paso::Midiendo {
                desde,
                arista,
                hasta,
            };
        }
    }

    #[test]
    fn guia_a_340_mm_del_piso_y_corregirla() {
        let mut doc = documento();
        let mut c = Cinta::default();
        // Empieza en la arista de abajo y el mouse sube (y se corre a lo largo de la
        // arista, que no cuenta): la guía queda horizontal, a la altura escrita.
        c.empezar(&en_arista(100.0));
        midiendo_hacia(&mut c, DVec3::new(300.0, 0.0, 120.0));
        assert_eq!(c.medidas().1, "120");
        c.aplicar_medida(&Entrada::Valores(vec![340.0]), &mut doc);
        let g = *doc
            .proyecto
            .guias
            .values()
            .next()
            .unwrap_or_else(|| panic!("hay guía"));
        assert_eq!(g.direccion, DVec3::X);
        assert!((g.distancia(DVec3::new(0.0, 0.0, 0.0)) - 340.0).abs() < 1e-9);
        assert!((g.punto.z - 340.0).abs() < 1e-9);
        // Corregir: ahora a 360, y un solo deshacer la saca.
        c.aplicar_medida(&Entrada::Valores(vec![360.0]), &mut doc);
        assert_eq!(doc.proyecto.guias.len(), 1);
        let g = doc.proyecto.guias.values().next().map(|g| g.punto.z);
        assert!((g.unwrap_or_default() - 360.0).abs() < 1e-9);
        doc.deshacer();
        assert!(doc.proyecto.guias.is_empty());
    }

    #[test]
    fn medir_entre_dos_puntos_no_deja_guia() {
        let mut doc = documento();
        let mut c = Cinta::default();
        let mut s = en_arista(0.0);
        s.tipo = TipoSnap::PuntoFinal;
        c.empezar(&s);
        midiendo_hacia(&mut c, DVec3::new(300.0, 400.0, 0.0));
        assert_eq!(c.medidas().1, "500");
        c.avanzar(&mut doc);
        assert!(doc.proyecto.guias.is_empty());
        assert_eq!(c.medidas().1, "500");
    }

    #[test]
    fn con_ctrl_desde_una_arista_solo_mide() {
        let mut doc = documento();
        let mut c = Cinta {
            guia: false,
            ..Cinta::default()
        };
        c.empezar(&en_arista(100.0));
        midiendo_hacia(&mut c, DVec3::new(100.0, 0.0, 250.0));
        c.avanzar(&mut doc);
        assert!(doc.proyecto.guias.is_empty());
        assert_eq!(c.ultima_medida, Some(250.0));
    }
}
