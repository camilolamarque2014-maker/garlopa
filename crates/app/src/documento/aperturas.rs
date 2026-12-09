//! Puertas y cajones abiertos (modo Probar, especificación 6.3).
//!
//! La apertura es un estado de la interfaz, como la selección: no entra al historial ni se
//! guarda en el archivo. Cada cajón o puerta se nombra por su unión (corredera o
//! bisagras); si la unión desaparece, su apertura se ignora.

use std::collections::BTreeSet;

use glam::DVec3;
use nucleo::comando::Comando;
use nucleo::{IdPieza, IdUnion, Pieza, Tirador};
use simulacion::choques::{self, Choque, Cosa};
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
            self.version_aperturas += 1;
        }
        self.actualizar_chocando();
    }

    /// Recalcula lo que choca con lo abierto, si cambió el modelo o lo abierto.
    fn actualizar_chocando(&mut self) {
        let clave = (self.modelo, self.version_aperturas);
        if self.clave_chocando == Some(clave) {
            return;
        }
        self.chocando = choques::chocando(&self.proyecto, &self.moviles, &self.aperturas);
        self.abiertas = self
            .calcular_abiertas()
            .into_iter()
            .map(|p| (p.id, p))
            .collect();
        self.clave_chocando = Some(clave);
    }

    /// Las piezas y tiradores que chocan ahora (para pintarlos de rojo).
    pub fn chocando(&self) -> &BTreeSet<Cosa> {
        &self.chocando
    }

    /// El primer choque de un cajón o una puerta al abrirlo, con los demás como están.
    pub fn choque_de(&self, union: IdUnion) -> Option<Choque> {
        let m = self.moviles.moviles.iter().find(|m| m.union == union)?;
        choques::choque_de(&self.proyecto, &self.moviles, m, &self.aperturas)
    }

    /// El nombre de lo que choca, para los mensajes: el de la pieza, o «tirador de» y el
    /// de su pieza.
    pub fn nombre_cosa(&self, c: Cosa) -> String {
        match c {
            Cosa::Pieza(id) => self
                .proyecto
                .pieza(id)
                .map_or_else(String::new, |p| p.nombre.clone()),
            Cosa::Tirador(id) => {
                let pieza = self
                    .proyecto
                    .tiradores
                    .get(&id)
                    .and_then(|t| self.proyecto.pieza(t.pieza))
                    .map_or_else(String::new, |p| p.nombre.clone());
                t::tirador_de(&pieza)
            }
            Cosa::Habitacion(parte) => t::parte_habitacion(parte).to_owned(),
        }
    }

    /// El nombre de un cajón o una puerta: el de su pieza más hacia afuera (el frente).
    pub fn nombre_movil(&self, m: &Movil) -> String {
        m.piezas
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id))
            .max_by(|a, b| {
                let c = |p: &Pieza| {
                    p.transformacion
                        .aplicar(p.medidas.como_vector() * 0.5)
                        .dot(m.afuera)
                };
                c(a).total_cmp(&c(b))
            })
            .map_or_else(String::new, |p| p.nombre.clone())
    }

    /// «La puerta izquierda choca con el tirador del cajón a los 146,6°».
    pub fn mensaje_choque(&self, c: &Choque) -> String {
        let Some(m) = self.moviles.moviles.iter().find(|m| m.union == c.movil) else {
            return String::new();
        };
        let contra: Vec<String> = c.contra.iter().map(|x| self.nombre_cosa(*x)).collect();
        let su_tirador =
            !c.propias.is_empty() && c.propias.iter().all(|x| matches!(x, Cosa::Tirador(_)));
        t::mensaje_choque(
            &self.nombre_movil(m),
            su_tirador,
            &contra,
            c.valor,
            m.es_cajon(),
        )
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
        self.version_aperturas += 1;
        self.actualizar_chocando();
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
            self.version_aperturas += 1;
            self.actualizar_chocando();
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
        self.abiertas.values().cloned().collect()
    }

    fn calcular_abiertas(&self) -> Vec<Pieza> {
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
                    .filter(|p| self.proyecto.se_ve(p))
                    .map(|p| mov.aplicar(p)),
            );
        }
        v
    }

    /// Hacia dónde mira el frente de la pieza y, si es una puerta, hacia dónde queda su
    /// canto libre (para proponer dónde va un tirador). Sin cajón ni puerta, hacia −Y.
    pub fn lugar_del_tirador(&self, pieza: &Pieza) -> (DVec3, Option<DVec3>) {
        lugar_del_tirador(&self.moviles, pieza)
    }

    /// El primer modelo de tirador con todas sus medidas en los datos.
    pub fn modelo_de_tirador(&self) -> Option<nucleo::herrajes::ModeloTirador> {
        self.herrajes
            .tiradores
            .iter()
            .find(|m| m.medidas().is_some())
            .cloned()
    }

    /// Un tirador del primer modelo con medidas de los datos en cada pieza, donde lo
    /// propone [`Self::lugar_del_tirador`] (para las demos). `false` si no hay modelos.
    pub fn poner_tiradores(&mut self, piezas: &[IdPieza]) -> bool {
        self.actualizar_moviles();
        let Some(modelo) = self.modelo_de_tirador() else {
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

/// Hacia dónde mira el frente de la pieza y, si es una puerta, hacia dónde queda su canto
/// libre, según los cajones y puertas dados. Sin cajón ni puerta, hacia −Y.
pub fn lugar_del_tirador(moviles: &Moviles, pieza: &Pieza) -> (DVec3, Option<DVec3>) {
    let Some(m) = moviles
        .moviles
        .iter()
        .find(|m| m.piezas.contains(&pieza.id))
    else {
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
