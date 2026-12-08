//! Mover / copiar (M), como en SketchUp:
//!
//! 1. Clic en el punto base (se mueve la selección o, si no hay, lo que está bajo el mouse).
//! 2. Clic en el destino, o escribir la distancia y Enter. También se puede arrastrar.
//!
//! - Ctrl alterna entre mover y copiar.
//! - Las flechas bloquean a un eje (→ rojo, ← verde, ↑ azul, ↓ libera).
//! - Después de terminar, escribir otra distancia corrige lo último; después de una copia,
//!   `x4` hace 4 copias seguidas y `/4` reparte 4 en el mismo espacio.
//! - Cerca de otra pieza, lo que se mueve se apoya cara contra cara (encastre magnético).

use std::collections::BTreeSet;

use egui::Painter;
use geometria::picking::Rayo;
use geometria::snaps::{Snap, TipoSnap};
use glam::DVec3;
use nucleo::medida::Entrada;
use nucleo::{IdPieza, Movimiento};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::apuntar::{self, DibujoSnap, Hecha};
use crate::herramientas::encastre::{self, Caja};
use crate::herramientas::{AjustesEscena, EntradaVisor, Proyector, mm};
use crate::tema::Paleta;

/// Distancia en la pantalla (puntos) a la que actúa el encastre magnético.
const TOLERANCIA_ENCASTRE: f64 = 12.0;

#[derive(Clone, Debug, PartialEq)]
enum Paso {
    Base,
    Destino {
        ids: Vec<IdPieza>,
        base: DVec3,
        destino: DVec3,
    },
}

#[derive(Default)]
pub struct Mover {
    paso: Option<Paso>,
    version: u64,
    copia: bool,
    ctrl_antes: bool,
    bloqueo: Option<usize>,
    referencia: Option<DVec3>,
    /// Lo que se movería si se hace clic ahora (sin selección).
    bajo_mouse: BTreeSet<IdPieza>,
    snap: Option<Snap>,
    encastre: bool,
    ultima: Option<Hecha>,
    /// Cuántos movimientos o copias terminó (la línea de comandos termina MOVE con uno).
    hechas: u32,
}

impl Mover {
    fn paso(&self) -> &Paso {
        self.paso.as_ref().unwrap_or(&Paso::Base)
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// Mover con copiar ya prendido (COPY en la línea de comandos).
    pub fn copiando() -> Self {
        Mover {
            copia: true,
            ..Mover::default()
        }
    }

    pub fn hechas(&self) -> u32 {
        self.hechas
    }

    /// `@x,y,z` en la línea de comandos: mueve (o copia) lo elegido ese desplazamiento,
    /// esté o no marcado el punto base.
    pub fn desplazar(&mut self, delta: DVec3, doc: &mut Documento) {
        let ids = match self.paso().clone() {
            Paso::Destino { ids, .. } => ids,
            Paso::Base => apuntar::objetivo(doc, &BTreeSet::new()),
        };
        if ids.is_empty() {
            doc.avisar_error(t::LINEA_NADA_ELEGIDO.to_owned());
            return;
        }
        self.terminar(doc, ids, delta);
    }

    fn tocar(&mut self) {
        self.version += 1;
    }

    pub fn instruccion(&self) -> &'static str {
        match (self.paso(), self.copia) {
            (Paso::Base, _) => t::INSTRUCCION_MOVER_BASE,
            (Paso::Destino { .. }, false) => t::INSTRUCCION_MOVER_DESTINO,
            (Paso::Destino { .. }, true) => t::INSTRUCCION_MOVER_COPIA,
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        match self.paso() {
            Paso::Destino { base, destino, .. } => {
                (t::MEDIDAS_DISTANCIA, mm(destino.distance(*base)))
            }
            Paso::Base => match &self.ultima {
                Some(h) if h.copia => (t::MEDIDAS_COPIAS, String::new()),
                Some(h) => (t::MEDIDAS_DISTANCIA, mm(h.paso.traslacion.length())),
                None => (t::MEDIDAS_DISTANCIA, String::new()),
            },
        }
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        // Ctrl alterna copiar (al apretarlo, no mientras se mantiene).
        if e.ctrl && !self.ctrl_antes {
            self.copia = !self.copia;
            self.tocar();
        }
        self.ctrl_antes = e.ctrl;
        if apuntar::cambiar_bloqueo(&mut self.bloqueo, e.tecla_eje, doc) {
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
        puntero: Option<egui::Pos2>,
        doc: &Documento,
    ) {
        match self.paso().clone() {
            Paso::Base => {
                let bajo = apuntar::bajo_mouse(Some(rayo), doc, &e.mallas);
                if bajo != self.bajo_mouse {
                    self.bajo_mouse = bajo;
                    self.tocar();
                }
                self.snap = apuntar::buscar(e, rayo, puntero, doc, &BTreeSet::new(), None, None);
            }
            Paso::Destino { ids, base, destino } => {
                let excluir: BTreeSet<IdPieza> = ids.iter().copied().collect();
                let snap =
                    apuntar::buscar(e, rayo, puntero, doc, &excluir, Some(base), self.referencia);
                if let Some(r) = apuntar::referencia_de(snap.as_ref()) {
                    self.referencia = Some(r);
                }
                let mut nuevo = match (self.bloqueo, &snap) {
                    (Some(i), _) => apuntar::sobre_eje(rayo, base, DVec3::AXES[i], snap.as_ref()),
                    (None, Some(s)) => s.punto,
                    (None, None) => destino,
                };
                // Encastre: solo si el destino no es un punto exacto.
                self.encastre = false;
                if !snap.as_ref().is_some_and(|s| s.tipo.es_punto()) {
                    let permitidos = match (self.bloqueo, snap.map(|s| s.tipo)) {
                        (Some(i), _) | (None, Some(TipoSnap::EnEje(i))) => {
                            std::array::from_fn(|j| j == i)
                        }
                        (None, Some(TipoSnap::Paralelo)) => [false; 3],
                        _ => [true; 3],
                    };
                    let tolerancia = TOLERANCIA_ENCASTRE * e.proyector.mm_por_punto(nuevo);
                    if let Some(d) = encastrar(doc, &ids, nuevo - base, tolerancia, permitidos) {
                        self.encastre = (d - (nuevo - base)).length() > 1e-9;
                        nuevo = base + d;
                    }
                }
                self.snap = snap;
                if nuevo != destino {
                    self.paso = Some(Paso::Destino {
                        ids,
                        base,
                        destino: nuevo,
                    });
                    self.tocar();
                }
            }
        }
    }

    fn avanzar(&mut self, doc: &mut Documento) {
        match self.paso().clone() {
            Paso::Base => {
                let ids = apuntar::objetivo(doc, &self.bajo_mouse);
                let Some(snap) = self.snap else {
                    return;
                };
                if ids.is_empty() {
                    doc.avisar(t::MENSAJE_NADA_PARA_MOVER.to_owned());
                    return;
                }
                // Lo bloqueado no se mueve (copiarlo, sí).
                if !self.copia && doc.avisar_si_bloqueadas(&ids) {
                    return;
                }
                if doc.seleccion().is_empty() {
                    doc.seleccionar(ids.iter().copied(), false);
                }
                self.bajo_mouse.clear();
                self.referencia = None;
                self.paso = Some(Paso::Destino {
                    ids,
                    base: snap.punto,
                    destino: snap.punto,
                });
                self.tocar();
            }
            Paso::Destino { ids, base, destino } => {
                // Un clic en el mismo punto base (por ejemplo, el final de un arrastre que
                // no se movió) no hace nada.
                if destino.distance(base) < 1e-9 {
                    return;
                }
                self.terminar(doc, ids, destino - base);
            }
        }
    }

    fn terminar(&mut self, doc: &mut Documento, ids: Vec<IdPieza>, delta: DVec3) {
        let mut hecha = Hecha::nueva(ids, Movimiento::traslacion(delta), self.copia);
        if hecha.ejecutar(doc, t::ACCION_MOVER) {
            if hecha.copia {
                doc.avisar(t::MENSAJE_COPIADO.to_owned());
            } else {
                doc.avisar(format!(
                    "{} {} mm. {}",
                    t::MENSAJE_MOVIDO,
                    mm(delta.length()),
                    t::MENSAJE_CORREGIR_DISTANCIA
                ));
            }
            self.ultima = Some(hecha);
            self.hechas += 1;
        }
        self.paso = Some(Paso::Base);
        self.encastre = false;
        self.tocar();
    }

    pub fn aplicar_medida(&mut self, entrada: &Entrada, doc: &mut Documento) {
        match (self.paso().clone(), entrada) {
            (Paso::Destino { ids, base, destino }, Entrada::Valores(v)) => {
                let Some(delta) = delta_escrito(v, destino - base, doc) else {
                    return;
                };
                self.terminar(doc, ids, delta);
            }
            (Paso::Base, Entrada::Valores(v)) => {
                let Some(ultima) = &mut self.ultima else {
                    doc.avisar(t::INSTRUCCION_MOVER_BASE.to_owned());
                    return;
                };
                let Some(delta) = delta_escrito(v, ultima.paso.traslacion, doc) else {
                    return;
                };
                ultima.rehacer(doc, t::ACCION_MOVER, |h| {
                    h.paso = Movimiento::traslacion(delta);
                });
                self.tocar();
            }
            (Paso::Base, Entrada::Multiplicar(n) | Entrada::Dividir(n)) => {
                let repartidas = matches!(entrada, Entrada::Dividir(_));
                match &mut self.ultima {
                    Some(ultima) => ultima.arreglo(doc, t::ACCION_MOVER, *n, repartidas),
                    None => doc.avisar_error(t::MENSAJE_ARREGLO_SIN_COPIA.to_owned()),
                }
                self.tocar();
            }
            (Paso::Destino { .. }, _) => doc.avisar_error(t::MENSAJE_ARREGLO_SIN_COPIA.to_owned()),
        }
    }

    pub fn cancelar(&mut self) -> bool {
        let habia = matches!(self.paso(), Paso::Destino { .. });
        self.paso = Some(Paso::Base);
        self.encastre = false;
        self.tocar();
        habia
    }

    pub fn ajustes_escena(&self, doc: &Documento) -> AjustesEscena {
        match self.paso() {
            Paso::Base => AjustesEscena {
                resaltadas: self.bajo_mouse.clone(),
                ..AjustesEscena::default()
            },
            Paso::Destino { ids, base, destino } => {
                let mov = Movimiento::traslacion(*destino - *base);
                previa_movida(doc, ids, &mov, self.copia)
            }
        }
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        let (desde, punto) = match self.paso() {
            Paso::Base => (None, None),
            Paso::Destino { base, destino, .. } => (Some(*base), Some(*destino)),
        };
        DibujoSnap {
            snap: self.snap.as_ref(),
            punto,
            desde,
            bloqueo: self.bloqueo,
            encastre: self.encastre,
        }
        .dibujar(painter, paleta, proyector);
    }
}

/// Lo que se ve mientras se mueve o se rota: las piezas en su nuevo lugar (o las copias).
pub fn previa_movida(
    doc: &Documento,
    ids: &[IdPieza],
    mov: &Movimiento,
    copia: bool,
) -> AjustesEscena {
    let extra = ids
        .iter()
        .filter_map(|id| doc.proyecto.pieza(*id))
        .map(|p| mov.aplicar(p))
        .collect();
    AjustesEscena {
        reemplazadas: if copia {
            BTreeSet::new()
        } else {
            ids.iter().copied().collect()
        },
        extra,
        ..AjustesEscena::default()
    }
}

/// El encastre de las piezas `ids` movidas `delta`, contra las demás piezas visibles.
fn encastrar(
    doc: &Documento,
    ids: &[IdPieza],
    delta: DVec3,
    tolerancia: f64,
    permitidos: [bool; 3],
) -> Option<DVec3> {
    let movil: Caja = doc.proyecto.caja_de_piezas(ids)?;
    let fijas: Vec<Caja> = doc
        .proyecto
        .piezas_visibles()
        .filter(|p| !ids.contains(&p.id))
        .map(nucleo::Pieza::caja_envolvente)
        .collect();
    encastre::encastrar(movil, delta, &fijas, tolerancia, permitidos)
}

/// La traslación que corresponde a lo escrito: una distancia en la dirección del mouse
/// (`direccion`), o `x;y;z` relativos.
fn delta_escrito(v: &[f64], direccion: DVec3, doc: &mut Documento) -> Option<DVec3> {
    match *v {
        [d] => match direccion.try_normalize() {
            Some(u) => Some(u * d),
            None => {
                doc.avisar_error(t::MENSAJE_SIN_DIRECCION.to_owned());
                None
            }
        },
        [x, y, z] => Some(DVec3::new(x, y, z)),
        _ => {
            doc.avisar_error(t::ERROR_DISTANCIA.to_owned());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect};
    use glam::Mat4;
    use nucleo::{Catalogo, Pieza};

    use super::*;

    fn documento() -> (Documento, IdPieza) {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        let id = doc.proyecto.reservar_id();
        let p = Pieza::desde_caja(
            id,
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [50.0, 50.0, 700.0],
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.crear_piezas(vec![p], "Pata"));
        (doc, id)
    }

    /// Rayo vertical desde arriba hacia (x, y); sin puntero, así no hay snaps de puntos.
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

    fn posicion(doc: &Documento, id: IdPieza) -> DVec3 {
        doc.proyecto
            .pieza(id)
            .map_or(DVec3::NAN, |p| p.transformacion.posicion)
    }

    #[test]
    fn desplazar_como_en_autocad() {
        let (mut doc, id) = documento();
        let mut m = Mover::default();
        // Sin nada elegido, avisa y no mueve.
        m.desplazar(DVec3::new(100.0, 0.0, 0.0), &mut doc);
        assert_eq!(posicion(&doc, id), DVec3::ZERO);
        assert_eq!(m.hechas(), 0);
        // Con la pata elegida, `@100,0,50` la mueve sin marcar el punto base.
        doc.seleccionar([id], false);
        m.desplazar(DVec3::new(100.0, 0.0, 50.0), &mut doc);
        assert_eq!(posicion(&doc, id), DVec3::new(100.0, 0.0, 50.0));
        assert_eq!(m.hechas(), 1);
        // COPY: deja la pata donde está y suma una copia.
        let mut c = Mover::copiando();
        c.desplazar(DVec3::new(0.0, 200.0, 0.0), &mut doc);
        assert_eq!(posicion(&doc, id), DVec3::new(100.0, 0.0, 50.0));
        assert_eq!(doc.proyecto.piezas.len(), 2);
        assert_eq!(c.hechas(), 1);
    }

    #[test]
    fn mover_con_dos_clics_y_corregir_la_distancia() {
        let (mut doc, id) = documento();
        let mut m = Mover::default();
        // Base sobre la cara de arriba de la pata (z = 700), destino en el piso a 1000 mm.
        m.manejar(&entrada(25.0, 25.0, true), &mut doc);
        m.manejar(&entrada(1025.0, 25.0, false), &mut doc);
        assert!(!m.ajustes_escena(&doc).extra.is_empty(), "hay vista previa");
        // El destino escrito toma la dirección del mouse.
        m.aplicar_medida(&Entrada::Valores(vec![300.0]), &mut doc);
        let p = posicion(&doc, id);
        assert!(p.x > 0.0, "se movió hacia +X: {p:?}");
        assert!((p.length() - 300.0).abs() < 1e-9);
        // Corregir: ahora 450 en la misma dirección.
        m.aplicar_medida(&Entrada::Valores(vec![450.0]), &mut doc);
        assert!((posicion(&doc, id).length() - 450.0).abs() < 1e-9);
        // Un solo deshacer vuelve al principio.
        doc.deshacer();
        assert_eq!(posicion(&doc, id), DVec3::ZERO);
    }

    #[test]
    fn copiar_y_hacer_un_arreglo() {
        let (mut doc, id) = documento();
        let mut m = Mover::default();
        doc.seleccionar([id], false);
        m.manejar(&entrada(25.0, 25.0, true), &mut doc);
        // Ctrl: copiar.
        m.manejar(
            &EntradaVisor {
                ctrl: true,
                ..entrada(25.0, 25.0, false)
            },
            &mut doc,
        );
        m.manejar(&entrada(525.0, 25.0, false), &mut doc);
        // La base quedó arriba de la pata y el mouse en el piso: se escribe el vector.
        m.aplicar_medida(&Entrada::Valores(vec![500.0, 0.0, 0.0]), &mut doc);
        assert_eq!(doc.proyecto.piezas.len(), 2);
        // x4: cuatro copias, cada 500 mm.
        m.aplicar_medida(&Entrada::Multiplicar(4), &mut doc);
        assert_eq!(doc.proyecto.piezas.len(), 5);
        let max_x = doc
            .proyecto
            .piezas
            .values()
            .map(|p| p.transformacion.posicion.x)
            .fold(f64::MIN, f64::max);
        assert!((max_x - 2000.0).abs() < 1e-9);
        // /4: cuatro copias repartidas en los 500 mm.
        m.aplicar_medida(&Entrada::Dividir(4), &mut doc);
        assert_eq!(doc.proyecto.piezas.len(), 5);
        let max_x = doc
            .proyecto
            .piezas
            .values()
            .map(|p| p.transformacion.posicion.x)
            .fold(f64::MIN, f64::max);
        assert!((max_x - 500.0).abs() < 1e-9);
        doc.deshacer();
        assert_eq!(doc.proyecto.piezas.len(), 1);
    }

    #[test]
    fn x4_sin_copia_avisa() {
        let (mut doc, id) = documento();
        let mut m = Mover::default();
        doc.seleccionar([id], false);
        m.manejar(&entrada(25.0, 25.0, true), &mut doc);
        m.aplicar_medida(&Entrada::Valores(vec![0.0, 100.0, 0.0]), &mut doc);
        assert_eq!(posicion(&doc, id), DVec3::new(0.0, 100.0, 0.0));
        m.aplicar_medida(&Entrada::Multiplicar(4), &mut doc);
        assert_eq!(doc.proyecto.piezas.len(), 1);
        assert!(doc.mensaje().is_some());
    }

    #[test]
    fn el_bloqueo_de_eje_deja_el_destino_sobre_el_eje() {
        let (mut doc, id) = documento();
        let mut m = Mover::default();
        doc.seleccionar([id], false);
        m.manejar(&entrada(2000.0, 0.0, true), &mut doc);
        m.manejar(
            &EntradaVisor {
                tecla_eje: Some(crate::herramientas::TeclaEje::Eje(0)),
                ..entrada(2000.0, 0.0, false)
            },
            &mut doc,
        );
        m.manejar(&entrada(2600.0, 333.0, true), &mut doc);
        assert_eq!(posicion(&doc, id), DVec3::new(600.0, 0.0, 0.0));
    }
}
