//! Operaciones de edición que arman comandos teniendo en cuenta los grupos y componentes:
//! borrar, crear, mover, copiar, ocultar, agrupar.
//!
//! Reglas:
//! - Mover un grupo entero mueve también su marco.
//! - Adentro de un grupo abierto, lo que se crea o se copia queda en el grupo.
//! - Adentro de un componente abierto, crear, borrar, mover o rotar una pieza cambia la
//!   pieza que le corresponde en todas las copias del componente.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;
use nucleo::grupo::{a_marco, desde_marco, propagar_a_instancias};
use nucleo::{
    Comando, Grupo, IdAnclaje, IdCarga, IdCota, IdMaterial, IdPieza, IdUnion, Material, Movimiento,
    Pieza, Transformacion, Union,
};

use super::Documento;
use crate::cadenas as t;

impl Documento {
    /// Borra la selección. Las piezas salen de sus grupos; un grupo que queda vacío se borra.
    pub fn borrar_seleccion(&mut self) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let elegidas: Vec<IdPieza> = self.seleccion.iter().copied().collect();
        if self.avisar_si_bloqueadas(&elegidas) {
            return;
        }
        let mut ids: BTreeSet<IdPieza> = elegidas.into_iter().collect();
        // En un componente abierto, se borra la pieza correspondiente de cada copia.
        if let Some(g) = self.grupo_abierto()
            && let Some(componente) = g.componente
        {
            let indices: Vec<usize> = g
                .piezas
                .iter()
                .enumerate()
                .filter(|(_, id)| ids.contains(id))
                .map(|(k, _)| k)
                .collect();
            for otra in self.proyecto.instancias(componente) {
                ids.extend(indices.iter().filter_map(|k| otra.piezas.get(*k)));
            }
        }
        let mut comandos = Vec::new();
        let mut borrar_grupos = Vec::new();
        let mut reemplazar_grupos = Vec::new();
        for g in self.proyecto.grupos.values() {
            if !g.piezas.iter().any(|id| ids.contains(id)) {
                continue;
            }
            let quedan: Vec<IdPieza> = g
                .piezas
                .iter()
                .copied()
                .filter(|id| !ids.contains(id))
                .collect();
            if quedan.is_empty() {
                borrar_grupos.push(g.id);
            } else {
                reemplazar_grupos.push(Grupo {
                    piezas: quedan,
                    ..g.clone()
                });
            }
        }
        if !borrar_grupos.is_empty() {
            comandos.push(Comando::BorrarGrupos(borrar_grupos));
        }
        if !reemplazar_grupos.is_empty() {
            comandos.push(Comando::ReemplazarGrupos(reemplazar_grupos));
        }
        // Las uniones de las piezas borradas se van con ellas (primero, porque una pieza con
        // uniones no se puede borrar).
        let uniones: Vec<IdUnion> = self
            .proyecto
            .uniones
            .values()
            .filter(|u| u.piezas.iter().any(|id| ids.contains(id)))
            .map(|u| u.id)
            .collect();
        if !uniones.is_empty() {
            comandos.insert(0, Comando::BorrarUniones(uniones));
        }
        // Lo mismo con las cotas ancladas a ellas.
        let cotas: Vec<IdCota> = self
            .proyecto
            .cotas
            .values()
            .filter(|c| c.piezas().any(|id| ids.contains(&id)))
            .map(|c| c.id)
            .collect();
        if !cotas.is_empty() {
            comandos.insert(0, Comando::BorrarCotas(cotas));
        }
        // Y con las cargas y los anclajes.
        let cargas: Vec<IdCarga> = self
            .proyecto
            .cargas
            .values()
            .filter(|c| ids.contains(&c.pieza))
            .map(|c| c.id)
            .collect();
        if !cargas.is_empty() {
            comandos.insert(0, Comando::BorrarCargas(cargas));
        }
        let anclajes: Vec<IdAnclaje> = self
            .proyecto
            .anclajes
            .values()
            .filter(|a| ids.contains(&a.pieza))
            .map(|a| a.id)
            .collect();
        if !anclajes.is_empty() {
            comandos.insert(0, Comando::BorrarAnclajes(anclajes));
        }
        // Y con los tiradores.
        let tiradores: Vec<nucleo::IdTirador> = self
            .proyecto
            .tiradores
            .values()
            .filter(|t| ids.contains(&t.pieza))
            .map(|t| t.id)
            .collect();
        if !tiradores.is_empty() {
            comandos.insert(0, Comando::BorrarTiradores(tiradores));
        }
        comandos.push(Comando::BorrarPiezas(ids.into_iter().collect()));
        self.ejecutar(lote(comandos), t::ACCION_BORRAR);
    }

    /// Crea piezas nuevas. Con un grupo abierto, quedan en el grupo (y, si es un componente,
    /// aparecen en todas sus copias).
    pub fn crear_piezas(&mut self, piezas: Vec<Pieza>, descripcion: &str) -> bool {
        let Some(abierto) = self.grupo_abierto().cloned() else {
            return self.ejecutar(Comando::CrearPiezas(piezas), descripcion);
        };
        let mut todas = piezas.clone();
        let mut grupos = vec![Grupo {
            piezas: abierto
                .piezas
                .iter()
                .copied()
                .chain(piezas.iter().map(|p| p.id))
                .collect(),
            ..abierto.clone()
        }];
        if let Some(componente) = abierto.componente {
            let otras: Vec<Grupo> = self
                .proyecto
                .instancias(componente)
                .filter(|g| g.id != abierto.id)
                .cloned()
                .collect();
            for mut otra in otras {
                for p in &piezas {
                    let mut copia = p.clone();
                    copia.id = self.proyecto.reservar_id();
                    let local = a_marco(&abierto.transformacion, &p.transformacion);
                    copia.transformacion = desde_marco(&otra.transformacion, &local);
                    otra.piezas.push(copia.id);
                    todas.push(copia);
                }
                grupos.push(otra);
            }
        }
        self.ejecutar(
            Comando::Lote(vec![
                Comando::CrearPiezas(todas),
                Comando::ReemplazarGrupos(grupos),
            ]),
            descripcion,
        )
    }

    /// Cambia propiedades de piezas (medidas, material, veta, nombre…). Una pieza de un
    /// componente arrastra a sus pares de las otras copias.
    pub fn editar_piezas(&mut self, piezas: Vec<Pieza>, descripcion: &str) -> bool {
        let mut todas: BTreeMap<IdPieza, Pieza> = BTreeMap::new();
        for p in &piezas {
            for q in propagar_a_instancias(&self.proyecto, p) {
                todas.insert(q.id, q);
            }
        }
        // Las editadas a mano ganan sobre lo propagado (si se editan dos copias a la vez).
        for p in piezas {
            todas.insert(p.id, p);
        }
        // Una bloqueada no cambia de lugar ni de medidas (tampoco por ser copia de otra).
        let bloqueadas: Vec<IdPieza> = todas
            .values()
            .filter(|p| {
                self.proyecto.pieza(p.id).is_some_and(|antes| {
                    antes.bloqueada
                        && p.bloqueada
                        && (antes.transformacion != p.transformacion || antes.medidas != p.medidas)
                })
            })
            .map(|p| p.id)
            .collect();
        if self.avisar_si_bloqueadas(&bloqueadas) {
            return false;
        }
        self.ejecutar(
            Comando::ReemplazarPiezas(todas.into_values().collect()),
            descripcion,
        )
    }

    /// Cambia el nombre de un grupo o componente.
    pub fn renombrar_grupo(&mut self, id: nucleo::IdGrupo, nombre: String) -> bool {
        let Some(g) = self.proyecto.grupos.get(&id) else {
            return false;
        };
        let grupo = Grupo {
            nombre,
            ..g.clone()
        };
        self.ejecutar(Comando::ReemplazarGrupos(vec![grupo]), t::ACCION_RENOMBRAR)
    }

    // --- Materiales propios ---

    /// Duplica un material para poder editarlo. Devuelve el id del nuevo.
    pub fn duplicar_material(&mut self, id: &IdMaterial) -> Option<IdMaterial> {
        let base = self.material(id)?.clone();
        let mut n = 1;
        let nuevo = loop {
            let candidato = IdMaterial(format!("propio_{n}"));
            if self.material(&candidato).is_none() {
                break candidato;
            }
            n += 1;
        };
        let nombre = format!("{} ({})", base.nombre(), t::MATERIAL_COPIA);
        let material = base.renombrado(nuevo.clone(), nombre);
        self.ejecutar(
            Comando::PonerMaterialPropio {
                id: nuevo.clone(),
                material: Some(material),
            },
            t::ACCION_DUPLICAR_MATERIAL,
        )
        .then_some(nuevo)
    }

    /// Guarda los cambios de un material propio.
    pub fn editar_material(&mut self, material: Material) -> bool {
        let id = material.id().clone();
        self.ejecutar(
            Comando::PonerMaterialPropio {
                id,
                material: Some(material),
            },
            t::ACCION_EDITAR_MATERIAL,
        )
    }

    /// Borra un material propio (si ninguna pieza lo usa).
    pub fn borrar_material(&mut self, id: &IdMaterial) -> bool {
        self.ejecutar(
            Comando::PonerMaterialPropio {
                id: id.clone(),
                material: None,
            },
            t::ACCION_BORRAR_MATERIAL,
        )
    }

    /// El comando que mueve (o rota) las piezas dadas.
    pub fn comando_mover(&self, ids: &[IdPieza], mov: &Movimiento) -> Comando {
        let movidas: Vec<Pieza> = ids
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id))
            .map(|p| mov.aplicar(p))
            .collect();
        let en_componente = self.grupo_abierto().is_some_and(|g| g.componente.is_some());
        let piezas: Vec<Pieza> = if en_componente {
            // Cada pieza movida arrastra a sus pares de las otras copias.
            let mut todas: BTreeMap<IdPieza, Pieza> = BTreeMap::new();
            for p in &movidas {
                for q in propagar_a_instancias(&self.proyecto, p) {
                    todas.insert(q.id, q);
                }
            }
            todas.into_values().collect()
        } else {
            movidas
        };
        let mut comandos = vec![Comando::ReemplazarPiezas(piezas)];
        let grupos: Vec<Grupo> = self
            .grupos_enteros(ids)
            .map(|g| Grupo {
                transformacion: mov.aplicar_transformacion(&g.transformacion),
                ..g.clone()
            })
            .collect();
        if !grupos.is_empty() {
            comandos.push(Comando::ReemplazarGrupos(grupos));
        }
        lote(comandos)
    }

    /// Mueve (o rota) las piezas.
    pub fn mover(&mut self, ids: &[IdPieza], mov: &Movimiento, descripcion: &str) -> bool {
        let comando = self.comando_mover(ids, mov);
        self.ejecutar(comando, descripcion)
    }

    /// Copia las piezas una vez por cada movimiento. Los grupos enteros se copian como
    /// grupos (un componente copiado es otra copia del mismo componente). Devuelve las
    /// piezas nuevas, o `None` si no se pudo.
    pub fn copiar(
        &mut self,
        ids: &[IdPieza],
        movimientos: &[Movimiento],
        descripcion: &str,
    ) -> Option<Vec<IdPieza>> {
        if self.grupo_abierto().is_some_and(|g| g.componente.is_some()) {
            self.avisar_error(t::ERROR_COPIAR_EN_COMPONENTE.to_owned());
            return None;
        }
        let originales: Vec<Pieza> = ids
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id).cloned())
            .collect();
        let grupos: Vec<Grupo> = self.grupos_enteros(ids).cloned().collect();
        let mut abierto = self.grupo_abierto().cloned();
        let mut piezas_nuevas = Vec::new();
        let mut grupos_nuevos = Vec::new();
        let mut uniones_nuevas = Vec::new();
        // Las uniones entre piezas copiadas se copian también (un módulo copiado sigue
        // armado igual).
        let uniones: Vec<Union> = self
            .proyecto
            .uniones
            .values()
            .filter(|u| u.piezas.iter().all(|id| ids.contains(id)))
            .cloned()
            .collect();
        for mov in movimientos {
            let mut nuevo_id = BTreeMap::new();
            for p in &originales {
                let mut copia = mov.aplicar(p);
                copia.id = self.proyecto.reservar_id();
                nuevo_id.insert(p.id, copia.id);
                piezas_nuevas.push(copia);
            }
            for g in &grupos {
                grupos_nuevos.push(Grupo {
                    id: self.proyecto.reservar_id_grupo(),
                    piezas: g
                        .piezas
                        .iter()
                        .filter_map(|id| nuevo_id.get(id))
                        .copied()
                        .collect(),
                    transformacion: mov.aplicar_transformacion(&g.transformacion),
                    ..g.clone()
                });
            }
            for u in &uniones {
                if let (Some(&a), Some(&b)) =
                    (nuevo_id.get(&u.piezas[0]), nuevo_id.get(&u.piezas[1]))
                {
                    uniones_nuevas.push(Union {
                        id: self.proyecto.reservar_id_union(),
                        piezas: [a, b],
                        parametros: u.parametros.clone(),
                        posiciones: None,
                    });
                }
            }
            if let Some(a) = &mut abierto {
                a.piezas.extend(nuevo_id.values());
            }
        }
        let ids_nuevos: Vec<IdPieza> = piezas_nuevas.iter().map(|p| p.id).collect();
        let mut comandos = vec![Comando::CrearPiezas(piezas_nuevas)];
        if !grupos_nuevos.is_empty() {
            comandos.push(Comando::CrearGrupos(grupos_nuevos));
        }
        if let Some(a) = abierto {
            comandos.push(Comando::ReemplazarGrupos(vec![a]));
        }
        if !uniones_nuevas.is_empty() {
            comandos.push(Comando::CrearUniones(uniones_nuevas));
        }
        self.ejecutar(lote(comandos), descripcion)
            .then_some(ids_nuevos)
    }

    /// Los grupos (cerrados) que están enteros entre las piezas dadas.
    fn grupos_enteros<'a>(&'a self, ids: &'a [IdPieza]) -> impl Iterator<Item = &'a Grupo> {
        let abierto = self.grupo_abierto;
        self.proyecto
            .grupos
            .values()
            .filter(move |g| Some(g.id) != abierto && g.piezas.iter().all(|id| ids.contains(id)))
    }

    // --- Ocultar y aislar ---

    /// Oculta o muestra piezas (desde el Árbol, por ejemplo).
    pub fn cambiar_visibilidad(&mut self, ids: Vec<IdPieza>, oculta: bool) -> bool {
        let descripcion = if oculta {
            t::ACCION_OCULTAR
        } else {
            t::ACCION_MOSTRAR
        };
        self.poner_ocultas(ids, oculta, descripcion)
    }

    fn poner_ocultas(&mut self, ids: Vec<IdPieza>, oculta: bool, descripcion: &str) -> bool {
        let piezas: Vec<Pieza> = ids
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id))
            .filter(|p| p.oculta != oculta)
            .map(|p| Pieza {
                oculta,
                ..p.clone()
            })
            .collect();
        if piezas.is_empty() {
            return false;
        }
        self.ejecutar(Comando::ReemplazarPiezas(piezas), descripcion)
    }

    /// Oculta la selección (Ctrl+H).
    pub fn ocultar_seleccion(&mut self) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let ids = self.seleccion.iter().copied().collect();
        self.poner_ocultas(ids, true, t::ACCION_OCULTAR);
    }

    /// Oculta todo lo que no está seleccionado (Alt+H).
    pub fn aislar_seleccion(&mut self) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let ids = self
            .proyecto
            .piezas_visibles()
            .map(|p| p.id)
            .filter(|id| !self.seleccion.contains(id))
            .collect();
        self.poner_ocultas(ids, true, t::ACCION_AISLAR);
    }

    /// Vuelve a mostrar todas las piezas ocultas.
    pub fn mostrar_todo(&mut self) {
        let ids = self.proyecto.piezas.keys().copied().collect();
        if !self.poner_ocultas(ids, false, t::ACCION_MOSTRAR_TODO) {
            self.avisar(t::MENSAJE_NADA_OCULTO.to_owned());
        }
    }

    // --- Grupos ---

    /// Junta la selección en un grupo (o en un componente).
    pub fn agrupar(&mut self, componente: bool) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let ids: Vec<IdPieza> = self.seleccion.iter().copied().collect();
        if self.grupo_abierto.is_some()
            || ids.iter().any(|id| self.proyecto.grupo_de(*id).is_some())
        {
            self.avisar_error(t::ERROR_GRUPO_ANIDADO.to_owned());
            return;
        }
        // El marco del grupo, en la esquina mínima de la caja que lo envuelve.
        let posicion = self
            .proyecto
            .caja_de_piezas(&ids)
            .map_or(DVec3::ZERO, |(min, _)| min);
        let id = self.proyecto.reservar_id_grupo();
        let (nombre, componente, descripcion, aviso) = if componente {
            (
                t::NOMBRE_COMPONENTE,
                Some(self.proyecto.reservar_id_componente()),
                t::ACCION_CREAR_COMPONENTE,
                t::MENSAJE_COMPONENTE_CREADO,
            )
        } else {
            (
                t::NOMBRE_GRUPO,
                None,
                t::ACCION_CREAR_GRUPO,
                t::MENSAJE_GRUPO_CREADO,
            )
        };
        let grupo = Grupo {
            id,
            nombre: format!("{nombre} {}", id.0),
            piezas: ids,
            componente,
            transformacion: Transformacion {
                posicion,
                ..Transformacion::default()
            },
        };
        if self.ejecutar(Comando::CrearGrupos(vec![grupo]), descripcion) {
            self.avisar(aviso.to_owned());
        }
    }

    /// Deshace los grupos de la selección: sus piezas quedan sueltas y seleccionadas.
    pub fn desagrupar(&mut self) {
        let grupos: Vec<_> = self
            .proyecto
            .grupos
            .values()
            .filter(|g| g.piezas.iter().any(|id| self.seleccion.contains(id)))
            .filter(|g| Some(g.id) != self.grupo_abierto)
            .map(|g| g.id)
            .collect();
        if grupos.is_empty() {
            self.avisar(t::ERROR_SIN_GRUPOS.to_owned());
            return;
        }
        self.ejecutar(Comando::BorrarGrupos(grupos), t::ACCION_DESAGRUPAR);
    }
}

/// Un solo comando si hay uno; si no, un lote.
pub(super) fn lote(mut comandos: Vec<Comando>) -> Comando {
    if comandos.len() == 1
        && let Some(c) = comandos.pop()
    {
        return c;
    }
    Comando::Lote(comandos)
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use nucleo::{Catalogo, IdPieza, Movimiento, Pieza};

    use super::*;

    fn documento() -> Documento {
        Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")))
    }

    fn crear(doc: &mut Documento, x: f64) -> IdPieza {
        let id = doc.proyecto.reservar_id();
        let p = Pieza::desde_caja(
            id,
            DVec3::new(x, 0.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [400.0, 300.0, 18.0],
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.crear_piezas(vec![p], "Pieza nueva"));
        id
    }

    fn x(doc: &Documento, id: IdPieza) -> f64 {
        doc.proyecto
            .pieza(id)
            .map_or(f64::NAN, |p| p.transformacion.posicion.x)
    }

    #[test]
    fn clic_en_una_pieza_de_un_grupo_selecciona_el_grupo() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        let b = crear(&mut doc, 500.0);
        let c = crear(&mut doc, 1000.0);
        doc.seleccionar([a, b], false);
        doc.agrupar(false);
        doc.seleccionar([a], false);
        assert!(doc.esta_seleccionada(b));
        assert!(!doc.esta_seleccionada(c));
        // Adentro del grupo, se elige pieza por pieza y lo de afuera no se puede señalar.
        assert!(doc.abrir_grupo_de(a));
        doc.seleccionar([a], false);
        assert!(!doc.esta_seleccionada(b));
        assert!(doc.esta_atenuada(c));
        assert_eq!(doc.piezas_elegibles().count(), 2);
        assert!(doc.cerrar_grupo());
        assert!(doc.esta_seleccionada(a) && doc.esta_seleccionada(b));
    }

    #[test]
    fn copiar_un_componente_y_editar_una_copia_cambia_las_otras() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        doc.seleccionar([a], false);
        doc.agrupar(true);
        // Cuatro copias seguidas, cada una 500 mm más allá (como escribir x4).
        let paso = Movimiento::traslacion(DVec3::new(500.0, 0.0, 0.0));
        let movs: Vec<Movimiento> = (1..=4).map(|k| paso.repetido(k)).collect();
        let nuevas = doc
            .copiar(&[a], &movs, t::ACCION_ARREGLO)
            .unwrap_or_else(|| panic!("se copia"));
        assert_eq!(nuevas.len(), 4);
        assert_eq!(doc.proyecto.grupos.len(), 5, "cinco copias del componente");
        assert_eq!(x(&doc, nuevas[3]), 2000.0);

        // Adentro de la primera, se corre la pieza 50 mm en Y: todas las copias la siguen.
        assert!(doc.abrir_grupo_de(a));
        assert!(doc.mover(
            &[a],
            &Movimiento::traslacion(DVec3::new(0.0, 50.0, 0.0)),
            t::ACCION_MOVER
        ));
        for id in &nuevas {
            let y = doc
                .proyecto
                .pieza(*id)
                .map_or(f64::NAN, |p| p.transformacion.posicion.y);
            assert_eq!(y, 50.0);
        }
        // Copiar adentro de un componente no se puede (todavía).
        assert!(doc.copiar(&[a], &[paso], t::ACCION_COPIAR).is_none());
        // Deshacer el movimiento vuelve todas a su lugar.
        doc.deshacer();
        assert_eq!(
            doc.proyecto
                .pieza(nuevas[0])
                .map(|p| p.transformacion.posicion.y),
            Some(0.0)
        );
    }

    #[test]
    fn crear_y_borrar_adentro_de_un_componente() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        doc.seleccionar([a], false);
        doc.agrupar(true);
        let paso = Movimiento::traslacion(DVec3::new(1000.0, 0.0, 0.0));
        assert!(doc.copiar(&[a], &[paso], t::ACCION_COPIAR).is_some());
        assert!(doc.abrir_grupo_de(a));
        let nueva = crear(&mut doc, 0.0);
        assert_eq!(
            doc.proyecto.piezas.len(),
            4,
            "la pieza nueva aparece en las dos"
        );
        doc.seleccionar([nueva], false);
        doc.borrar_seleccion();
        assert_eq!(doc.proyecto.piezas.len(), 2, "y se borra de las dos");
        assert!(doc.proyecto.grupos.values().all(|g| g.piezas.len() == 1));
    }

    #[test]
    fn mover_un_grupo_mueve_su_marco() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        let b = crear(&mut doc, 500.0);
        doc.seleccionar([a, b], false);
        doc.agrupar(false);
        let antes = doc.proyecto.grupo_de(a).map(|g| g.transformacion.posicion);
        assert_eq!(antes, Some(DVec3::ZERO));
        let d = DVec3::new(10.0, 20.0, 30.0);
        assert!(doc.mover(&[a, b], &Movimiento::traslacion(d), t::ACCION_MOVER));
        assert_eq!(
            doc.proyecto.grupo_de(a).map(|g| g.transformacion.posicion),
            Some(d)
        );
        assert_eq!(x(&doc, b), 510.0);
    }

    #[test]
    fn borrar_un_grupo_entero_y_deshacer() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        let b = crear(&mut doc, 500.0);
        doc.seleccionar([a, b], false);
        doc.agrupar(false);
        doc.seleccionar([a], false);
        doc.borrar_seleccion();
        assert!(doc.proyecto.piezas.is_empty() && doc.proyecto.grupos.is_empty());
        doc.deshacer();
        assert_eq!(doc.proyecto.grupos.len(), 1);
        assert_eq!(doc.proyecto.piezas.len(), 2);
    }

    #[test]
    fn ocultar_aislar_y_mostrar_todo() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        let b = crear(&mut doc, 500.0);
        let c = crear(&mut doc, 1000.0);
        doc.seleccionar([a], false);
        doc.aislar_seleccion();
        assert_eq!(doc.proyecto.piezas_visibles().count(), 1);
        doc.ocultar_seleccion();
        assert_eq!(doc.proyecto.piezas_visibles().count(), 0);
        assert!(doc.seleccion().is_empty(), "lo oculto sale de la selección");
        doc.mostrar_todo();
        assert_eq!(doc.proyecto.piezas_visibles().count(), 3);
        doc.deshacer();
        doc.deshacer();
        assert_eq!(
            doc.proyecto
                .piezas_visibles()
                .map(|p| p.id)
                .collect::<Vec<_>>(),
            vec![a]
        );
        let _ = (b, c);
    }

    #[test]
    fn no_se_anidan_grupos() {
        let mut doc = documento();
        let a = crear(&mut doc, 0.0);
        let b = crear(&mut doc, 500.0);
        doc.seleccionar([a], false);
        doc.agrupar(false);
        doc.seleccionar([a, b], false);
        doc.agrupar(false);
        assert_eq!(doc.proyecto.grupos.len(), 1);
        doc.desagrupar();
        assert!(doc.proyecto.grupos.is_empty());
    }
}
