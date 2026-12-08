//! Bloquear, hacer única, espejo, alinear y distribuir (ESPECIFICACION 3.2 y 3.3).
//!
//! Todo arma comandos: se deshace en un paso.
//!
//! - Se trabaja por «unidades»: un grupo cerrado entero cuenta como una sola cosa (se alinea
//!   o se reparte su caja, no cada pieza), y adentro de un grupo abierto cada pieza es una.
//! - El espejo refleja cada pieza en un plano perpendicular a un eje del modelo. Con sus
//!   piezas viajan los tiradores (y, si se espeja en el lugar, los anclajes y las cargas
//!   puntuales). Las uniones ubicadas a mano vuelven a repartirse parejo, porque sus medidas
//!   se cuentan desde una punta que el espejo da vuelta.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;
use nucleo::carga::TipoCarga;
use nucleo::pieza::{reflejar_direccion, reflejar_local};
use nucleo::{Comando, Grupo, IdPieza, Movimiento, Pieza, Transformacion, Union};

use super::Documento;
use super::edicion::lote;
use crate::cadenas as t;

/// Contra qué lado de la selección se alinea.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alineacion {
    Minimo,
    Centro,
    Maximo,
}

impl Documento {
    // --- Bloquear ---

    /// Si alguna de las piezas está bloqueada, avisa y devuelve `true`.
    pub fn avisar_si_bloqueadas(&mut self, ids: &[IdPieza]) -> bool {
        let n = ids
            .iter()
            .filter(|id| self.proyecto.pieza(**id).is_some_and(|p| p.bloqueada))
            .count();
        if n > 0 {
            self.avisar_error(t::error_bloqueadas(n));
        }
        n > 0
    }

    /// Bloquea o desbloquea la selección.
    pub fn bloquear_seleccion(&mut self, bloquear: bool) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let piezas: Vec<Pieza> = self
            .seleccion
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id))
            .filter(|p| p.bloqueada != bloquear)
            .map(|p| Pieza {
                bloqueada: bloquear,
                ..p.clone()
            })
            .collect();
        if piezas.is_empty() {
            self.avisar(
                if bloquear {
                    t::MENSAJE_YA_BLOQUEADAS
                } else {
                    t::MENSAJE_NADA_BLOQUEADO
                }
                .to_owned(),
            );
            return;
        }
        let (descripcion, aviso) = if bloquear {
            (t::ACCION_BLOQUEAR, t::MENSAJE_BLOQUEADAS)
        } else {
            (t::ACCION_DESBLOQUEAR, t::MENSAJE_DESBLOQUEADAS)
        };
        if self.ejecutar(Comando::ReemplazarPiezas(piezas), descripcion) {
            self.avisar(aviso.to_owned());
        }
    }

    /// Si hay alguna pieza bloqueada en la selección (para el menú: Bloquear/Desbloquear).
    pub fn hay_bloqueadas_en_seleccion(&self) -> bool {
        self.seleccion
            .iter()
            .any(|id| self.proyecto.pieza(*id).is_some_and(|p| p.bloqueada))
    }

    // --- Hacer única ---

    /// Las copias de componentes elegidas pasan a ser un componente aparte: editar sus
    /// piezas ya no cambia las otras copias (ni al revés).
    pub fn hacer_unica(&mut self) {
        let ids: Vec<IdPieza> = self.seleccion.iter().copied().collect();
        let grupos: Vec<Grupo> = self
            .grupos_enteros_de(&ids)
            .filter_map(|g| g.componente.map(|c| (g, c)))
            .filter(|(_, c)| self.proyecto.instancias(*c).count() > 1)
            .map(|(g, _)| g.clone())
            .collect();
        if grupos.is_empty() {
            self.avisar(t::ERROR_HACER_UNICA.to_owned());
            return;
        }
        let nuevos: Vec<Grupo> = grupos
            .into_iter()
            .map(|g| Grupo {
                componente: Some(self.proyecto.reservar_id_componente()),
                ..g
            })
            .collect();
        let n = nuevos.len();
        if self.ejecutar(Comando::ReemplazarGrupos(nuevos), t::ACCION_HACER_UNICA) {
            self.avisar(t::mensaje_hecha_unica(n));
        }
    }

    /// Las copias de componentes con otras copias entre la selección (para el menú).
    pub fn se_puede_hacer_unica(&self) -> bool {
        let ids: Vec<IdPieza> = self.seleccion.iter().copied().collect();
        self.grupos_enteros_de(&ids)
            .filter_map(|g| g.componente)
            .any(|c| self.proyecto.instancias(c).count() > 1)
    }

    // --- Unidades ---

    /// Los grupos (cerrados) que están enteros entre las piezas dadas.
    fn grupos_enteros_de<'a>(&'a self, ids: &'a [IdPieza]) -> impl Iterator<Item = &'a Grupo> {
        let abierto = self.grupo_abierto;
        self.proyecto
            .grupos
            .values()
            .filter(move |g| Some(g.id) != abierto && g.piezas.iter().all(|id| ids.contains(id)))
    }

    /// La selección partida en unidades: cada grupo cerrado entero es una, y cada pieza
    /// suelta (o del grupo abierto) es otra.
    fn unidades(&self) -> Vec<Vec<IdPieza>> {
        let mut vistas = BTreeSet::new();
        let mut unidades = Vec::new();
        for id in &self.seleccion {
            if vistas.contains(id) {
                continue;
            }
            let unidad: Vec<IdPieza> = self
                .unidad(*id)
                .into_iter()
                .filter(|p| self.seleccion.contains(p))
                .collect();
            vistas.extend(unidad.iter().copied());
            unidades.push(unidad);
        }
        unidades
    }

    // --- Alinear y distribuir ---

    /// Alinea las unidades elegidas contra un lado (o el centro) de la caja que las envuelve,
    /// en un eje del modelo (0 = X, 1 = Y, 2 = Z).
    pub fn alinear_seleccion(&mut self, eje: usize, como: Alineacion) {
        let unidades = self.unidades();
        if unidades.len() < 2 {
            self.avisar(t::ERROR_ALINEAR_POCAS.to_owned());
            return;
        }
        let todas: Vec<IdPieza> = unidades.iter().flatten().copied().collect();
        if self.avisar_si_bloqueadas(&todas) {
            return;
        }
        let Some(caja) = self.proyecto.caja_de_piezas(&todas) else {
            return;
        };
        let objetivo = lado(caja, eje, como);
        let mut comandos = Vec::new();
        for u in &unidades {
            let Some(c) = self.proyecto.caja_de_piezas(u) else {
                continue;
            };
            let d = objetivo - lado(c, eje, como);
            if d.abs() > 1e-9 {
                let mut v = DVec3::ZERO;
                v[eje] = d;
                comandos.push(self.comando_mover(u, &Movimiento::traslacion(v)));
            }
        }
        if comandos.is_empty() {
            self.avisar(t::MENSAJE_YA_ALINEADAS.to_owned());
            return;
        }
        if self.ejecutar(lote(comandos), t::ACCION_ALINEAR) {
            self.avisar(t::MENSAJE_ALINEADAS.to_owned());
        }
    }

    /// Reparte las unidades elegidas a lo largo de un eje con la misma separación entre una y
    /// otra. La primera y la última (las de las puntas) no se mueven: por ejemplo, con la
    /// base, los estantes y el techo de un módulo, los estantes quedan a la misma distancia.
    pub fn distribuir_seleccion(&mut self, eje: usize) {
        let unidades = self.unidades();
        if unidades.len() < 3 {
            self.avisar(t::ERROR_DISTRIBUIR_POCAS.to_owned());
            return;
        }
        let mut cajas: Vec<(Vec<IdPieza>, f64, f64)> = unidades
            .into_iter()
            .filter_map(|u| {
                let (min, max) = self.proyecto.caja_de_piezas(&u)?;
                Some((u, min[eje], max[eje]))
            })
            .collect();
        cajas.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (Some(primera), Some(ultima)) = (cajas.first(), cajas.last()) else {
            return;
        };
        let inicio = primera.1;
        let fin = ultima.2;
        let ocupado: f64 = cajas.iter().map(|(_, a, b)| b - a).sum();
        let separacion = (fin - inicio - ocupado) / (cajas.len() - 1) as f64;
        if separacion < 0.0 {
            self.avisar_error(t::ERROR_DISTRIBUIR_NO_ENTRAN.to_owned());
            return;
        }
        let medio = &cajas[1..cajas.len() - 1];
        let mutables: Vec<IdPieza> = medio.iter().flat_map(|(u, _, _)| u.clone()).collect();
        if self.avisar_si_bloqueadas(&mutables) {
            return;
        }
        let mut comandos = Vec::new();
        let mut cursor = primera.2 + separacion;
        for (u, min, max) in medio {
            let d = cursor - min;
            if d.abs() > 1e-9 {
                let mut v = DVec3::ZERO;
                v[eje] = d;
                comandos.push(self.comando_mover(u, &Movimiento::traslacion(v)));
            }
            cursor += (max - min) + separacion;
        }
        if comandos.is_empty() {
            self.avisar(t::MENSAJE_YA_DISTRIBUIDAS.to_owned());
            return;
        }
        if self.ejecutar(lote(comandos), t::ACCION_DISTRIBUIR) {
            self.avisar(t::mensaje_distribuidas(separacion));
        }
    }

    // --- Espejo ---

    /// Espeja la selección en un plano perpendicular a un eje del modelo (0 = X, 1 = Y,
    /// 2 = Z).
    ///
    /// - En el lugar (`copiar = false`): el plano pasa por el centro de la selección, que
    ///   queda dada vuelta ocupando el mismo lugar.
    /// - Copia (`copiar = true`): el plano es la cara de la selección del lado positivo del
    ///   eje, así la copia queda pegada al lado (por ejemplo, el lateral derecho a partir del
    ///   izquierdo, o el otro medio mueble).
    pub fn espejar_seleccion(&mut self, eje: usize, copiar: bool) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let ids: Vec<IdPieza> = self.seleccion.iter().copied().collect();
        // Un componente no se puede espejar: sus copias comparten piezas con un marco que
        // solo se mueve y gira.
        let en_componente = self.grupo_abierto().is_some_and(|g| g.componente.is_some())
            || self.grupos_enteros_de(&ids).any(|g| g.componente.is_some());
        if en_componente {
            self.avisar_error(t::ERROR_ESPEJO_COMPONENTE.to_owned());
            return;
        }
        if !copiar && self.avisar_si_bloqueadas(&ids) {
            return;
        }
        let Some((min, max)) = self.proyecto.caja_de_piezas(&ids) else {
            return;
        };
        let mut normal = DVec3::ZERO;
        normal[eje] = 1.0;
        let punto = if copiar { max } else { (min + max) * 0.5 };

        let mut reflejadas = Vec::new();
        // Por pieza: el eje local que se invirtió y su medida.
        let mut invertido: BTreeMap<IdPieza, (usize, f64)> = BTreeMap::new();
        for id in &ids {
            let Some(p) = self.proyecto.pieza(*id) else {
                continue;
            };
            let (r, k) = p.reflejada(punto, normal);
            invertido.insert(p.id, (k, p.medidas.como_vector()[k]));
            reflejadas.push(r);
        }
        if copiar {
            self.espejar_copia(&ids, reflejadas, &invertido);
        } else {
            self.espejar_en_el_lugar(&ids, reflejadas, &invertido);
        }
    }

    fn espejar_en_el_lugar(
        &mut self,
        ids: &[IdPieza],
        reflejadas: Vec<Pieza>,
        invertido: &BTreeMap<IdPieza, (usize, f64)>,
    ) {
        let grupos: Vec<Grupo> = self
            .grupos_enteros_de(ids)
            .map(|g| Grupo {
                transformacion: marco_nuevo(&reflejadas, &g.piezas),
                ..g.clone()
            })
            .collect();
        let mut comandos = vec![Comando::ReemplazarPiezas(reflejadas)];
        if !grupos.is_empty() {
            comandos.push(Comando::ReemplazarGrupos(grupos));
        }
        let tiradores: Vec<_> = self
            .proyecto
            .tiradores
            .values()
            .filter_map(|ti| {
                let (k, medida) = *invertido.get(&ti.pieza)?;
                let mut nuevo = ti.clone();
                nuevo.centro = reflejar_local(ti.centro, k, medida);
                nuevo.normal = reflejar_direccion(ti.normal, k);
                nuevo.direccion = reflejar_direccion(ti.direccion, k);
                Some(nuevo)
            })
            .collect();
        if !tiradores.is_empty() {
            comandos.push(Comando::ReemplazarTiradores(tiradores));
        }
        let cargas: Vec<_> = self
            .proyecto
            .cargas
            .values()
            .filter_map(|c| {
                let (k, medida) = *invertido.get(&c.pieza)?;
                let TipoCarga::Puntual { kg, local } = c.tipo else {
                    return None;
                };
                let mut nueva = c.clone();
                nueva.tipo = TipoCarga::Puntual {
                    kg,
                    local: reflejar_local(local, k, medida),
                };
                Some(nueva)
            })
            .collect();
        if !cargas.is_empty() {
            comandos.push(Comando::ReemplazarCargas(cargas));
        }
        let anclajes: Vec<_> = self
            .proyecto
            .anclajes
            .values()
            .filter_map(|a| {
                let (k, medida) = *invertido.get(&a.pieza)?;
                let mut nuevo = *a;
                nuevo.local = reflejar_local(a.local, k, medida);
                Some(nuevo)
            })
            .collect();
        if !anclajes.is_empty() {
            comandos.push(Comando::BorrarAnclajes(
                anclajes.iter().map(|a| a.id).collect(),
            ));
            comandos.push(Comando::CrearAnclajes(anclajes));
        }
        let uniones: Vec<Union> = self
            .proyecto
            .uniones
            .values()
            .filter(|u| u.posiciones.is_some() && u.piezas.iter().any(|p| ids.contains(p)))
            .map(|u| Union {
                posiciones: None,
                ..u.clone()
            })
            .collect();
        let repartidas = !uniones.is_empty();
        if repartidas {
            comandos.push(Comando::ReemplazarUniones(uniones));
        }
        if self.ejecutar(lote(comandos), t::ACCION_ESPEJAR) {
            self.avisar(if repartidas {
                format!("{} {}", t::MENSAJE_ESPEJADO, t::MENSAJE_UNIONES_REPARTIDAS)
            } else {
                t::MENSAJE_ESPEJADO.to_owned()
            });
        }
    }

    fn espejar_copia(
        &mut self,
        ids: &[IdPieza],
        reflejadas: Vec<Pieza>,
        invertido: &BTreeMap<IdPieza, (usize, f64)>,
    ) {
        let mut nuevo_id = BTreeMap::new();
        let mut piezas = Vec::new();
        for mut p in reflejadas {
            let id = self.proyecto.reservar_id();
            nuevo_id.insert(p.id, id);
            p.id = id;
            piezas.push(p);
        }
        let grupos: Vec<Grupo> = self
            .grupos_enteros_de(ids)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .map(|g| {
                let piezas_grupo: Vec<IdPieza> = g
                    .piezas
                    .iter()
                    .filter_map(|id| nuevo_id.get(id))
                    .copied()
                    .collect();
                Grupo {
                    id: self.proyecto.reservar_id_grupo(),
                    transformacion: marco_nuevo(&piezas, &piezas_grupo),
                    piezas: piezas_grupo,
                    ..g
                }
            })
            .collect();
        let uniones_originales: Vec<Union> = self
            .proyecto
            .uniones
            .values()
            .filter(|u| u.piezas.iter().all(|id| ids.contains(id)))
            .cloned()
            .collect();
        let mut uniones = Vec::new();
        for u in uniones_originales {
            if let (Some(&a), Some(&b)) = (nuevo_id.get(&u.piezas[0]), nuevo_id.get(&u.piezas[1])) {
                uniones.push(Union {
                    id: self.proyecto.reservar_id_union(),
                    piezas: [a, b],
                    parametros: u.parametros,
                    posiciones: None,
                });
            }
        }
        let tiradores_originales: Vec<_> = self
            .proyecto
            .tiradores
            .values()
            .filter(|ti| invertido.contains_key(&ti.pieza))
            .cloned()
            .collect();
        let mut tiradores = Vec::new();
        for ti in tiradores_originales {
            let (Some(&(k, medida)), Some(&pieza)) =
                (invertido.get(&ti.pieza), nuevo_id.get(&ti.pieza))
            else {
                continue;
            };
            let mut nuevo = ti.clone();
            nuevo.id = self.proyecto.reservar_id_tirador();
            nuevo.pieza = pieza;
            nuevo.centro = reflejar_local(ti.centro, k, medida);
            nuevo.normal = reflejar_direccion(ti.normal, k);
            nuevo.direccion = reflejar_direccion(ti.direccion, k);
            tiradores.push(nuevo);
        }
        let ids_nuevos: Vec<IdPieza> = piezas.iter().map(|p| p.id).collect();
        let mut comandos = vec![Comando::CrearPiezas(piezas)];
        if !grupos.is_empty() {
            comandos.push(Comando::CrearGrupos(grupos));
        }
        if let Some(mut a) = self.grupo_abierto().cloned() {
            a.piezas.extend(ids_nuevos.iter().copied());
            comandos.push(Comando::ReemplazarGrupos(vec![a]));
        }
        if !uniones.is_empty() {
            comandos.push(Comando::CrearUniones(uniones));
        }
        if !tiradores.is_empty() {
            comandos.push(Comando::CrearTiradores(tiradores));
        }
        if self.ejecutar(lote(comandos), t::ACCION_ESPEJAR_COPIA) {
            self.seleccionar(ids_nuevos, false);
            self.avisar(t::MENSAJE_ESPEJADO_COPIA.to_owned());
        }
    }
}

/// Un lado (o el centro) de una caja en un eje.
fn lado((min, max): (DVec3, DVec3), eje: usize, como: Alineacion) -> f64 {
    match como {
        Alineacion::Minimo => min[eje],
        Alineacion::Centro => (min[eje] + max[eje]) * 0.5,
        Alineacion::Maximo => max[eje],
    }
}

/// El marco de un grupo espejado: un marco solo se mueve y gira (no se refleja), así que se
/// pone en la esquina mínima de sus piezas nuevas, derecho, como al agrupar.
fn marco_nuevo(piezas: &[Pieza], del_grupo: &[IdPieza]) -> Transformacion {
    let posicion = piezas
        .iter()
        .filter(|p| del_grupo.contains(&p.id))
        .map(|p| p.caja_envolvente().0)
        .reduce(DVec3::min)
        .unwrap_or(DVec3::ZERO);
    Transformacion {
        posicion,
        ..Transformacion::default()
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use nucleo::{Catalogo, IdPieza, Pieza};

    use super::*;

    fn documento() -> Documento {
        Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")))
    }

    /// Una pieza de `tam` con su esquina mínima en `origen`.
    fn crear(doc: &mut Documento, origen: DVec3, tam: [f64; 3]) -> IdPieza {
        let id = doc.proyecto.reservar_id();
        let p = Pieza::desde_caja(
            id,
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.crear_piezas(vec![p], "Pieza nueva"));
        id
    }

    fn min(doc: &Documento, id: IdPieza) -> DVec3 {
        doc.proyecto
            .pieza(id)
            .map_or(DVec3::NAN, |p| p.caja_envolvente().0)
    }

    #[test]
    fn distribuir_estantes_entre_la_base_y_el_techo() {
        // Módulo de 18 mm de espesor: base en z = 0, techo en z = 782 (arriba a 800). Dos
        // estantes amontonados abajo. Libre entre base y techo: 782 − 18 = 764 mm; menos dos
        // estantes de 18: 728, repartido en tres huecos = 242,666… mm.
        let mut doc = documento();
        let tam = [600.0, 400.0, 18.0];
        let base = crear(&mut doc, DVec3::ZERO, tam);
        let techo = crear(&mut doc, DVec3::new(0.0, 0.0, 782.0), tam);
        let e1 = crear(&mut doc, DVec3::new(0.0, 0.0, 40.0), tam);
        let e2 = crear(&mut doc, DVec3::new(0.0, 0.0, 100.0), tam);
        doc.seleccionar([base, techo, e1, e2], false);
        doc.distribuir_seleccion(2);
        let hueco = 728.0 / 3.0;
        assert!((min(&doc, e1).z - (18.0 + hueco)).abs() < 1e-9);
        assert!((min(&doc, e2).z - (18.0 + 2.0 * hueco + 18.0)).abs() < 1e-9);
        assert_eq!(min(&doc, base).z, 0.0);
        assert_eq!(min(&doc, techo).z, 782.0);
        doc.deshacer();
        assert_eq!(min(&doc, e1).z, 40.0, "se deshace en un paso");
    }

    #[test]
    fn alinear_contra_el_lado_mas_bajo_y_al_centro() {
        let mut doc = documento();
        let a = crear(&mut doc, DVec3::new(0.0, 0.0, 0.0), [400.0, 300.0, 18.0]);
        let b = crear(&mut doc, DVec3::new(500.0, 50.0, 0.0), [200.0, 100.0, 18.0]);
        doc.seleccionar([a, b], false);
        doc.alinear_seleccion(1, Alineacion::Minimo);
        assert_eq!(min(&doc, b).y, 0.0);
        // Centro en X: la caja de las dos va de 0 a 700 (centro 350); a mide 400 → 150,
        // b mide 200 → 250.
        doc.alinear_seleccion(0, Alineacion::Centro);
        assert_eq!(min(&doc, a).x, 150.0);
        assert_eq!(min(&doc, b).x, 250.0);
    }

    #[test]
    fn una_pieza_bloqueada_no_se_alinea_ni_se_espeja_pero_se_copia() {
        let mut doc = documento();
        let a = crear(&mut doc, DVec3::ZERO, [400.0, 300.0, 18.0]);
        let b = crear(&mut doc, DVec3::new(0.0, 500.0, 40.0), [400.0, 300.0, 18.0]);
        doc.seleccionar([a], false);
        doc.bloquear_seleccion(true);
        doc.seleccionar([a, b], false);
        doc.alinear_seleccion(2, Alineacion::Minimo);
        assert_eq!(min(&doc, b).z, 40.0, "no se movió nada");
        doc.seleccionar([a], false);
        let antes = doc.proyecto.pieza(a).map(|p| p.transformacion);
        doc.espejar_seleccion(0, false);
        assert_eq!(doc.proyecto.pieza(a).map(|p| p.transformacion), antes);
        doc.borrar_seleccion();
        assert!(doc.proyecto.pieza(a).is_some(), "no se borra");
        let antes = doc.proyecto.piezas.len();
        doc.espejar_seleccion(0, true);
        assert_eq!(doc.proyecto.piezas.len(), antes + 1, "la copia sí");
    }

    #[test]
    fn copia_en_espejo_pegada_al_lado_con_su_tirador() {
        use nucleo::tirador::{TipoTirador, Tirador};
        let mut doc = documento();
        // Una puerta de 400 de ancho (en X) con la manija cerca del borde derecho (x = 360).
        let puerta = crear(&mut doc, DVec3::ZERO, [700.0, 400.0, 18.0]);
        // Parada: largo en Z, ancho en X, espesor en Y.
        let parada = Pieza::desde_caja(
            puerta,
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [400.0, 18.0, 700.0],
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!());
        assert!(doc.editar_piezas(vec![parada.clone()], "Parar"));
        // El tirador, en el marco de la pieza: el punto del modelo (360, 0, 350) en la cara
        // de adelante (y = 0).
        let centro = parada
            .transformacion
            .invertir(DVec3::new(360.0, 0.0, 350.0));
        let normal = parada.transformacion.rotacion.inverse() * DVec3::NEG_Y;
        let direccion = parada.transformacion.rotacion.inverse() * DVec3::Z;
        let id = doc.proyecto.reservar_id_tirador();
        let ti = Tirador {
            id,
            pieza: puerta,
            modelo: String::new(),
            tipo: TipoTirador::default(),
            entre_agujeros: 96.0,
            largo: 128.0,
            sobresale: 30.0,
            diametro: 12.0,
            centro,
            normal,
            direccion,
        };
        assert!(doc.ejecutar(Comando::CrearTiradores(vec![ti]), "Tirador"));
        doc.seleccionar([puerta], false);
        doc.espejar_seleccion(0, true);
        let nueva = doc
            .seleccion()
            .iter()
            .next()
            .copied()
            .unwrap_or_else(|| panic!("la copia queda elegida"));
        let p = doc
            .proyecto
            .pieza(nueva)
            .cloned()
            .unwrap_or_else(|| panic!());
        let (mn, mx) = p.caja_envolvente();
        assert!((mn - DVec3::new(400.0, 0.0, 0.0)).length() < 1e-9, "{mn}");
        assert!(
            (mx - DVec3::new(800.0, 18.0, 700.0)).length() < 1e-9,
            "{mx}"
        );
        // La manija pasa al borde izquierdo de la copia (x = 440), en la misma cara.
        let ti = doc
            .proyecto
            .tiradores_de(nueva)
            .next()
            .cloned()
            .unwrap_or_else(|| panic!("la copia trae su tirador"));
        let mundo = p.transformacion.aplicar(ti.centro);
        assert!(
            (mundo - DVec3::new(440.0, 0.0, 350.0)).length() < 1e-9,
            "{mundo}"
        );
        let n = p.transformacion.rotacion * ti.normal;
        assert!((n - DVec3::NEG_Y).length() < 1e-9, "{n}");
    }

    #[test]
    fn hacer_unica_una_copia_de_componente() {
        let mut doc = documento();
        let a = crear(&mut doc, DVec3::ZERO, [400.0, 300.0, 18.0]);
        doc.seleccionar([a], false);
        doc.agrupar(true);
        let paso = Movimiento::traslacion(DVec3::new(500.0, 0.0, 0.0));
        let b = doc
            .copiar(&[a], &[paso], t::ACCION_COPIAR)
            .unwrap_or_else(|| panic!())[0];
        doc.seleccionar([b], false);
        assert!(doc.se_puede_hacer_unica());
        doc.hacer_unica();
        assert!(!doc.se_puede_hacer_unica(), "ya no tiene otras copias");
        // Editar la de b ya no cambia la de a.
        assert!(doc.abrir_grupo_de(b));
        assert!(doc.mover(
            &[b],
            &Movimiento::traslacion(DVec3::new(0.0, 50.0, 0.0)),
            t::ACCION_MOVER
        ));
        assert_eq!(min(&doc, a).y, 0.0);
        assert_eq!(min(&doc, b).y, 50.0);
        // Espejar un componente no se puede.
        doc.cerrar_grupo();
        doc.seleccionar([a], false);
        let antes = doc.proyecto.piezas.len();
        doc.espejar_seleccion(0, true);
        assert_eq!(doc.proyecto.piezas.len(), antes);
    }
}
