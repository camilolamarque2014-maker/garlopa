//! Perfiles de atajos de teclado (ESPECIFICACION 2.4): una tabla acción → teclas.
//!
//! Hay dos perfiles de base, «Moderno (SketchUp)» y «Clásico (AutoCAD)», y se pueden
//! duplicar y editar. Con la línea de comandos visible (el Clásico la trae prendida), las
//! teclas sin Ctrl ni Alt se escriben en la línea: por eso el Clásico no tiene atajos de
//! una letra.
//!
//! Los perfiles se guardan como preferencia de la app y se exportan a un archivo JSON con
//! las teclas escritas como `Ctrl+Shift+Z` (los nombres de tecla de egui, en inglés, para
//! que el archivo no dependa del idioma de la interfaz).

use std::collections::BTreeMap;

use egui::{Key, Modifiers};
use serde::{Deserialize, Serialize};

use crate::cadenas as t;

/// Lo que se le escribe al archivo de un perfil exportado, para reconocerlo al importar.
const FORMATO: &str = "garlopa-atajos";
const VERSION: u32 = 1;

/// Todo lo que se puede hacer con un atajo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Accion {
    Nuevo,
    Abrir,
    Guardar,
    GuardarComo,
    Deshacer,
    Rehacer,
    SeleccionarTodo,
    Borrar,
    Ocultar,
    Aislar,
    MostrarTodo,
    CrearGrupo,
    CrearComponente,
    Desagrupar,
    Seleccionar,
    PiezaNueva,
    Mover,
    Rotar,
    Escalar,
    Cinta,
    Acotar,
    Cargas,
    Probar,
    ZoomATodo,
    ZoomASeleccion,
    Realista,
    Rendimiento,
}

/// Para agrupar las acciones en el editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grupo {
    Archivo,
    Editar,
    Herramientas,
    Ver,
}

impl Grupo {
    pub const TODOS: [Grupo; 4] = [
        Grupo::Archivo,
        Grupo::Editar,
        Grupo::Herramientas,
        Grupo::Ver,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Grupo::Archivo => t::MENU_ARCHIVO,
            Grupo::Editar => t::MENU_EDITAR,
            Grupo::Herramientas => t::MENU_HERRAMIENTAS,
            Grupo::Ver => t::MENU_VER,
        }
    }
}

impl Accion {
    pub const TODAS: [Accion; 27] = [
        Accion::Nuevo,
        Accion::Abrir,
        Accion::Guardar,
        Accion::GuardarComo,
        Accion::Deshacer,
        Accion::Rehacer,
        Accion::SeleccionarTodo,
        Accion::Borrar,
        Accion::Ocultar,
        Accion::Aislar,
        Accion::MostrarTodo,
        Accion::CrearGrupo,
        Accion::CrearComponente,
        Accion::Desagrupar,
        Accion::Seleccionar,
        Accion::PiezaNueva,
        Accion::Mover,
        Accion::Rotar,
        Accion::Escalar,
        Accion::Cinta,
        Accion::Acotar,
        Accion::Cargas,
        Accion::Probar,
        Accion::ZoomATodo,
        Accion::ZoomASeleccion,
        Accion::Realista,
        Accion::Rendimiento,
    ];

    /// Nombre estable para el archivo. No traducir.
    pub fn clave(self) -> &'static str {
        match self {
            Accion::Nuevo => "nuevo",
            Accion::Abrir => "abrir",
            Accion::Guardar => "guardar",
            Accion::GuardarComo => "guardar_como",
            Accion::Deshacer => "deshacer",
            Accion::Rehacer => "rehacer",
            Accion::SeleccionarTodo => "seleccionar_todo",
            Accion::Borrar => "borrar",
            Accion::Ocultar => "ocultar",
            Accion::Aislar => "aislar",
            Accion::MostrarTodo => "mostrar_todo",
            Accion::CrearGrupo => "crear_grupo",
            Accion::CrearComponente => "crear_componente",
            Accion::Desagrupar => "desagrupar",
            Accion::Seleccionar => "seleccionar",
            Accion::PiezaNueva => "pieza_nueva",
            Accion::Mover => "mover",
            Accion::Rotar => "rotar",
            Accion::Escalar => "escalar",
            Accion::Cinta => "cinta",
            Accion::Acotar => "acotar",
            Accion::Cargas => "cargas",
            Accion::Probar => "probar",
            Accion::ZoomATodo => "zoom_todo",
            Accion::ZoomASeleccion => "zoom_seleccion",
            Accion::Realista => "realista",
            Accion::Rendimiento => "rendimiento",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Accion> {
        Accion::TODAS.into_iter().find(|a| a.clave() == clave)
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Accion::Nuevo => t::ARCHIVO_NUEVO,
            Accion::Abrir => t::ARCHIVO_ABRIR,
            Accion::Guardar => t::ARCHIVO_GUARDAR,
            Accion::GuardarComo => t::ARCHIVO_GUARDAR_COMO,
            Accion::Deshacer => t::EDITAR_DESHACER,
            Accion::Rehacer => t::EDITAR_REHACER,
            Accion::SeleccionarTodo => t::EDITAR_SELECCIONAR_TODO,
            Accion::Borrar => t::EDITAR_BORRAR,
            Accion::Ocultar => t::EDITAR_OCULTAR,
            Accion::Aislar => t::EDITAR_AISLAR,
            Accion::MostrarTodo => t::EDITAR_MOSTRAR_TODO,
            Accion::CrearGrupo => t::EDITAR_CREAR_GRUPO,
            Accion::CrearComponente => t::EDITAR_CREAR_COMPONENTE,
            Accion::Desagrupar => t::EDITAR_DESAGRUPAR,
            Accion::Seleccionar => t::HERRAMIENTA_SELECCIONAR,
            Accion::PiezaNueva => t::HERRAMIENTA_PIEZA_NUEVA,
            Accion::Mover => t::HERRAMIENTA_MOVER,
            Accion::Rotar => t::HERRAMIENTA_ROTAR,
            Accion::Escalar => t::ATAJOS_ESCALAR,
            Accion::Cinta => t::HERRAMIENTA_CINTA,
            Accion::Acotar => t::HERRAMIENTA_ACOTAR,
            Accion::Cargas => t::HERRAMIENTA_CARGAS,
            Accion::Probar => t::HERRAMIENTA_PROBAR,
            Accion::ZoomATodo => t::VER_ZOOM_TODO,
            Accion::ZoomASeleccion => t::VER_ZOOM_SELECCION,
            Accion::Realista => t::VER_REALISTA,
            Accion::Rendimiento => t::VER_RENDIMIENTO,
        }
    }

    pub fn grupo(self) -> Grupo {
        match self {
            Accion::Nuevo | Accion::Abrir | Accion::Guardar | Accion::GuardarComo => Grupo::Archivo,
            Accion::Deshacer
            | Accion::Rehacer
            | Accion::SeleccionarTodo
            | Accion::Borrar
            | Accion::Ocultar
            | Accion::Aislar
            | Accion::MostrarTodo
            | Accion::CrearGrupo
            | Accion::CrearComponente
            | Accion::Desagrupar => Grupo::Editar,
            Accion::Seleccionar
            | Accion::PiezaNueva
            | Accion::Mover
            | Accion::Rotar
            | Accion::Escalar
            | Accion::Cinta
            | Accion::Acotar
            | Accion::Cargas
            | Accion::Probar => Grupo::Herramientas,
            Accion::ZoomATodo | Accion::ZoomASeleccion | Accion::Realista | Accion::Rendimiento => {
                Grupo::Ver
            }
        }
    }
}

/// Una combinación de teclas. Ctrl es Cmd en Mac (`Modifiers::COMMAND`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tecla {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub tecla: Key,
}

/// Teclas que usa la app y no se pueden asignar: Esc cancela, Enter y Retroceso son de la
/// caja de medidas y de la línea de comandos, y las flechas bloquean a un eje.
const RESERVADAS: [Key; 7] = [
    Key::Escape,
    Key::Enter,
    Key::Backspace,
    Key::ArrowUp,
    Key::ArrowDown,
    Key::ArrowLeft,
    Key::ArrowRight,
];

impl Tecla {
    pub const fn sola(tecla: Key) -> Self {
        Tecla {
            ctrl: false,
            shift: false,
            alt: false,
            tecla,
        }
    }

    pub const fn ctrl(tecla: Key) -> Self {
        Tecla {
            ctrl: true,
            ..Tecla::sola(tecla)
        }
    }

    pub const fn ctrl_shift(tecla: Key) -> Self {
        Tecla {
            ctrl: true,
            shift: true,
            ..Tecla::sola(tecla)
        }
    }

    pub const fn shift(tecla: Key) -> Self {
        Tecla {
            shift: true,
            ..Tecla::sola(tecla)
        }
    }

    pub const fn alt(tecla: Key) -> Self {
        Tecla {
            alt: true,
            ..Tecla::sola(tecla)
        }
    }

    pub fn desde_evento(tecla: Key, m: Modifiers) -> Self {
        Tecla {
            ctrl: m.command || m.ctrl,
            shift: m.shift,
            alt: m.alt,
            tecla,
        }
    }

    pub fn modificadores(self) -> Modifiers {
        let mut m = Modifiers::NONE;
        if self.ctrl {
            m = m.plus(Modifiers::COMMAND);
        }
        if self.shift {
            m = m.plus(Modifiers::SHIFT);
        }
        if self.alt {
            m = m.plus(Modifiers::ALT);
        }
        m
    }

    fn cantidad_modificadores(self) -> usize {
        usize::from(self.ctrl) + usize::from(self.shift) + usize::from(self.alt)
    }

    /// Si la usa la app para otra cosa (ver `RESERVADAS`).
    pub fn reservada(self) -> bool {
        RESERVADAS.contains(&self.tecla)
    }

    /// Si con la línea de comandos visible esta tecla se escribe en la línea en vez de
    /// disparar el atajo: letras, números, signos y la barra espaciadora, sin Ctrl ni Alt.
    pub fn se_escribe(self) -> bool {
        !self.ctrl && !self.alt && es_de_escribir(self.tecla)
    }

    /// Para el archivo: `Ctrl+Shift+Z`. No traducir.
    pub fn a_texto(self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str("Ctrl+");
        }
        if self.shift {
            s.push_str("Shift+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        s.push_str(self.tecla.name());
        s
    }

    pub fn desde_texto(texto: &str) -> Option<Self> {
        let mut partes: Vec<&str> = texto.split('+').map(str::trim).collect();
        let nombre = partes.pop()?;
        let mut tecla = Tecla::sola(Key::from_name(nombre)?);
        for p in partes {
            match p.to_ascii_lowercase().as_str() {
                "ctrl" | "cmd" => tecla.ctrl = true,
                "shift" => tecla.shift = true,
                "alt" => tecla.alt = true,
                _ => return None,
            }
        }
        Some(tecla)
    }

    /// Para mostrar en la interfaz: `Ctrl+Shift+Z`, `Supr`, `Espacio`.
    pub fn mostrar(self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str(t::TECLA_CTRL);
            s.push('+');
        }
        if self.shift {
            s.push_str(t::TECLA_SHIFT);
            s.push('+');
        }
        if self.alt {
            s.push_str(t::TECLA_ALT);
            s.push('+');
        }
        s.push_str(t::nombre_tecla(self.tecla));
        s
    }
}

/// Las teclas que escriben algo (sin contar los modificadores).
fn es_de_escribir(tecla: Key) -> bool {
    use Key::*;
    matches!(
        tecla,
        Space
            | Colon
            | Comma
            | Backslash
            | Slash
            | Pipe
            | Questionmark
            | Exclamationmark
            | OpenBracket
            | CloseBracket
            | OpenCurlyBracket
            | CloseCurlyBracket
            | Backtick
            | Minus
            | Period
            | Plus
            | Equals
            | Semicolon
            | Quote
            | Num0
            | Num1
            | Num2
            | Num3
            | Num4
            | Num5
            | Num6
            | Num7
            | Num8
            | Num9
            | A
            | B
            | C
            | D
            | E
            | F
            | G
            | H
            | I
            | J
            | K
            | L
            | M
            | N
            | O
            | P
            | Q
            | R
            | S
            | T
            | U
            | V
            | W
            | X
            | Y
            | Z
    )
}

/// De qué perfil de fábrica sale uno: sus teclas por defecto, y las que se completan si
/// una versión nueva de la app suma acciones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Moderno,
    Clasico,
}

impl Base {
    fn clave(self) -> &'static str {
        match self {
            Base::Moderno => "moderno",
            Base::Clasico => "clasico",
        }
    }

    fn desde_clave(clave: &str) -> Option<Base> {
        match clave {
            "moderno" => Some(Base::Moderno),
            "clasico" => Some(Base::Clasico),
            _ => None,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Base::Moderno => t::PERFIL_MODERNO,
            Base::Clasico => t::PERFIL_CLASICO,
        }
    }

    /// Las teclas de fábrica de una acción.
    pub fn teclas(self, accion: Accion) -> Vec<Tecla> {
        use Accion as A;
        // Las de Ctrl, Supr y F12 son iguales en los dos perfiles (y en SketchUp y AutoCAD).
        let comunes = match accion {
            A::Nuevo => Some(vec![Tecla::ctrl(Key::N)]),
            A::Abrir => Some(vec![Tecla::ctrl(Key::O)]),
            A::Guardar => Some(vec![Tecla::ctrl(Key::S)]),
            A::GuardarComo => Some(vec![Tecla::ctrl_shift(Key::S)]),
            A::Deshacer => Some(vec![Tecla::ctrl(Key::Z)]),
            A::Rehacer => Some(vec![Tecla::ctrl(Key::Y), Tecla::ctrl_shift(Key::Z)]),
            A::SeleccionarTodo => Some(vec![Tecla::ctrl(Key::A)]),
            A::Borrar => Some(vec![Tecla::sola(Key::Delete)]),
            A::Ocultar => Some(vec![Tecla::ctrl(Key::H)]),
            A::Aislar => Some(vec![Tecla::alt(Key::H)]),
            A::MostrarTodo => Some(vec![Tecla::ctrl_shift(Key::H)]),
            A::CrearGrupo => Some(vec![Tecla::ctrl(Key::G)]),
            A::Desagrupar => Some(vec![Tecla::ctrl_shift(Key::G)]),
            A::Rendimiento => Some(vec![Tecla::sola(Key::F12)]),
            _ => None,
        };
        if let Some(teclas) = comunes {
            return teclas;
        }
        match self {
            // ESPECIFICACION 2.4 (las de SketchUp), más las propias de Garlopa.
            Base::Moderno => match accion {
                A::Seleccionar => vec![Tecla::sola(Key::Space)],
                A::PiezaNueva => vec![Tecla::sola(Key::P)],
                A::Mover => vec![Tecla::sola(Key::M)],
                A::Rotar => vec![Tecla::sola(Key::Q)],
                A::Escalar => vec![Tecla::sola(Key::S)],
                A::Cinta => vec![Tecla::sola(Key::T)],
                A::Acotar => vec![Tecla::sola(Key::D)],
                A::Cargas => vec![Tecla::sola(Key::K)],
                A::Probar => vec![Tecla::sola(Key::A)],
                A::CrearComponente => vec![Tecla::sola(Key::G)],
                A::ZoomATodo => vec![Tecla::shift(Key::Z)],
                // Como en Blender (ESPECIFICACION 2.5).
                A::Realista => vec![Tecla::sola(Key::Z)],
                _ => Vec::new(),
            },
            // En AutoCAD las herramientas se piden por la línea de comandos.
            Base::Clasico => Vec::new(),
        }
    }
}

/// Un perfil de atajos.
#[derive(Clone, Debug, PartialEq)]
pub struct Perfil {
    pub nombre: String,
    pub base: Base,
    /// La línea de comandos estilo AutoCAD, abajo.
    pub linea_comandos: bool,
    /// Todas las acciones están (una lista vacía es «sin atajo»).
    teclas: BTreeMap<Accion, Vec<Tecla>>,
}

/// Dos acciones (o más) con la misma tecla.
#[derive(Clone, Debug, PartialEq)]
pub struct Conflicto {
    pub tecla: Tecla,
    pub acciones: Vec<Accion>,
}

impl Perfil {
    pub fn de_fabrica(base: Base) -> Self {
        Perfil {
            nombre: base.nombre().to_owned(),
            base,
            linea_comandos: base == Base::Clasico,
            teclas: Accion::TODAS
                .into_iter()
                .map(|a| (a, base.teclas(a)))
                .collect(),
        }
    }

    /// Si es uno de los dos de fábrica (se pueden editar y restaurar, pero no borrar).
    pub fn es_de_fabrica(&self) -> bool {
        self.nombre == self.base.nombre()
    }

    pub fn teclas(&self, accion: Accion) -> &[Tecla] {
        self.teclas.get(&accion).map(Vec::as_slice).unwrap_or(&[])
    }

    /// El texto para los menús: la primera tecla, o nada.
    pub fn texto(&self, accion: Accion) -> String {
        self.teclas(accion)
            .first()
            .map(|t| t.mostrar())
            .unwrap_or_default()
    }

    pub fn agregar(&mut self, accion: Accion, tecla: Tecla) {
        let lista = self.teclas.entry(accion).or_default();
        if !lista.contains(&tecla) {
            lista.push(tecla);
        }
    }

    pub fn quitar(&mut self, accion: Accion, tecla: Tecla) {
        if let Some(lista) = self.teclas.get_mut(&accion) {
            lista.retain(|t| *t != tecla);
        }
    }

    /// Vuelve las teclas a las de fábrica de su base.
    pub fn restaurar(&mut self) {
        let nombre = std::mem::take(&mut self.nombre);
        *self = Perfil {
            nombre,
            ..Perfil::de_fabrica(self.base)
        };
    }

    /// Las acciones que usan una tecla.
    pub fn quien_usa(&self, tecla: Tecla) -> Vec<Accion> {
        self.teclas
            .iter()
            .filter(|(_, lista)| lista.contains(&tecla))
            .map(|(a, _)| *a)
            .collect()
    }

    pub fn conflictos(&self) -> Vec<Conflicto> {
        let mut por_tecla: BTreeMap<Tecla, Vec<Accion>> = BTreeMap::new();
        for (accion, lista) in &self.teclas {
            for tecla in lista {
                por_tecla.entry(*tecla).or_default().push(*accion);
            }
        }
        por_tecla
            .into_iter()
            .filter(|(_, acciones)| acciones.len() > 1)
            .map(|(tecla, acciones)| Conflicto { tecla, acciones })
            .collect()
    }

    /// Si una tecla no va a andar porque se escribe en la línea de comandos.
    pub fn tapada_por_linea(&self, tecla: Tecla) -> bool {
        self.linea_comandos && tecla.se_escribe()
    }

    /// Consume las teclas apretadas en este cuadro y devuelve qué acciones dispararon.
    ///
    /// egui compara Shift y Alt «lógicamente» (Ctrl+Shift+Z también cuenta como Ctrl+Z), así
    /// que se prueban primero las combinaciones de más teclas. Si dos acciones comparten
    /// tecla, gana la primera (el editor lo marca como conflicto).
    pub fn disparadas(&self, i: &mut egui::InputState) -> Vec<Accion> {
        let mut pares: Vec<(Tecla, Accion)> = self
            .teclas
            .iter()
            .flat_map(|(a, lista)| lista.iter().map(move |t| (*t, *a)))
            .filter(|(t, _)| !self.tapada_por_linea(*t))
            .collect();
        pares.sort_by_key(|(t, a)| (std::cmp::Reverse(t.cantidad_modificadores()), *a));
        pares
            .into_iter()
            .filter(|(t, _)| i.consume_key(t.modificadores(), t.tecla))
            .map(|(_, a)| a)
            .collect()
    }

    fn a_archivo(&self) -> ArchivoPerfil {
        ArchivoPerfil {
            formato: FORMATO.to_owned(),
            version: VERSION,
            nombre: self.nombre.clone(),
            base: self.base.clave().to_owned(),
            linea_comandos: self.linea_comandos,
            atajos: self
                .teclas
                .iter()
                .map(|(a, lista)| {
                    (
                        a.clave().to_owned(),
                        lista.iter().map(|t| t.a_texto()).collect(),
                    )
                })
                .collect(),
        }
    }

    /// Lee un perfil. Las acciones o teclas que no se conocen se saltean (y se cuentan en
    /// `ignoradas`); las acciones que faltan toman las teclas de fábrica de su base.
    fn desde_archivo(a: ArchivoPerfil) -> Result<(Perfil, usize), String> {
        if a.formato != FORMATO {
            return Err(t::ATAJOS_ERROR_FORMATO.to_owned());
        }
        if a.version > VERSION {
            return Err(t::ATAJOS_ERROR_VERSION.to_owned());
        }
        let base = Base::desde_clave(&a.base).unwrap_or(Base::Moderno);
        let mut perfil = Perfil::de_fabrica(base);
        perfil.nombre = a.nombre.trim().to_owned();
        if perfil.nombre.is_empty() {
            perfil.nombre = t::ATAJOS_SIN_NOMBRE.to_owned();
        }
        perfil.linea_comandos = a.linea_comandos;
        let mut ignoradas = 0;
        for (clave, lista) in a.atajos {
            let Some(accion) = Accion::desde_clave(&clave) else {
                ignoradas += 1;
                continue;
            };
            let mut teclas = Vec::new();
            for texto in lista {
                match Tecla::desde_texto(&texto) {
                    Some(tecla) if !tecla.reservada() && !teclas.contains(&tecla) => {
                        teclas.push(tecla);
                    }
                    Some(_) => {}
                    None => ignoradas += 1,
                }
            }
            perfil.teclas.insert(accion, teclas);
        }
        Ok((perfil, ignoradas))
    }

    /// El archivo para exportar.
    pub fn exportar(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.a_archivo()).map_err(|e| e.to_string())
    }

    /// Lee un archivo exportado. Devuelve el perfil y cuántas cosas no se entendieron.
    pub fn importar(json: &str) -> Result<(Perfil, usize), String> {
        let archivo: ArchivoPerfil =
            serde_json::from_str(json).map_err(|e| format!("{} {e}", t::ATAJOS_ERROR_LEER))?;
        Perfil::desde_archivo(archivo)
    }
}

/// Un perfil, como se escribe en el archivo.
#[derive(Serialize, Deserialize)]
struct ArchivoPerfil {
    formato: String,
    version: u32,
    nombre: String,
    base: String,
    #[serde(default)]
    linea_comandos: bool,
    atajos: BTreeMap<String, Vec<String>>,
}

/// La preferencia guardada: los perfiles y cuál se usa.
#[derive(Serialize, Deserialize)]
struct ArchivoPreferencia {
    activo: String,
    perfiles: Vec<ArchivoPerfil>,
}

/// Los perfiles de atajos de la app.
#[derive(Clone, Debug, PartialEq)]
pub struct Atajos {
    perfiles: Vec<Perfil>,
    activo: usize,
}

impl Default for Atajos {
    fn default() -> Self {
        Atajos {
            perfiles: vec![
                Perfil::de_fabrica(Base::Moderno),
                Perfil::de_fabrica(Base::Clasico),
            ],
            activo: 0,
        }
    }
}

impl Atajos {
    pub fn activo(&self) -> &Perfil {
        // `activo` siempre es un índice válido (ver `elegir` y `borrar`).
        &self.perfiles[self.activo.min(self.perfiles.len() - 1)]
    }

    pub fn activo_mut(&mut self) -> &mut Perfil {
        let n = self.activo.min(self.perfiles.len() - 1);
        &mut self.perfiles[n]
    }

    pub fn indice_activo(&self) -> usize {
        self.activo
    }

    pub fn perfiles(&self) -> &[Perfil] {
        &self.perfiles
    }

    pub fn elegir(&mut self, indice: usize) {
        if indice < self.perfiles.len() {
            self.activo = indice;
        }
    }

    /// Elige el primero con esa base (el selector rápido Moderno / Clásico).
    pub fn elegir_base(&mut self, base: Base) {
        if let Some(n) = self.perfiles.iter().position(|p| p.base == base) {
            self.activo = n;
        }
    }

    /// Un nombre que no use otro perfil: «Mi perfil», «Mi perfil 2»…
    fn nombre_libre(&self, deseado: &str) -> String {
        let usado = |n: &str| self.perfiles.iter().any(|p| p.nombre == n);
        if !usado(deseado) {
            return deseado.to_owned();
        }
        (2..)
            .map(|i| format!("{deseado} {i}"))
            .find(|n| !usado(n))
            .unwrap_or_else(|| deseado.to_owned())
    }

    /// Copia el perfil activo con otro nombre y lo deja activo.
    pub fn duplicar(&mut self) {
        let mut copia = self.activo().clone();
        copia.nombre = self.nombre_libre(&format!("{} {}", copia.nombre, t::ATAJOS_COPIA));
        self.perfiles.push(copia);
        self.activo = self.perfiles.len() - 1;
    }

    /// Cambia el nombre del activo (si no lo usa otro y no es uno de fábrica).
    pub fn renombrar(&mut self, nombre: &str) -> bool {
        let nombre = nombre.trim();
        if nombre.is_empty()
            || self.activo().es_de_fabrica()
            || Base::Moderno.nombre() == nombre
            || Base::Clasico.nombre() == nombre
            || self
                .perfiles
                .iter()
                .enumerate()
                .any(|(i, p)| i != self.activo && p.nombre == nombre)
        {
            return false;
        }
        self.activo_mut().nombre = nombre.to_owned();
        true
    }

    /// Borra el activo, si no es de fábrica.
    pub fn borrar(&mut self) -> bool {
        if self.activo().es_de_fabrica() {
            return false;
        }
        self.perfiles.remove(self.activo);
        self.activo = 0;
        true
    }

    /// Suma un perfil importado y lo deja activo. Si ya hay uno con ese nombre, lo
    /// reemplaza (salvo que sea de fábrica: entonces le cambia el nombre).
    pub fn sumar(&mut self, mut perfil: Perfil) {
        if let Some(n) = self.perfiles.iter().position(|p| p.nombre == perfil.nombre) {
            if self.perfiles[n].es_de_fabrica() {
                perfil.nombre = self.nombre_libre(&perfil.nombre);
            } else {
                self.perfiles[n] = perfil;
                self.activo = n;
                return;
            }
        }
        self.perfiles.push(perfil);
        self.activo = self.perfiles.len() - 1;
    }

    pub fn guardar(&self) -> Result<String, String> {
        let pref = ArchivoPreferencia {
            activo: self.activo().nombre.clone(),
            perfiles: self.perfiles.iter().map(Perfil::a_archivo).collect(),
        };
        serde_json::to_string(&pref).map_err(|e| e.to_string())
    }

    /// Lee la preferencia guardada. Los dos perfiles de fábrica siempre quedan.
    pub fn leer(json: &str) -> Result<Atajos, String> {
        let pref: ArchivoPreferencia = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let mut atajos = Atajos {
            perfiles: Vec::new(),
            activo: 0,
        };
        for a in pref.perfiles {
            let (perfil, _) = Perfil::desde_archivo(a)?;
            if !atajos.perfiles.iter().any(|p| p.nombre == perfil.nombre) {
                atajos.perfiles.push(perfil);
            }
        }
        for base in [Base::Clasico, Base::Moderno] {
            if !atajos.perfiles.iter().any(|p| p.nombre == base.nombre()) {
                atajos.perfiles.insert(0, Perfil::de_fabrica(base));
            }
        }
        atajos.activo = atajos
            .perfiles
            .iter()
            .position(|p| p.nombre == pref.activo)
            .unwrap_or(0);
        Ok(atajos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_moderno_tiene_las_teclas_de_sketchup() {
        let p = Perfil::de_fabrica(Base::Moderno);
        assert_eq!(p.teclas(Accion::Mover), &[Tecla::sola(Key::M)]);
        assert_eq!(p.teclas(Accion::ZoomATodo), &[Tecla::shift(Key::Z)]);
        assert_eq!(p.texto(Accion::Ocultar), "Ctrl+H");
        assert_eq!(p.texto(Accion::Borrar), "Supr");
        assert_eq!(p.texto(Accion::Seleccionar), "Espacio");
        assert!(!p.linea_comandos);
        assert!(p.conflictos().is_empty(), "{:?}", p.conflictos());
    }

    #[test]
    fn el_clasico_no_tiene_atajos_de_una_letra() {
        let p = Perfil::de_fabrica(Base::Clasico);
        assert!(p.linea_comandos);
        assert!(p.conflictos().is_empty());
        for a in Accion::TODAS {
            for tecla in p.teclas(a) {
                assert!(!p.tapada_por_linea(*tecla), "{a:?} con {tecla:?}");
            }
        }
        assert_eq!(p.texto(Accion::Deshacer), "Ctrl+Z");
        assert_eq!(p.texto(Accion::Mover), "");
    }

    #[test]
    fn texto_de_ida_y_vuelta() {
        for tecla in [
            Tecla::ctrl_shift(Key::Z),
            Tecla::alt(Key::H),
            Tecla::sola(Key::Delete),
            Tecla::sola(Key::F12),
            Tecla::shift(Key::Num4),
        ] {
            assert_eq!(Tecla::desde_texto(&tecla.a_texto()), Some(tecla));
        }
        assert_eq!(Tecla::desde_texto("ctrl + s"), Some(Tecla::ctrl(Key::S)));
        assert_eq!(Tecla::desde_texto("Hiper+S"), None);
        assert_eq!(Tecla::desde_texto("Ctrl+"), None);
    }

    #[test]
    fn detecta_conflictos() {
        let mut p = Perfil::de_fabrica(Base::Moderno);
        p.agregar(Accion::Cinta, Tecla::sola(Key::M));
        let c = p.conflictos();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].tecla, Tecla::sola(Key::M));
        assert_eq!(c[0].acciones, vec![Accion::Mover, Accion::Cinta]);
        p.quitar(Accion::Cinta, Tecla::sola(Key::M));
        assert!(p.conflictos().is_empty());
    }

    #[test]
    fn la_linea_de_comandos_tapa_las_letras() {
        let mut p = Perfil::de_fabrica(Base::Moderno);
        assert!(!p.tapada_por_linea(Tecla::sola(Key::M)));
        p.linea_comandos = true;
        assert!(p.tapada_por_linea(Tecla::sola(Key::M)));
        assert!(p.tapada_por_linea(Tecla::shift(Key::Z)));
        assert!(!p.tapada_por_linea(Tecla::ctrl(Key::M)));
        assert!(!p.tapada_por_linea(Tecla::sola(Key::F12)));
        assert!(!p.tapada_por_linea(Tecla::sola(Key::Delete)));
    }

    #[test]
    fn exportar_e_importar() {
        let mut p = Perfil::de_fabrica(Base::Moderno);
        p.nombre = "Taller de la escuela".into();
        p.quitar(Accion::Mover, Tecla::sola(Key::M));
        p.agregar(Accion::Mover, Tecla::sola(Key::V));
        let json = p.exportar().unwrap_or_else(|e| panic!("{e}"));
        let (leido, ignoradas) = Perfil::importar(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(leido, p);
        assert_eq!(ignoradas, 0);
    }

    #[test]
    fn importar_saltea_lo_desconocido_y_completa_lo_que_falta() {
        let json = r#"{
            "formato": "garlopa-atajos", "version": 1, "nombre": "Raro", "base": "moderno",
            "atajos": { "mover": ["V", "Hiper+X", "Escape"], "volar": ["F"] }
        }"#;
        let (p, ignoradas) = Perfil::importar(json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(ignoradas, 2, "la tecla rara y la acción que no existe");
        // Esc está reservada: se descarta sin contarla como error.
        assert_eq!(p.teclas(Accion::Mover), &[Tecla::sola(Key::V)]);
        assert_eq!(p.teclas(Accion::Rotar), &[Tecla::sola(Key::Q)]);
        assert!(!p.linea_comandos);
    }

    #[test]
    fn importar_rechaza_otros_archivos() {
        let json = r#"{"formato": "otro", "version": 1, "nombre": "x", "base": "moderno",
            "atajos": {}}"#;
        assert!(Perfil::importar(json).is_err());
        assert!(Perfil::importar("no es json").is_err());
    }

    #[test]
    fn la_preferencia_se_guarda_y_se_lee() {
        let mut a = Atajos::default();
        a.duplicar();
        assert_eq!(
            a.activo().nombre,
            format!("{} {}", t::PERFIL_MODERNO, t::ATAJOS_COPIA)
        );
        assert!(a.renombrar("Mi casa"));
        a.activo_mut().agregar(Accion::Cargas, Tecla::sola(Key::C));
        let json = a.guardar().unwrap_or_else(|e| panic!("{e}"));
        let leida = Atajos::leer(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(leida, a);
        assert_eq!(leida.activo().nombre, "Mi casa");
    }

    #[test]
    fn los_de_fabrica_no_se_borran_ni_se_renombran() {
        let mut a = Atajos::default();
        assert!(!a.borrar());
        assert!(!a.renombrar("Otro"));
        a.duplicar();
        assert!(!a.renombrar(t::PERFIL_CLASICO), "ese nombre es de fábrica");
        assert!(a.borrar());
        assert_eq!(a.perfiles().len(), 2);
        // Si se pierden de la preferencia, vuelven.
        let leida =
            Atajos::leer(r#"{"activo": "x", "perfiles": []}"#).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(leida, Atajos::default());
    }

    #[test]
    fn importar_con_el_nombre_de_uno_de_fabrica_no_lo_pisa() {
        let mut a = Atajos::default();
        let mut p = Perfil::de_fabrica(Base::Moderno);
        p.agregar(Accion::Cargas, Tecla::sola(Key::C));
        a.sumar(p);
        assert_eq!(a.perfiles().len(), 3);
        assert_eq!(a.perfiles()[0], Perfil::de_fabrica(Base::Moderno));
        assert_eq!(a.activo().nombre, format!("{} 2", t::PERFIL_MODERNO));
    }

    #[test]
    fn restaurar_vuelve_a_las_de_fabrica() {
        let mut p = Perfil::de_fabrica(Base::Clasico);
        p.nombre = "Mío".into();
        p.agregar(Accion::Mover, Tecla::ctrl(Key::M));
        p.linea_comandos = false;
        p.restaurar();
        assert_eq!(p.nombre, "Mío");
        assert!(p.linea_comandos);
        assert!(p.teclas(Accion::Mover).is_empty());
    }

    #[test]
    fn las_de_mas_modificadores_disparan_primero() {
        let p = Perfil::de_fabrica(Base::Moderno);
        let mut i = egui::InputState::default();
        i.events.push(egui::Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND.plus(Modifiers::SHIFT),
        });
        assert_eq!(p.disparadas(&mut i), vec![Accion::Rehacer]);
        i.events.push(egui::Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::SHIFT,
        });
        assert_eq!(p.disparadas(&mut i), vec![Accion::ZoomATodo]);
    }
}
