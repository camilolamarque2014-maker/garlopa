//! Comandos: la única forma de cambiar el modelo (patrón command).
//!
//! Cada comando, al aplicarse, devuelve su inverso: el comando que deja el proyecto como
//! estaba. El [`crate::historial::Historial`] guarda esos inversos para deshacer, y al
//! deshacer obtiene a su vez el comando para rehacer.

use std::collections::BTreeSet;

use crate::carga::{Anclaje, Carga, IdAnclaje, IdCarga};
use crate::cota::{Cota, Guia, IdCota, IdGuia};
use crate::despiece::OpcionesDespiece;
use crate::dibujo::Planos;
use crate::grupo::{Grupo, IdGrupo};
use crate::habitacion::Habitacion;
use crate::material::{IdMaterial, Material};
use crate::pieza::{IdEtiqueta, IdPieza, Pieza};
use crate::proyecto::{Etiqueta, Proyecto};
use crate::tirador::{IdTirador, Tirador};
use crate::union::{IdUnion, Union};

#[derive(Clone, Debug, PartialEq)]
pub enum Comando {
    /// Agrega piezas nuevas (con ids reservados con [`Proyecto::reservar_id`]).
    CrearPiezas(Vec<Pieza>),
    /// Saca piezas del proyecto.
    BorrarPiezas(Vec<IdPieza>),
    /// Reemplaza piezas existentes por una versión nueva: sirve para mover, rotar y
    /// cambiar cualquier propiedad. El id de cada pieza dice cuál reemplaza.
    ReemplazarPiezas(Vec<Pieza>),
    /// Agrega grupos (o instancias de componentes).
    CrearGrupos(Vec<Grupo>),
    /// Saca grupos; sus piezas quedan sueltas.
    BorrarGrupos(Vec<IdGrupo>),
    /// Reemplaza grupos existentes (para cambiar sus piezas, su nombre o su marco).
    ReemplazarGrupos(Vec<Grupo>),
    /// Agrega, cambia (con `Some`) o saca (con `None`) un material propio del proyecto.
    PonerMaterialPropio {
        id: IdMaterial,
        material: Option<Material>,
    },
    /// Agrega uniones (con ids reservados con [`Proyecto::reservar_id_union`]).
    CrearUniones(Vec<Union>),
    /// Saca uniones.
    BorrarUniones(Vec<IdUnion>),
    /// Reemplaza uniones existentes (para cambiar sus medidas).
    ReemplazarUniones(Vec<Union>),
    /// Cambia las opciones del despiece (sobremedidas, hoja de sierra).
    CambiarOpcionesDespiece(OpcionesDespiece),
    /// Cambia el rótulo, el formato o la escala de los planos.
    CambiarPlanos(Box<Planos>),
    /// Agrega cotas (con ids reservados con [`Proyecto::reservar_id_cota`]).
    CrearCotas(Vec<Cota>),
    /// Saca cotas.
    BorrarCotas(Vec<IdCota>),
    /// Agrega guías (con ids reservados con [`Proyecto::reservar_id_guia`]).
    CrearGuias(Vec<Guia>),
    /// Saca guías.
    BorrarGuias(Vec<IdGuia>),
    /// Agrega cargas (con ids reservados con [`Proyecto::reservar_id_carga`]).
    CrearCargas(Vec<Carga>),
    /// Saca cargas.
    BorrarCargas(Vec<IdCarga>),
    /// Cambia cargas que ya existen (el peso, si es sostenida).
    ReemplazarCargas(Vec<Carga>),
    /// Agrega anclajes a la pared (con ids de [`Proyecto::reservar_id_anclaje`]).
    CrearAnclajes(Vec<Anclaje>),
    /// Saca anclajes.
    BorrarAnclajes(Vec<IdAnclaje>),
    /// Agrega tiradores (con ids de [`Proyecto::reservar_id_tirador`]).
    CrearTiradores(Vec<Tirador>),
    /// Saca tiradores.
    BorrarTiradores(Vec<IdTirador>),
    /// Cambia tiradores que ya existen (el lugar o el modelo).
    ReemplazarTiradores(Vec<Tirador>),
    /// Agrega etiquetas (con ids de [`Proyecto::reservar_id_etiqueta`]).
    CrearEtiquetas(Vec<Etiqueta>),
    /// Saca etiquetas que ninguna pieza usa.
    BorrarEtiquetas(Vec<IdEtiqueta>),
    /// Cambia etiquetas que ya existen (el nombre o si se ven).
    ReemplazarEtiquetas(Vec<Etiqueta>),
    /// Pone, cambia o saca la habitación.
    CambiarHabitacion(Option<Box<Habitacion>>),
    /// Cambia los pasos de armado (la lista entera).
    CambiarInstrucciones(Vec<crate::instrucciones::Paso>),
    /// Reemplaza la lista de referencias importadas (agregar, mover, ocultar, quitar).
    CambiarReferencias(Vec<crate::referencia::Referencia>),
    /// Varios comandos como uno solo (un arreglo x4, por ejemplo). Se aplican en orden y
    /// se deshacen en el orden contrario.
    Lote(Vec<Comando>),
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ErrorModelo {
    #[error("la pieza {0:?} no existe")]
    PiezaInexistente(IdPieza),
    #[error("ya hay una pieza con el id {0:?}")]
    IdRepetido(IdPieza),
    #[error("la pieza {0:?} tiene medidas inválidas")]
    MedidasInvalidas(IdPieza),
    #[error("el comando no cambia nada")]
    Vacio,
    #[error("el grupo {0:?} no existe")]
    GrupoInexistente(IdGrupo),
    #[error("ya hay un grupo con el id {0:?}")]
    GrupoRepetido(IdGrupo),
    #[error("la pieza {0:?} quedaría en dos grupos a la vez")]
    PiezaEnDosGrupos(IdPieza),
    #[error("la pieza {0:?} está en un grupo: primero hay que sacarla del grupo")]
    PiezaEnGrupo(IdPieza),
    #[error("el grupo {0:?} no tiene piezas")]
    GrupoVacio(IdGrupo),
    #[error("el material «{0}» no coincide con su id")]
    MaterialMalIdentificado(IdMaterial),
    #[error("el material «{0}» lo usan piezas del proyecto: cambiales el material primero")]
    MaterialEnUso(IdMaterial),
    #[error("la unión {0:?} no existe")]
    UnionInexistente(IdUnion),
    #[error("ya hay una unión con el id {0:?}")]
    UnionRepetida(IdUnion),
    #[error("la unión {0:?} tiene medidas inválidas o une una pieza consigo misma")]
    UnionInvalida(IdUnion),
    #[error("la pieza {0:?} tiene uniones: primero hay que borrarlas")]
    PiezaConUniones(IdPieza),
    #[error("las opciones del despiece tienen un valor negativo o inválido")]
    OpcionesInvalidas,
    #[error("las opciones de los planos no son válidas")]
    PlanosInvalidos,
    #[error("la cota {0:?} no existe")]
    CotaInexistente(IdCota),
    #[error("ya hay una cota o una guía con el id {0}")]
    AnotacionRepetida(u64),
    #[error("la cota {0:?} tiene puntos inválidos o mide 0")]
    CotaInvalida(IdCota),
    #[error("la guía {0:?} no existe")]
    GuiaInexistente(IdGuia),
    #[error("la guía {0:?} tiene un punto o una dirección inválidos")]
    GuiaInvalida(IdGuia),
    #[error("la pieza {0:?} tiene cotas: primero hay que borrarlas")]
    PiezaConCotas(IdPieza),
    #[error("la carga {0:?} no existe")]
    CargaInexistente(IdCarga),
    #[error("el anclaje {0:?} no existe")]
    AnclajeInexistente(IdAnclaje),
    #[error("ya hay una carga o un anclaje con el id {0}")]
    SimulacionRepetida(u64),
    #[error("la carga {0:?} no tiene un peso válido")]
    CargaInvalida(IdCarga),
    #[error("el anclaje {0:?} tiene un punto inválido")]
    AnclajeInvalido(IdAnclaje),
    #[error("la pieza {0:?} tiene cargas o anclajes: primero hay que borrarlos")]
    PiezaConCargas(IdPieza),
    #[error("el tirador {0:?} no existe")]
    TiradorInexistente(IdTirador),
    #[error("ya hay un tirador con el id {0:?}")]
    TiradorRepetido(IdTirador),
    #[error("el tirador {0:?} tiene medidas o ejes inválidos")]
    TiradorInvalido(IdTirador),
    #[error("la pieza {0:?} tiene tiradores: primero hay que borrarlos")]
    PiezaConTiradores(IdPieza),
    #[error("la habitación tiene medidas inválidas o aberturas que no entran")]
    HabitacionInvalida,
    #[error("una pieza está en dos pasos de armado")]
    InstruccionesInvalidas,
    #[error("la etiqueta {0:?} no existe")]
    EtiquetaInexistente(IdEtiqueta),
    #[error("ya hay una etiqueta con el id {0:?}")]
    EtiquetaRepetida(IdEtiqueta),
    #[error("la etiqueta {0:?} no tiene nombre")]
    EtiquetaSinNombre(IdEtiqueta),
    #[error("la etiqueta {0:?} la usan piezas: primero hay que sacársela")]
    EtiquetaEnUso(IdEtiqueta),
    #[error(
        "la pieza {0:?} está bloqueada: desbloqueala para moverla, cambiarle las medidas o borrarla"
    )]
    PiezaBloqueada(IdPieza),
}

impl Comando {
    /// Aplica el comando y devuelve su inverso. Si falla, el proyecto queda sin cambios.
    pub fn aplicar(self, proyecto: &mut Proyecto) -> Result<Comando, ErrorModelo> {
        self.validar(proyecto)?;
        Ok(self.aplicar_validado(proyecto))
    }

    /// Revisa, sin tocar nada, que el comando se pueda aplicar entero.
    fn validar(&self, proyecto: &Proyecto) -> Result<(), ErrorModelo> {
        match self {
            Comando::CrearPiezas(piezas) => {
                if piezas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = std::collections::BTreeSet::new();
                for p in piezas {
                    if proyecto.piezas.contains_key(&p.id) || !vistos.insert(p.id) {
                        return Err(ErrorModelo::IdRepetido(p.id));
                    }
                    if !p.medidas.son_validas() {
                        return Err(ErrorModelo::MedidasInvalidas(p.id));
                    }
                }
            }
            Comando::BorrarPiezas(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.piezas.contains_key(id)) {
                    return Err(ErrorModelo::PiezaInexistente(*id));
                }
                if let Some(id) = ids
                    .iter()
                    .find(|id| proyecto.piezas.get(id).is_some_and(|p| p.bloqueada))
                {
                    return Err(ErrorModelo::PiezaBloqueada(*id));
                }
                // Un grupo no puede quedar apuntando a una pieza que ya no existe.
                if let Some(id) = ids.iter().find(|id| proyecto.grupo_de(**id).is_some()) {
                    return Err(ErrorModelo::PiezaEnGrupo(*id));
                }
                // Tampoco una unión ni una cota.
                if let Some(id) = ids
                    .iter()
                    .find(|id| proyecto.uniones_de(**id).next().is_some())
                {
                    return Err(ErrorModelo::PiezaConUniones(*id));
                }
                if let Some(id) = ids
                    .iter()
                    .find(|id| proyecto.cotas_de(**id).next().is_some())
                {
                    return Err(ErrorModelo::PiezaConCotas(*id));
                }
                if let Some(id) = ids.iter().find(|id| proyecto.tiene_cargas_o_anclajes(**id)) {
                    return Err(ErrorModelo::PiezaConCargas(*id));
                }
                if let Some(id) = ids
                    .iter()
                    .find(|id| proyecto.tiradores_de(**id).next().is_some())
                {
                    return Err(ErrorModelo::PiezaConTiradores(*id));
                }
            }
            Comando::ReemplazarPiezas(piezas) => {
                if piezas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                for p in piezas {
                    let Some(antes) = proyecto.piezas.get(&p.id) else {
                        return Err(ErrorModelo::PiezaInexistente(p.id));
                    };
                    if !p.medidas.son_validas() {
                        return Err(ErrorModelo::MedidasInvalidas(p.id));
                    }
                    // Bloqueada (antes y después): no cambia de lugar ni de medidas.
                    if antes.bloqueada
                        && p.bloqueada
                        && (antes.transformacion != p.transformacion || antes.medidas != p.medidas)
                    {
                        return Err(ErrorModelo::PiezaBloqueada(p.id));
                    }
                }
            }
            Comando::PonerMaterialPropio { id, material } => match material {
                Some(m) if m.id() != id => {
                    return Err(ErrorModelo::MaterialMalIdentificado(id.clone()));
                }
                Some(_) => {}
                None => {
                    if !proyecto.materiales_propios.contains_key(id) {
                        return Err(ErrorModelo::Vacio);
                    }
                    if proyecto.piezas.values().any(|p| &p.material == id) {
                        return Err(ErrorModelo::MaterialEnUso(id.clone()));
                    }
                }
            },
            Comando::CrearGrupos(grupos) => {
                if grupos.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for g in grupos {
                    if proyecto.grupos.contains_key(&g.id) || !vistos.insert(g.id) {
                        return Err(ErrorModelo::GrupoRepetido(g.id));
                    }
                }
                validar_piezas_de_grupos(proyecto, grupos)?;
            }
            Comando::BorrarGrupos(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.grupos.contains_key(id)) {
                    return Err(ErrorModelo::GrupoInexistente(*id));
                }
            }
            Comando::ReemplazarGrupos(grupos) => {
                if grupos.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(g) = grupos.iter().find(|g| !proyecto.grupos.contains_key(&g.id)) {
                    return Err(ErrorModelo::GrupoInexistente(g.id));
                }
                validar_piezas_de_grupos(proyecto, grupos)?;
            }
            Comando::CrearUniones(uniones) => {
                if uniones.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for u in uniones {
                    if proyecto.uniones.contains_key(&u.id) || !vistos.insert(u.id) {
                        return Err(ErrorModelo::UnionRepetida(u.id));
                    }
                    validar_union(proyecto, u)?;
                }
            }
            Comando::BorrarUniones(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.uniones.contains_key(id)) {
                    return Err(ErrorModelo::UnionInexistente(*id));
                }
            }
            Comando::ReemplazarUniones(uniones) => {
                if uniones.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                for u in uniones {
                    if !proyecto.uniones.contains_key(&u.id) {
                        return Err(ErrorModelo::UnionInexistente(u.id));
                    }
                    validar_union(proyecto, u)?;
                }
            }
            Comando::CambiarOpcionesDespiece(o) => {
                let valido = |v: Option<f64>| v.is_none_or(|x| x.is_finite() && x >= 0.0);
                if ![
                    o.sobremedida_largo_mm,
                    o.sobremedida_ancho_mm,
                    o.hoja_placa_mm,
                    o.hoja_macizo_mm,
                ]
                .into_iter()
                .all(valido)
                {
                    return Err(ErrorModelo::OpcionesInvalidas);
                }
                if *o == proyecto.opciones_despiece {
                    return Err(ErrorModelo::Vacio);
                }
            }
            Comando::CambiarPlanos(p) => {
                if !p.es_valido() {
                    return Err(ErrorModelo::PlanosInvalidos);
                }
                if **p == proyecto.planos {
                    return Err(ErrorModelo::Vacio);
                }
            }
            Comando::CrearCotas(cotas) => {
                if cotas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for c in cotas {
                    if proyecto.cotas.contains_key(&c.id)
                        || proyecto.guias.contains_key(&IdGuia(c.id.0))
                        || !vistos.insert(c.id)
                    {
                        return Err(ErrorModelo::AnotacionRepetida(c.id.0));
                    }
                    if let Some(id) = c.piezas().find(|id| !proyecto.piezas.contains_key(id)) {
                        return Err(ErrorModelo::PiezaInexistente(id));
                    }
                    let mide = c.geometria(proyecto).is_some_and(|g| g.medida > 1e-9);
                    if !c.es_valida() || !mide {
                        return Err(ErrorModelo::CotaInvalida(c.id));
                    }
                }
            }
            Comando::BorrarCotas(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.cotas.contains_key(id)) {
                    return Err(ErrorModelo::CotaInexistente(*id));
                }
            }
            Comando::CrearGuias(guias) => {
                if guias.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for g in guias {
                    if proyecto.guias.contains_key(&g.id)
                        || proyecto.cotas.contains_key(&IdCota(g.id.0))
                        || !vistos.insert(g.id)
                    {
                        return Err(ErrorModelo::AnotacionRepetida(g.id.0));
                    }
                    if !g.es_valida() {
                        return Err(ErrorModelo::GuiaInvalida(g.id));
                    }
                }
            }
            Comando::BorrarGuias(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.guias.contains_key(id)) {
                    return Err(ErrorModelo::GuiaInexistente(*id));
                }
            }
            Comando::CrearCargas(cargas) => {
                if cargas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for c in cargas {
                    if proyecto.cargas.contains_key(&c.id)
                        || proyecto.anclajes.contains_key(&IdAnclaje(c.id.0))
                        || !vistos.insert(c.id)
                    {
                        return Err(ErrorModelo::SimulacionRepetida(c.id.0));
                    }
                    validar_carga(proyecto, c)?;
                }
            }
            Comando::BorrarCargas(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.cargas.contains_key(id)) {
                    return Err(ErrorModelo::CargaInexistente(*id));
                }
            }
            Comando::ReemplazarCargas(cargas) => {
                if cargas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                for c in cargas {
                    if !proyecto.cargas.contains_key(&c.id) {
                        return Err(ErrorModelo::CargaInexistente(c.id));
                    }
                    validar_carga(proyecto, c)?;
                }
            }
            Comando::CrearAnclajes(anclajes) => {
                if anclajes.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for a in anclajes {
                    if proyecto.anclajes.contains_key(&a.id)
                        || proyecto.cargas.contains_key(&IdCarga(a.id.0))
                        || !vistos.insert(a.id)
                    {
                        return Err(ErrorModelo::SimulacionRepetida(a.id.0));
                    }
                    if !proyecto.piezas.contains_key(&a.pieza) {
                        return Err(ErrorModelo::PiezaInexistente(a.pieza));
                    }
                    if !a.es_valido() {
                        return Err(ErrorModelo::AnclajeInvalido(a.id));
                    }
                }
            }
            Comando::BorrarAnclajes(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.anclajes.contains_key(id)) {
                    return Err(ErrorModelo::AnclajeInexistente(*id));
                }
            }
            Comando::CrearTiradores(tiradores) => {
                if tiradores.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for t in tiradores {
                    if proyecto.tiradores.contains_key(&t.id) || !vistos.insert(t.id) {
                        return Err(ErrorModelo::TiradorRepetido(t.id));
                    }
                    validar_tirador(proyecto, t)?;
                }
            }
            Comando::BorrarTiradores(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.tiradores.contains_key(id)) {
                    return Err(ErrorModelo::TiradorInexistente(*id));
                }
            }
            Comando::ReemplazarTiradores(tiradores) => {
                if tiradores.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                for t in tiradores {
                    if !proyecto.tiradores.contains_key(&t.id) {
                        return Err(ErrorModelo::TiradorInexistente(t.id));
                    }
                    validar_tirador(proyecto, t)?;
                }
            }
            Comando::CambiarHabitacion(h) => {
                if h.as_ref().is_some_and(|h| !h.es_valida()) {
                    return Err(ErrorModelo::HabitacionInvalida);
                }
                if h.as_deref() == proyecto.habitacion.as_ref() {
                    return Err(ErrorModelo::Vacio);
                }
            }
            Comando::CambiarInstrucciones(pasos) => {
                if !crate::instrucciones::son_validas(pasos) {
                    return Err(ErrorModelo::InstruccionesInvalidas);
                }
                if *pasos == proyecto.instrucciones {
                    return Err(ErrorModelo::Vacio);
                }
            }
            Comando::CambiarReferencias(r) => {
                if *r == proyecto.referencias {
                    return Err(ErrorModelo::Vacio);
                }
            }
            Comando::CrearEtiquetas(etiquetas) => {
                if etiquetas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                let mut vistos = BTreeSet::new();
                for e in etiquetas {
                    if proyecto.etiquetas.contains_key(&e.id) || !vistos.insert(e.id) {
                        return Err(ErrorModelo::EtiquetaRepetida(e.id));
                    }
                    if e.nombre.trim().is_empty() {
                        return Err(ErrorModelo::EtiquetaSinNombre(e.id));
                    }
                }
            }
            Comando::BorrarEtiquetas(ids) => {
                if ids.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                if let Some(id) = ids.iter().find(|id| !proyecto.etiquetas.contains_key(id)) {
                    return Err(ErrorModelo::EtiquetaInexistente(*id));
                }
                if let Some(id) = ids
                    .iter()
                    .find(|id| proyecto.piezas_con_etiqueta(**id).next().is_some())
                {
                    return Err(ErrorModelo::EtiquetaEnUso(*id));
                }
            }
            Comando::ReemplazarEtiquetas(etiquetas) => {
                if etiquetas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                for e in etiquetas {
                    if !proyecto.etiquetas.contains_key(&e.id) {
                        return Err(ErrorModelo::EtiquetaInexistente(e.id));
                    }
                    if e.nombre.trim().is_empty() {
                        return Err(ErrorModelo::EtiquetaSinNombre(e.id));
                    }
                }
            }
            Comando::Lote(comandos) => {
                if comandos.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                // Cada paso depende del anterior: se valida sobre una copia.
                let mut copia = proyecto.clone();
                for c in comandos {
                    c.clone().aplicar(&mut copia)?;
                }
            }
        }
        Ok(())
    }

    fn aplicar_validado(self, proyecto: &mut Proyecto) -> Comando {
        match self {
            Comando::CrearPiezas(piezas) => {
                let ids = piezas.iter().map(|p| p.id).collect();
                for p in piezas {
                    proyecto.piezas.insert(p.id, p);
                }
                Comando::BorrarPiezas(ids)
            }
            Comando::BorrarPiezas(ids) => {
                let borradas = ids
                    .iter()
                    .filter_map(|id| proyecto.piezas.remove(id))
                    .collect();
                Comando::CrearPiezas(borradas)
            }
            Comando::ReemplazarPiezas(piezas) => {
                let anteriores = piezas
                    .into_iter()
                    .filter_map(|p| proyecto.piezas.insert(p.id, p))
                    .collect();
                Comando::ReemplazarPiezas(anteriores)
            }
            Comando::PonerMaterialPropio { id, material } => {
                let anterior = match material {
                    Some(m) => proyecto.materiales_propios.insert(id.clone(), m),
                    None => proyecto.materiales_propios.remove(&id),
                };
                Comando::PonerMaterialPropio {
                    id,
                    material: anterior,
                }
            }
            Comando::CrearGrupos(grupos) => {
                let ids = grupos.iter().map(|g| g.id).collect();
                for g in grupos {
                    proyecto.grupos.insert(g.id, g);
                }
                Comando::BorrarGrupos(ids)
            }
            Comando::BorrarGrupos(ids) => {
                let borrados = ids
                    .iter()
                    .filter_map(|id| proyecto.grupos.remove(id))
                    .collect();
                Comando::CrearGrupos(borrados)
            }
            Comando::ReemplazarGrupos(grupos) => {
                let anteriores = grupos
                    .into_iter()
                    .filter_map(|g| proyecto.grupos.insert(g.id, g))
                    .collect();
                Comando::ReemplazarGrupos(anteriores)
            }
            Comando::CrearUniones(uniones) => {
                let ids = uniones.iter().map(|u| u.id).collect();
                for u in uniones {
                    proyecto.uniones.insert(u.id, u);
                }
                Comando::BorrarUniones(ids)
            }
            Comando::BorrarUniones(ids) => {
                let borradas = ids
                    .iter()
                    .filter_map(|id| proyecto.uniones.remove(id))
                    .collect();
                Comando::CrearUniones(borradas)
            }
            Comando::ReemplazarUniones(uniones) => {
                let anteriores = uniones
                    .into_iter()
                    .filter_map(|u| proyecto.uniones.insert(u.id, u))
                    .collect();
                Comando::ReemplazarUniones(anteriores)
            }
            Comando::CambiarOpcionesDespiece(o) => Comando::CambiarOpcionesDespiece(
                std::mem::replace(&mut proyecto.opciones_despiece, o),
            ),
            Comando::CambiarPlanos(p) => {
                Comando::CambiarPlanos(Box::new(std::mem::replace(&mut proyecto.planos, *p)))
            }
            Comando::CrearCotas(cotas) => {
                let ids = cotas.iter().map(|c| c.id).collect();
                for c in cotas {
                    proyecto.cotas.insert(c.id, c);
                }
                Comando::BorrarCotas(ids)
            }
            Comando::BorrarCotas(ids) => {
                let borradas = ids
                    .iter()
                    .filter_map(|id| proyecto.cotas.remove(id))
                    .collect();
                Comando::CrearCotas(borradas)
            }
            Comando::CrearGuias(guias) => {
                let ids = guias.iter().map(|g| g.id).collect();
                for g in guias {
                    proyecto.guias.insert(g.id, g);
                }
                Comando::BorrarGuias(ids)
            }
            Comando::BorrarGuias(ids) => {
                let borradas = ids
                    .iter()
                    .filter_map(|id| proyecto.guias.remove(id))
                    .collect();
                Comando::CrearGuias(borradas)
            }
            Comando::CrearCargas(cargas) => {
                let ids = cargas.iter().map(|c| c.id).collect();
                for c in cargas {
                    proyecto.cargas.insert(c.id, c);
                }
                Comando::BorrarCargas(ids)
            }
            Comando::BorrarCargas(ids) => {
                let borradas = ids
                    .iter()
                    .filter_map(|id| proyecto.cargas.remove(id))
                    .collect();
                Comando::CrearCargas(borradas)
            }
            Comando::ReemplazarCargas(cargas) => {
                let anteriores = cargas
                    .into_iter()
                    .filter_map(|c| proyecto.cargas.insert(c.id, c))
                    .collect();
                Comando::ReemplazarCargas(anteriores)
            }
            Comando::CrearAnclajes(anclajes) => {
                let ids = anclajes.iter().map(|a| a.id).collect();
                for a in anclajes {
                    proyecto.anclajes.insert(a.id, a);
                }
                Comando::BorrarAnclajes(ids)
            }
            Comando::BorrarAnclajes(ids) => {
                let borrados = ids
                    .iter()
                    .filter_map(|id| proyecto.anclajes.remove(id))
                    .collect();
                Comando::CrearAnclajes(borrados)
            }
            Comando::CrearTiradores(tiradores) => {
                let ids = tiradores.iter().map(|t| t.id).collect();
                for t in tiradores {
                    proyecto.tiradores.insert(t.id, t);
                }
                Comando::BorrarTiradores(ids)
            }
            Comando::BorrarTiradores(ids) => {
                let borrados = ids
                    .iter()
                    .filter_map(|id| proyecto.tiradores.remove(id))
                    .collect();
                Comando::CrearTiradores(borrados)
            }
            Comando::ReemplazarTiradores(tiradores) => {
                let anteriores = tiradores
                    .into_iter()
                    .filter_map(|t| proyecto.tiradores.insert(t.id, t))
                    .collect();
                Comando::ReemplazarTiradores(anteriores)
            }
            Comando::CambiarHabitacion(h) => {
                let anterior = std::mem::replace(&mut proyecto.habitacion, h.map(|h| *h));
                Comando::CambiarHabitacion(anterior.map(Box::new))
            }
            Comando::CambiarInstrucciones(pasos) => {
                Comando::CambiarInstrucciones(std::mem::replace(&mut proyecto.instrucciones, pasos))
            }
            Comando::CambiarReferencias(r) => {
                Comando::CambiarReferencias(std::mem::replace(&mut proyecto.referencias, r))
            }
            Comando::CrearEtiquetas(etiquetas) => {
                let ids = etiquetas.iter().map(|e| e.id).collect();
                for e in etiquetas {
                    proyecto.etiquetas.insert(e.id, e);
                }
                Comando::BorrarEtiquetas(ids)
            }
            Comando::BorrarEtiquetas(ids) => {
                let borradas = ids
                    .iter()
                    .filter_map(|id| proyecto.etiquetas.remove(id))
                    .collect();
                Comando::CrearEtiquetas(borradas)
            }
            Comando::ReemplazarEtiquetas(etiquetas) => {
                let anteriores = etiquetas
                    .into_iter()
                    .filter_map(|e| proyecto.etiquetas.insert(e.id, e))
                    .collect();
                Comando::ReemplazarEtiquetas(anteriores)
            }
            Comando::Lote(comandos) => {
                let mut inversos: Vec<Comando> = comandos
                    .into_iter()
                    .map(|c| c.aplicar_validado(proyecto))
                    .collect();
                inversos.reverse();
                Comando::Lote(inversos)
            }
        }
    }
}

/// Un tirador tiene que estar sobre una pieza que exista, con medidas válidas.
fn validar_tirador(proyecto: &Proyecto, t: &Tirador) -> Result<(), ErrorModelo> {
    if !proyecto.piezas.contains_key(&t.pieza) {
        return Err(ErrorModelo::PiezaInexistente(t.pieza));
    }
    if !t.es_valido() {
        return Err(ErrorModelo::TiradorInvalido(t.id));
    }
    Ok(())
}

/// Una carga tiene que estar sobre una pieza que exista, con un peso válido.
fn validar_carga(proyecto: &Proyecto, c: &Carga) -> Result<(), ErrorModelo> {
    if !proyecto.piezas.contains_key(&c.pieza) {
        return Err(ErrorModelo::PiezaInexistente(c.pieza));
    }
    if !c.es_valida() {
        return Err(ErrorModelo::CargaInvalida(c.id));
    }
    Ok(())
}

/// Una unión tiene que unir dos piezas distintas que existan, con medidas válidas.
fn validar_union(proyecto: &Proyecto, u: &Union) -> Result<(), ErrorModelo> {
    if let Some(id) = u.piezas.iter().find(|id| !proyecto.piezas.contains_key(id)) {
        return Err(ErrorModelo::PiezaInexistente(*id));
    }
    if u.piezas[0] == u.piezas[1] || !u.es_valida() {
        return Err(ErrorModelo::UnionInvalida(u.id));
    }
    Ok(())
}

/// Las piezas de los grupos tienen que existir, el grupo no puede estar vacío y ninguna
/// pieza puede quedar en dos grupos (contando los que ya están en el proyecto y no se
/// reemplazan).
fn validar_piezas_de_grupos(proyecto: &Proyecto, grupos: &[Grupo]) -> Result<(), ErrorModelo> {
    let reemplazados: BTreeSet<IdGrupo> = grupos.iter().map(|g| g.id).collect();
    let mut usadas: BTreeSet<IdPieza> = proyecto
        .grupos
        .values()
        .filter(|g| !reemplazados.contains(&g.id))
        .flat_map(|g| g.piezas.iter().copied())
        .collect();
    for g in grupos {
        if g.piezas.is_empty() {
            return Err(ErrorModelo::GrupoVacio(g.id));
        }
        for id in &g.piezas {
            if !proyecto.piezas.contains_key(id) {
                return Err(ErrorModelo::PiezaInexistente(*id));
            }
            if !usadas.insert(*id) {
                return Err(ErrorModelo::PiezaEnDosGrupos(*id));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::Movimiento;
    use glam::DVec3;

    use super::*;
    use crate::cota::Ancla;
    use crate::material::IdMaterial;

    fn tabla(p: &mut Proyecto, x: f64) -> Pieza {
        let id = p.reservar_id();
        Pieza::desde_caja(
            id,
            DVec3::new(x, 0.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    /// Aplica el comando, revisa el resultado con `revisar`, aplica el inverso y comprueba
    /// que el proyecto volvió exactamente a como estaba; después rehace y compara.
    fn ida_y_vuelta(p: &mut Proyecto, c: Comando, revisar: impl Fn(&Proyecto)) {
        let antes = p.clone();
        let inverso = match c.aplicar(p) {
            Ok(i) => i,
            Err(e) => panic!("no se aplicó: {e}"),
        };
        revisar(p);
        let despues = p.clone();
        let rehacer = match inverso.aplicar(p) {
            Ok(r) => r,
            Err(e) => panic!("no se deshizo: {e}"),
        };
        assert_eq!(p.piezas, antes.piezas, "deshacer no dejó todo como estaba");
        if let Err(e) = rehacer.aplicar(p) {
            panic!("no se rehízo: {e}");
        }
        assert_eq!(p.piezas, despues.piezas, "rehacer no dio lo mismo");
    }

    #[test]
    fn crear_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let b = tabla(&mut p, 700.0);
        ida_y_vuelta(&mut p, Comando::CrearPiezas(vec![a, b]), |p| {
            assert_eq!(p.piezas.len(), 2)
        });
    }

    #[test]
    fn borrar_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let b = tabla(&mut p, 700.0);
        let (ia, ib) = (a.id, b.id);
        if let Err(e) = Comando::CrearPiezas(vec![a, b]).aplicar(&mut p) {
            panic!("{e}");
        }
        ida_y_vuelta(&mut p, Comando::BorrarPiezas(vec![ia]), |p| {
            assert!(p.pieza(ia).is_none());
            assert!(p.pieza(ib).is_some());
        });
    }

    #[test]
    fn mover_y_cambiar_propiedades_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let id = a.id;
        if let Err(e) = Comando::CrearPiezas(vec![a.clone()]).aplicar(&mut p) {
            panic!("{e}");
        }
        let mut cambiada = a;
        cambiada.transformacion.posicion += DVec3::new(10.0, 20.0, 30.0);
        cambiada.medidas.espesor = 25.0;
        cambiada.nombre = "Tapa".into();
        ida_y_vuelta(&mut p, Comando::ReemplazarPiezas(vec![cambiada]), |p| {
            let x = p.pieza(id).unwrap_or_else(|| panic!("existe"));
            assert_eq!(x.medidas.espesor, 25.0);
            assert_eq!(x.nombre, "Tapa");
        });
    }

    #[test]
    fn un_lote_se_deshace_entero_y_en_orden() {
        // Crear una pieza y después moverla, como un solo paso.
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let id = a.id;
        let mut movida = a.clone();
        movida.transformacion.posicion.z = 500.0;
        let lote = Comando::Lote(vec![
            Comando::CrearPiezas(vec![a]),
            Comando::ReemplazarPiezas(vec![movida]),
        ]);
        ida_y_vuelta(&mut p, lote, |p| {
            let x = p.pieza(id).unwrap_or_else(|| panic!("existe"));
            assert_eq!(x.transformacion.posicion.z, 500.0);
        });
        assert_eq!(p.piezas.len(), 1);
    }

    #[test]
    fn un_comando_invalido_no_cambia_nada() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let mut mala = tabla(&mut p, 0.0);
        mala.medidas.ancho = 0.0;
        let antes = p.clone();
        // El lote falla en el segundo paso: tampoco se aplica el primero.
        let r = Comando::Lote(vec![
            Comando::CrearPiezas(vec![a]),
            Comando::CrearPiezas(vec![mala.clone()]),
        ])
        .aplicar(&mut p);
        assert_eq!(r, Err(ErrorModelo::MedidasInvalidas(mala.id)));
        assert_eq!(p, antes);

        assert_eq!(
            Comando::BorrarPiezas(vec![IdPieza(99)]).aplicar(&mut p),
            Err(ErrorModelo::PiezaInexistente(IdPieza(99)))
        );
        assert_eq!(
            Comando::BorrarPiezas(vec![]).aplicar(&mut p),
            Err(ErrorModelo::Vacio)
        );
    }

    fn grupo(p: &mut Proyecto, piezas: Vec<IdPieza>) -> Grupo {
        Grupo {
            id: p.reservar_id_grupo(),
            nombre: "Grupo".into(),
            piezas,
            componente: None,
            transformacion: crate::pieza::Transformacion::default(),
        }
    }

    #[test]
    fn material_propio_ida_y_vuelta_y_en_uso() {
        let catalogo = crate::material::Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let base = catalogo
            .get(&IdMaterial::from("melamina"))
            .unwrap_or_else(|| panic!("hay melamina"));
        let id = IdMaterial::from("propio_1");
        let propio = base.renombrado(id.clone(), "Melamina gris".into());
        let mut p = Proyecto::nuevo();
        ida_y_vuelta(
            &mut p,
            Comando::PonerMaterialPropio {
                id: id.clone(),
                material: Some(propio.clone()),
            },
            |p| assert!(p.materiales_propios.contains_key(&id)),
        );
        assert!(p.materiales_propios.contains_key(&id));
        // Con una pieza que lo usa, no se puede sacar.
        let mut t = tabla(&mut p, 0.0);
        t.material = id.clone();
        if let Err(e) = Comando::CrearPiezas(vec![t]).aplicar(&mut p) {
            panic!("{e}");
        }
        assert_eq!(
            Comando::PonerMaterialPropio {
                id: id.clone(),
                material: None
            }
            .aplicar(&mut p),
            Err(ErrorModelo::MaterialEnUso(id.clone()))
        );
        // Un material con otro id no entra.
        assert!(
            Comando::PonerMaterialPropio {
                id: IdMaterial::from("otro"),
                material: Some(propio)
            }
            .aplicar(&mut p)
            .is_err()
        );
    }

    #[test]
    fn agrupar_desagrupar_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let b = tabla(&mut p, 700.0);
        let (ia, ib) = (a.id, b.id);
        if let Err(e) = Comando::CrearPiezas(vec![a, b]).aplicar(&mut p) {
            panic!("{e}");
        }
        let g = grupo(&mut p, vec![ia, ib]);
        let id_g = g.id;
        ida_y_vuelta(&mut p, Comando::CrearGrupos(vec![g]), |p| {
            assert_eq!(p.grupo_de(ia).map(|g| g.id), Some(id_g));
        });
        assert_eq!(p.grupos.len(), 1);
        ida_y_vuelta(&mut p, Comando::BorrarGrupos(vec![id_g]), |p| {
            assert!(p.grupo_de(ia).is_none());
        });
    }

    #[test]
    fn una_pieza_no_puede_estar_en_dos_grupos_ni_borrarse_si_esta_en_uno() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let ia = a.id;
        if let Err(e) = Comando::CrearPiezas(vec![a]).aplicar(&mut p) {
            panic!("{e}");
        }
        let g1 = grupo(&mut p, vec![ia]);
        let g2 = grupo(&mut p, vec![ia]);
        assert_eq!(
            Comando::CrearGrupos(vec![g1.clone(), g2]).aplicar(&mut p),
            Err(ErrorModelo::PiezaEnDosGrupos(ia))
        );
        if let Err(e) = Comando::CrearGrupos(vec![g1.clone()]).aplicar(&mut p) {
            panic!("{e}");
        }
        assert_eq!(
            Comando::BorrarPiezas(vec![ia]).aplicar(&mut p),
            Err(ErrorModelo::PiezaEnGrupo(ia))
        );
        // Borrar el grupo y la pieza en un lote sí se puede.
        let r = Comando::Lote(vec![
            Comando::BorrarGrupos(vec![g1.id]),
            Comando::BorrarPiezas(vec![ia]),
        ])
        .aplicar(&mut p);
        assert!(r.is_ok());
        assert!(p.piezas.is_empty() && p.grupos.is_empty());
    }

    #[test]
    fn no_se_puede_crear_dos_veces_el_mismo_id() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        assert_eq!(
            Comando::CrearPiezas(vec![a.clone(), a.clone()]).aplicar(&mut p),
            Err(ErrorModelo::IdRepetido(a.id))
        );
    }

    fn tarugos(p: &mut Proyecto, a: IdPieza, b: IdPieza) -> Union {
        Union {
            id: p.reservar_id_union(),
            piezas: [a, b],
            parametros: crate::union::Parametros::Tarugos {
                cantidad: 3,
                diametro: 8.0,
                largo: 35.0,
                margen: 32.0,
                profundidad_base: 12.0,
                holgura: 1.0,
            },
            posiciones: None,
        }
    }

    #[test]
    fn uniones_ida_y_vuelta_y_piezas_unidas_no_se_borran_solas() {
        let mut p = Proyecto::nuevo();
        let (a, b) = (tabla(&mut p, 0.0), tabla(&mut p, 700.0));
        let (ia, ib) = (a.id, b.id);
        if let Err(e) = Comando::CrearPiezas(vec![a, b]).aplicar(&mut p) {
            panic!("{e}");
        }
        let u = tarugos(&mut p, ia, ib);
        let iu = u.id;
        let antes = p.clone();
        let inverso = Comando::CrearUniones(vec![u.clone()])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.uniones_de(ia).count(), 1);
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p, antes);
        Comando::CrearUniones(vec![u.clone()])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));

        // Una pieza unida no se puede borrar sola; con un lote que borra antes la unión, sí.
        assert_eq!(
            Comando::BorrarPiezas(vec![ia]).aplicar(&mut p),
            Err(ErrorModelo::PiezaConUniones(ia))
        );
        let con_union = p.clone();
        let inverso = Comando::Lote(vec![
            Comando::BorrarUniones(vec![iu]),
            Comando::BorrarPiezas(vec![ia]),
        ])
        .aplicar(&mut p)
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(p.uniones.is_empty() && p.pieza(ia).is_none());
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p, con_union);

        // Cambiar las medidas y deshacer.
        let mut cambiada = u;
        if let crate::union::Parametros::Tarugos { cantidad, .. } = &mut cambiada.parametros {
            *cantidad = 4;
        }
        let inverso = Comando::ReemplazarUniones(vec![cambiada])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.uniones[&iu].parametros.cantidad(), 4);
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p, con_union);
    }

    #[test]
    fn una_union_invalida_no_entra() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let ia = a.id;
        if let Err(e) = Comando::CrearPiezas(vec![a]).aplicar(&mut p) {
            panic!("{e}");
        }
        let consigo_misma = tarugos(&mut p, ia, ia);
        let id = consigo_misma.id;
        assert_eq!(
            Comando::CrearUniones(vec![consigo_misma]).aplicar(&mut p),
            Err(ErrorModelo::UnionInvalida(id))
        );
        let con_fantasma = tarugos(&mut p, ia, IdPieza(999));
        assert_eq!(
            Comando::CrearUniones(vec![con_fantasma]).aplicar(&mut p),
            Err(ErrorModelo::PiezaInexistente(IdPieza(999)))
        );
    }

    #[test]
    fn cambiar_opciones_del_despiece_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let nuevas = OpcionesDespiece {
            sobremedida_largo_mm: Some(30.0),
            ..OpcionesDespiece::default()
        };
        let inverso = Comando::CambiarOpcionesDespiece(nuevas.clone())
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.opciones_despiece, nuevas);
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.opciones_despiece, OpcionesDespiece::default());

        // Las mismas que ya hay no cambian nada; una negativa no vale.
        assert_eq!(
            Comando::CambiarOpcionesDespiece(OpcionesDespiece::default()).aplicar(&mut p),
            Err(ErrorModelo::Vacio)
        );
        let negativa = OpcionesDespiece {
            hoja_placa_mm: Some(-1.0),
            ..OpcionesDespiece::default()
        };
        assert_eq!(
            Comando::CambiarOpcionesDespiece(negativa).aplicar(&mut p),
            Err(ErrorModelo::OpcionesInvalidas)
        );
    }

    #[test]
    fn tiradores_ida_y_vuelta() {
        use crate::tirador::{TipoTirador, Tirador};
        use glam::DVec3;
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let ia = a.id;
        if let Err(e) = Comando::CrearPiezas(vec![a]).aplicar(&mut p) {
            panic!("{e}");
        }
        let vacio = p.clone();
        let t = Tirador {
            id: p.reservar_id_tirador(),
            pieza: ia,
            modelo: "barra".into(),
            tipo: TipoTirador::Barra,
            entre_agujeros: 128.0,
            largo: 148.0,
            sobresale: 35.0,
            diametro: 12.0,
            centro: DVec3::new(100.0, 50.0, 18.0),
            normal: DVec3::Z,
            direccion: DVec3::X,
        };
        let inverso = Comando::CrearTiradores(vec![t.clone()])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.tiradores.len(), 1);
        // La pieza no se puede borrar mientras tenga el tirador.
        assert_eq!(
            Comando::BorrarPiezas(vec![ia]).aplicar(&mut p),
            Err(ErrorModelo::PiezaConTiradores(ia))
        );
        // Moverlo y deshacer.
        let mut movido = t.clone();
        movido.centro.x = 200.0;
        let vuelta = Comando::ReemplazarTiradores(vec![movido])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.tiradores[&t.id].centro.x, 200.0);
        vuelta.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.tiradores[&t.id], t);
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.tiradores, vacio.tiradores);
        // Uno inválido no entra.
        let mut malo = t;
        malo.diametro = 0.0;
        assert_eq!(
            Comando::CrearTiradores(vec![malo.clone()]).aplicar(&mut p),
            Err(ErrorModelo::TiradorInvalido(malo.id))
        );
    }

    #[test]
    fn cargas_y_anclajes_ida_y_vuelta() {
        use crate::carga::{Anclaje, Carga, TipoCarga};
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let ia = a.id;
        Comando::CrearPiezas(vec![a])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        let carga = Carga {
            id: p.reservar_id_carga(),
            pieza: ia,
            tipo: TipoCarga::Distribuida { kg: 25.0 },
            sostenida: true,
            nombre: "Libros".to_owned(),
        };
        let anclaje = Anclaje {
            id: p.reservar_id_anclaje(),
            pieza: ia,
            local: DVec3::new(300.0, 400.0, 18.0),
        };
        // Comparten el contador: los ids no se pisan.
        assert_ne!(carga.id.0, anclaje.id.0);
        let antes = p.clone();
        let inverso = Comando::Lote(vec![
            Comando::CrearCargas(vec![carga.clone()]),
            Comando::CrearAnclajes(vec![anclaje]),
        ])
        .aplicar(&mut p)
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((p.cargas.len(), p.anclajes.len()), (1, 1));

        // Cambiar el peso y deshacerlo.
        let mut mas = carga.clone();
        mas.tipo = TipoCarga::Distribuida { kg: 40.0 };
        let deshacer = Comando::ReemplazarCargas(vec![mas])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.cargas.get(&carga.id).map(Carga::kg), Some(40.0));
        deshacer.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.cargas.get(&carga.id).map(Carga::kg), Some(25.0));

        // Una pieza con cargas no se borra sola.
        assert_eq!(
            Comando::BorrarPiezas(vec![ia]).aplicar(&mut p),
            Err(ErrorModelo::PiezaConCargas(ia))
        );
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p, antes);

        // Un peso de 0 o negativo no vale.
        let mut nada = carga;
        nada.tipo = TipoCarga::Puntual {
            kg: 0.0,
            local: DVec3::ZERO,
        };
        assert_eq!(
            Comando::CrearCargas(vec![nada.clone()]).aplicar(&mut p),
            Err(ErrorModelo::CargaInvalida(nada.id))
        );
    }

    #[test]
    fn cotas_y_guias_ida_y_vuelta() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let ia = a.id;
        Comando::CrearPiezas(vec![a])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        let cota = Cota {
            id: p.reservar_id_cota(),
            a: Ancla::EnPieza {
                pieza: ia,
                local: DVec3::ZERO,
            },
            b: Ancla::Libre(DVec3::new(600.0, 0.0, 0.0)),
            desplazamiento: DVec3::new(0.0, -50.0, 0.0),
        };
        let guia = Guia::nueva(p.reservar_id_guia(), DVec3::new(0.0, 0.0, 340.0), DVec3::X)
            .unwrap_or_else(|| panic!("guía válida"));
        // Cotas y guías comparten el contador: los ids no se pisan.
        assert_ne!(cota.id.0, guia.id.0);
        let antes = p.clone();
        let inverso = Comando::Lote(vec![
            Comando::CrearCotas(vec![cota]),
            Comando::CrearGuias(vec![guia]),
        ])
        .aplicar(&mut p)
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((p.cotas.len(), p.guias.len()), (1, 1));
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p, antes);

        // Una cota que mide 0 o que apunta a una pieza que no existe no se crea.
        let mut cero = cota;
        cero.b = Ancla::Libre(DVec3::ZERO);
        assert_eq!(
            Comando::CrearCotas(vec![cero]).aplicar(&mut p),
            Err(ErrorModelo::CotaInvalida(cota.id))
        );
        let mut huerfana = cota;
        huerfana.a = Ancla::EnPieza {
            pieza: IdPieza(99),
            local: DVec3::ZERO,
        };
        assert_eq!(
            Comando::CrearCotas(vec![huerfana]).aplicar(&mut p),
            Err(ErrorModelo::PiezaInexistente(IdPieza(99)))
        );

        // Una pieza con cotas no se borra sola; con un lote que borra antes la cota, sí.
        Comando::CrearCotas(vec![cota])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            Comando::BorrarPiezas(vec![ia]).aplicar(&mut p),
            Err(ErrorModelo::PiezaConCotas(ia))
        );
        let deshacer = Comando::Lote(vec![
            Comando::BorrarCotas(vec![cota.id]),
            Comando::BorrarPiezas(vec![ia]),
        ])
        .aplicar(&mut p)
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(p.piezas.is_empty() && p.cotas.is_empty());
        deshacer.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.cotas.len(), 1);
        assert_eq!(p.piezas.len(), 1);
    }

    #[test]
    fn cambiar_los_planos_y_deshacer() {
        let mut p = Proyecto::nuevo();
        let mut nuevos = p.planos.clone();
        nuevos.formato = "A4".into();
        nuevos.rotulo.alumno = "Juana".into();
        let inverso = Comando::CambiarPlanos(Box::new(nuevos.clone()))
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.planos, nuevos);
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.planos, Planos::default());
        // Un formato que no existe no se acepta.
        let mut malo = nuevos;
        malo.formato = "A0".into();
        assert_eq!(
            Comando::CambiarPlanos(Box::new(malo)).aplicar(&mut p),
            Err(ErrorModelo::PlanosInvalidos)
        );
    }

    #[test]
    fn etiquetas_que_ocultan_piezas_y_se_deshacen() {
        let mut p = Proyecto::nuevo();
        let mut a = tabla(&mut p, 0.0);
        let b = tabla(&mut p, 500.0);
        let e = Etiqueta {
            id: p.reservar_id_etiqueta(),
            nombre: "Puertas".into(),
            visible: true,
        };
        a.etiqueta = Some(e.id);
        let ia = a.id;
        let crear = Comando::Lote(vec![
            Comando::CrearEtiquetas(vec![e.clone()]),
            Comando::CrearPiezas(vec![a, b]),
        ]);
        if let Err(err) = crear.aplicar(&mut p) {
            panic!("{err}");
        }
        assert_eq!(p.piezas_visibles().count(), 2);

        // Apagar la etiqueta oculta solo su pieza, y se deshace.
        let antes = p.clone();
        let apagada = Etiqueta {
            visible: false,
            ..e.clone()
        };
        let inverso = Comando::ReemplazarEtiquetas(vec![apagada])
            .aplicar(&mut p)
            .unwrap_or_else(|err| panic!("{err}"));
        let visibles: Vec<IdPieza> = p.piezas_visibles().map(|x| x.id).collect();
        assert!(!visibles.contains(&ia));
        assert_eq!(visibles.len(), 1);
        inverso
            .aplicar(&mut p)
            .unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(p, antes);

        // No se borra mientras una pieza la use, ni se crea sin nombre.
        assert_eq!(
            Comando::BorrarEtiquetas(vec![e.id]).aplicar(&mut p),
            Err(ErrorModelo::EtiquetaEnUso(e.id))
        );
        let sin_nombre = Etiqueta {
            id: p.reservar_id_etiqueta(),
            nombre: "  ".into(),
            visible: true,
        };
        assert_eq!(
            Comando::CrearEtiquetas(vec![sin_nombre.clone()]).aplicar(&mut p),
            Err(ErrorModelo::EtiquetaSinNombre(sin_nombre.id))
        );
    }

    #[test]
    fn una_etiqueta_vieja_sin_visible_se_ve() {
        // Los archivos anteriores no guardaban `visible`: tiene que leerse como visible.
        let e: Etiqueta = serde_json::from_str(r#"{"id":1,"nombre":"Cajones"}"#)
            .unwrap_or_else(|err| panic!("{err}"));
        assert!(e.visible);
    }

    #[test]
    fn la_habitacion_se_pone_y_se_deshace() {
        use crate::habitacion::Habitacion;
        let mut p = Proyecto::nuevo();
        let h = Habitacion::alrededor(None);
        let inverso = Comando::CambiarHabitacion(Some(Box::new(h.clone())))
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.habitacion.as_ref(), Some(&h));
        inverso.aplicar(&mut p).unwrap_or_else(|e| panic!("{e}"));
        assert!(p.habitacion.is_none());
        let mala = Habitacion { alto: 0.0, ..h };
        assert_eq!(
            Comando::CambiarHabitacion(Some(Box::new(mala))).aplicar(&mut p),
            Err(ErrorModelo::HabitacionInvalida)
        );
    }

    #[test]
    fn una_pieza_bloqueada_no_se_mueve_ni_se_borra() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        let id = a.id;
        Comando::CrearPiezas(vec![a.clone()])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        // Bloquear es un cambio más (se deshace).
        let bloqueada = Pieza {
            bloqueada: true,
            ..a.clone()
        };
        Comando::ReemplazarPiezas(vec![bloqueada.clone()])
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e}"));
        let movida = Movimiento::traslacion(DVec3::X * 10.0).aplicar(&bloqueada);
        assert_eq!(
            Comando::ReemplazarPiezas(vec![movida]).aplicar(&mut p),
            Err(ErrorModelo::PiezaBloqueada(id))
        );
        assert_eq!(
            Comando::BorrarPiezas(vec![id]).aplicar(&mut p),
            Err(ErrorModelo::PiezaBloqueada(id))
        );
        // Ocultarla o renombrarla sí.
        let oculta = Pieza {
            oculta: true,
            nombre: "Lateral".into(),
            ..bloqueada.clone()
        };
        assert!(
            Comando::ReemplazarPiezas(vec![oculta])
                .aplicar(&mut p)
                .is_ok()
        );
        // Desbloquear y mover en el mismo paso, no: primero se desbloquea.
        let suelta = Pieza {
            bloqueada: false,
            ..bloqueada
        };
        assert!(
            Comando::ReemplazarPiezas(vec![suelta.clone()])
                .aplicar(&mut p)
                .is_ok()
        );
        let movida = Movimiento::traslacion(DVec3::X * 10.0).aplicar(&suelta);
        assert!(
            Comando::ReemplazarPiezas(vec![movida])
                .aplicar(&mut p)
                .is_ok()
        );
    }
}
