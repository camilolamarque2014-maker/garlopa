//! Ubicar a mano los elementos de una unión en el visor, mientras se la edita en el panel
//! Herrajes y ensambles (la vista previa del documento):
//! - arrastrar un elemento lo corre a lo largo del contacto, con imanes cada 32 mm desde
//!   los dos extremos y al retiro del sistema 32;
//! - un clic sobre la línea del contacto agrega uno ahí;
//! - un clic sobre un elemento lo elige: Supr lo saca y la caja de Medidas le da la
//!   distancia exacta desde el extremo inicial.
//!
//! Tocar un elemento repartido parejo pasa la unión a "a mano", desde donde estaban.

use egui::{Color32, Painter, Pos2, Stroke};
use geometria::contacto::Contacto;
use geometria::uniones::{calcular_en, posiciones};
use glam::DVec3;
use nucleo::Union;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::{EntradaVisor, Proyector, mm};
use crate::tema::Paleta;

/// Distancia en pantalla (puntos) para tomar un elemento o la línea del contacto.
const TOLERANCIA_ELEMENTO: f32 = 10.0;
const TOLERANCIA_LINEA: f32 = 7.0;
/// Distancia en pantalla a la que un imán atrae.
const TOLERANCIA_IMAN: f64 = 8.0;
const RADIO_ELEMENTO: f32 = 5.0;

#[derive(Default)]
pub struct EditorUnion {
    /// Elemento elegido (índice en la lista de posiciones).
    elegido: Option<usize>,
    arrastrando: Option<usize>,
    bajo_mouse: Option<usize>,
    /// Distancia a lo largo del contacto del punto de la línea bajo el mouse.
    sobre_linea: Option<f64>,
}

/// La línea por donde van los elementos y dónde está cada uno.
struct Linea {
    inicio: DVec3,
    direccion: DVec3,
    largo: f64,
    posiciones: Vec<f64>,
}

impl Linea {
    fn de(union: &Union, doc: &Documento) -> Option<Self> {
        // Una ranura o un rebaje no tiene elementos que ubicar.
        if !union.parametros.tiene_elementos() {
            return None;
        }
        let c: Contacto = calcular_en(union, &doc.proyecto).contacto?;
        let posiciones = match &union.posiciones {
            Some(p) => p.clone(),
            None => posiciones(
                c.largo,
                union.parametros.cantidad(),
                union.parametros.margen(),
            ),
        };
        Some(Self {
            inicio: c.punto(0.0, c.ancho / 2.0),
            direccion: c.u,
            largo: c.largo,
            posiciones,
        })
    }

    fn punto(&self, s: f64) -> DVec3 {
        self.inicio + self.direccion * s
    }

    /// Dónde cae sobre la línea el punto más cercano al rayo del mouse.
    fn bajo_rayo(&self, origen: DVec3, rayo: DVec3) -> Option<f64> {
        let w0 = self.inicio - origen;
        let b = self.direccion.dot(rayo);
        let c = rayo.dot(rayo);
        let d = self.direccion.dot(w0);
        let e = rayo.dot(w0);
        let denominador = c - b * b;
        if denominador.abs() < 1e-9 {
            return None; // mirando a lo largo de la línea
        }
        Some((b * e - c * d) / denominador)
    }
}

impl EditorUnion {
    pub fn elegido(&self) -> Option<usize> {
        self.elegido
    }

    /// Esc: suelta el elemento elegido. Devuelve `false` si no había ninguno.
    pub fn soltar(&mut self) -> bool {
        self.arrastrando = None;
        self.elegido.take().is_some()
    }

    /// La distancia del elemento elegido, para la caja de medidas.
    pub fn medida(&self, doc: &Documento) -> Option<String> {
        let u = doc.previa_union()?;
        let linea = Linea::de(u, doc)?;
        linea.posiciones.get(self.elegido?).map(|s| mm(*s))
    }

    /// Lo escrito en la caja de medidas: la distancia del elegido desde el extremo inicial.
    pub fn poner_distancia(&mut self, doc: &mut Documento, distancia: f64) {
        let Some(i) = self.elegido else {
            return;
        };
        let Some((mut u, linea)) = previa_y_linea(doc) else {
            return;
        };
        if !(0.0..=linea.largo).contains(&distancia) {
            doc.avisar_error(format!(
                "{} {} mm.",
                t::ERROR_FUERA_DEL_CONTACTO,
                mm(linea.largo)
            ));
            return;
        }
        let mut lista = linea.posiciones;
        if let Some(x) = lista.get_mut(i) {
            *x = distancia;
            u.posiciones = Some(lista);
            doc.poner_previa_union(Some(u));
        }
    }

    /// Supr: saca el elemento elegido. Devuelve `false` si no había ninguno.
    pub fn sacar_elegido(&mut self, doc: &mut Documento) -> bool {
        let Some(i) = self.elegido.take() else {
            return false;
        };
        let Some((mut u, linea)) = previa_y_linea(doc) else {
            return true;
        };
        let mut lista = linea.posiciones;
        if lista.len() <= 1 {
            doc.avisar(t::MENSAJE_QUEDA_UNO.to_owned());
            return true;
        }
        if i < lista.len() {
            lista.remove(i);
        }
        u.posiciones = Some(lista);
        doc.poner_previa_union(Some(u));
        true
    }

    /// Maneja el mouse. Devuelve `true` si se usó el evento (la herramienta no lo recibe).
    pub fn manejar(&mut self, entrada: &EntradaVisor, doc: &mut Documento) -> bool {
        let Some((mut u, linea)) = previa_y_linea(doc) else {
            *self = Self::default();
            return false;
        };
        if self.elegido.is_some_and(|i| i >= linea.posiciones.len()) {
            self.elegido = None;
        }
        let p = &entrada.proyector;

        // Arrastrando un elemento: sigue al mouse sobre la línea.
        if let Some(i) = self.arrastrando {
            if entrada.fin_arrastre || !entrada.arrastrando {
                self.arrastrando = None;
            } else if let Some(rayo) = &entrada.rayo
                && let Some(s) = linea.bajo_rayo(rayo.origen, rayo.direccion)
            {
                let s = self.iman(&linea, s, p, doc);
                let mut lista = linea.posiciones;
                if let Some(x) = lista.get_mut(i) {
                    *x = s;
                }
                u.posiciones = Some(lista);
                doc.poner_previa_union(Some(u));
            }
            return true;
        }

        // Qué hay bajo el mouse.
        self.bajo_mouse = None;
        self.sobre_linea = None;
        if let Some(puntero) = entrada.puntero {
            self.bajo_mouse = linea
                .posiciones
                .iter()
                .enumerate()
                .filter(|(_, s)| (0.0..=linea.largo).contains(*s))
                .filter_map(|(i, s)| Some((i, p.a_pantalla(linea.punto(*s))?.distance(puntero))))
                .filter(|(_, d)| *d <= TOLERANCIA_ELEMENTO)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i);
            if self.bajo_mouse.is_none()
                && let (Some(a), Some(b)) = (
                    p.a_pantalla(linea.punto(0.0)),
                    p.a_pantalla(linea.punto(linea.largo)),
                )
                && distancia_a_segmento(puntero, a, b) <= TOLERANCIA_LINEA
                && let Some(rayo) = &entrada.rayo
            {
                self.sobre_linea = linea
                    .bajo_rayo(rayo.origen, rayo.direccion)
                    .map(|s| self.iman(&linea, s, p, doc));
            }
        }

        // Empezar a arrastrar un elemento.
        if entrada.inicio_arrastre.is_some()
            && let Some(i) = self.bajo_mouse
        {
            self.arrastrando = Some(i);
            self.elegido = Some(i);
            if u.posiciones.is_none() {
                u.posiciones = Some(linea.posiciones);
                doc.poner_previa_union(Some(u));
            }
            return true;
        }
        if entrada.clic {
            if let Some(i) = self.bajo_mouse {
                self.elegido = Some(i);
                return true;
            }
            if let Some(s) = self.sobre_linea {
                let mut lista = linea.posiciones;
                lista.push(s);
                self.elegido = Some(lista.len() - 1);
                u.posiciones = Some(lista);
                doc.poner_previa_union(Some(u));
                return true;
            }
            self.elegido = None;
        }
        // Mientras el mouse está sobre un elemento o la línea, la herramienta no se entera
        // (no resalta ni selecciona piezas por debajo).
        self.bajo_mouse.is_some() || self.sobre_linea.is_some()
    }

    /// Imanes: múltiplos del paso del sistema 32 desde los dos extremos, el retiro del
    /// sistema 32 desde cada extremo y los extremos mismos. Si ninguno está cerca, al
    /// milímetro.
    fn iman(&self, linea: &Linea, s: f64, p: &Proyector, doc: &Documento) -> f64 {
        let s = s.clamp(0.0, linea.largo);
        let tolerancia = TOLERANCIA_IMAN * p.mm_por_punto(linea.punto(s));
        let sistema = &doc.herrajes.sistema_32;
        let mut candidatos = vec![0.0, linea.largo];
        if let Some(retiro) = sistema.retiro_desde_frente_mm.valor {
            candidatos.extend([retiro, linea.largo - retiro]);
        }
        if let Some(paso) = sistema.paso_mm.valor.filter(|p| *p > 0.0) {
            let k = (s / paso).round();
            candidatos.extend([
                k * paso,
                linea.largo - ((linea.largo - s) / paso).round() * paso,
            ]);
        }
        candidatos
            .into_iter()
            .filter(|c| (0.0..=linea.largo).contains(c))
            .map(|c| (c, (c - s).abs()))
            .filter(|(_, d)| *d <= tolerancia)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(s.round(), |(c, _)| c)
    }

    /// Hay algo para tomar bajo el mouse (para el cursor).
    pub fn ofrece_algo(&self) -> bool {
        self.arrastrando.is_some() || self.bajo_mouse.is_some() || self.sobre_linea.is_some()
    }

    /// La línea del contacto, el extremo inicial y los elementos, encima del visor.
    pub fn dibujar_encima(
        &self,
        painter: &Painter,
        paleta: &Paleta,
        proyector: &Proyector,
        doc: &Documento,
    ) {
        let Some(u) = doc.previa_union() else {
            return;
        };
        let Some(linea) = Linea::de(u, doc) else {
            return;
        };
        let (Some(a), Some(b)) = (
            proyector.a_pantalla(linea.punto(0.0)),
            proyector.a_pantalla(linea.punto(linea.largo)),
        ) else {
            return;
        };
        let ancho_linea = if self.sobre_linea.is_some() { 2.5 } else { 1.5 };
        painter.line_segment([a, b], Stroke::new(ancho_linea, paleta.acento));
        painter.circle_filled(a, 4.0, paleta.eje_y);
        for (i, s) in linea.posiciones.iter().enumerate() {
            if !(0.0..=linea.largo).contains(s) {
                continue;
            }
            let Some(q) = proyector.a_pantalla(linea.punto(*s)) else {
                continue;
            };
            let elegido = self.elegido == Some(i);
            let bajo = self.bajo_mouse == Some(i) || self.arrastrando == Some(i);
            let relleno = if elegido {
                paleta.acento
            } else {
                paleta.fondo_ventana
            };
            let radio = if bajo {
                RADIO_ELEMENTO + 2.0
            } else {
                RADIO_ELEMENTO
            };
            painter.circle(q, radio, relleno, Stroke::new(1.5, paleta.acento));
            if elegido || bajo {
                rotulo(painter, paleta, q, &format!("{} mm", mm(*s)));
            }
        }
        // Dónde se agregaría uno con un clic.
        if let Some(s) = self.sobre_linea
            && let Some(q) = proyector.a_pantalla(linea.punto(s))
        {
            painter.circle_stroke(q, RADIO_ELEMENTO, Stroke::new(1.5, paleta.acento));
            rotulo(painter, paleta, q, &format!("+ {} mm", mm(s)));
        }
    }
}

fn previa_y_linea(doc: &Documento) -> Option<(Union, Linea)> {
    let u = doc.previa_union()?.clone();
    let linea = Linea::de(&u, doc)?;
    Some((u, linea))
}

fn rotulo(painter: &Painter, paleta: &Paleta, q: Pos2, texto: &str) {
    let fuente = egui::FontId::proportional(12.0);
    let galera = painter.layout_no_wrap(texto.to_owned(), fuente, paleta.texto);
    let pos = q + egui::vec2(10.0, -10.0 - galera.size().y);
    let rect = egui::Rect::from_min_size(pos, galera.size()).expand(3.0);
    painter.rect_filled(rect, 3.0, paleta.fondo_ventana.gamma_multiply(0.92));
    painter.galley(pos, galera, Color32::WHITE);
}

fn distancia_a_segmento(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let largo2 = ab.length_sq();
    if largo2 <= f32::EPSILON {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / largo2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distancia_de_un_punto_a_un_segmento() {
        let (a, b) = (Pos2::new(0.0, 0.0), Pos2::new(10.0, 0.0));
        assert_eq!(distancia_a_segmento(Pos2::new(5.0, 3.0), a, b), 3.0);
        // Más allá de la punta: la distancia a la punta (3-4-5).
        assert_eq!(distancia_a_segmento(Pos2::new(13.0, 4.0), a, b), 5.0);
    }

    #[test]
    fn el_rayo_cae_sobre_la_linea_donde_pasa_mas_cerca() {
        let linea = Linea {
            inicio: DVec3::ZERO,
            direccion: DVec3::X,
            largo: 400.0,
            posiciones: Vec::new(),
        };
        // Un rayo que baja vertical por x = 120 (a 50 mm por encima de la línea).
        let s = linea.bajo_rayo(DVec3::new(120.0, 0.0, 50.0), -DVec3::Z);
        assert!(s.is_some_and(|s| (s - 120.0).abs() < 1e-9));
        // Mirando a lo largo de la línea no hay un punto definido.
        assert!(
            linea
                .bajo_rayo(DVec3::new(-10.0, 0.0, 0.0), DVec3::X)
                .is_none()
        );
    }
}
