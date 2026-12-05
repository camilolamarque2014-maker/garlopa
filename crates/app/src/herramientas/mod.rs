//! Herramientas del visor (Seleccionar, Pieza nueva…). Cada una recibe lo que hizo el
//! mouse en el visor, muestra una vista previa y, al terminar, manda un comando.

mod pieza_nueva;
mod seleccion;

use egui::{Painter, Pos2, Rect};
use geometria::picking::Rayo;
use glam::{DVec2, DVec3, Mat4, Vec2};
use nucleo::medida::{self, Entrada};
use render::Escena;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

pub use pieza_nueva::PiezaNueva;
pub use seleccion::Seleccion;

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
    pub proyector: Proyector,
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
}

pub enum Herramienta {
    Seleccionar(Seleccion),
    PiezaNueva(PiezaNueva),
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
        }
    }

    pub fn instruccion(&self) -> &'static str {
        match self {
            Herramienta::Seleccionar(h) => h.instruccion(),
            Herramienta::PiezaNueva(h) => h.instruccion(),
        }
    }

    /// Rótulo y valor actual de la caja de medidas (por ejemplo "Largo; ancho" y "600; 400").
    pub fn medidas(&self) -> (&'static str, String) {
        match self {
            Herramienta::Seleccionar(_) => (t::ESTADO_MEDIDAS, String::new()),
            Herramienta::PiezaNueva(h) => h.medidas(),
        }
    }

    pub fn manejar(&mut self, entrada: &EntradaVisor, doc: &mut Documento) {
        match self {
            Herramienta::Seleccionar(h) => h.manejar(entrada, doc),
            Herramienta::PiezaNueva(h) => h.manejar(entrada, doc),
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
        }
    }

    /// Esc: deja la operación a medio hacer. Devuelve `false` si no había nada que cancelar.
    pub fn cancelar(&mut self) -> bool {
        match self {
            Herramienta::Seleccionar(h) => h.cancelar(),
            Herramienta::PiezaNueva(h) => h.cancelar(),
        }
    }

    /// Geometría provisoria para el visor 3D.
    pub fn vista_previa(&self, doc: &Documento, paleta: &Paleta) -> Escena {
        match self {
            Herramienta::Seleccionar(_) => Escena::default(),
            Herramienta::PiezaNueva(h) => h.vista_previa(doc, paleta),
        }
    }

    /// Cambia cada vez que cambia la vista previa (para no rearmarla en cada cuadro).
    pub fn version_vista_previa(&self) -> u64 {
        match self {
            Herramienta::Seleccionar(_) => 0,
            Herramienta::PiezaNueva(h) => h.version(),
        }
    }

    /// Dibujos 2D encima del visor (rectángulo de selección, rótulos).
    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        match self {
            Herramienta::Seleccionar(h) => h.dibujar_encima(painter, paleta),
            Herramienta::PiezaNueva(h) => h.dibujar_encima(painter, paleta, proyector),
        }
    }

    /// Ícono del cursor sobre el visor.
    pub fn cursor(&self) -> egui::CursorIcon {
        match self {
            Herramienta::Seleccionar(_) => egui::CursorIcon::Default,
            Herramienta::PiezaNueva(_) => egui::CursorIcon::Crosshair,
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
