//! Instrucciones de armado creadas por el usuario (ESPECIFICACION 7.6): una lista de pasos,
//! cada uno con su texto y las piezas que se agregan. Los herrajes de cada paso salen solos
//! de las uniones que quedan completas en él. La imagen de cada paso es una vista
//! explosionada: lo de los pasos anteriores en su lugar y lo nuevo corrido hacia afuera.

use std::collections::{BTreeMap, BTreeSet};

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::pieza::IdPieza;
use crate::proyecto::Proyecto;
use crate::union::Union;

/// Un paso del armado.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paso {
    pub texto: String,
    /// Las piezas que se agregan en este paso. Una pieza está en un solo paso. Si se borra
    /// del modelo, el paso la sigue nombrando (así deshacer la vuelve a poner) y se ignora.
    pub piezas: Vec<IdPieza>,
}

/// Si las instrucciones son válidas: ninguna pieza en dos pasos.
pub fn son_validas(pasos: &[Paso]) -> bool {
    let mut vistas = BTreeSet::new();
    pasos
        .iter()
        .flat_map(|p| &p.piezas)
        .all(|id| vistas.insert(*id))
}

/// Las piezas del paso `i` que existen en el proyecto.
pub fn piezas_del_paso(proyecto: &Proyecto, pasos: &[Paso], i: usize) -> Vec<IdPieza> {
    pasos.get(i).map_or_else(Vec::new, |p| {
        p.piezas
            .iter()
            .copied()
            .filter(|id| proyecto.pieza(*id).is_some())
            .collect()
    })
}

/// Las piezas de los pasos anteriores al `i` que existen en el proyecto.
pub fn piezas_antes(proyecto: &Proyecto, pasos: &[Paso], i: usize) -> Vec<IdPieza> {
    (0..i.min(pasos.len()))
        .flat_map(|k| piezas_del_paso(proyecto, pasos, k))
        .collect()
}

/// Las piezas del proyecto que no están en ningún paso, en orden de creación.
pub fn sin_paso(proyecto: &Proyecto, pasos: &[Paso]) -> Vec<IdPieza> {
    let usadas: BTreeSet<IdPieza> = pasos
        .iter()
        .flat_map(|p| p.piezas.iter().copied())
        .collect();
    proyecto
        .piezas
        .keys()
        .copied()
        .filter(|id| !usadas.contains(id))
        .collect()
}

/// Las uniones que se hacen en el paso `i`: sus dos piezas ya están (en este paso o en uno
/// anterior) y al menos una es de este paso.
pub fn uniones_del_paso<'a>(proyecto: &'a Proyecto, pasos: &[Paso], i: usize) -> Vec<&'a Union> {
    let nuevas: BTreeSet<IdPieza> = piezas_del_paso(proyecto, pasos, i).into_iter().collect();
    let antes: BTreeSet<IdPieza> = piezas_antes(proyecto, pasos, i).into_iter().collect();
    let esta = |id: &IdPieza| nuevas.contains(id) || antes.contains(id);
    proyecto
        .uniones
        .values()
        .filter(|u| u.piezas.iter().all(esta) && u.piezas.iter().any(|id| nuevas.contains(id)))
        .collect()
}

/// Cuánto se separa una pieza nueva, sobre el tamaño de lo armado hasta el paso.
const SEPARACION: f64 = 0.4;
/// Separación mínima (mm), para muebles muy chicos.
const SEPARACION_MINIMA: f64 = 100.0;

/// Cuánto se corre cada pieza nueva del paso `i` en la vista explosionada.
///
/// El centro es el de lo que ya estaba armado (o, en un paso sin nada antes, el de las
/// piezas nuevas). Cada pieza nueva se aleja de ese centro por el eje en que más se separa
/// de él (así se lee hacia dónde va: arriba, al costado, atrás); si está justo en el
/// centro, hacia arriba. La distancia es el 40 % del lado mayor de lo armado hasta este
/// paso, y nunca menos de 100 mm.
pub fn explosion(proyecto: &Proyecto, pasos: &[Paso], i: usize) -> BTreeMap<IdPieza, DVec3> {
    let nuevas = piezas_del_paso(proyecto, pasos, i);
    let antes = piezas_antes(proyecto, pasos, i);
    let caja = |ids: &[IdPieza]| {
        ids.iter()
            .filter_map(|id| proyecto.pieza(*id))
            .map(|p| p.caja_envolvente())
            .reduce(|(a0, a1), (b0, b1)| (a0.min(b0), a1.max(b1)))
    };
    let Some((min_total, max_total)) = caja(&[antes.as_slice(), nuevas.as_slice()].concat()) else {
        return BTreeMap::new();
    };
    let referencia = if antes.is_empty() { &nuevas } else { &antes };
    let Some((min_ref, max_ref)) = caja(referencia) else {
        return BTreeMap::new();
    };
    let centro = (min_ref + max_ref) / 2.0;
    let distancia = ((max_total - min_total).max_element() * SEPARACION).max(SEPARACION_MINIMA);
    nuevas
        .iter()
        .filter_map(|id| {
            let (a, b) = proyecto.pieza(*id)?.caja_envolvente();
            let d = (a + b) / 2.0 - centro;
            let eje = if d.length() < 1e-6 {
                DVec3::Z
            } else if d.x.abs() >= d.y.abs() && d.x.abs() >= d.z.abs() {
                DVec3::X * d.x.signum()
            } else if d.y.abs() >= d.z.abs() {
                DVec3::Y * d.y.signum()
            } else {
                DVec3::Z * d.z.signum()
            };
            Some((*id, eje * distancia))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comando::Comando;
    use crate::material::IdMaterial;
    use crate::pieza::Pieza;
    use crate::union::Parametros;

    fn caja(p: &mut Proyecto, origen: DVec3, tam: [f64; 3]) -> IdPieza {
        let id = p.reservar_id();
        let pieza = Pieza::desde_caja(
            id,
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            IdMaterial::from("melamina"),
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
                largo: 30.0,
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

    /// Un cajón abierto de 1000 × 500 × 800: piso abajo, dos laterales y un techo.
    /// Paso 1: piso y lateral izquierdo; paso 2: lateral derecho; paso 3: techo.
    fn modulo() -> (Proyecto, Vec<Paso>, [IdPieza; 4]) {
        let mut p = Proyecto::nuevo();
        let piso = caja(&mut p, DVec3::new(0.0, 0.0, 0.0), [1000.0, 500.0, 18.0]);
        let izq = caja(&mut p, DVec3::new(0.0, 0.0, 18.0), [18.0, 500.0, 764.0]);
        let der = caja(&mut p, DVec3::new(982.0, 0.0, 18.0), [18.0, 500.0, 764.0]);
        let techo = caja(&mut p, DVec3::new(0.0, 0.0, 782.0), [1000.0, 500.0, 18.0]);
        unir(&mut p, piso, izq);
        unir(&mut p, piso, der);
        unir(&mut p, izq, techo);
        unir(&mut p, der, techo);
        let pasos = vec![
            Paso {
                texto: "Piso y lateral".into(),
                piezas: vec![piso, izq],
            },
            Paso {
                texto: "Lateral derecho".into(),
                piezas: vec![der],
            },
            Paso {
                texto: "Techo".into(),
                piezas: vec![techo],
            },
        ];
        (p, pasos, [piso, izq, der, techo])
    }

    /// Paso 1: la unión piso–lateral izquierdo (las dos piezas son nuevas). Paso 2: piso–
    /// lateral derecho. Paso 3: las dos del techo. Cada unión, en un solo paso.
    #[test]
    fn cada_union_va_en_el_paso_que_la_completa() {
        let (p, pasos, _) = modulo();
        let cuantas: Vec<usize> = (0..3)
            .map(|i| uniones_del_paso(&p, &pasos, i).len())
            .collect();
        assert_eq!(cuantas, [1, 1, 2]);
        assert!(son_validas(&pasos));
        assert!(sin_paso(&p, &pasos).is_empty());
    }

    /// Paso 3 (el techo): lo armado antes va de (0, 0, 0) a (1000, 500, 782), con centro
    /// en (500, 250, 391); el techo tiene centro en (500, 250, 791): se aleja 400 en z,
    /// así que sube. Lo armado hasta el paso mide 1000 × 500 × 800: el lado mayor es 1000 y
    /// se separa 0,4 · 1000 = 400 mm hacia arriba.
    /// Paso 2 (lateral derecho): lo de antes va de x = 0 a 1000, centro x = 500; el lateral
    /// está en x = 991, así que se corre 400 hacia la derecha (+x).
    #[test]
    fn lo_nuevo_se_aleja_por_su_eje() {
        let (p, pasos, [_, _, der, techo]) = modulo();
        let e3 = explosion(&p, &pasos, 2);
        assert!(
            (e3[&techo] - DVec3::new(0.0, 0.0, 400.0)).length() < 1e-9,
            "{:?}",
            e3
        );
        let e2 = explosion(&p, &pasos, 1);
        assert!(
            (e2[&der] - DVec3::new(400.0, 0.0, 0.0)).length() < 1e-9,
            "{:?}",
            e2
        );
    }

    #[test]
    fn una_pieza_en_dos_pasos_no_vale() {
        let (_, mut pasos, [piso, ..]) = modulo();
        pasos[2].piezas.push(piso);
        assert!(!son_validas(&pasos));
    }

    /// Cambiar las instrucciones se deshace; una pieza en dos pasos no entra.
    #[test]
    fn cambiar_instrucciones_y_deshacer() {
        let (mut p, pasos, [piso, ..]) = modulo();
        let deshacer = Comando::CambiarInstrucciones(pasos.clone())
            .aplicar(&mut p)
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(p.instrucciones, pasos);
        let mut malas = pasos.clone();
        malas[1].piezas.push(piso);
        assert!(
            Comando::CambiarInstrucciones(malas)
                .aplicar(&mut p)
                .is_err()
        );
        deshacer.aplicar(&mut p).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(p.instrucciones.is_empty());
    }
}
