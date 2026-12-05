//! Comandos: la única forma de cambiar el modelo (patrón command).
//!
//! Cada comando, al aplicarse, devuelve su inverso: el comando que deja el proyecto como
//! estaba. El [`crate::historial::Historial`] guarda esos inversos para deshacer, y al
//! deshacer obtiene a su vez el comando para rehacer.

use crate::pieza::{IdPieza, Pieza};
use crate::proyecto::Proyecto;

#[derive(Clone, Debug, PartialEq)]
pub enum Comando {
    /// Agrega piezas nuevas (con ids reservados con [`Proyecto::reservar_id`]).
    CrearPiezas(Vec<Pieza>),
    /// Saca piezas del proyecto.
    BorrarPiezas(Vec<IdPieza>),
    /// Reemplaza piezas existentes por una versión nueva: sirve para mover, rotar y
    /// cambiar cualquier propiedad. El id de cada pieza dice cuál reemplaza.
    ReemplazarPiezas(Vec<Pieza>),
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
            }
            Comando::ReemplazarPiezas(piezas) => {
                if piezas.is_empty() {
                    return Err(ErrorModelo::Vacio);
                }
                for p in piezas {
                    if !proyecto.piezas.contains_key(&p.id) {
                        return Err(ErrorModelo::PiezaInexistente(p.id));
                    }
                    if !p.medidas.son_validas() {
                        return Err(ErrorModelo::MedidasInvalidas(p.id));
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

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::material::IdMaterial;

    fn tabla(p: &mut Proyecto, x: f64) -> Pieza {
        let id = p.reservar_id();
        Pieza::desde_caja(
            id,
            DVec3::new(x, 0.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("pino_elliottii"),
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

    #[test]
    fn no_se_puede_crear_dos_veces_el_mismo_id() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, 0.0);
        assert_eq!(
            Comando::CrearPiezas(vec![a.clone(), a.clone()]).aplicar(&mut p),
            Err(ErrorModelo::IdRepetido(a.id))
        );
    }
}
