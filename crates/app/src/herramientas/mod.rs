//! Herramientas del visor (Seleccionar, Pieza nueva…). Cada una recibe lo que hizo el
//! mouse en el visor, muestra una vista previa y, al terminar, manda un comando.

mod apuntar;
mod encastre;
mod mover;
mod pieza_nueva;
mod rotar;
mod seleccion;

use std::collections::BTreeSet;
use std::sync::Arc;

use egui::{Painter, Pos2, Rect};
use geometria::picking::{MallasPiezas, Rayo};
use glam::{DVec2, DVec3, Mat4, Vec2};
use nucleo::medida::{self, Entrada};
use nucleo::{IdPieza, Pieza};
use render::Escena;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

pub use mover::Mover;
pub use pieza_nueva::PiezaNueva;
pub use rotar::Rotar;
pub use seleccion::Seleccion;

/// Flechas del teclado durante Mover o Rotar: bloquean a un eje, como en SketchUp
/// (→ rojo, ← verde, ↑ azul; ↓ lo libera).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeclaEje {
    Eje(usize),
    Libre,
}

/// Cómo tiene que cambiar el dibujo del modelo mientras trabaja una herramienta.
#[derive(Default)]
pub struct AjustesEscena {
    /// Piezas bajo el mouse (se resaltan sus aristas).
    pub resaltadas: BTreeSet<IdPieza>,
    /// Piezas que no se dibujan en su lugar (porque se están moviendo).
    pub reemplazadas: BTreeSet<IdPieza>,
    /// Piezas provisorias (movidas o copias), dibujadas como seleccionadas.
    pub extra: Vec<Pieza>,
}

/// Lo que pasó con el mouse en el visor en este cuadro.
pub struct EntradaVisor {
    /// Rayo bajo el puntero, si está sobre el visor.
    pub rayo: Option<Rayo>,
    /// Posición del puntero en la pantalla.
    pub puntero: Option<Pos2>,
    /// Clic con el botón izquierdo (sin arrastrar).
    pub clic: bool,
    /// Empezó un arrastre con el botón izquierdo, desde este punto.
    pub inicio_arrastre: Option<Pos2>,
    /// Rayo por el punto donde empezó el arrastre.
    pub rayo_inicio_arrastre: Option<Rayo>,
    /// Se está arrastrando con el botón izquierdo.
    pub arrastrando: bool,
    /// Se soltó el botón izquierdo al final de un arrastre.
    pub fin_arrastre: bool,
    pub ctrl: bool,
    pub shift: bool,
    /// Doble clic con el botón izquierdo (llega junto con el segundo `clic`).
    pub doble_clic: bool,
    /// Flecha apretada en este cuadro.
    pub tecla_eje: Option<TeclaEje>,
    pub proyector: Proyector,
    /// Las mallas cortadas que se ven, para elegir piezas con el mouse.
    pub mallas: Arc<MallasPiezas>,
}

/// Lleva puntos del modelo a la pantalla, con la cámara de este cuadro.
#[derive(Clone, Copy)]
pub struct Proyector {
    vista_proyeccion: Mat4,
    rect: Rect,
}

impl Proyector {
    pub fn new(vista_proyeccion: Mat4, rect: Rect) -> Self {
        Self {
            vista_proyeccion,
            rect,
        }
    }

    /// Punto de la pantalla (en puntos de la interfaz), o `None` si está detrás de la cámara.
    pub fn a_pantalla(&self, p: DVec3) -> Option<Pos2> {
        let c = self.vista_proyeccion * p.as_vec3().extend(1.0);
        if c.w <= 1e-6 {
            return None;
        }
        let ndc = Vec2::new(c.x / c.w, c.y / c.w);
        Some(Pos2::new(
            self.rect.left() + (ndc.x + 1.0) * 0.5 * self.rect.width(),
            self.rect.top() + (1.0 - ndc.y) * 0.5 * self.rect.height(),
        ))
    }

    pub fn a_pantalla_d(&self, p: DVec3) -> Option<DVec2> {
        self.a_pantalla(p)
            .map(|q| DVec2::new(f64::from(q.x), f64::from(q.y)))
    }

    /// Cuántos milímetros del modelo entran en un punto de la pantalla cerca de `p`, para
    /// pasar tolerancias de pantalla a milímetros.
    pub fn mm_por_punto(&self, p: DVec3) -> f64 {
        const LARGO: f64 = 100.0;
        let Some(q) = self.a_pantalla_d(p) else {
            return 1.0;
        };
        let maximo = DVec3::AXES
            .iter()
            .filter_map(|e| self.a_pantalla_d(p + *e * LARGO))
            .map(|r| r.distance(q))
            .fold(0.0, f64::max);
        if maximo > 1e-6 { LARGO / maximo } else { 1.0 }
    }
}

pub enum Herramienta {
    Seleccionar(Seleccion),
    PiezaNueva(PiezaNueva),
    Mover(Mover),
    Rotar(Rotar),
}

impl Default for Herramienta {
    fn default() -> Self {
        Herramienta::Seleccionar(Seleccion::default())
    }
}

impl Herramienta {
    pub fn seleccionar() -> Self {
        Herramienta::Seleccionar(Seleccion::default())
    }

    pub fn pieza_nueva() -> Self {
        Herramienta::PiezaNueva(PiezaNueva::default())
    }

    pub fn mover() -> Self {
        Herramienta::Mover(Mover::default())
    }

    pub fn rotar() -> Self {
        Herramienta::Rotar(Rotar::default())
    }

    pub fn es_mover(&self) -> bool {
        matches!(self, Herramienta::Mover(_))
    }

    pub fn es_rotar(&self) -> bool {
        matches!(self, Herramienta::Rotar(_))
    }

    pub fn es_seleccionar(&self) -> bool {
        matches!(self, Herramienta::Seleccionar(_))
    }

    pub fn es_pieza_nueva(&self) -> bool {
        matches!(self, Herramienta::PiezaNueva(_))
    }

    pub fn nombre(&self) -> &'static str {
        match self {
            Herramienta::Seleccionar(_) => t::HERRAMIENTA_SELECCIONAR,
            Herramienta::PiezaNueva(_) => t::HERRAMIENTA_PIEZA_NUEVA,
            Herramienta::Mover(_) => t::HERRAMIENTA_MOVER,
            Herramienta::Rotar(_) => t::HERRAMIENTA_ROTAR,
        }
    }

    pub fn instruccion(&self) -> &'static str {
        match self {
            Herramienta::Seleccionar(h) => h.instruccion(),
            Herramienta::PiezaNueva(h) => h.instruccion(),
            Herramienta::Mover(h) => h.instruccion(),
            Herramienta::Rotar(h) => h.instruccion(),
        }
    }

    /// Rótulo y valor actual de la caja de medidas (por ejemplo "Largo; ancho" y "600; 400").
    pub fn medidas(&self) -> (&'static str, String) {
        match self {
            Herramienta::Seleccionar(_) => (t::ESTADO_MEDIDAS, String::new()),
            Herramienta::PiezaNueva(h) => h.medidas(),
            Herramienta::Mover(h) => h.medidas(),
            Herramienta::Rotar(h) => h.medidas(),
        }
    }

    pub fn manejar(&mut self, entrada: &EntradaVisor, doc: &mut Documento) {
        match self {
            Herramienta::Seleccionar(h) => h.manejar(entrada, doc),
            Herramienta::PiezaNueva(h) => h.manejar(entrada, doc),
            Herramienta::Mover(h) => h.manejar(entrada, doc),
            Herramienta::Rotar(h) => h.manejar(entrada, doc),
        }
    }

    /// Aplica lo escrito en la caja de medidas.
    pub fn aplicar_medida(&mut self, texto: &str, doc: &mut Documento) {
        let entrada = match medida::leer(texto) {
            Ok(e) => e,
            Err(e) => {
                doc.avisar_error(format!("{} {}", t::ERROR_MEDIDA, describir_error(&e)));
                return;
            }
        };
        match self {
            Herramienta::Seleccionar(_) => doc.avisar(t::MENSAJE_MEDIDA_SIN_HERRAMIENTA.to_owned()),
            Herramienta::PiezaNueva(h) => h.aplicar_medida(&entrada, doc),
            Herramienta::Mover(h) => h.aplicar_medida(&entrada, doc),
            Herramienta::Rotar(h) => h.aplicar_medida(&entrada, doc),
        }
    }

    /// Esc: deja la operación a medio hacer. Devuelve `false` si no había nada que cancelar.
    pub fn cancelar(&mut self) -> bool {
        match self {
            Herramienta::Seleccionar(h) => h.cancelar(),
            Herramienta::PiezaNueva(h) => h.cancelar(),
            Herramienta::Mover(h) => h.cancelar(),
            Herramienta::Rotar(h) => h.cancelar(),
        }
    }

    /// Geometría provisoria para el visor 3D.
    pub fn vista_previa(&self, doc: &Documento, paleta: &Paleta) -> Escena {
        match self {
            Herramienta::PiezaNueva(h) => h.vista_previa(doc, paleta),
            _ => Escena::default(),
        }
    }

    /// Cambia cada vez que cambia la vista previa (para no rearmarla en cada cuadro).
    pub fn clave_vista_previa(&self) -> (u8, u64) {
        match self {
            Herramienta::PiezaNueva(h) => (1, h.version()),
            _ => (0, 0),
        }
    }

    /// Cómo cambia el dibujo del modelo (piezas resaltadas, movidas o copiadas).
    pub fn ajustes_escena(&self, doc: &Documento) -> AjustesEscena {
        match self {
            Herramienta::Seleccionar(h) => h.ajustes_escena(),
            Herramienta::PiezaNueva(_) => AjustesEscena::default(),
            Herramienta::Mover(h) => h.ajustes_escena(doc),
            Herramienta::Rotar(h) => h.ajustes_escena(doc),
        }
    }

    /// Cambia cada vez que cambian los ajustes de la escena.
    pub fn clave_escena(&self) -> (u8, u64) {
        match self {
            Herramienta::Seleccionar(h) => (0, h.version()),
            Herramienta::PiezaNueva(_) => (1, 0),
            Herramienta::Mover(h) => (2, h.version()),
            Herramienta::Rotar(h) => (3, h.version()),
        }
    }

    /// Dibujos 2D encima del visor (rectángulo de selección, rótulos).
    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        match self {
            Herramienta::Seleccionar(h) => h.dibujar_encima(painter, paleta),
            Herramienta::PiezaNueva(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Mover(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Rotar(h) => h.dibujar_encima(painter, paleta, proyector),
        }
    }

    /// Ícono del cursor sobre el visor.
    pub fn cursor(&self) -> egui::CursorIcon {
        match self {
            Herramienta::Seleccionar(_) => egui::CursorIcon::Default,
            Herramienta::PiezaNueva(_) | Herramienta::Rotar(_) => egui::CursorIcon::Crosshair,
            Herramienta::Mover(_) => egui::CursorIcon::Move,
        }
    }
}

fn describir_error(e: &medida::ErrorEntrada) -> String {
    match e {
        medida::ErrorEntrada::Vacia => t::ERROR_MEDIDA_VACIA.to_owned(),
        medida::ErrorEntrada::NoEsNumero(x) => format!("{} «{x}»", t::ERROR_MEDIDA_NO_NUMERO),
        medida::ErrorEntrada::UnidadDesconocida(u) => format!("{} «{u}»", t::ERROR_MEDIDA_UNIDAD),
        medida::ErrorEntrada::CantidadInvalida => t::ERROR_MEDIDA_CANTIDAD.to_owned(),
    }
}

/// Texto de una medida en mm para mostrar: "600", "18,5".
pub fn mm(valor: f64) -> String {
    medida::formatear(valor, 1)
}

/// Valores escritos que espera una herramienta, o el error para el usuario.
fn valores<'a>(entrada: &'a Entrada, doc: &mut Documento) -> Option<&'a [f64]> {
    match entrada {
        Entrada::Valores(v) => Some(v),
        _ => {
            doc.avisar_error(t::ERROR_MEDIDA_ARREGLO_SIN_COPIA.to_owned());
            None
        }
    }
}
