//! El documento abierto: proyecto, historial de deshacer, catálogo y selección.
//!
//! Todo cambio al proyecto pasa por [`Documento::ejecutar`], que usa el patrón command de
//! `nucleo`. La selección no es parte del modelo: no entra al historial.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use nucleo::material::MATERIAL_POR_DEFECTO;
use nucleo::{Catalogo, Comando, Historial, IdMaterial, IdPieza, Material, Proyecto};

use crate::cadenas as t;

/// Cuánto tiempo queda a la vista un mensaje en la barra de estado.
const DURACION_MENSAJE: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoMensaje {
    Info,
    Error,
}

pub struct Mensaje {
    pub texto: String,
    pub tipo: TipoMensaje,
    desde: Instant,
}

pub struct Documento {
    pub proyecto: Proyecto,
    historial: Historial,
    pub catalogo: Catalogo,
    seleccion: BTreeSet<IdPieza>,
    /// Material para las piezas nuevas.
    pub material_actual: IdMaterial,
    /// Cambia con cada cambio del modelo o de la selección: el visor lo usa para saber
    /// cuándo rearmar la escena.
    version: u64,
    mensaje: Option<Mensaje>,
}

impl Documento {
    pub fn new(catalogo: Catalogo) -> Self {
        Self {
            proyecto: Proyecto::nuevo(),
            historial: Historial::default(),
            catalogo,
            seleccion: BTreeSet::new(),
            material_actual: IdMaterial::from(MATERIAL_POR_DEFECTO),
            version: 0,
            mensaje: None,
        }
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// Aplica un comando y lo deja en el historial. Si falla, avisa en la barra de estado.
    pub fn ejecutar(&mut self, comando: Comando, descripcion: &str) -> bool {
        match self
            .historial
            .ejecutar(&mut self.proyecto, comando, descripcion)
        {
            Ok(()) => {
                self.limpiar_seleccion_inexistente();
                self.version += 1;
                true
            }
            Err(e) => {
                self.avisar_error(format!("{} {e}", t::ERROR_COMANDO));
                false
            }
        }
    }

    pub fn deshacer(&mut self) {
        match self.historial.deshacer(&mut self.proyecto) {
            Ok(Some(desc)) => self.avisar(format!("{} {desc}", t::MENSAJE_DESHECHO)),
            Ok(None) => self.avisar(t::MENSAJE_NADA_PARA_DESHACER.to_owned()),
            Err(e) => self.avisar_error(format!("{} {e}", t::ERROR_COMANDO)),
        }
        self.limpiar_seleccion_inexistente();
        self.version += 1;
    }

    pub fn rehacer(&mut self) {
        match self.historial.rehacer(&mut self.proyecto) {
            Ok(Some(desc)) => self.avisar(format!("{} {desc}", t::MENSAJE_REHECHO)),
            Ok(None) => self.avisar(t::MENSAJE_NADA_PARA_REHACER.to_owned()),
            Err(e) => self.avisar_error(format!("{} {e}", t::ERROR_COMANDO)),
        }
        self.limpiar_seleccion_inexistente();
        self.version += 1;
    }

    pub fn descripcion_deshacer(&self) -> Option<&str> {
        self.historial.descripcion_deshacer()
    }

    pub fn descripcion_rehacer(&self) -> Option<&str> {
        self.historial.descripcion_rehacer()
    }

    // --- Selección ---

    pub fn seleccion(&self) -> &BTreeSet<IdPieza> {
        &self.seleccion
    }

    pub fn esta_seleccionada(&self, id: IdPieza) -> bool {
        self.seleccion.contains(&id)
    }

    pub fn seleccionar(&mut self, ids: impl IntoIterator<Item = IdPieza>, agregar: bool) {
        if !agregar {
            self.seleccion.clear();
        }
        self.seleccion.extend(ids);
        self.version += 1;
    }

    pub fn alternar_seleccion(&mut self, id: IdPieza) {
        if !self.seleccion.remove(&id) {
            self.seleccion.insert(id);
        }
        self.version += 1;
    }

    pub fn deseleccionar_todo(&mut self) {
        if !self.seleccion.is_empty() {
            self.seleccion.clear();
            self.version += 1;
        }
    }

    pub fn seleccionar_todo(&mut self) {
        let ids: Vec<IdPieza> = self.proyecto.piezas_visibles().map(|p| p.id).collect();
        self.seleccionar(ids, false);
    }

    pub fn borrar_seleccion(&mut self) {
        if self.seleccion.is_empty() {
            self.avisar(t::MENSAJE_NADA_SELECCIONADO.to_owned());
            return;
        }
        let ids: Vec<IdPieza> = self.seleccion.iter().copied().collect();
        self.ejecutar(Comando::BorrarPiezas(ids), t::ACCION_BORRAR);
    }

    fn limpiar_seleccion_inexistente(&mut self) {
        let piezas = &self.proyecto.piezas;
        self.seleccion.retain(|id| piezas.contains_key(id));
    }

    // --- Materiales ---

    pub fn material(&self, id: &IdMaterial) -> Option<&Material> {
        self.catalogo.get(id)
    }

    /// Color sRGB de una pieza: el propio si tiene, si no el de su material.
    pub fn color_de_pieza(&self, pieza: &nucleo::Pieza) -> [u8; 3] {
        pieza.color.unwrap_or_else(|| {
            self.material(&pieza.material)
                .map_or(COLOR_SIN_MATERIAL, Material::color)
        })
    }

    // --- Mensajes de la barra de estado ---

    pub fn avisar(&mut self, texto: String) {
        self.mensaje = Some(Mensaje {
            texto,
            tipo: TipoMensaje::Info,
            desde: Instant::now(),
        });
    }

    pub fn avisar_error(&mut self, texto: String) {
        log::warn!("{texto}");
        self.mensaje = Some(Mensaje {
            texto,
            tipo: TipoMensaje::Error,
            desde: Instant::now(),
        });
    }

    /// El mensaje vigente, si todavía no venció.
    pub fn mensaje(&self) -> Option<&Mensaje> {
        self.mensaje
            .as_ref()
            .filter(|m| m.desde.elapsed() < DURACION_MENSAJE)
    }
}

/// Gris para una pieza cuyo material no está en el catálogo.
const COLOR_SIN_MATERIAL: [u8; 3] = [160, 160, 160];

#[cfg(test)]
mod tests {
    use glam::DVec3;
    use nucleo::Pieza;

    use super::*;

    fn documento() -> Documento {
        Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")))
    }

    fn crear(doc: &mut Documento) -> IdPieza {
        let id = doc.proyecto.reservar_id();
        let p = Pieza::desde_caja(
            id,
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            doc.material_actual.clone(),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        assert!(doc.ejecutar(Comando::CrearPiezas(vec![p]), "Pieza nueva"));
        id
    }

    #[test]
    fn borrar_la_seleccion_y_deshacer() {
        let mut doc = documento();
        let a = crear(&mut doc);
        let b = crear(&mut doc);
        doc.seleccionar([a], false);
        doc.borrar_seleccion();
        assert!(doc.proyecto.pieza(a).is_none());
        assert!(doc.proyecto.pieza(b).is_some());
        assert!(
            doc.seleccion().is_empty(),
            "la pieza borrada sale de la selección"
        );
        doc.deshacer();
        assert!(doc.proyecto.pieza(a).is_some());
    }

    #[test]
    fn deshacer_una_creacion_saca_la_pieza_de_la_seleccion() {
        let mut doc = documento();
        let a = crear(&mut doc);
        doc.seleccionar([a], false);
        doc.deshacer();
        assert!(doc.seleccion().is_empty());
    }

    #[test]
    fn la_version_cambia_con_el_modelo_y_con_la_seleccion() {
        let mut doc = documento();
        let v0 = doc.version();
        let a = crear(&mut doc);
        let v1 = doc.version();
        assert!(v1 > v0);
        doc.alternar_seleccion(a);
        assert!(doc.version() > v1);
        assert!(doc.esta_seleccionada(a));
        doc.alternar_seleccion(a);
        assert!(!doc.esta_seleccionada(a));
    }

    #[test]
    fn el_color_sale_del_material_o_de_la_pieza() {
        let mut doc = documento();
        let a = crear(&mut doc);
        let p = doc
            .proyecto
            .pieza(a)
            .cloned()
            .unwrap_or_else(|| panic!("existe"));
        let pino = doc
            .material(&IdMaterial::from(MATERIAL_POR_DEFECTO))
            .map(Material::color);
        assert_eq!(Some(doc.color_de_pieza(&p)), pino);
        let mut roja = p;
        roja.color = Some([255, 0, 0]);
        assert_eq!(doc.color_de_pieza(&roja), [255, 0, 0]);
    }
}
