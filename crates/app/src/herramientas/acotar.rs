//! Acotar (D): una cota lineal que queda en el modelo.
//!
//! 1. Clic en el primer punto (con snaps).
//! 2. Clic en el segundo punto.
//! 3. Mover el mouse para correr la línea de cota y clic, o escribir cuánto se corre y
//!    Enter.
//!
//! Las puntas que caen en una pieza quedan ancladas a ella: si la pieza se mueve, la cota
//! la sigue. La línea de cota se corre en el plano que más mira a la cámara de los que
//! contienen el segmento y un eje del modelo, como en SketchUp.

use std::collections::BTreeSet;

use egui::Painter;
use geometria::picking::Rayo;
use geometria::snaps::Snap;
use glam::DVec3;
use nucleo::Ancla;
use nucleo::cota::{geometria, perpendicular};
use nucleo::medida::Entrada;

use crate::anotaciones;
use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::apuntar::{self, DibujoSnap};
use crate::herramientas::{EntradaVisor, Proyector, mm, valores};
use crate::tema::Paleta;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Paso {
    Primero,
    Segundo {
        a: Ancla,
        pa: DVec3,
        hasta: DVec3,
    },
    Desplazar {
        a: Ancla,
        b: Ancla,
        pa: DVec3,
        pb: DVec3,
        desplazamiento: DVec3,
    },
}

pub struct Acotar {
    paso: Paso,
    bloqueo: Option<usize>,
    snap: Option<Snap>,
}

impl Default for Acotar {
    fn default() -> Self {
        Self {
            paso: Paso::Primero,
            bloqueo: None,
            snap: None,
        }
    }
}

impl Acotar {
    pub fn instruccion(&self) -> &'static str {
        match self.paso {
            Paso::Primero => t::INSTRUCCION_ACOTAR_PRIMERO,
            Paso::Segundo { .. } => t::INSTRUCCION_ACOTAR_SEGUNDO,
            Paso::Desplazar { .. } => t::INSTRUCCION_ACOTAR_DESPLAZAR,
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        match self.paso {
            Paso::Primero => (t::MEDIDAS_DISTANCIA, String::new()),
            Paso::Segundo { pa, hasta, .. } => (t::MEDIDAS_DISTANCIA, mm(pa.distance(hasta))),
            Paso::Desplazar { desplazamiento, .. } => {
                (t::MEDIDAS_DESPLAZAMIENTO, mm(desplazamiento.length()))
            }
        }
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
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
            Paso::Primero => None,
            Paso::Segundo { pa, .. } => Some(pa),
            Paso::Desplazar { pb, .. } => Some(pb),
        };
        let snap = apuntar::buscar(e, rayo, puntero, doc, &BTreeSet::new(), desde, None);
        match &mut self.paso {
            Paso::Primero => {}
            Paso::Segundo { pa, hasta, .. } => {
                *hasta = match (self.bloqueo, &snap) {
                    (Some(i), _) => apuntar::sobre_eje(rayo, *pa, DVec3::AXES[i], snap.as_ref()),
                    (None, Some(s)) => s.punto,
                    (None, None) => *hasta,
                };
            }
            Paso::Desplazar {
                pa,
                pb,
                desplazamiento,
                ..
            } => {
                // Un punto exacto (una esquina) alinea la línea de cota con él; si no, el
                // mouse sobre el plano que más mira a la cámara.
                let punto = snap
                    .filter(|s| s.tipo.es_punto())
                    .map(|s| s.punto)
                    .or_else(|| punto_en_plano(rayo, *pa, *pb));
                if let (Some(p), Some(u)) = (punto, (*pb - *pa).try_normalize()) {
                    *desplazamiento = perpendicular(p - *pa, u);
                }
            }
        }
        self.snap = snap;
    }

    fn avanzar(&mut self, doc: &mut Documento) {
        match self.paso {
            Paso::Primero => {
                if let Some(s) = self.snap {
                    self.paso = Paso::Segundo {
                        a: doc.ancla_de(&s),
                        pa: s.punto,
                        hasta: s.punto,
                    };
                }
            }
            Paso::Segundo { a, pa, hasta } => {
                if pa.distance(hasta) < 1e-6 {
                    return;
                }
                // Con bloqueo de eje el punto puede no ser el del snap: se ancla a la
                // pieza del snap solo si coincide.
                let pieza = self
                    .snap
                    .filter(|s| s.punto.distance(hasta) < 1e-9)
                    .and_then(|s| s.pieza);
                self.paso = Paso::Desplazar {
                    a,
                    b: doc.ancla(hasta, pieza),
                    pa,
                    pb: hasta,
                    desplazamiento: DVec3::ZERO,
                };
            }
            Paso::Desplazar {
                a,
                b,
                desplazamiento,
                ..
            } => self.terminar(doc, a, b, desplazamiento),
        }
    }

    fn terminar(&mut self, doc: &mut Documento, a: Ancla, b: Ancla, desplazamiento: DVec3) {
        if doc.crear_cota(a, b, desplazamiento) {
            doc.avisar(t::MENSAJE_COTA_CREADA.to_owned());
        }
        self.paso = Paso::Primero;
    }

    pub fn aplicar_medida(&mut self, entrada: &Entrada, doc: &mut Documento) {
        let Some(v) = valores(entrada, doc) else {
            return;
        };
        let [d] = *v else {
            doc.avisar_error(t::ERROR_UNA_DISTANCIA.to_owned());
            return;
        };
        match self.paso {
            Paso::Desplazar {
                a,
                b,
                desplazamiento,
                ..
            } => match desplazamiento.try_normalize() {
                Some(u) => self.terminar(doc, a, b, u * d),
                None => doc.avisar_error(t::MENSAJE_SIN_DIRECCION.to_owned()),
            },
            _ => doc.avisar(self.instruccion().to_owned()),
        }
    }

    pub fn cancelar(&mut self) -> bool {
        let habia = self.paso != Paso::Primero;
        self.paso = Paso::Primero;
        habia
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        match self.paso {
            Paso::Primero => DibujoSnap {
                snap: self.snap.as_ref(),
                punto: None,
                desde: None,
                bloqueo: self.bloqueo,
                encastre: false,
            }
            .dibujar(painter, paleta, proyector),
            Paso::Segundo { pa, hasta, .. } => DibujoSnap {
                snap: self.snap.as_ref(),
                punto: Some(hasta),
                desde: Some(pa),
                bloqueo: self.bloqueo,
                encastre: false,
            }
            .dibujar(painter, paleta, proyector),
            Paso::Desplazar {
                pa,
                pb,
                desplazamiento,
                ..
            } => {
                let g = geometria(pa, pb, desplazamiento);
                anotaciones::dibujar_cota(painter, paleta, proyector, &g, true);
            }
        }
    }
}

/// El punto del mouse sobre el plano en que se corre la cota: de los planos que contienen
/// el segmento `pa`–`pb` y un eje del modelo, el que más mira a la cámara.
fn punto_en_plano(rayo: &Rayo, pa: DVec3, pb: DVec3) -> Option<DVec3> {
    let u = (pb - pa).try_normalize()?;
    let normal = DVec3::AXES
        .iter()
        .filter_map(|e| u.cross(*e).try_normalize())
        .max_by(|m, n| {
            m.dot(rayo.direccion)
                .abs()
                .total_cmp(&n.dot(rayo.direccion).abs())
        })?;
    rayo.cortar_plano(pa, normal)
}

#[cfg(test)]
mod tests {
    use nucleo::{Catalogo, Pieza};

    use super::*;

    #[test]
    fn la_cota_se_corre_en_el_plano_que_mira_a_la_camara() {
        // Segmento a lo largo de X en el piso; la cámara mira desde arriba: el plano es el
        // piso, y el mouse en (300, -80) corre la cota 80 hacia -Y.
        let rayo = Rayo::nuevo(DVec3::new(300.0, -80.0, 1000.0), DVec3::NEG_Z);
        let p = punto_en_plano(&rayo, DVec3::ZERO, DVec3::new(600.0, 0.0, 0.0))
            .unwrap_or_else(|| panic!("corta el plano"));
        assert!((p - DVec3::new(300.0, -80.0, 0.0)).length() < 1e-9);
        // Mirando de frente (hacia +Y), el plano es el vertical XZ.
        let rayo = Rayo::nuevo(DVec3::new(300.0, -1000.0, 120.0), DVec3::Y);
        let p = punto_en_plano(&rayo, DVec3::ZERO, DVec3::new(600.0, 0.0, 0.0))
            .unwrap_or_else(|| panic!("corta el plano"));
        assert!((p - DVec3::new(300.0, 0.0, 120.0)).length() < 1e-9);
    }

    #[test]
    fn acotar_una_pieza_escribiendo_el_desplazamiento() {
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
        // Las dos esquinas de adelante de la tabla, ancladas a ella.
        let a = doc.ancla(DVec3::ZERO, Some(id));
        let b = doc.ancla(DVec3::new(600.0, 0.0, 0.0), Some(id));
        let mut h = Acotar {
            paso: Paso::Desplazar {
                a,
                b,
                pa: DVec3::ZERO,
                pb: DVec3::new(600.0, 0.0, 0.0),
                desplazamiento: DVec3::new(0.0, -10.0, 0.0),
            },
            ..Acotar::default()
        };
        h.aplicar_medida(&Entrada::Valores(vec![50.0]), &mut doc);
        let cota = *doc
            .proyecto
            .cotas
            .values()
            .next()
            .unwrap_or_else(|| panic!("hay cota"));
        assert_eq!(cota.desplazamiento, DVec3::new(0.0, -50.0, 0.0));
        let g = cota
            .geometria(&doc.proyecto)
            .unwrap_or_else(|| panic!("se puede dibujar"));
        assert_eq!(g.medida, 600.0);

        // Borrar la pieza se lleva la cota, y deshacer devuelve las dos.
        doc.seleccionar([id], false);
        doc.borrar_seleccion();
        assert!(doc.proyecto.piezas.is_empty() && doc.proyecto.cotas.is_empty());
        doc.deshacer();
        assert_eq!(doc.proyecto.cotas.len(), 1);
    }
}
