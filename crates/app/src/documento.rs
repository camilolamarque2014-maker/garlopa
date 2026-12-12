//! El documento abierto: proyecto, historial de deshacer, catálogo y selección.
//!
//! Todo cambio al proyecto pasa por [`Documento::ejecutar`], que usa el patrón command de
//! `nucleo`. La selección no es parte del modelo: no entra al historial.

mod acomodar;
mod anotaciones;
mod aperturas;
mod biblioteca;
mod edicion;
mod etiquetas;
mod plantillas;
mod uniones;
mod versiones;

pub use acomodar::Alineacion;
pub use anotaciones::Anotacion;
pub(crate) use plantillas::MACIZO_DE_PRUEBA;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use exportar::archivo::Manifiesto;
use exportar::historial::Versiones;
use geometria::validaciones::{Aviso, validar, validar_union};

use nucleo::datos_simulacion::DatosSimulacion;
use nucleo::herrajes::DatosHerrajes;
use nucleo::insumos::Insumos;
use nucleo::material::MATERIAL_POR_DEFECTO;
use nucleo::taller::Taller;
use nucleo::{
    Catalogo, Comando, Grupo, Historial, IdGrupo, IdMaterial, IdPieza, Material, Pieza, Proyecto,
    Union,
};

use crate::cadenas as t;

/// Cuánto tiempo queda a la vista un mensaje en la barra de estado.
const DURACION_MENSAJE: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoMensaje {
    Info,
    Error,
    /// Algo salió bien y conviene que se note (por ejemplo, guardar en la biblioteca).
    Exito,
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
    /// Herrajes y reglas de ensambles, con fuentes.
    pub herrajes: DatosHerrajes,
    /// Cola, tapacantos, sobremedidas y hoja de sierra, con fuentes (para el despiece).
    pub insumos: Insumos,
    /// Fluencia, presets de carga y ensayos de vuelco, con fuentes (para la simulación).
    pub datos_simulacion: DatosSimulacion,
    /// El preset que usa la herramienta Cargas (`None`: se escriben los kg). Es un ajuste
    /// de la interfaz, no del proyecto.
    pub preset_carga: Option<String>,
    /// Los escenarios de vuelco que se suman (panel Simulación). Ajuste de la interfaz.
    pub escenarios_vuelco: simulacion::vuelco::Escenarios,
    /// Desde cuándo se reproduce la animación del vuelco («Ver cómo vuelca»).
    pub reproducir_vuelco: Option<std::time::Instant>,
    /// El perfil de taller del usuario. Es una preferencia de la app, no del proyecto:
    /// no se guarda en el archivo ni cambia al abrir otro.
    pub taller: Taller,
    seleccion: BTreeSet<IdPieza>,
    /// Grupo que se está editando por dentro (doble clic). Las demás piezas se ven
    /// atenuadas y no se pueden señalar.
    grupo_abierto: Option<IdGrupo>,
    /// La cota o guía elegida (aparte de la selección de piezas).
    anotacion: Option<Anotacion>,
    /// Material para las piezas nuevas.
    pub material_actual: IdMaterial,
    /// Cambia con cada cambio del modelo o de la selección: el visor lo usa para saber
    /// cuándo rearmar la escena.
    version: u64,
    mensaje: Option<Mensaje>,
    /// Dónde está guardado el proyecto (`None` si todavía no se guardó).
    ruta: Option<PathBuf>,
    /// Autor, fechas y versión del archivo; se actualiza al guardar.
    pub manifiesto: Manifiesto,
    /// Versiones guardadas del proyecto (viajan en el archivo, en `historial/`).
    pub versiones: Versiones,
    /// Unión que se está armando en el panel y todavía no se aplicó.
    previa_union: Option<Union>,
    /// Cambia solo con los cambios del modelo (no con la selección): para saber cuándo
    /// rehacer las validaciones.
    modelo: u64,
    /// Los avisos de las uniones (validaciones en vivo) y de qué estado del modelo son.
    avisos: Vec<Aviso>,
    modelo_avisos: Option<u64>,
    /// Cajones y puertas del modelo (modo Probar) y de qué estado del modelo son.
    moviles: simulacion::cinematica::Moviles,
    modelo_moviles: Option<u64>,
    /// Cuánto está abierto cada cajón o puerta (por su unión). Estado de la interfaz.
    aperturas: std::collections::BTreeMap<nucleo::IdUnion, f64>,
    /// Cambia con cada cambio de las aperturas.
    version_aperturas: u64,
    /// Lo que choca ahora con lo abierto, y de qué modelo y aperturas es.
    chocando: BTreeSet<simulacion::choques::Cosa>,
    clave_chocando: Option<(u64, u64)>,
    /// Las piezas de los cajones y puertas abiertos, en su lugar abierto (al día con
    /// `clave_chocando`): se eligen donde se ven.
    abiertas: std::collections::BTreeMap<IdPieza, Pieza>,
}

impl Documento {
    pub fn new(catalogo: Catalogo) -> Self {
        Self {
            proyecto: Proyecto::nuevo(),
            historial: Historial::default(),
            catalogo,
            herrajes: DatosHerrajes::default(),
            insumos: Insumos::default(),
            datos_simulacion: DatosSimulacion::default(),
            preset_carga: None,
            escenarios_vuelco: simulacion::vuelco::Escenarios::default(),
            reproducir_vuelco: None,
            taller: Taller::default(),
            seleccion: BTreeSet::new(),
            grupo_abierto: None,
            anotacion: None,
            material_actual: IdMaterial::from(MATERIAL_POR_DEFECTO),
            version: 0,
            mensaje: None,
            ruta: None,
            manifiesto: Manifiesto::nuevo(env!("CARGO_PKG_VERSION")),
            versiones: Versiones::default(),
            previa_union: None,
            modelo: 0,
            avisos: Vec::new(),
            modelo_avisos: None,
            moviles: simulacion::cinematica::Moviles::default(),
            modelo_moviles: None,
            aperturas: std::collections::BTreeMap::new(),
            version_aperturas: 0,
            chocando: BTreeSet::new(),
            clave_chocando: None,
            abiertas: std::collections::BTreeMap::new(),
        }
    }

    // --- Validaciones ---

    /// Rehace las validaciones si cambió el modelo desde la última vez.
    pub fn actualizar_avisos(&mut self) {
        if self.modelo_avisos == Some(self.modelo) {
            return;
        }
        let avisos = validar(&self.proyecto, &self.herrajes, &|id| self.material(id));
        self.avisos = avisos;
        self.modelo_avisos = Some(self.modelo);
    }

    /// Los avisos de todas las uniones, como quedaron en el último `actualizar_avisos`.
    pub fn avisos(&self) -> &[Aviso] {
        &self.avisos
    }

    /// Los avisos de una unión que puede no estar en el proyecto (la vista previa).
    pub fn validar_union(&self, u: &Union) -> Vec<Aviso> {
        validar_union(u, &self.proyecto, &self.herrajes, &|id| self.material(id))
    }

    // --- Archivo ---

    pub fn ruta(&self) -> Option<&Path> {
        self.ruta.as_deref()
    }

    /// El nombre que va en el título: el del archivo sin la extensión, o "Sin título".
    pub fn nombre_visible(&self) -> String {
        self.ruta.as_deref().and_then(Path::file_stem).map_or_else(
            || t::SIN_TITULO.to_owned(),
            |n| n.to_string_lossy().into_owned(),
        )
    }

    pub fn hay_cambios(&self) -> bool {
        self.historial.hay_cambios_sin_guardar()
    }

    /// Cambia el autor y la escuela del archivo. No es parte del modelo (no se deshace),
    /// pero deja el proyecto con cambios sin guardar.
    pub fn cambiar_datos(&mut self, autor: &str, escuela: &str) {
        let (autor, escuela) = (autor.trim(), escuela.trim());
        if self.manifiesto.autor == autor && self.manifiesto.escuela == escuela {
            return;
        }
        self.manifiesto.autor = autor.to_owned();
        self.manifiesto.escuela = escuela.to_owned();
        self.historial.olvidar_guardado();
        self.version += 1;
    }

    /// Después de guardar en `ruta`.
    pub fn marcar_guardado(&mut self, ruta: PathBuf) {
        self.ruta = Some(ruta);
        self.historial.marcar_guardado();
    }

    /// Cambia el proyecto entero (Nuevo, Abrir, Recuperar). El historial empieza de cero.
    /// `con_cambios` deja el proyecto marcado como no guardado (al recuperar).
    pub fn reemplazar(
        &mut self,
        proyecto: Proyecto,
        ruta: Option<PathBuf>,
        manifiesto: Manifiesto,
        con_cambios: bool,
    ) {
        self.proyecto = proyecto;
        self.ruta = ruta;
        self.manifiesto = manifiesto;
        // Las versiones son del archivo: quien abre uno las pone después.
        self.versiones = Versiones::default();
        self.historial.reiniciar();
        if con_cambios {
            self.historial.olvidar_guardado();
        }
        self.seleccion.clear();
        self.grupo_abierto = None;
        self.previa_union = None;
        // El material de las piezas nuevas puede haber sido uno propio del proyecto anterior.
        if self.material(&self.material_actual).is_none() {
            self.material_actual = IdMaterial::from(MATERIAL_POR_DEFECTO);
        }
        self.version += 1;
        self.modelo += 1;
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// Como [`Self::version`], pero cambia solo con el modelo (no con la selección).
    pub fn modelo(&self) -> u64 {
        self.modelo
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
                self.modelo += 1;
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
        self.modelo += 1;
    }

    pub fn rehacer(&mut self) {
        match self.historial.rehacer(&mut self.proyecto) {
            Ok(Some(desc)) => self.avisar(format!("{} {desc}", t::MENSAJE_REHECHO)),
            Ok(None) => self.avisar(t::MENSAJE_NADA_PARA_REHACER.to_owned()),
            Err(e) => self.avisar_error(format!("{} {e}", t::ERROR_COMANDO)),
        }
        self.limpiar_seleccion_inexistente();
        self.version += 1;
        self.modelo += 1;
    }

    /// Cambia con cada comando, deshacer o rehacer: sirve para saber si lo último que hay en
    /// el historial sigue siendo lo que hizo una herramienta.
    pub fn revision(&self) -> u64 {
        self.historial.revision()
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

    /// Selecciona piezas. Una pieza de un grupo cerrado trae a todo su grupo.
    pub fn seleccionar(&mut self, ids: impl IntoIterator<Item = IdPieza>, agregar: bool) {
        if !agregar {
            self.seleccion.clear();
        }
        self.anotacion = None;
        let unidades: Vec<IdPieza> = ids.into_iter().flat_map(|id| self.unidad(id)).collect();
        self.seleccion.extend(unidades);
        self.version += 1;
    }

    /// Suma o saca de la selección la pieza (o su grupo entero).
    pub fn alternar_seleccion(&mut self, id: IdPieza) {
        let unidad = self.unidad(id);
        if unidad.iter().all(|id| self.seleccion.contains(id)) {
            for id in &unidad {
                self.seleccion.remove(id);
            }
        } else {
            self.seleccion.extend(unidad);
        }
        self.version += 1;
    }

    pub fn deseleccionar_todo(&mut self) {
        self.anotacion = None;
        if !self.seleccion.is_empty() {
            self.seleccion.clear();
            self.version += 1;
        }
    }

    pub fn seleccionar_todo(&mut self) {
        let ids: Vec<IdPieza> = self.piezas_elegibles().map(|p| p.id).collect();
        self.seleccionar(ids, false);
    }

    // --- Grupos ---

    /// Lo que se selecciona al señalar una pieza: su grupo entero, salvo que sea el grupo
    /// que se está editando.
    pub fn unidad(&self, id: IdPieza) -> Vec<IdPieza> {
        match self.proyecto.grupo_de(id) {
            Some(g) if Some(g.id) != self.grupo_abierto => g.piezas.clone(),
            _ => vec![id],
        }
    }

    pub fn grupo_abierto(&self) -> Option<&Grupo> {
        self.grupo_abierto
            .and_then(|id| self.proyecto.grupos.get(&id))
    }

    /// Las piezas que se pueden señalar con el mouse: las visibles y, con un grupo abierto,
    /// solo las de ese grupo. Las de un cajón o una puerta abiertos vienen en su lugar
    /// abierto, que es donde se ven: así se puede elegir lo que tapaban.
    pub fn piezas_elegibles(&self) -> impl Iterator<Item = &Pieza> + Clone {
        let abierto = self.grupo_abierto();
        self.proyecto
            .piezas
            .values()
            .filter(move |p| self.proyecto.se_ve(p) && abierto.is_none_or(|g| g.contiene(p.id)))
            .map(|p| self.abiertas.get(&p.id).unwrap_or(p))
    }

    /// Si la pieza queda atenuada (hay un grupo abierto y ella está afuera).
    pub fn esta_atenuada(&self, id: IdPieza) -> bool {
        self.grupo_abierto().is_some_and(|g| !g.contiene(id))
    }

    /// Entra a editar el grupo de la pieza (doble clic). Devuelve `false` si la pieza no está
    /// en un grupo.
    pub fn abrir_grupo_de(&mut self, id: IdPieza) -> bool {
        let Some(g) = self.proyecto.grupo_de(id) else {
            return false;
        };
        let (id_grupo, nombre, componente) = (g.id, g.nombre.clone(), g.componente.is_some());
        self.grupo_abierto = Some(id_grupo);
        self.seleccion.clear();
        self.version += 1;
        if componente {
            self.avisar(format!(
                "{} «{nombre}». {} {}",
                t::MENSAJE_EDITANDO_COMPONENTE,
                t::MENSAJE_COMPONENTE_TODAS,
                t::MENSAJE_SALIR_GRUPO
            ));
        } else {
            self.avisar(format!(
                "{} «{nombre}». {}",
                t::MENSAJE_EDITANDO_GRUPO,
                t::MENSAJE_SALIR_GRUPO
            ));
        }
        true
    }

    /// Sale del grupo que se está editando y lo deja seleccionado. Devuelve `false` si no
    /// había ninguno abierto.
    pub fn cerrar_grupo(&mut self) -> bool {
        let Some(g) = self.grupo_abierto() else {
            self.grupo_abierto = None;
            return false;
        };
        let piezas = g.piezas.clone();
        self.grupo_abierto = None;
        self.seleccion = piezas.into_iter().collect();
        self.version += 1;
        true
    }

    /// Después de un cambio: saca de la selección lo que ya no existe o quedó oculto, y sale
    /// del grupo abierto si el grupo ya no existe.
    fn limpiar_seleccion_inexistente(&mut self) {
        let proyecto = &self.proyecto;
        self.seleccion
            .retain(|id| proyecto.pieza(*id).is_some_and(|p| proyecto.se_ve(p)));
        if self
            .grupo_abierto
            .is_some_and(|id| !self.proyecto.grupos.contains_key(&id))
        {
            self.grupo_abierto = None;
        }
    }

    // --- Materiales ---

    /// Un material: primero los propios del proyecto, después el catálogo.
    pub fn material(&self, id: &IdMaterial) -> Option<&Material> {
        self.proyecto
            .materiales_propios
            .get(id)
            .or_else(|| self.catalogo.get(id))
    }

    /// Todos los materiales: los del catálogo ordenados por categoría y nombre, y al final
    /// los propios del proyecto.
    pub fn materiales(&self) -> Vec<&Material> {
        let mut v = self.catalogo.ordenados();
        v.extend(self.proyecto.materiales_propios.values());
        v
    }

    pub fn es_material_propio(&self, id: &IdMaterial) -> bool {
        self.proyecto.materiales_propios.contains_key(id)
    }

    /// Color sRGB de una pieza: el propio si tiene, si no el de su material.
    pub fn color_de_pieza(&self, pieza: &Pieza) -> [u8; 3] {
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

    /// Un aviso de que algo salió bien: además de la barra de estado, se muestra arriba
    /// del visor.
    pub fn avisar_exito(&mut self, texto: String) {
        self.mensaje = Some(Mensaje {
            texto,
            tipo: TipoMensaje::Exito,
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
