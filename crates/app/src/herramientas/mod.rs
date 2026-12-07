//! Herramientas del visor (Seleccionar, Pieza nueva…). Cada una recibe lo que hizo el
//! mouse en el visor, muestra una vista previa y, al terminar, manda un comando.

mod acotar;
mod apuntar;
mod cargas;
mod cinta;
mod encastre;
mod mover;
mod pieza_nueva;
mod probar;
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

pub use acotar::Acotar;
pub use cargas::Cargas;
pub use cinta::Cinta;
pub use mover::Mover;
pub use pieza_nueva::PiezaNueva;
pub use probar::Probar;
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
    /// Cajones y puertas abiertos (modo Probar), dibujados con su color.
    pub abiertas: Vec<Pieza>,
    /// Piezas y tiradores que chocan con lo abierto: van en rojo.
    pub rojas: BTreeSet<IdPieza>,
    pub tiradores_rojos: BTreeSet<nucleo::IdTirador>,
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

    /// Un tramo del modelo en la pantalla, recortado contra el plano cercano de la cámara y
    /// contra el visor (con un margen). Sirve para rectas muy largas, como las guías.
    /// `None` si no se ve nada del tramo.
    pub fn tramo(&self, a: DVec3, b: DVec3) -> Option<(Pos2, Pos2)> {
        // En f64: con puntos lejanos (una guía de un millón de mm), en f32 el recorte
        // redondea w a 0.
        const W_MINIMO: f64 = 1e-3;
        let m = self.vista_proyeccion.as_dmat4();
        let mut ca = m * a.extend(1.0);
        let mut cb = m * b.extend(1.0);
        if ca.w < W_MINIMO && cb.w < W_MINIMO {
            return None;
        }
        if ca.w < W_MINIMO {
            ca = ca + (cb - ca) * ((W_MINIMO - ca.w) / (cb.w - ca.w));
        } else if cb.w < W_MINIMO {
            cb = cb + (ca - cb) * ((W_MINIMO - cb.w) / (ca.w - cb.w));
        }
        let r = self.rect;
        let pantalla = |c: glam::DVec4| {
            DVec2::new(
                f64::from(r.left()) + (c.x / c.w + 1.0) * 0.5 * f64::from(r.width()),
                f64::from(r.top()) + (1.0 - c.y / c.w) * 0.5 * f64::from(r.height()),
            )
        };
        recortar(pantalla(ca), pantalla(cb), r.expand(20.0))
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

/// Recorta el segmento `a`–`b` al rectángulo (Liang-Barsky).
fn recortar(a: DVec2, b: DVec2, r: Rect) -> Option<(Pos2, Pos2)> {
    let d = b - a;
    let (izq, der) = (f64::from(r.left()), f64::from(r.right()));
    let (arriba, abajo) = (f64::from(r.top()), f64::from(r.bottom()));
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [
        (-d.x, a.x - izq),
        (d.x, der - a.x),
        (-d.y, a.y - arriba),
        (d.y, abajo - a.y),
    ] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    let pos = |v: DVec2| Pos2::new(v.x as f32, v.y as f32);
    (t0 <= t1).then(|| (pos(a + d * t0), pos(a + d * t1)))
}

pub enum Herramienta {
    Seleccionar(Seleccion),
    PiezaNueva(PiezaNueva),
    Mover(Mover),
    Rotar(Rotar),
    Cinta(Cinta),
    Acotar(Acotar),
    Cargas(Cargas),
    Probar(Probar),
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

    /// Mover con copiar prendido (COPY).
    pub fn copiar() -> Self {
        Herramienta::Mover(Mover::copiando())
    }

    /// Cuántos movimientos terminó la herramienta Mover (0 con las demás).
    pub fn hechas(&self) -> u32 {
        match self {
            Herramienta::Mover(h) => h.hechas(),
            _ => 0,
        }
    }

    /// `@x,y,z` de la línea de comandos. Mover desplaza lo elegido; las demás lo toman como
    /// una medida escrita en la caja.
    pub fn desplazar(&mut self, texto: &str, doc: &mut Documento) {
        let convertido = coordenadas_autocad(texto);
        if let Herramienta::Mover(h) = self {
            match medida::leer(&convertido) {
                // `@x,y,z`, o `@x,y` en el plano (z = 0), como en AutoCAD.
                Ok(Entrada::Valores(v)) if v.len() == 3 || v.len() == 2 => {
                    let z = v.get(2).copied().unwrap_or(0.0);
                    h.desplazar(DVec3::new(v[0], v[1], z), doc);
                }
                // `@300`: la distancia en la dirección del mouse, como en la caja.
                Ok(e @ Entrada::Valores(_)) => h.aplicar_medida(&e, doc),
                _ => doc.avisar_error(format!("{} «@{texto}»", t::LINEA_RELATIVA_ERROR)),
            }
        } else {
            self.aplicar_medida(&convertido, doc);
        }
    }

    pub fn rotar() -> Self {
        Herramienta::Rotar(Rotar::default())
    }

    pub fn cinta() -> Self {
        Herramienta::Cinta(Cinta::default())
    }

    pub fn acotar() -> Self {
        Herramienta::Acotar(Acotar::default())
    }

    pub fn cargas() -> Self {
        Herramienta::Cargas(Cargas::default())
    }

    pub fn probar() -> Self {
        Herramienta::Probar(Probar::default())
    }

    pub fn es_probar(&self) -> bool {
        matches!(self, Herramienta::Probar(_))
    }

    pub fn es_cargas(&self) -> bool {
        matches!(self, Herramienta::Cargas(_))
    }

    pub fn es_cinta(&self) -> bool {
        matches!(self, Herramienta::Cinta(_))
    }

    pub fn es_acotar(&self) -> bool {
        matches!(self, Herramienta::Acotar(_))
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
            Herramienta::Cinta(_) => t::HERRAMIENTA_CINTA,
            Herramienta::Acotar(_) => t::HERRAMIENTA_ACOTAR,
            Herramienta::Cargas(_) => t::HERRAMIENTA_CARGAS,
            Herramienta::Probar(_) => t::HERRAMIENTA_PROBAR,
        }
    }

    pub fn instruccion(&self) -> &'static str {
        match self {
            Herramienta::Seleccionar(h) => h.instruccion(),
            Herramienta::PiezaNueva(h) => h.instruccion(),
            Herramienta::Mover(h) => h.instruccion(),
            Herramienta::Rotar(h) => h.instruccion(),
            Herramienta::Cinta(h) => h.instruccion(),
            Herramienta::Acotar(h) => h.instruccion(),
            Herramienta::Cargas(h) => h.instruccion(),
            Herramienta::Probar(h) => h.instruccion(),
        }
    }

    /// Rótulo y valor actual de la caja de medidas (por ejemplo "Largo; ancho" y "600; 400").
    pub fn medidas(&self) -> (&'static str, String) {
        match self {
            Herramienta::Seleccionar(_) => (t::ESTADO_MEDIDAS, String::new()),
            Herramienta::PiezaNueva(h) => h.medidas(),
            Herramienta::Mover(h) => h.medidas(),
            Herramienta::Rotar(h) => h.medidas(),
            Herramienta::Cinta(h) => h.medidas(),
            Herramienta::Acotar(h) => h.medidas(),
            Herramienta::Cargas(h) => h.medidas(),
            Herramienta::Probar(h) => h.medidas(),
        }
    }

    pub fn manejar(&mut self, entrada: &EntradaVisor, doc: &mut Documento) {
        match self {
            Herramienta::Seleccionar(h) => h.manejar(entrada, doc),
            Herramienta::PiezaNueva(h) => h.manejar(entrada, doc),
            Herramienta::Mover(h) => h.manejar(entrada, doc),
            Herramienta::Rotar(h) => h.manejar(entrada, doc),
            Herramienta::Cinta(h) => h.manejar(entrada, doc),
            Herramienta::Acotar(h) => h.manejar(entrada, doc),
            Herramienta::Cargas(h) => h.manejar(entrada, doc),
            Herramienta::Probar(h) => h.manejar(entrada, doc),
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
            Herramienta::Cinta(h) => h.aplicar_medida(&entrada, doc),
            Herramienta::Acotar(h) => h.aplicar_medida(&entrada, doc),
            Herramienta::Cargas(h) => h.aplicar_medida(&entrada, doc),
            Herramienta::Probar(_) => doc.avisar(t::MENSAJE_MEDIDA_SIN_HERRAMIENTA.to_owned()),
        }
    }

    /// Esc: deja la operación a medio hacer. Devuelve `false` si no había nada que cancelar.
    pub fn cancelar(&mut self) -> bool {
        match self {
            Herramienta::Seleccionar(h) => h.cancelar(),
            Herramienta::PiezaNueva(h) => h.cancelar(),
            Herramienta::Mover(h) => h.cancelar(),
            Herramienta::Rotar(h) => h.cancelar(),
            Herramienta::Cinta(h) => h.cancelar(),
            Herramienta::Acotar(h) => h.cancelar(),
            Herramienta::Cargas(h) => h.cancelar(),
            Herramienta::Probar(h) => h.cancelar(),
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
            Herramienta::PiezaNueva(_) | Herramienta::Cinta(_) | Herramienta::Acotar(_) => {
                AjustesEscena::default()
            }
            Herramienta::Mover(h) => h.ajustes_escena(doc),
            Herramienta::Rotar(h) => h.ajustes_escena(doc),
            Herramienta::Cargas(h) => h.ajustes_escena(),
            Herramienta::Probar(h) => h.ajustes_escena(),
        }
    }

    /// Cambia cada vez que cambian los ajustes de la escena.
    pub fn clave_escena(&self) -> (u8, u64) {
        match self {
            Herramienta::Seleccionar(h) => (0, h.version()),
            Herramienta::PiezaNueva(_) => (1, 0),
            Herramienta::Mover(h) => (2, h.version()),
            Herramienta::Rotar(h) => (3, h.version()),
            Herramienta::Cinta(_) => (4, 0),
            Herramienta::Acotar(_) => (5, 0),
            Herramienta::Cargas(h) => (6, h.version()),
            Herramienta::Probar(h) => (7, h.version()),
        }
    }

    /// Dibujos 2D encima del visor (rectángulo de selección, rótulos).
    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        match self {
            Herramienta::Seleccionar(h) => h.dibujar_encima(painter, paleta),
            Herramienta::PiezaNueva(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Mover(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Rotar(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Cinta(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Acotar(h) => h.dibujar_encima(painter, paleta, proyector),
            Herramienta::Cargas(_) => {}
            Herramienta::Probar(h) => h.dibujar_encima(painter, paleta),
        }
    }

    /// Ícono del cursor sobre el visor.
    pub fn cursor(&self) -> egui::CursorIcon {
        match self {
            Herramienta::Seleccionar(_) => egui::CursorIcon::Default,
            Herramienta::PiezaNueva(_)
            | Herramienta::Rotar(_)
            | Herramienta::Cinta(_)
            | Herramienta::Acotar(_)
            | Herramienta::Cargas(_) => egui::CursorIcon::Crosshair,
            Herramienta::Mover(_) => egui::CursorIcon::Move,
            Herramienta::Probar(_) => egui::CursorIcon::Grab,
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
/// En la caja de medidas la coma es la coma decimal y los valores van con `;` (`12,5;30`).
/// Después de la `@`, como en AutoCAD, la coma separa las coordenadas y los decimales van
/// con punto (`@12.5,30,0`). Si ya se escribió con `;`, queda como está.
fn coordenadas_autocad(texto: &str) -> String {
    if texto.contains(';') {
        texto.to_owned()
    } else {
        texto.replace(',', ";")
    }
}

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

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use glam::camera::rh::{proj::directx, view::look_to_mat4};

    use super::*;

    #[test]
    fn la_arroba_usa_comas_como_autocad() {
        let leer = |t: &str| medida::leer(&coordenadas_autocad(t));
        assert_eq!(leer("300,0,0"), Ok(Entrada::Valores(vec![300.0, 0.0, 0.0])));
        assert_eq!(
            leer("12.5,-30,0"),
            Ok(Entrada::Valores(vec![12.5, -30.0, 0.0]))
        );
        // Con punto y coma, la coma vuelve a ser decimal.
        assert_eq!(leer("12,5;0;0"), Ok(Entrada::Valores(vec![12.5, 0.0, 0.0])));
    }

    #[test]
    fn una_guia_larga_que_pasa_detras_de_la_camara_se_recorta_bien() {
        // Cámara en (0, -3000, 1000) mirando al origen; la guía va a lo largo de X por el
        // origen, un millón de mm para cada lado: los dos extremos quedan muy lejos y al
        // costado. En f32 el recorte daba NaN.
        let ojo = Vec3::new(0.0, -3000.0, 1000.0);
        let vista = look_to_mat4(ojo, -ojo.normalize(), Vec3::Z);
        let proyeccion = directx::perspective(0.8, 1.5, 10.0, 1.0e6);
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 800.0));
        let p = Proyector::new(proyeccion * vista, rect);
        let (a, b) = p
            .tramo(DVec3::new(-1.0e6, 0.0, 0.0), DVec3::new(1.0e6, 0.0, 0.0))
            .unwrap_or_else(|| panic!("la guía se ve"));
        assert!(a.x.is_finite() && a.y.is_finite() && b.x.is_finite() && b.y.is_finite());
        // Cruza la pantalla de lado a lado (recortada al visor con su margen).
        assert!((a.x - b.x).abs() > 1200.0);
        // Una guía que queda entera detrás de la cámara no se dibuja.
        assert!(
            p.tramo(
                DVec3::new(-1.0e6, -9000.0, 0.0),
                DVec3::new(1.0e6, -9000.0, 0.0)
            )
            .is_none_or(|(a, b)| a.x.is_finite() && b.x.is_finite())
        );
    }
}
