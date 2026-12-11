//! Biblioteca de piezas y muebles propios (ESPECIFICACION 3.4, FASES 7.2).
//!
//! Un elemento de la biblioteca es un proyecto chico: las piezas elegidas con sus uniones,
//! tiradores, anclajes, grupos enteros y materiales propios, corrido para que su esquina
//! mínima quede en el origen. Se guarda como un `.garlopa` común (lo hace `exportar`).
//! Al insertarlo, todo recibe ids nuevos del proyecto de destino y entra en un solo paso
//! de deshacer.

use std::collections::BTreeMap;

use glam::DVec3;

use crate::carga::Anclaje;
use crate::comando::Comando;
use crate::grupo::Grupo;
use crate::pieza::{IdPieza, Pieza, Transformacion};
use crate::proyecto::Proyecto;
use crate::tirador::Tirador;
use crate::union::Union;

/// Arma el elemento de biblioteca con las piezas `ids` del proyecto. Devuelve `None` si
/// no hay ninguna pieza.
///
/// Lo que no viaja: cargas (son del ensayo, no del mueble), cotas, guías, etiquetas (son
/// del proyecto) y el vínculo de componente (las copias insertadas son grupos comunes).
pub fn extraer(proyecto: &Proyecto, ids: &[IdPieza], nombre: &str) -> Option<Proyecto> {
    let piezas: Vec<&Pieza> = ids.iter().filter_map(|id| proyecto.pieza(*id)).collect();
    let minimo = piezas
        .iter()
        .map(|p| p.caja_envolvente().0)
        .reduce(DVec3::min)?;
    let dentro = |id: &IdPieza| piezas.iter().any(|p| p.id == *id);

    let mut item = Proyecto::nuevo();
    item.nombre = nombre.to_owned();
    for p in &piezas {
        let mut p = (*p).clone();
        p.transformacion.posicion -= minimo;
        p.etiqueta = None;
        p.bloqueada = false;
        if let Some(m) = proyecto.materiales_propios.get(&p.material) {
            item.materiales_propios
                .insert(p.material.clone(), m.clone());
        }
        item.piezas.insert(p.id, p);
    }
    for g in proyecto.grupos.values() {
        if g.piezas.iter().all(&dentro) {
            let mut g = g.clone();
            g.componente = None;
            g.transformacion.posicion -= minimo;
            item.grupos.insert(g.id, g);
        }
    }
    for u in proyecto.uniones.values() {
        if u.piezas.iter().all(&dentro) {
            item.uniones.insert(u.id, u.clone());
        }
    }
    for t in proyecto.tiradores.values() {
        if dentro(&t.pieza) {
            item.tiradores.insert(t.id, t.clone());
        }
    }
    for a in proyecto.anclajes.values() {
        if dentro(&a.pieza) {
            item.anclajes.insert(a.id, *a);
        }
    }
    Some(item)
}

/// Lo que hay que ejecutar para meter el elemento en `destino`, con su esquina mínima en
/// `origen`, y las piezas nuevas (para elegirlas). Reserva los ids en `destino` sin
/// cambiar nada más. Si el elemento no trae grupos, sus piezas van en un grupo con su
/// nombre, como un mueble de plantilla. Un material propio que el destino ya tiene (mismo
/// id) no se pisa.
pub fn insertar(item: &Proyecto, destino: &mut Proyecto, origen: DVec3) -> (Comando, Vec<IdPieza>) {
    let mut nuevo: BTreeMap<IdPieza, IdPieza> = BTreeMap::new();
    let mut piezas = Vec::new();
    for p in item.piezas.values() {
        let mut p = p.clone();
        let id = destino.reservar_id();
        nuevo.insert(p.id, id);
        p.id = id;
        p.transformacion.posicion += origen;
        piezas.push(p);
    }
    let ids: Vec<IdPieza> = piezas.iter().map(|p| p.id).collect();
    let mapear = |lista: &[IdPieza]| -> Vec<IdPieza> {
        lista
            .iter()
            .filter_map(|id| nuevo.get(id))
            .copied()
            .collect()
    };

    let mut pasos = Vec::new();
    for (id, m) in &item.materiales_propios {
        if !destino.materiales_propios.contains_key(id) {
            pasos.push(Comando::PonerMaterialPropio {
                id: id.clone(),
                material: Some(m.clone()),
            });
        }
    }
    pasos.push(Comando::CrearPiezas(piezas));

    let mut grupos: Vec<Grupo> = item
        .grupos
        .values()
        .map(|g| {
            let mut t = g.transformacion;
            t.posicion += origen;
            Grupo {
                id: destino.reservar_id_grupo(),
                nombre: g.nombre.clone(),
                piezas: mapear(&g.piezas),
                componente: None,
                transformacion: t,
            }
        })
        .filter(|g| !g.piezas.is_empty())
        .collect();
    if grupos.is_empty() && !ids.is_empty() {
        grupos.push(Grupo {
            id: destino.reservar_id_grupo(),
            nombre: item.nombre.clone(),
            piezas: ids.clone(),
            componente: None,
            transformacion: Transformacion {
                posicion: origen,
                ..Transformacion::default()
            },
        });
    }
    if !grupos.is_empty() {
        pasos.push(Comando::CrearGrupos(grupos));
    }

    let uniones: Vec<Union> = item
        .uniones
        .values()
        .filter_map(|u| {
            Some(Union {
                id: destino.reservar_id_union(),
                piezas: [*nuevo.get(&u.piezas[0])?, *nuevo.get(&u.piezas[1])?],
                parametros: u.parametros.clone(),
                posiciones: u.posiciones.clone(),
            })
        })
        .collect();
    if !uniones.is_empty() {
        pasos.push(Comando::CrearUniones(uniones));
    }
    let tiradores: Vec<Tirador> = item
        .tiradores
        .values()
        .filter_map(|t| {
            Some(Tirador {
                id: destino.reservar_id_tirador(),
                pieza: *nuevo.get(&t.pieza)?,
                ..t.clone()
            })
        })
        .collect();
    if !tiradores.is_empty() {
        pasos.push(Comando::CrearTiradores(tiradores));
    }
    let anclajes: Vec<Anclaje> = item
        .anclajes
        .values()
        .filter_map(|a| {
            Some(Anclaje {
                id: destino.reservar_id_anclaje(),
                pieza: *nuevo.get(&a.pieza)?,
                local: a.local,
            })
        })
        .collect();
    if !anclajes.is_empty() {
        pasos.push(Comando::CrearAnclajes(anclajes));
    }
    (Comando::Lote(pasos), ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::IdMaterial;
    use crate::union::Parametros;

    /// Una tabla de 100 × 20 × 300 con su esquina en `x`, `y`, `z`.
    fn tabla(p: &mut Proyecto, x: f64, y: f64, z: f64) -> IdPieza {
        let id = p.reservar_id();
        let pieza = Pieza::desde_caja(
            id,
            DVec3::new(x, y, z),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [100.0, 20.0, 300.0],
            IdMaterial::from("pino"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        Comando::CrearPiezas(vec![pieza])
            .aplicar(p)
            .unwrap_or_else(|e| panic!("{e:?}"));
        id
    }

    fn unir(p: &mut Proyecto, a: IdPieza, b: IdPieza) {
        let u = Union {
            id: p.reservar_id_union(),
            piezas: [a, b],
            parametros: Parametros::Tarugos {
                cantidad: 2,
                diametro: 8.0,
                largo: 35.0,
                margen: 32.0,
                profundidad_base: 12.0,
                holgura: 1.0,
            },
            posiciones: None,
        };
        Comando::CrearUniones(vec![u])
            .aplicar(p)
            .unwrap_or_else(|e| panic!("{e:?}"));
    }

    /// Dos tablas unidas en (500, 200, 0) y (600, 200, 0), y una tercera suelta. Se guardan
    /// las dos primeras: la caja de las dos va de (500, 200, 0) a (700, 220, 300), así que
    /// en el elemento quedan en x = 0 y x = 100, con y = 0, y la unión entre ellas viaja.
    /// La unión con la tercera no.
    #[test]
    fn extraer_corre_al_origen_y_lleva_solo_las_uniones_internas() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 500.0, 200.0, 0.0);
        let b = tabla(&mut p, 600.0, 200.0, 0.0);
        let c = tabla(&mut p, 900.0, 0.0, 0.0);
        unir(&mut p, a, b);
        unir(&mut p, b, c);
        let item = extraer(&p, &[a, b], "Marco").unwrap_or_else(|| panic!("hay piezas"));
        assert_eq!(item.nombre, "Marco");
        assert_eq!(item.piezas.len(), 2);
        assert_eq!(item.uniones.len(), 1);
        let (min, max) = item
            .caja_envolvente()
            .unwrap_or_else(|| panic!("tiene piezas"));
        assert!((min - DVec3::ZERO).length() < 1e-9, "{min}");
        assert!(
            (max - DVec3::new(200.0, 20.0, 300.0)).length() < 1e-9,
            "{max}"
        );
        assert!(extraer(&p, &[], "Nada").is_none());
    }

    /// Insertar dos veces el mismo elemento en un proyecto que ya tiene piezas: cada vez
    /// entran 2 piezas, 1 unión y 1 grupo con ids nuevos, con la esquina en el origen
    /// pedido (1000, 0, 0 la primera), y se deshace de una sola vez.
    #[test]
    fn insertar_con_ids_nuevos_en_un_paso() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0, 0.0, 0.0);
        let b = tabla(&mut p, 100.0, 0.0, 0.0);
        unir(&mut p, a, b);
        let item = extraer(&p, &[a, b], "Marco").unwrap_or_else(|| panic!("hay piezas"));

        let (lote, ids) = insertar(&item, &mut p, DVec3::new(1000.0, 0.0, 0.0));
        assert_eq!(ids.len(), 2);
        assert!(!ids.contains(&a) && !ids.contains(&b));
        let deshacer = lote.aplicar(&mut p).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(p.piezas.len(), 4);
        assert_eq!(p.uniones.len(), 2);
        assert_eq!(p.grupos.len(), 1);
        let x_min = ids
            .iter()
            .filter_map(|id| p.pieza(*id))
            .map(|q| q.caja_envolvente().0.x)
            .fold(f64::INFINITY, f64::min);
        assert!((x_min - 1000.0).abs() < 1e-9, "{x_min}");

        let (otro, _) = insertar(&item, &mut p, DVec3::new(2000.0, 0.0, 0.0));
        otro.aplicar(&mut p).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(p.piezas.len(), 6);
        assert_eq!(p.grupos.len(), 2);

        deshacer.aplicar(&mut p).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(p.grupos.len(), 1);
    }
}
