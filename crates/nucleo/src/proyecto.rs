//! El proyecto: todas las piezas y etiquetas de un mueble.

use std::collections::BTreeMap;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::carga::{Anclaje, Carga, IdAnclaje, IdCarga};
use crate::cota::{Cota, Guia, IdCota, IdGuia};
use crate::despiece::OpcionesDespiece;
use crate::dibujo::Planos;
use crate::grupo::{Grupo, IdComponente, IdGrupo};
use crate::habitacion::Habitacion;
use crate::material::{IdMaterial, Material};
use crate::pieza::{IdEtiqueta, IdPieza, Pieza};
use crate::tirador::{IdTirador, Tirador};
use crate::union::{IdUnion, Union};

/// Una etiqueta (capa, como en SketchUp o AutoCAD): agrupa piezas para ocultarlas o
/// mostrarlas juntas. Cada pieza tiene a lo sumo una.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Etiqueta {
    pub id: IdEtiqueta,
    pub nombre: String,
    #[serde(default = "verdadero")]
    pub visible: bool,
}

fn verdadero() -> bool {
    true
}

/// El modelo completo. Solo se cambia a través de [`crate::comando::Comando`], para que
/// deshacer/rehacer funcione siempre. La única excepción es [`Proyecto::reservar_id`],
/// que avanza un contador y no cambia el contenido.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Proyecto {
    #[serde(default)]
    pub nombre: String,
    /// Ordenadas por id: el orden de creación, estable al guardar y abrir.
    #[serde(default)]
    pub piezas: BTreeMap<IdPieza, Pieza>,
    #[serde(default)]
    pub etiquetas: BTreeMap<IdEtiqueta, Etiqueta>,
    #[serde(default)]
    pub grupos: BTreeMap<IdGrupo, Grupo>,
    /// Materiales creados por el usuario (duplicando uno del catálogo). Viajan con el
    /// proyecto.
    #[serde(default)]
    pub materiales_propios: BTreeMap<IdMaterial, Material>,
    /// Uniones entre piezas (ensambles y herrajes).
    #[serde(default)]
    pub uniones: BTreeMap<IdUnion, Union>,
    /// Sobremedidas y hoja de sierra del despiece (lo demás sale de los datos).
    #[serde(default)]
    pub opciones_despiece: OpcionesDespiece,
    /// Cotas del usuario (herramienta Acotar).
    #[serde(default)]
    pub cotas: BTreeMap<IdCota, Cota>,
    /// Guías de la Cinta métrica.
    #[serde(default)]
    pub guias: BTreeMap<IdGuia, Guia>,
    /// Rótulo, formato y escala de los planos.
    #[serde(default)]
    pub planos: Planos,
    /// Cargas para la simulación (herramienta Cargas).
    #[serde(default)]
    pub cargas: BTreeMap<IdCarga, Carga>,
    /// Anclajes a la pared (antivuelco).
    #[serde(default)]
    pub anclajes: BTreeMap<IdAnclaje, Anclaje>,
    /// Tiradores y manijas sobre frentes y puertas.
    #[serde(default)]
    pub tiradores: BTreeMap<IdTirador, Tirador>,
    /// Paredes, piso y aberturas alrededor del mueble (opcional).
    #[serde(default)]
    pub habitacion: Option<Habitacion>,
    /// Pasos de armado (ESPECIFICACION 7.6).
    #[serde(default)]
    pub instrucciones: Vec<crate::instrucciones::Paso>,
    /// Mallas importadas para calcar (ESPECIFICACION 10). Su malla va aparte en el archivo.
    #[serde(default)]
    pub referencias: Vec<crate::referencia::Referencia>,
    /// Próximo id libre. Nunca retrocede, ni al deshacer: un id no se reutiliza.
    #[serde(default = "primer_id")]
    siguiente_id: u64,
    /// Próximo id libre para grupos y componentes.
    #[serde(default = "primer_id")]
    siguiente_id_grupo: u64,
    /// Próximo id libre para uniones.
    #[serde(default = "primer_id")]
    siguiente_id_union: u64,
    /// Próximo id libre para cotas y guías (comparten el contador).
    #[serde(default = "primer_id")]
    siguiente_id_anotacion: u64,
    /// Próximo id libre para cargas y anclajes (comparten el contador).
    #[serde(default = "primer_id")]
    siguiente_id_simulacion: u64,
    /// Próximo id libre para tiradores.
    #[serde(default = "primer_id")]
    siguiente_id_tirador: u64,
    /// Próximo id libre para etiquetas.
    #[serde(default = "primer_id")]
    siguiente_id_etiqueta: u64,
}

fn primer_id() -> u64 {
    1
}

impl Proyecto {
    pub fn nuevo() -> Self {
        Self {
            siguiente_id: primer_id(),
            siguiente_id_grupo: primer_id(),
            siguiente_id_union: primer_id(),
            siguiente_id_anotacion: primer_id(),
            siguiente_id_simulacion: primer_id(),
            siguiente_id_tirador: primer_id(),
            siguiente_id_etiqueta: primer_id(),
            ..Self::default()
        }
    }

    /// Reserva un id nuevo para una pieza que se va a crear con un comando.
    pub fn reservar_id(&mut self) -> IdPieza {
        // Por si el archivo vino con piezas de ids más altos que el contador.
        let maximo = self.piezas.keys().next_back().map_or(0, |id| id.0);
        self.siguiente_id = self.siguiente_id.max(maximo + 1).max(1);
        let id = IdPieza(self.siguiente_id);
        self.siguiente_id += 1;
        id
    }

    /// Reserva un id nuevo para un grupo.
    pub fn reservar_id_grupo(&mut self) -> IdGrupo {
        let maximo = self.grupos.keys().next_back().map_or(0, |id| id.0);
        IdGrupo(self.avanzar_contador_grupo(maximo))
    }

    /// Reserva un id nuevo para la definición de un componente.
    pub fn reservar_id_componente(&mut self) -> IdComponente {
        let maximo = self
            .grupos
            .values()
            .filter_map(|g| g.componente.map(|c| c.0))
            .max()
            .unwrap_or(0);
        IdComponente(self.avanzar_contador_grupo(maximo))
    }

    fn avanzar_contador_grupo(&mut self, maximo: u64) -> u64 {
        self.siguiente_id_grupo = self.siguiente_id_grupo.max(maximo + 1).max(1);
        let id = self.siguiente_id_grupo;
        self.siguiente_id_grupo += 1;
        id
    }

    /// Reserva un id nuevo para una unión.
    pub fn reservar_id_union(&mut self) -> IdUnion {
        let maximo = self.uniones.keys().next_back().map_or(0, |id| id.0);
        self.siguiente_id_union = self.siguiente_id_union.max(maximo + 1).max(1);
        let id = IdUnion(self.siguiente_id_union);
        self.siguiente_id_union += 1;
        id
    }

    /// Reserva un id nuevo para una cota.
    pub fn reservar_id_cota(&mut self) -> IdCota {
        IdCota(self.avanzar_contador_anotacion())
    }

    /// Reserva un id nuevo para una guía.
    pub fn reservar_id_guia(&mut self) -> IdGuia {
        IdGuia(self.avanzar_contador_anotacion())
    }

    fn avanzar_contador_anotacion(&mut self) -> u64 {
        let maximo = self
            .cotas
            .keys()
            .map(|id| id.0)
            .chain(self.guias.keys().map(|id| id.0))
            .max()
            .unwrap_or(0);
        self.siguiente_id_anotacion = self.siguiente_id_anotacion.max(maximo + 1).max(1);
        let id = self.siguiente_id_anotacion;
        self.siguiente_id_anotacion += 1;
        id
    }

    /// Reserva un id nuevo para una carga.
    pub fn reservar_id_carga(&mut self) -> IdCarga {
        IdCarga(self.avanzar_contador_simulacion())
    }

    /// Reserva un id nuevo para un anclaje.
    pub fn reservar_id_anclaje(&mut self) -> IdAnclaje {
        IdAnclaje(self.avanzar_contador_simulacion())
    }

    fn avanzar_contador_simulacion(&mut self) -> u64 {
        let maximo = self
            .cargas
            .keys()
            .map(|id| id.0)
            .chain(self.anclajes.keys().map(|id| id.0))
            .max()
            .unwrap_or(0);
        self.siguiente_id_simulacion = self.siguiente_id_simulacion.max(maximo + 1).max(1);
        let id = self.siguiente_id_simulacion;
        self.siguiente_id_simulacion += 1;
        id
    }

    /// Reserva un id nuevo para un tirador.
    pub fn reservar_id_tirador(&mut self) -> IdTirador {
        let maximo = self.tiradores.keys().map(|id| id.0).max().unwrap_or(0);
        self.siguiente_id_tirador = self.siguiente_id_tirador.max(maximo + 1).max(1);
        let id = self.siguiente_id_tirador;
        self.siguiente_id_tirador += 1;
        IdTirador(id)
    }

    /// Reserva un id nuevo para una etiqueta.
    pub fn reservar_id_etiqueta(&mut self) -> IdEtiqueta {
        let maximo = self.etiquetas.keys().map(|id| id.0).max().unwrap_or(0);
        self.siguiente_id_etiqueta = self.siguiente_id_etiqueta.max(maximo + 1).max(1);
        let id = self.siguiente_id_etiqueta;
        self.siguiente_id_etiqueta += 1;
        IdEtiqueta(id)
    }

    /// Las piezas que tienen una etiqueta.
    pub fn piezas_con_etiqueta(&self, etiqueta: IdEtiqueta) -> impl Iterator<Item = &Pieza> {
        self.piezas
            .values()
            .filter(move |p| p.etiqueta == Some(etiqueta))
    }

    /// Si una pieza se ve: no está oculta y su etiqueta (si tiene una que exista) está
    /// visible.
    pub fn se_ve(&self, p: &Pieza) -> bool {
        !p.oculta
            && p.etiqueta
                .and_then(|e| self.etiquetas.get(&e))
                .is_none_or(|e| e.visible)
    }

    /// Los tiradores de una pieza.
    pub fn tiradores_de(&self, pieza: IdPieza) -> impl Iterator<Item = &Tirador> {
        self.tiradores.values().filter(move |t| t.pieza == pieza)
    }

    /// Las cargas y los anclajes de una pieza (lo que hay que borrar antes que ella).
    pub fn tiene_cargas_o_anclajes(&self, pieza: IdPieza) -> bool {
        self.cargas.values().any(|c| c.pieza == pieza)
            || self.anclajes.values().any(|a| a.pieza == pieza)
    }

    /// Las cotas ancladas a una pieza.
    pub fn cotas_de(&self, pieza: IdPieza) -> impl Iterator<Item = &Cota> {
        self.cotas
            .values()
            .filter(move |c| c.piezas().any(|p| p == pieza))
    }

    /// Las uniones en las que participa una pieza.
    pub fn uniones_de(&self, pieza: IdPieza) -> impl Iterator<Item = &Union> {
        self.uniones.values().filter(move |u| u.une(pieza))
    }

    /// El grupo al que pertenece una pieza, si pertenece a alguno.
    pub fn grupo_de(&self, id: IdPieza) -> Option<&Grupo> {
        self.grupos.values().find(|g| g.contiene(id))
    }

    /// Las instancias de un componente.
    pub fn instancias(&self, componente: IdComponente) -> impl Iterator<Item = &Grupo> {
        self.grupos
            .values()
            .filter(move |g| g.componente == Some(componente))
    }

    pub fn pieza(&self, id: IdPieza) -> Option<&Pieza> {
        self.piezas.get(&id)
    }

    pub fn piezas_visibles(&self) -> impl Iterator<Item = &Pieza> {
        self.piezas.values().filter(|p| self.se_ve(p))
    }

    /// Caja que envuelve las piezas visibles, o `None` si no hay ninguna.
    pub fn caja_envolvente(&self) -> Option<(DVec3, DVec3)> {
        caja_de(self.piezas_visibles())
    }

    /// Caja que envuelve las piezas dadas que existan.
    pub fn caja_de_piezas<'a>(
        &self,
        ids: impl IntoIterator<Item = &'a IdPieza>,
    ) -> Option<(DVec3, DVec3)> {
        caja_de(ids.into_iter().filter_map(|id| self.piezas.get(id)))
    }
}

fn caja_de<'a>(piezas: impl Iterator<Item = &'a Pieza>) -> Option<(DVec3, DVec3)> {
    piezas
        .map(Pieza::caja_envolvente)
        .reduce(|(a0, a1), (b0, b1)| (a0.min(b0), a1.max(b1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::IdMaterial;

    fn tabla(p: &mut Proyecto, origen: DVec3) -> Pieza {
        let id = p.reservar_id();
        Pieza::desde_caja(
            id,
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [100.0, 50.0, 10.0],
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    #[test]
    fn los_ids_no_se_repiten_aunque_el_archivo_traiga_ids_altos() {
        let mut p = Proyecto::nuevo();
        assert_eq!(p.reservar_id(), IdPieza(1));
        assert_eq!(p.reservar_id(), IdPieza(2));
        let mut otra = tabla(&mut p, DVec3::ZERO);
        otra.id = IdPieza(40);
        p.piezas.insert(otra.id, otra);
        assert_eq!(p.reservar_id(), IdPieza(41));
    }

    #[test]
    fn caja_envolvente_ignora_las_ocultas() {
        let mut p = Proyecto::nuevo();
        assert_eq!(p.caja_envolvente(), None);
        let a = tabla(&mut p, DVec3::ZERO);
        let mut b = tabla(&mut p, DVec3::new(1000.0, 0.0, 0.0));
        p.piezas.insert(a.id, a);
        let id_b = b.id;
        b.oculta = true;
        p.piezas.insert(b.id, b);
        assert_eq!(
            p.caja_envolvente(),
            Some((DVec3::ZERO, DVec3::new(100.0, 50.0, 10.0)))
        );
        let (_, max) = p
            .caja_de_piezas([&IdPieza(1), &id_b])
            .unwrap_or_else(|| panic!("hay piezas"));
        assert_eq!(max, DVec3::new(1100.0, 50.0, 10.0));
    }
}
