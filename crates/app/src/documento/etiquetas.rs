//! Etiquetas (capas): crearlas, renombrarlas, prenderlas y apagarlas, y ponérselas a las
//! piezas. Todo pasa por comandos, así que se deshace.

use nucleo::{Comando, Etiqueta, IdEtiqueta, IdPieza, Pieza};

use super::Documento;
use crate::cadenas as t;

impl Documento {
    /// Crea una etiqueta con un nombre libre («Etiqueta 1», «Etiqueta 2»…).
    pub fn crear_etiqueta(&mut self) -> Option<IdEtiqueta> {
        let nombre = (1..)
            .map(|n| format!("{} {n}", t::ETIQUETA_NUEVA))
            .find(|n| !self.proyecto.etiquetas.values().any(|e| &e.nombre == n))?;
        let id = self.proyecto.reservar_id_etiqueta();
        let e = Etiqueta {
            id,
            nombre,
            visible: true,
        };
        self.ejecutar(Comando::CrearEtiquetas(vec![e]), t::ACCION_ETIQUETA_NUEVA)
            .then_some(id)
    }

    pub fn renombrar_etiqueta(&mut self, id: IdEtiqueta, nombre: &str) {
        let nombre = nombre.trim();
        let Some(e) = self.proyecto.etiquetas.get(&id) else {
            return;
        };
        if nombre.is_empty() || e.nombre == nombre {
            return;
        }
        let e = Etiqueta {
            nombre: nombre.to_owned(),
            ..e.clone()
        };
        self.ejecutar(
            Comando::ReemplazarEtiquetas(vec![e]),
            t::ACCION_RENOMBRAR_ETIQUETA,
        );
    }

    /// Prende o apaga una etiqueta: sus piezas se ven o no.
    pub fn poner_etiqueta_visible(&mut self, id: IdEtiqueta, visible: bool) {
        let Some(e) = self.proyecto.etiquetas.get(&id) else {
            return;
        };
        if e.visible == visible {
            return;
        }
        let e = Etiqueta {
            visible,
            ..e.clone()
        };
        let descripcion = if visible {
            t::ACCION_MOSTRAR_ETIQUETA
        } else {
            t::ACCION_OCULTAR_ETIQUETA
        };
        self.ejecutar(Comando::ReemplazarEtiquetas(vec![e]), descripcion);
    }

    /// Borra una etiqueta; sus piezas quedan sin etiqueta (no se borran).
    pub fn borrar_etiqueta(&mut self, id: IdEtiqueta) {
        if !self.proyecto.etiquetas.contains_key(&id) {
            return;
        }
        let sueltas: Vec<Pieza> = self
            .proyecto
            .piezas_con_etiqueta(id)
            .map(|p| Pieza {
                etiqueta: None,
                ..p.clone()
            })
            .collect();
        let mut pasos = Vec::new();
        if !sueltas.is_empty() {
            pasos.push(Comando::ReemplazarPiezas(sueltas));
        }
        pasos.push(Comando::BorrarEtiquetas(vec![id]));
        self.ejecutar(Comando::Lote(pasos), t::ACCION_BORRAR_ETIQUETA);
    }

    /// Les pone una etiqueta (o ninguna) a las piezas.
    pub fn poner_etiqueta(&mut self, ids: &[IdPieza], etiqueta: Option<IdEtiqueta>) {
        let piezas: Vec<Pieza> = ids
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id))
            .filter(|p| p.etiqueta != etiqueta)
            .map(|p| Pieza {
                etiqueta,
                ..p.clone()
            })
            .collect();
        if piezas.is_empty() {
            return;
        }
        self.ejecutar(Comando::ReemplazarPiezas(piezas), t::ACCION_PONER_ETIQUETA);
    }

    /// Pone (o saca) el color de identificación de las piezas.
    pub fn poner_color(&mut self, ids: &[IdPieza], color: Option<[u8; 3]>) {
        let piezas: Vec<Pieza> = ids
            .iter()
            .filter_map(|id| self.proyecto.pieza(*id))
            .filter(|p| p.color != color)
            .map(|p| Pieza { color, ..p.clone() })
            .collect();
        if piezas.is_empty() {
            return;
        }
        self.ejecutar(Comando::ReemplazarPiezas(piezas), t::ACCION_COLOR);
    }

    /// La etiqueta de una pieza, si tiene una que exista.
    pub fn etiqueta_de(&self, p: &Pieza) -> Option<&Etiqueta> {
        p.etiqueta.and_then(|e| self.proyecto.etiquetas.get(&e))
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use nucleo::Catalogo;

    use super::*;

    fn documento_con_piezas() -> (Documento, IdPieza, IdPieza) {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        let mut ids = Vec::new();
        for x in [0.0, 800.0] {
            let id = doc.proyecto.reservar_id();
            let p = Pieza::desde_caja(
                id,
                DVec3::new(x, 0.0, 0.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [600.0, 400.0, 18.0],
                doc.material_actual.clone(),
            )
            .unwrap_or_else(|| panic!("medidas válidas"));
            assert!(doc.ejecutar(Comando::CrearPiezas(vec![p]), "Pieza nueva"));
            ids.push(id);
        }
        (doc, ids[0], ids[1])
    }

    #[test]
    fn apagar_una_etiqueta_oculta_sus_piezas_y_la_saca_de_la_seleccion() {
        let (mut doc, a, b) = documento_con_piezas();
        let e = doc.crear_etiqueta().unwrap_or_else(|| panic!("se crea"));
        doc.poner_etiqueta(&[a], Some(e));
        doc.seleccionar([a, b], false);
        doc.poner_etiqueta_visible(e, false);
        let visibles: Vec<IdPieza> = doc.proyecto.piezas_visibles().map(|p| p.id).collect();
        assert_eq!(visibles, vec![b]);
        assert!(
            !doc.esta_seleccionada(a),
            "lo que no se ve no queda elegido"
        );
        doc.deshacer();
        assert_eq!(doc.proyecto.piezas_visibles().count(), 2);
    }

    #[test]
    fn borrar_una_etiqueta_deja_las_piezas_y_se_deshace() {
        let (mut doc, a, _) = documento_con_piezas();
        let e = doc.crear_etiqueta().unwrap_or_else(|| panic!("se crea"));
        let segunda = doc.crear_etiqueta().unwrap_or_else(|| panic!("se crea"));
        assert_ne!(
            doc.proyecto.etiquetas[&e].nombre, doc.proyecto.etiquetas[&segunda].nombre,
            "nombres distintos"
        );
        doc.poner_etiqueta(&[a], Some(e));
        doc.borrar_etiqueta(e);
        assert!(!doc.proyecto.etiquetas.contains_key(&e));
        assert_eq!(doc.proyecto.pieza(a).and_then(|p| p.etiqueta), None);
        doc.deshacer();
        assert_eq!(doc.proyecto.pieza(a).and_then(|p| p.etiqueta), Some(e));
    }

    #[test]
    fn el_color_de_identificacion_tapa_el_del_material() {
        let (mut doc, a, _) = documento_con_piezas();
        doc.poner_color(&[a], Some([10, 20, 30]));
        let p = doc.proyecto.pieza(a).cloned().unwrap_or_else(|| panic!());
        assert_eq!(doc.color_de_pieza(&p), [10, 20, 30]);
        doc.poner_color(&[a], None);
        let p = doc.proyecto.pieza(a).cloned().unwrap_or_else(|| panic!());
        assert_ne!(doc.color_de_pieza(&p), [10, 20, 30]);
    }
}
