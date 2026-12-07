//! Puertas y cajones abiertos (modo Probar, especificación 6.3).
//!
//! La apertura es un estado de la interfaz, como la selección: no entra al historial ni se
//! guarda en el archivo. Cada cajón o puerta se nombra por su unión (corredera o
//! bisagras); si la unión desaparece, su apertura se ignora.

use std::collections::BTreeSet;

use glam::DVec3;
use nucleo::comando::Comando;
use nucleo::{IdPieza, IdUnion, Pieza, Tirador};
use simulacion::cinematica::{Movil, Moviles, Tipo, moviles};

use super::Documento;
use crate::cadenas as t;

impl Documento {
    /// Recalcula los cajones y las puertas si cambió el modelo desde la última vez.
    pub fn actualizar_moviles(&mut self) {
        if self.modelo_moviles == Some(self.modelo) {
            return;
        }
        self.moviles = moviles(&self.proyecto);
        self.modelo_moviles = Some(self.modelo);
        let vivos: BTreeSet<IdUnion> = self.moviles.moviles.iter().map(|m| m.union).collect();
        let antes = self.aperturas.len();
        self.aperturas.retain(|u, _| vivos.contains(u));
        if self.aperturas.len() != antes {
            self.version += 1;
        }
    }

    /// Los cajones y las puertas del modelo (al día después de [`Self::actualizar_moviles`]).
    pub fn moviles(&self) -> &Moviles {
        &self.moviles
    }

    /// El cajón o la puerta que mueve esta pieza.
    pub fn movil_de(&self, pieza: IdPieza) -> Option<&Movil> {
        self.moviles
            .moviles
            .iter()
            .find(|m| m.piezas.contains(&pieza))
    }

    /// Cuánto está abierto (0 cerrado, 1 todo lo que da).
    pub fn apertura(&self, union: IdUnion) -> f64 {
        self.aperturas.get(&union).copied().unwrap_or(0.0)
    }

    pub fn abrir(&mut self, union: IdUnion, f: f64) {
        let f = if f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let antes = self.apertura(union);
        if (antes - f).abs() < 1e-9 {
            return;
        }
        if f <= 0.0 {
            self.aperturas.remove(&union);
        } else {
            self.aperturas.insert(union, f);
        }
        self.version += 1;
    }

    pub fn abrir_todo(&mut self) {
        let uniones: Vec<IdUnion> = self.moviles.moviles.iter().map(|m| m.union).collect();
        for u in uniones {
            self.abrir(u, 1.0);
        }
    }

    pub fn cerrar_todo(&mut self) {
        if !self.aperturas.is_empty() {
            self.aperturas.clear();
            self.version += 1;
        }
    }

    pub fn hay_abiertos(&self) -> bool {
        !self.aperturas.is_empty()
    }

    /// Los cajones y puertas abiertos, con cuánto.
    pub fn abiertos(&self) -> Vec<(&Movil, f64)> {
        self.moviles
            .moviles
            .iter()
            .map(|m| (m, self.apertura(m.union)))
            .filter(|(_, f)| *f > 0.0)
            .collect()
    }

    /// Las piezas de los cajones y puertas abiertos, en su lugar abierto.
    pub fn piezas_abiertas(&self) -> Vec<Pieza> {
        let mut v = Vec::new();
        for m in &self.moviles.moviles {
            let f = self.apertura(m.union);
            if f <= 0.0 {
                continue;
            }
            let mov = m.movimiento(f);
            v.extend(
                m.piezas
                    .iter()
                    .filter_map(|id| self.proyecto.pieza(*id))
                    .filter(|p| !p.oculta)
                    .map(|p| mov.aplicar(p)),
            );
        }
        v
    }

    /// Hacia dónde mira el frente de la pieza y, si es una puerta, hacia dónde queda su
    /// canto libre (para proponer dónde va un tirador). Sin cajón ni puerta, hacia −Y.
    pub fn lugar_del_tirador(&self, pieza: &Pieza) -> (DVec3, Option<DVec3>) {
        let Some(m) = self.movil_de(pieza.id) else {
            return (DVec3::NEG_Y, None);
        };
        match m.tipo {
            Tipo::Cajon { .. } => (m.afuera, None),
            Tipo::Puerta { pivote, eje, .. } => {
                let centro = pieza
                    .transformacion
                    .aplicar(pieza.medidas.como_vector() * 0.5);
                let v = centro - pivote;
                (m.afuera, (v - eje * v.dot(eje)).try_normalize())
            }
        }
    }

    /// Un tirador del primer modelo con medidas de los datos en cada pieza, donde lo
    /// propone [`Self::lugar_del_tirador`] (para las demos). `false` si no hay modelos.
    pub fn poner_tiradores(&mut self, piezas: &[IdPieza]) -> bool {
        self.actualizar_moviles();
        let Some(modelo) = self
            .herrajes
            .tiradores
            .iter()
            .find(|m| m.medidas().is_some())
            .cloned()
        else {
            return false;
        };
        let mut nuevos = Vec::new();
        for id in piezas {
            let Some(p) = self.proyecto.pieza(*id).cloned() else {
                continue;
            };
            let (afuera, libre) = self.lugar_del_tirador(&p);
            let nuevo = self.proyecto.reservar_id_tirador();
            nuevos.extend(Tirador::nuevo(nuevo, &p, &modelo, afuera, libre));
        }
        !nuevos.is_empty()
            && self.ejecutar(Comando::CrearTiradores(nuevos), t::DESC_AGREGAR_TIRADOR)
    }
}
