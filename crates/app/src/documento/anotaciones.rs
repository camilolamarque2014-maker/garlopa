//! Cotas y guías: crearlas, elegirlas y borrarlas.
//!
//! Se elige una sola anotación por vez, aparte de la selección de piezas (elegir una saca
//! la otra). Como la selección, no entra al historial.

use geometria::snaps::Snap;
use glam::DVec3;
use nucleo::{Ancla, Comando, Cota, Guia, IdCota, IdGuia, IdPieza};

use super::Documento;
use crate::cadenas as t;

/// Una cota o una guía elegida con el mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anotacion {
    Cota(IdCota),
    Guia(IdGuia),
}

impl Documento {
    /// La anotación elegida, si todavía existe (deshacer puede haberla sacado).
    pub fn anotacion(&self) -> Option<Anotacion> {
        self.anotacion.filter(|a| match a {
            Anotacion::Cota(id) => self.proyecto.cotas.contains_key(id),
            Anotacion::Guia(id) => self.proyecto.guias.contains_key(id),
        })
    }

    /// Elige una anotación (y deselecciona las piezas), o ninguna.
    pub fn elegir_anotacion(&mut self, a: Option<Anotacion>) {
        if a.is_some() {
            self.deseleccionar_todo();
        }
        self.anotacion = a;
    }

    /// Un punto del modelo como punta de cota: anclado a la pieza donde cayó el snap, si
    /// cayó sobre una.
    pub fn ancla(&self, punto: DVec3, pieza: Option<IdPieza>) -> Ancla {
        match pieza.and_then(|id| self.proyecto.pieza(id)) {
            Some(p) => Ancla::EnPieza {
                pieza: p.id,
                local: p.transformacion.invertir(punto),
            },
            None => Ancla::Libre(punto),
        }
    }

    /// El ancla de un snap.
    pub fn ancla_de(&self, snap: &Snap) -> Ancla {
        self.ancla(snap.punto, snap.pieza)
    }

    pub fn crear_cota(&mut self, a: Ancla, b: Ancla, desplazamiento: DVec3) -> bool {
        let cota = Cota {
            id: self.proyecto.reservar_id_cota(),
            a,
            b,
            desplazamiento,
        };
        let hecho = self.ejecutar(Comando::CrearCotas(vec![cota]), t::ACCION_ACOTAR);
        if hecho {
            self.anotacion = Some(Anotacion::Cota(cota.id));
        }
        hecho
    }

    pub fn crear_guia(&mut self, punto: DVec3, direccion: DVec3) -> bool {
        let id = self.proyecto.reservar_id_guia();
        let Some(guia) = Guia::nueva(id, punto, direccion) else {
            self.avisar_error(t::ERROR_GUIA.to_owned());
            return false;
        };
        self.ejecutar(Comando::CrearGuias(vec![guia]), t::ACCION_GUIA)
    }

    /// Borra la anotación elegida. Devuelve `false` si no había ninguna.
    pub fn borrar_anotacion(&mut self) -> bool {
        let Some(a) = self.anotacion() else {
            return false;
        };
        let comando = match a {
            Anotacion::Cota(id) => Comando::BorrarCotas(vec![id]),
            Anotacion::Guia(id) => Comando::BorrarGuias(vec![id]),
        };
        self.anotacion = None;
        self.ejecutar(comando, t::ACCION_BORRAR_ANOTACION);
        true
    }

    /// Borra todas las guías.
    pub fn borrar_guias(&mut self) {
        let ids: Vec<IdGuia> = self.proyecto.guias.keys().copied().collect();
        if ids.is_empty() {
            self.avisar(t::MENSAJE_SIN_GUIAS.to_owned());
            return;
        }
        self.ejecutar(Comando::BorrarGuias(ids), t::ACCION_BORRAR_GUIAS);
    }
}
