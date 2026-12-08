//! Línea de comandos estilo AutoCAD (ESPECIFICACION 2.4, perfil «Clásico»).
//!
//! Se escribe sin hacer clic en ningún lado, como en AutoCAD: `M` o `MOVE` y Enter (o la
//! barra espaciadora) pide la herramienta Mover. Con un comando andando, lo que se escribe
//! son sus datos: `@100,0,0` mueve 100 mm en X, un número solo es la distancia (como en la
//! caja de medidas) y Enter vacío termina el comando. Sin comando, Enter repite el último.
//! Esc cancela.
//!
//! Este módulo lee el teclado y entiende el texto; lo que hace cada comando está en
//! `app.rs`, que tiene el documento y las herramientas.

use std::collections::VecDeque;

use crate::cadenas as t;

/// Cuántas líneas anteriores se muestran arriba de la línea de comandos.
pub const LINEAS_VISIBLES: usize = 3;
const LINEAS_GUARDADAS: usize = 50;

/// Los comandos (con sus alias de AutoCAD).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orden {
    Mover,
    Copiar,
    Rotar,
    Distancia,
    Acotar,
    Zoom,
    Capas,
    Borrar,
    Espejo,
    Matriz,
    Caja,
    Deshacer,
    Rehacer,
    Realista,
}

impl Orden {
    /// Nombre y alias en inglés (los de AutoCAD, que andan en cualquier idioma con `_`
    /// adelante) y los nombres completos de AutoCAD en español.
    const ALIAS: [(Orden, &'static [&'static str]); 14] = [
        (Orden::Mover, &["M", "MOVE", "DESPLAZA"]),
        (Orden::Copiar, &["CO", "CP", "COPY", "COPIA"]),
        (Orden::Rotar, &["RO", "ROTATE", "GIRA"]),
        (Orden::Distancia, &["DI", "DIST"]),
        (Orden::Acotar, &["DIM", "ACOTAR"]),
        (Orden::Zoom, &["Z", "ZOOM"]),
        (Orden::Capas, &["LA", "LAYER", "CAPA"]),
        (Orden::Borrar, &["E", "ERASE", "BORRA"]),
        (Orden::Espejo, &["MI", "MIRROR", "SIMETRIA"]),
        (Orden::Matriz, &["AR", "ARRAY", "MATRIZ"]),
        (Orden::Caja, &["BOX"]),
        (Orden::Deshacer, &["U", "UNDO"]),
        (Orden::Rehacer, &["REDO"]),
        // VSCURRENT (estilo visual): alterna entre técnico y realista.
        (Orden::Realista, &["VS", "VSCURRENT"]),
    ];

    pub fn desde_texto(texto: &str) -> Option<Orden> {
        let texto = texto.trim().trim_start_matches(['_', '.']).to_uppercase();
        // «SIMETRÍA» con tilde también.
        let texto = texto.replace('Í', "I");
        Orden::ALIAS
            .iter()
            .find(|(_, alias)| alias.contains(&texto.as_str()))
            .map(|(o, _)| *o)
    }

    /// El nombre que se muestra en la línea (el de AutoCAD en inglés).
    pub fn nombre(self) -> &'static str {
        match self {
            Orden::Mover => "MOVE",
            Orden::Copiar => "COPY",
            Orden::Rotar => "ROTATE",
            Orden::Distancia => "DIST",
            Orden::Acotar => "DIM",
            Orden::Zoom => "ZOOM",
            Orden::Capas => "LAYER",
            Orden::Borrar => "ERASE",
            Orden::Espejo => "MIRROR",
            Orden::Matriz => "ARRAY",
            Orden::Caja => "BOX",
            Orden::Deshacer => "U",
            Orden::Rehacer => "REDO",
            Orden::Realista => "VSCURRENT",
        }
    }

    /// Si el comando sigue andando después de pedirlo (una herramienta o una pregunta).
    pub fn queda_activa(self) -> bool {
        !matches!(
            self,
            Orden::Capas | Orden::Deshacer | Orden::Rehacer | Orden::Realista
        )
    }
}

/// Qué quiso decir lo que se escribió.
#[derive(Clone, Debug, PartialEq)]
pub enum Interpretacion {
    /// Enter sin nada: termina el comando activo o repite el último.
    Vacio,
    /// Un comando, con lo que se haya escrito después (`Z E`).
    Orden(Orden, Option<String>),
    /// La respuesta a la pregunta de ZOOM.
    OpcionZoom(OpcionZoom),
    /// MIRROR: el eje del espejo (0 = X, 1 = Y, 2 = Z).
    EjeEspejo(usize),
    /// MIRROR: si se deja el original (sí = copia en espejo).
    DejarOriginal(bool),
    /// `@x,y,z`: desplazamiento relativo (sin la `@`).
    Relativa(String),
    /// Un número, una distancia, `x4`…: va a la herramienta, como la caja de medidas.
    Medida(String),
    Desconocida(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpcionZoom {
    Todo,
    Seleccion,
}

impl OpcionZoom {
    pub fn desde_texto(texto: &str) -> Option<OpcionZoom> {
        match texto.trim().to_uppercase().as_str() {
            // E: «Extents» en AutoCAD; T: «todo».
            "E" | "EXTENTS" | "T" | "TODO" | "A" | "ALL" => Some(OpcionZoom::Todo),
            "S" | "SELECCION" | "SELECCIÓN" | "O" | "OBJECT" => Some(OpcionZoom::Seleccion),
            _ => None,
        }
    }
}

/// Qué pasó con el teclado en este cuadro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventoLinea {
    Nada,
    /// Enter o la barra espaciadora (con o sin texto).
    Enter(String),
    /// Esc con la línea vacía.
    Cancelar,
}

#[derive(Default)]
pub struct LineaComandos {
    texto: String,
    historial: VecDeque<String>,
    /// El comando que está andando.
    activa: Option<Orden>,
    /// El último que se pidió, para repetirlo con Enter.
    ultima: Option<Orden>,
    /// Cuántos movimientos había hecho la herramienta Mover al empezar MOVE (MOVE termina
    /// después de uno, como en AutoCAD).
    hechas_al_empezar: u32,
    /// MIRROR: el eje ya elegido (falta preguntar si se deja el original).
    eje_espejo: Option<usize>,
}

impl LineaComandos {
    pub fn texto(&self) -> &str {
        &self.texto
    }

    pub fn activa(&self) -> Option<Orden> {
        self.activa
    }

    pub fn ultima(&self) -> Option<Orden> {
        self.ultima
    }

    pub fn eje_espejo(&self) -> Option<usize> {
        self.eje_espejo
    }

    pub fn elegir_eje_espejo(&mut self, eje: usize) {
        self.eje_espejo = Some(eje);
    }

    pub fn hechas_al_empezar(&self) -> u32 {
        self.hechas_al_empezar
    }

    pub fn historial(&self) -> impl Iterator<Item = &String> {
        let saltear = self.historial.len().saturating_sub(LINEAS_VISIBLES);
        self.historial.iter().skip(saltear)
    }

    pub fn anotar(&mut self, linea: String) {
        self.historial.push_back(linea);
        while self.historial.len() > LINEAS_GUARDADAS {
            self.historial.pop_front();
        }
    }

    /// Empieza un comando (y lo recuerda para repetirlo).
    pub fn empezar(&mut self, orden: Orden, hechas: u32) {
        self.ultima = Some(orden);
        self.activa = orden.queda_activa().then_some(orden);
        self.hechas_al_empezar = hechas;
        self.eje_espejo = None;
    }

    pub fn terminar(&mut self) {
        self.activa = None;
        self.eje_espejo = None;
    }

    pub fn limpiar(&mut self) {
        self.texto.clear();
        self.activa = None;
        self.eje_espejo = None;
    }

    /// Entiende lo que se escribió, según el comando que esté andando.
    pub fn interpretar(&self, texto: &str) -> Interpretacion {
        let texto = texto.trim();
        if texto.is_empty() {
            return Interpretacion::Vacio;
        }
        if self.activa == Some(Orden::Zoom)
            && let Some(opcion) = OpcionZoom::desde_texto(texto)
        {
            return Interpretacion::OpcionZoom(opcion);
        }
        if self.activa == Some(Orden::Espejo) {
            let respuesta = texto.to_uppercase();
            if self.eje_espejo.is_none() {
                match respuesta.as_str() {
                    "X" => return Interpretacion::EjeEspejo(0),
                    "Y" => return Interpretacion::EjeEspejo(1),
                    "Z" => return Interpretacion::EjeEspejo(2),
                    _ => {}
                }
            } else {
                match respuesta.as_str() {
                    "S" | "SI" | "SÍ" | "Y" | "YES" => return Interpretacion::DejarOriginal(true),
                    "N" | "NO" => return Interpretacion::DejarOriginal(false),
                    _ => {}
                }
            }
        }
        if let Some(resto) = texto.strip_prefix('@') {
            return Interpretacion::Relativa(resto.trim().to_owned());
        }
        let mut palabras = texto.splitn(2, char::is_whitespace);
        let primera = palabras.next().unwrap_or_default();
        if let Some(orden) = Orden::desde_texto(primera) {
            let resto = palabras
                .next()
                .map(str::trim)
                .filter(|r| !r.is_empty())
                .map(str::to_owned);
            return Interpretacion::Orden(orden, resto);
        }
        let mut letras = texto.chars();
        let empieza_con_letra = letras.next().is_some_and(char::is_alphabetic);
        // `x4` (cuatro copias) es una medida, no un comando.
        let es_cantidad =
            texto.starts_with(['x', 'X']) && letras.next().is_some_and(|c| c.is_ascii_digit());
        if empieza_con_letra && !es_cantidad {
            Interpretacion::Desconocida(texto.to_owned())
        } else {
            Interpretacion::Medida(texto.to_owned())
        }
    }

    /// Lee el teclado. Toma todo lo que se escribe (y las teclas de escribir, para que no
    /// disparen atajos de una letra), Retroceso, Enter, la barra espaciadora y Esc.
    pub fn leer_teclado(&mut self, ctx: &egui::Context) -> EventoLinea {
        ctx.input_mut(|i| self.leer_eventos(&mut i.events))
    }

    fn leer_eventos(&mut self, eventos: &mut Vec<egui::Event>) -> EventoLinea {
        let mut evento = EventoLinea::Nada;
        {
            eventos.retain(|e| match e {
                egui::Event::Text(texto) => {
                    for c in texto.chars() {
                        // La barra espaciadora es Enter (como en AutoCAD).
                        if !c.is_control() && c != ' ' {
                            self.texto.push(c);
                        }
                    }
                    false
                }
                egui::Event::Key {
                    key,
                    pressed,
                    modifiers,
                    ..
                } => {
                    if modifiers.command || modifiers.ctrl || modifiers.alt {
                        return true;
                    }
                    match key {
                        egui::Key::Backspace => {
                            if *pressed {
                                self.texto.pop();
                            }
                            false
                        }
                        egui::Key::Enter | egui::Key::Space => {
                            if *pressed && evento == EventoLinea::Nada {
                                evento = EventoLinea::Enter(std::mem::take(&mut self.texto));
                            }
                            false
                        }
                        egui::Key::Escape => {
                            if *pressed {
                                if self.texto.is_empty() {
                                    evento = EventoLinea::Cancelar;
                                } else {
                                    self.texto.clear();
                                }
                            }
                            false
                        }
                        k => !crate::atajos::Tecla::sola(*k).se_escribe(),
                    }
                }
                _ => true,
            });
        }
        evento
    }
}

/// Lo que dice la línea antes del cursor.
pub fn pregunta(activa: Option<Orden>, eje_espejo: Option<usize>, instruccion: &str) -> String {
    match activa {
        Some(Orden::Espejo) if eje_espejo.is_none() => t::LINEA_ESPEJO_EJE.to_owned(),
        Some(Orden::Espejo) => format!("{}: {}", Orden::Espejo.nombre(), t::LINEA_ESPEJO_COPIA),
        None => t::LINEA_COMANDO.to_owned(),
        Some(Orden::Zoom) => format!("{}: {}", Orden::Zoom.nombre(), t::LINEA_ZOOM_OPCIONES),
        Some(Orden::Borrar) => format!("{}: {}", Orden::Borrar.nombre(), t::LINEA_BORRAR_ELEGI),
        Some(o @ (Orden::Mover | Orden::Copiar | Orden::Matriz)) => {
            format!("{}: {} {}", o.nombre(), instruccion, t::LINEA_O_RELATIVA)
        }
        Some(o) => format!("{}: {}", o.nombre(), instruccion),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entiende_los_alias_de_autocad() {
        for (texto, orden) in [
            ("m", Orden::Mover),
            ("MOVE", Orden::Mover),
            ("_move", Orden::Mover),
            ("co", Orden::Copiar),
            ("copia", Orden::Copiar),
            ("RO", Orden::Rotar),
            ("di", Orden::Distancia),
            ("DIST", Orden::Distancia),
            ("dim", Orden::Acotar),
            ("z", Orden::Zoom),
            ("LA", Orden::Capas),
            ("e", Orden::Borrar),
            ("ERASE", Orden::Borrar),
            ("mi", Orden::Espejo),
            ("simetría", Orden::Espejo),
            ("ar", Orden::Matriz),
            ("u", Orden::Deshacer),
        ] {
            assert_eq!(Orden::desde_texto(texto), Some(orden), "{texto}");
        }
        assert_eq!(Orden::desde_texto("MOVER"), None);
        assert_eq!(Orden::desde_texto(""), None);
    }

    #[test]
    fn interpreta_lo_escrito() {
        let linea = LineaComandos::default();
        assert_eq!(linea.interpretar("  "), Interpretacion::Vacio);
        assert_eq!(
            linea.interpretar("m"),
            Interpretacion::Orden(Orden::Mover, None)
        );
        assert_eq!(
            linea.interpretar("Z E"),
            Interpretacion::Orden(Orden::Zoom, Some("E".into()))
        );
        assert_eq!(
            linea.interpretar("@100,0,0"),
            Interpretacion::Relativa("100,0,0".into())
        );
        assert_eq!(
            linea.interpretar("500"),
            Interpretacion::Medida("500".into())
        );
        assert_eq!(linea.interpretar("x4"), Interpretacion::Medida("x4".into()));
        assert_eq!(
            linea.interpretar("-20"),
            Interpretacion::Medida("-20".into())
        );
        assert_eq!(
            linea.interpretar("FOO"),
            Interpretacion::Desconocida("FOO".into())
        );
    }

    #[test]
    fn con_zoom_activo_la_e_es_extension_y_no_borrar() {
        let mut linea = LineaComandos::default();
        linea.empezar(Orden::Zoom, 0);
        assert_eq!(
            linea.interpretar("e"),
            Interpretacion::OpcionZoom(OpcionZoom::Todo)
        );
        assert_eq!(
            linea.interpretar("S"),
            Interpretacion::OpcionZoom(OpcionZoom::Seleccion)
        );
        linea.terminar();
        assert_eq!(
            linea.interpretar("e"),
            Interpretacion::Orden(Orden::Borrar, None)
        );
    }

    #[test]
    fn recuerda_el_ultimo_para_repetirlo() {
        let mut linea = LineaComandos::default();
        linea.empezar(Orden::Copiar, 0);
        assert_eq!(linea.activa(), Some(Orden::Copiar));
        linea.terminar();
        assert_eq!(linea.activa(), None);
        assert_eq!(linea.ultima(), Some(Orden::Copiar));
        // Deshacer no queda andando, pero se repite.
        linea.empezar(Orden::Deshacer, 0);
        assert_eq!(linea.activa(), None);
        assert_eq!(linea.ultima(), Some(Orden::Deshacer));
    }

    #[test]
    fn el_historial_muestra_las_ultimas() {
        let mut linea = LineaComandos::default();
        for n in 0..60 {
            linea.anotar(n.to_string());
        }
        let visibles: Vec<&String> = linea.historial().collect();
        assert_eq!(visibles, ["57", "58", "59"]);
        assert_eq!(linea.historial.len(), LINEAS_GUARDADAS);
    }

    #[test]
    fn lee_el_teclado_como_autocad() {
        let mut linea = LineaComandos::default();
        let tecla = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut eventos = vec![
            tecla(egui::Key::M),
            egui::Event::Text("m".into()),
            egui::Event::Key {
                key: egui::Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            },
        ];
        assert_eq!(linea.leer_eventos(&mut eventos), EventoLinea::Nada);
        assert_eq!(linea.texto(), "m");
        assert_eq!(eventos.len(), 1, "la M no llega a los atajos; Ctrl+Z sí");
        let mut eventos = vec![tecla(egui::Key::Space), egui::Event::Text(" ".into())];
        assert_eq!(
            linea.leer_eventos(&mut eventos),
            EventoLinea::Enter("m".into())
        );
        assert_eq!(linea.texto(), "");
        let mut eventos = vec![egui::Event::Text("@1".into()), tecla(egui::Key::Escape)];
        assert_eq!(linea.leer_eventos(&mut eventos), EventoLinea::Nada);
        assert_eq!(linea.texto(), "", "Esc con texto lo borra");
        let mut eventos = vec![tecla(egui::Key::Escape)];
        assert_eq!(linea.leer_eventos(&mut eventos), EventoLinea::Cancelar);
    }

    #[test]
    fn mirror_pregunta_el_eje_y_si_deja_el_original() {
        let mut l = LineaComandos::default();
        l.empezar(Orden::Espejo, 0);
        assert_eq!(l.interpretar("y"), Interpretacion::EjeEspejo(1));
        // «S» en la primera pregunta no es un eje.
        assert!(matches!(l.interpretar("s"), Interpretacion::Desconocida(_)));
        l.elegir_eje_espejo(1);
        assert_eq!(l.interpretar("s"), Interpretacion::DejarOriginal(true));
        assert_eq!(l.interpretar("no"), Interpretacion::DejarOriginal(false));
        l.terminar();
        assert_eq!(l.eje_espejo(), None);
    }
}
