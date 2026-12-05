//! Uniones entre piezas: crear, cambiar y borrar, y la vista previa del panel.
//!
//! Una unión entre dos piezas del mismo componente se repite en todas sus copias, igual
//! que cualquier otra edición adentro de un componente.

use nucleo::union::Parametros;
use nucleo::{Comando, IdPieza, IdUnion, Union};

use super::Documento;
use crate::cadenas as t;

impl Documento {
    /// Une dos piezas (y sus pares en las otras copias, si están en un componente).
    /// `posiciones`: los elementos ubicados a mano, o `None` para repartirlos parejo.
    pub fn crear_union(
        &mut self,
        piezas: [IdPieza; 2],
        parametros: Parametros,
        posiciones: Option<Vec<f64>>,
    ) -> bool {
        let uniones: Vec<Union> = self
            .pares_en_copias(piezas)
            .into_iter()
            .map(|par| Union {
                id: self.proyecto.reservar_id_union(),
                piezas: par,
                parametros: parametros.clone(),
                posiciones: posiciones.clone(),
            })
            .collect();
        self.ejecutar(Comando::CrearUniones(uniones), t::ACCION_CREAR_UNION)
    }

    /// Cambia las medidas y la ubicación de los elementos de una unión (y de sus pares en
    /// las otras copias).
    pub fn editar_union(
        &mut self,
        id: IdUnion,
        parametros: Parametros,
        posiciones: Option<Vec<f64>>,
    ) -> bool {
        let editadas: Vec<Union> = self
            .correspondientes(id)
            .into_iter()
            .map(|u| Union {
                parametros: parametros.clone(),
                posiciones: posiciones.clone(),
                ..u
            })
            .collect();
        if editadas.is_empty() {
            return false;
        }
        self.ejecutar(Comando::ReemplazarUniones(editadas), t::ACCION_EDITAR_UNION)
    }

    /// Borra una unión (y sus pares en las otras copias).
    pub fn borrar_union(&mut self, id: IdUnion) -> bool {
        let ids: Vec<IdUnion> = self.correspondientes(id).iter().map(|u| u.id).collect();
        if ids.is_empty() {
            return false;
        }
        self.ejecutar(Comando::BorrarUniones(ids), t::ACCION_BORRAR_UNION)
    }

    /// Las uniones entre dos piezas.
    pub fn uniones_entre(&self, a: IdPieza, b: IdPieza) -> impl Iterator<Item = &Union> {
        self.proyecto
            .uniones
            .values()
            .filter(move |u| u.une(a) && u.une(b) && a != b)
    }

    /// Muestra (o saca, con `None`) una unión que todavía no se aplicó. Si tiene el id de
    /// una unión existente, la reemplaza en el visor mientras dura.
    pub fn poner_previa_union(&mut self, previa: Option<Union>) {
        if self.previa_union != previa {
            self.previa_union = previa;
            self.version += 1;
        }
    }

    /// La vista previa, si sus dos piezas siguen seleccionadas y existen.
    pub fn previa_union(&self) -> Option<&Union> {
        self.previa_union.as_ref().filter(|u| {
            u.piezas
                .iter()
                .all(|id| self.seleccion.contains(id) && self.proyecto.pieza(*id).is_some())
        })
    }

    /// El par de piezas y sus pares en las otras copias del componente, si las dos están
    /// en el mismo componente. Si no, solo el par.
    fn pares_en_copias(&self, par: [IdPieza; 2]) -> Vec<[IdPieza; 2]> {
        let Some(g) = self.proyecto.grupo_de(par[0]) else {
            return vec![par];
        };
        let (Some(componente), true) = (g.componente, g.contiene(par[1])) else {
            return vec![par];
        };
        let indice = |id: IdPieza| g.piezas.iter().position(|x| *x == id);
        let (Some(k0), Some(k1)) = (indice(par[0]), indice(par[1])) else {
            return vec![par];
        };
        let mut pares: Vec<[IdPieza; 2]> = self
            .proyecto
            .instancias(componente)
            .filter_map(|copia| Some([*copia.piezas.get(k0)?, *copia.piezas.get(k1)?]))
            .collect();
        if !pares.contains(&par) {
            pares.push(par);
        }
        pares
    }

    /// La unión y las del mismo tipo entre los pares de sus piezas en las otras copias.
    fn correspondientes(&self, id: IdUnion) -> Vec<Union> {
        let Some(u) = self.proyecto.uniones.get(&id) else {
            return Vec::new();
        };
        let tipo = u.tipo();
        let mut todas: Vec<Union> = vec![u.clone()];
        for [a, b] in self.pares_en_copias(u.piezas) {
            for otra in self.uniones_entre(a, b) {
                if otra.tipo() == tipo && otra.id != id {
                    todas.push(otra.clone());
                }
            }
        }
        todas
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use nucleo::{Catalogo, Movimiento, Pieza};

    use super::*;

    fn documento() -> Documento {
        Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")))
    }

    fn crear(doc: &mut Documento, origen: [f64; 3], tam: [f64; 3]) -> IdPieza {
        let id = doc.proyecto.reservar_id();
        let p = Pieza::desde_caja(
            id,
            DVec3::from(origen),
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.crear_piezas(vec![p], "Pieza nueva"));
        id
    }

    /// Un lateral y un estante a tope en T.
    fn lateral_y_estante(doc: &mut Documento) -> [IdPieza; 2] {
        let lateral = crear(doc, [0.0, 0.0, 0.0], [18.0, 400.0, 700.0]);
        let estante = crear(doc, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        [lateral, estante]
    }

    fn tarugos(cantidad: u32) -> Parametros {
        Parametros::Tarugos {
            cantidad,
            diametro: 8.0,
            largo: 35.0,
            margen: 32.0,
            profundidad_base: 12.0,
            holgura: 1.0,
        }
    }

    #[test]
    fn crear_editar_borrar_y_deshacer_una_union() {
        let mut doc = documento();
        let par = lateral_y_estante(&mut doc);
        assert!(doc.crear_union(par, tarugos(3), None));
        let id = doc.uniones_entre(par[0], par[1]).map(|u| u.id).next();
        let Some(id) = id else {
            panic!("se creó la unión");
        };
        assert!(doc.editar_union(id, tarugos(4), None));
        assert_eq!(
            doc.proyecto
                .uniones
                .get(&id)
                .map(|u| u.parametros.cantidad()),
            Some(4)
        );
        doc.deshacer();
        assert_eq!(
            doc.proyecto
                .uniones
                .get(&id)
                .map(|u| u.parametros.cantidad()),
            Some(3)
        );
        assert!(doc.borrar_union(id));
        assert!(doc.proyecto.uniones.is_empty());
        doc.deshacer();
        assert_eq!(doc.proyecto.uniones.len(), 1);
    }

    #[test]
    fn ubicar_a_mano_y_volver_a_repartir_parejo() {
        let mut doc = documento();
        let par = lateral_y_estante(&mut doc);
        assert!(doc.crear_union(par, tarugos(3), Some(vec![50.0, 120.0])));
        let id = doc.uniones_entre(par[0], par[1]).map(|u| u.id).next();
        let Some(id) = id else {
            panic!("se creó la unión");
        };
        assert_eq!(doc.proyecto.uniones.get(&id).map(Union::cantidad), Some(2));
        assert!(doc.editar_union(id, tarugos(3), None));
        assert_eq!(doc.proyecto.uniones.get(&id).map(Union::cantidad), Some(3));
        doc.deshacer();
        assert_eq!(
            doc.proyecto
                .uniones
                .get(&id)
                .and_then(|u| u.posiciones.clone()),
            Some(vec![50.0, 120.0])
        );
        // Una lista vacía no es una unión válida.
        assert!(!doc.editar_union(id, tarugos(3), Some(Vec::new())));
    }

    #[test]
    fn borrar_una_pieza_borra_sus_uniones_y_deshacer_las_trae() {
        let mut doc = documento();
        let par = lateral_y_estante(&mut doc);
        assert!(doc.crear_union(par, tarugos(3), None));
        doc.seleccionar([par[1]], false);
        doc.borrar_seleccion();
        assert!(doc.proyecto.pieza(par[1]).is_none());
        assert!(doc.proyecto.uniones.is_empty());
        doc.deshacer();
        assert!(doc.proyecto.pieza(par[1]).is_some());
        assert_eq!(doc.proyecto.uniones.len(), 1);
    }

    #[test]
    fn copiar_las_dos_piezas_copia_la_union() {
        let mut doc = documento();
        let par = lateral_y_estante(&mut doc);
        assert!(doc.crear_union(par, tarugos(3), None));
        let mov = Movimiento::traslacion(DVec3::new(1000.0, 0.0, 0.0));
        let nuevas = doc
            .copiar(&par, &[mov], "Copiar")
            .unwrap_or_else(|| panic!("se copió"));
        assert_eq!(doc.proyecto.uniones.len(), 2);
        assert_eq!(doc.uniones_entre(nuevas[0], nuevas[1]).count(), 1);
        // Copiar una sola de las piezas no copia la unión.
        assert!(
            doc.copiar(&par[..1], &[mov.repetido(2)], "Copiar")
                .is_some()
        );
        assert_eq!(doc.proyecto.uniones.len(), 2);
    }

    #[test]
    fn en_un_componente_la_union_va_a_todas_las_copias() {
        let mut doc = documento();
        let par = lateral_y_estante(&mut doc);
        doc.seleccionar(par, false);
        doc.agrupar(true);
        let mov = Movimiento::traslacion(DVec3::new(1000.0, 0.0, 0.0));
        let copia = doc
            .copiar(&par, &[mov], "Copiar")
            .unwrap_or_else(|| panic!("se copió"));
        assert!(doc.abrir_grupo_de(par[0]));
        assert!(doc.crear_union(par, tarugos(3), None));
        assert_eq!(doc.proyecto.uniones.len(), 2);
        assert_eq!(doc.uniones_entre(copia[0], copia[1]).count(), 1);
        // Cambiar una cambia la otra, y borrar una borra las dos.
        let id = doc.uniones_entre(par[0], par[1]).map(|u| u.id).next();
        let Some(id) = id else {
            panic!("está la unión");
        };
        assert!(doc.editar_union(id, tarugos(5), None));
        assert!(
            doc.uniones_entre(copia[0], copia[1])
                .all(|u| u.parametros.cantidad() == 5)
        );
        assert!(doc.borrar_union(id));
        assert!(doc.proyecto.uniones.is_empty());
    }

    #[test]
    fn la_vista_previa_sigue_a_la_seleccion() {
        let mut doc = documento();
        let par = lateral_y_estante(&mut doc);
        doc.seleccionar(par, false);
        let v = doc.version();
        doc.poner_previa_union(Some(Union {
            id: IdUnion(0),
            piezas: par,
            parametros: tarugos(2),
            posiciones: None,
        }));
        assert!(doc.version() > v);
        assert!(doc.previa_union().is_some());
        doc.seleccionar([par[0]], false);
        assert!(doc.previa_union().is_none());
    }
}
