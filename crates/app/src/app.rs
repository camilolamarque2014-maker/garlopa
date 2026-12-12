//! Ventana principal: menús, barra de herramientas, barra de estado y paneles acoplables.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Button, RichText};
use egui_dock::{DockArea, DockState, TabViewer};
use glam::DVec3;
use nucleo::herrajes::{DatosHerrajes, PiezasDeLaUnion, TipoMaterial};
use nucleo::union::TipoUnion;
use nucleo::{Ancla, Catalogo, Comando, IdMaterial, IdPieza, Material, Pieza, Union};
use render::{Proyeccion, Vista};

use crate::archivo::{Archivo, Pedido};
use crate::asistente_taller::{AsistenteTaller, Resultado as ResultadoAsistente};
use crate::atajos::{Accion, Atajos, Base};
use crate::biblioteca;
use crate::bienvenida::{Bienvenida, Evento as EventoBienvenida, Zonas};
use crate::cadenas as t;
use crate::caja_medidas::{CajaMedidas, EventoCaja};
use crate::captura::Captura;
use crate::dialogo_datos::DialogoDatos;
use crate::dialogo_planos::{DialogoPlanos, Recordado};
use crate::dialogo_versiones::{self, DialogoVersiones};
use crate::disposicion::{self, Pestana};
use crate::documento::{Alineacion, Documento, TipoMensaje};
use crate::editor_atajos::EditorAtajos;
use crate::exportaciones::{Exportaciones, Modelo};
use crate::herramientas::{Herramienta, mm};
use crate::linea_comandos::{
    self as linea, EventoLinea, Interpretacion, LineaComandos, OpcionZoom, Orden,
};
use crate::paneles::{self, EstadoPaneles, lista_materiales};
use crate::preferencias;
use crate::render_blender::{self, VentanaRender};
use crate::seccion::PlanoSeccion;
use crate::simulador::Simulador;
use crate::tema::{self, Paleta, Tema};
use crate::ventana_actualizacion::VentanaActualizacion;
use crate::ventana_habitacion::VentanaHabitacion;
use crate::ventana_plantilla::{self, Destino, Resultado as ResultadoPlantilla, VentanaPlantilla};
use crate::ventana_referencias::VentanaReferencias;
use crate::visor::{AccionCamara, Visor};

/// Clave con la que se guarda el tema elegido entre sesiones.
/// Cuánto se queda quieto el último cuadro de «Ver cómo vuelca» (s).
const QUIETO_AL_FINAL: f64 = 1.5;
const CLAVE_TEMA: &str = "tema";
/// Clave de los perfiles de taller (JSON). Si no está, es la primera vez que se abre la app.
const CLAVE_TALLER: &str = "taller";
/// Claves de la escuela y el profesor del rótulo, que se recuerdan para el próximo proyecto.
const CLAVE_ESCUELA: &str = "planos_escuela";
const CLAVE_PROFESOR: &str = "planos_profesor";
/// Clave de los perfiles de atajos (JSON, ver `atajos.rs`).
const CLAVE_ATAJOS: &str = "atajos";
/// Si el visor estaba en modo realista, y su calidad (baja / media / alta).
const CLAVE_REALISTA: &str = "realista";
const CLAVE_CALIDAD: &str = "calidad_realista";
/// El autor de los proyectos, para el próximo (Archivo → Datos del proyecto).
const CLAVE_AUTOR: &str = "autor";
/// Los archivos recientes (JSON: lista de rutas).
const CLAVE_RECIENTES: &str = "recientes";
/// Cada cuántos minutos se hace la copia de recuperación.
const CLAVE_AUTOGUARDADO: &str = "autoguardado_min";
/// Cómo quedaron acomodadas las pestañas (JSON de egui_dock, ver `disposicion.rs`).
const CLAVE_DISPOSICION: &str = "disposicion";
/// Si se busca una versión nueva al abrir ("1" o "0").
const CLAVE_BUSCAR_ACTUALIZACIONES: &str = "buscar_actualizaciones";
/// La versión de la que el usuario pidió no avisar.
const CLAVE_VERSION_SALTEADA: &str = "version_salteada";
/// Separación entre una pieza creada con el diálogo y las que ya hay, en mm.
const SEPARACION_PIEZA_DIALOGO: f64 = 100.0;

pub struct AppGarlopa {
    tema: Tema,
    paleta: Paleta,
    dock: DockState<Pestana>,
    mostrar_acerca_de: bool,
    /// El cartel de la versión nueva (o la búsqueda en curso).
    actualizacion: Option<VentanaActualizacion>,
    /// Ver → Render con Blender, y lo elegido la última vez.
    render_blender: Option<VentanaRender>,
    render_elegido: render_blender::Elegido,
    buscar_actualizaciones: bool,
    version_salteada: Option<String>,
    visor: Visor,
    doc: Documento,
    herramienta: Herramienta,
    paneles: EstadoPaneles,
    archivo: Archivo,
    caja: CajaMedidas,
    dialogo_pieza: Option<DialogoPieza>,
    dialogo_planos: Option<DialogoPlanos>,
    exportaciones: Exportaciones,
    simulador: Simulador,
    /// «Ver simulación»: las piezas cargadas deformadas y con el mapa de colores.
    ver_simulacion: bool,
    /// El plano de sección (estado de la vista, no del modelo).
    seccion: PlanoSeccion,
    /// Arrancar la animación del vuelco en cuanto esté calculada (`GARLOPA_VER_VUELCO`).
    vuelco_al_arrancar: bool,
    /// La exageración elegida con el deslizador (`None`: automática).
    exageracion: Option<f64>,
    /// Escuela y profesor del último rótulo (preferencias).
    recordado: Recordado,
    mostrar_rendimiento: bool,
    rendimiento: Rendimiento,
    /// Solo para desarrollo: ver `captura.rs`.
    captura: Option<Captura>,
    asistente_taller: Option<AsistenteTaller>,
    /// Saludo, perfil de taller y tour del primer uso, o el tour solo (Ayuda).
    bienvenida: Option<Bienvenida>,
    /// Dónde quedó cada parte de la interfaz en el último cuadro, para el tour.
    zonas: Zonas,
    /// Si el perfil de taller ya se guardó o se mostró el asistente alguna vez: si no, al
    /// salir no se guarda nada y el asistente vuelve a aparecer la próxima vez.
    taller_visto: bool,
    /// Los perfiles de atajos (preferencia de la app).
    atajos: Atajos,
    /// La línea de comandos estilo AutoCAD (si el perfil la muestra).
    linea: LineaComandos,
    editor_atajos: Option<EditorAtajos>,
    dialogo_datos: Option<DialogoDatos>,
    dialogo_versiones: Option<DialogoVersiones>,
    ventana_referencias: Option<VentanaReferencias>,
    mostrar_preferencias: bool,
    ventana_habitacion: Option<VentanaHabitacion>,
    ventana_plantilla: Option<VentanaPlantilla>,
}

/// Diálogo "Pieza con medidas…".
#[derive(Clone)]
struct DialogoPieza {
    largo: f64,
    ancho: f64,
    espesor: f64,
    material: IdMaterial,
}

/// Mide el tiempo entre cuadros para el panel de rendimiento (F12).
#[derive(Default)]
struct Rendimiento {
    ultimo_cuadro: Option<Instant>,
    /// Promedio móvil del tiempo entre cuadros, en milisegundos.
    ms_cuadro: f32,
}

impl Rendimiento {
    fn registrar_cuadro(&mut self) {
        let ahora = Instant::now();
        if let Some(antes) = self.ultimo_cuadro {
            let ms = (ahora - antes).as_secs_f32() * 1000.0;
            self.ms_cuadro = if self.ms_cuadro == 0.0 {
                ms
            } else {
                self.ms_cuadro * 0.9 + ms * 0.1
            };
        }
        self.ultimo_cuadro = Some(ahora);
    }

    fn fps(&self) -> f32 {
        if self.ms_cuadro > 0.0 {
            1000.0 / self.ms_cuadro
        } else {
            0.0
        }
    }
}

impl AppGarlopa {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // `GARLOPA_TEMA` (oscuro / claro_sketchup) fuerza un tema sin tocar la preferencia
        // guardada; sirve para probar y capturar los dos temas.
        let tema = std::env::var("GARLOPA_TEMA")
            .ok()
            .or_else(|| cc.storage.and_then(|s| s.get_string(CLAVE_TEMA)))
            .and_then(|clave| Tema::desde_clave(&clave))
            .unwrap_or_default();
        let paleta = tema.paleta();
        tema::aplicar(&cc.egui_ctx, &paleta);

        let (catalogo, error_catalogo) = match Catalogo::incluido() {
            Ok(c) => (c, None),
            Err(e) => (
                Catalogo::default(),
                Some(format!("{} {e}", t::ERROR_CATALOGO)),
            ),
        };
        let mut doc = Documento::new(catalogo);
        if let Some(error) = error_catalogo {
            doc.avisar_error(error);
        }
        match DatosHerrajes::incluidos() {
            Ok(d) => doc.herrajes = d,
            Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_DATOS_HERRAJES)),
        }
        match nucleo::insumos::Insumos::incluidos() {
            Ok(i) => doc.insumos = i,
            Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_DATOS_INSUMOS)),
        }
        match nucleo::datos_simulacion::DatosSimulacion::incluidos() {
            Ok(d) => doc.datos_simulacion = d,
            Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_DATOS_SIMULACION)),
        }
        let taller_guardado = cc.storage.and_then(|s| s.get_string(CLAVE_TALLER));
        let taller_visto = taller_guardado.is_some();
        let leer = |clave: &str| {
            cc.storage
                .and_then(|s| s.get_string(clave))
                .unwrap_or_default()
        };
        let recordado = Recordado {
            escuela: leer(CLAVE_ESCUELA),
            profesor: leer(CLAVE_PROFESOR),
            autor: leer(CLAVE_AUTOR),
        };
        let mut atajos = match cc.storage.and_then(|s| s.get_string(CLAVE_ATAJOS)) {
            Some(json) => Atajos::leer(&json).unwrap_or_else(|e| {
                log::warn!("atajos guardados ilegibles: {e}");
                doc.avisar_error(t::ATAJOS_ERROR_PREFERENCIA.to_owned());
                Atajos::default()
            }),
            None => Atajos::default(),
        };
        // `GARLOPA_ATAJOS=clasico` arranca con el perfil Clásico (para probar y capturar).
        match std::env::var("GARLOPA_ATAJOS").as_deref() {
            Ok("clasico") => atajos.elegir_base(Base::Clasico),
            Ok("moderno") => atajos.elegir_base(Base::Moderno),
            _ => {}
        }
        if let Some(json) = taller_guardado {
            match serde_json::from_str(&json) {
                Ok(taller) => doc.taller = taller,
                Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_PERFIL_TALLER)),
            }
        }
        let de_prueba = std::env::var_os("GARLOPA_DEMO").is_some()
            || std::env::var_os("GARLOPA_CAPTURA").is_some();
        if std::env::var_os("GARLOPA_DEMO").is_some() {
            cargar_demo(&mut doc);
        }
        // Solo para desarrollo: `GARLOPA_ANOTACIONES` suma cotas del ancho y el alto y una
        // guía a 340 mm del piso (para ver cómo se dibujan).
        if std::env::var_os("GARLOPA_ANOTACIONES").is_some()
            && let Some((min, max)) = doc.proyecto.caja_envolvente()
        {
            let base = DVec3::new(min.x, min.y, min.z);
            doc.crear_cota(
                Ancla::Libre(base),
                Ancla::Libre(DVec3::new(max.x, min.y, min.z)),
                DVec3::new(0.0, -80.0, 0.0),
            );
            doc.crear_cota(
                Ancla::Libre(base),
                Ancla::Libre(DVec3::new(min.x, min.y, max.z)),
                DVec3::new(-80.0, 0.0, 0.0),
            );
            doc.crear_guia(base + DVec3::Z * 340.0, DVec3::X);
            doc.elegir_anotacion(None);
        }
        // Primer uso: el asistente del perfil de taller (no en las corridas de prueba).
        // `GARLOPA_BIENVENIDA` la abre siempre y `GARLOPA_TOUR=n` abre el tour en el paso n
        // (para probarlos y capturarlos).
        let bienvenida = match std::env::var("GARLOPA_TOUR").ok().map(|n| n.parse()) {
            Some(Ok(paso)) => Some(Bienvenida::tour_desde(paso)),
            _ => ((!taller_visto && !de_prueba)
                || std::env::var_os("GARLOPA_BIENVENIDA").is_some())
            .then(Bienvenida::primer_uso),
        };

        let mut app = Self {
            tema,
            visor: Visor::new(&paleta),
            paleta,
            dock: disposicion_inicial(cc.storage, de_prueba),
            mostrar_acerca_de: false,
            actualizacion: None,
            render_blender: None,
            render_elegido: render_blender::Elegido::default(),
            buscar_actualizaciones: true,
            version_salteada: None,
            doc,
            herramienta: Herramienta::default(),
            paneles: EstadoPaneles::default(),
            // Un archivo pasado al abrir la app (doble clic en el explorador de archivos).
            archivo: Archivo::new(std::env::args_os().nth(1).map(PathBuf::from)),
            caja: CajaMedidas::default(),
            dialogo_pieza: None,
            dialogo_planos: None,
            exportaciones: Exportaciones::default(),
            simulador: Simulador::default(),
            // `GARLOPA_SIMULACION` arranca con «Ver simulación» prendido (útil para capturas).
            ver_simulacion: std::env::var_os("GARLOPA_SIMULACION").is_some(),
            vuelco_al_arrancar: false,
            exageracion: None,
            recordado,
            // `GARLOPA_RENDIMIENTO` abre el panel de F12 desde el arranque (útil para capturas).
            mostrar_rendimiento: std::env::var_os("GARLOPA_RENDIMIENTO").is_some(),
            rendimiento: Rendimiento::default(),
            captura: Captura::desde_entorno(),
            taller_visto: taller_visto || bienvenida.is_some(),
            asistente_taller: None,
            bienvenida,
            zonas: Zonas::default(),
            atajos,
            linea: LineaComandos::default(),
            editor_atajos: None,
            dialogo_datos: None,
            dialogo_versiones: None,
            ventana_referencias: None,
            mostrar_preferencias: false,
            ventana_habitacion: None,
            ventana_plantilla: None,
            seccion: PlanoSeccion::default(),
        };
        // Archivos recientes y guardado automático de la última vez (en las corridas de
        // prueba no se leen, para no mezclar).
        if !de_prueba {
            let recientes: Vec<PathBuf> = leer_pref(cc, CLAVE_RECIENTES)
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();
            app.archivo.poner_recientes(recientes);
        }
        // Buscar una versión nueva (en un hilo: no demora el arranque). No en las corridas de
        // prueba (salvo con `GARLOPA_ACTUALIZACION`, un JSON local para ver el cartel), ni con
        // `GARLOPA_SIN_ACTUALIZAR`.
        app.buscar_actualizaciones =
            leer_pref(cc, CLAVE_BUSCAR_ACTUALIZACIONES).as_deref() != Some("0");
        app.version_salteada = leer_pref(cc, CLAVE_VERSION_SALTEADA).filter(|v| !v.is_empty());
        if app.buscar_actualizaciones
            && (!de_prueba || std::env::var_os("GARLOPA_ACTUALIZACION").is_some())
            && std::env::var_os("GARLOPA_SIN_ACTUALIZAR").is_none()
        {
            app.actualizacion = Some(VentanaActualizacion::buscar(
                false,
                app.version_salteada.clone(),
                &cc.egui_ctx,
            ));
        }
        if std::env::var_os("GARLOPA_AUTOGUARDADO").is_none()
            && let Some(min) = leer_pref(cc, CLAVE_AUTOGUARDADO).and_then(|m| m.parse::<u32>().ok())
        {
            let min = min.clamp(preferencias::MINUTOS_MIN, preferencias::MINUTOS_MAX);
            app.archivo
                .poner_intervalo_autoguardado(Duration::from_secs(u64::from(min) * 60));
        }
        if std::env::var_os("GARLOPA_RAYOS_X").is_some() {
            app.visor.alternar_rayos_x();
        }
        // El modo del visor: el de la última vez, o el que pidan `GARLOPA_REALISTA=1` y
        // `GARLOPA_CALIDAD=baja|media|alta` (para probar y medir).
        let pref = |clave: &str| cc.storage.and_then(|s| s.get_string(clave));
        let realista = std::env::var("GARLOPA_REALISTA")
            .ok()
            .or_else(|| pref(CLAVE_REALISTA))
            .is_some_and(|v| v == "1");
        let calidad = std::env::var("GARLOPA_CALIDAD")
            .ok()
            .or_else(|| pref(CLAVE_CALIDAD))
            .and_then(|c| calidad_desde_clave(&c))
            .unwrap_or_default();
        app.visor.poner_modo(render::ModoVisor {
            realista,
            calidad,
            solo_aristas: false,
        });
        // Solo para desarrollo: `GARLOPA_RENDER_BLENDER` abre la ventana del render al arrancar.
        if std::env::var_os("GARLOPA_RENDER_BLENDER").is_some() {
            app.render_blender = Some(VentanaRender::new(app.render_elegido));
        }
        // Solo para desarrollo: `GARLOPA_PLANOS` abre el diálogo de planos al arrancar
        // (`GARLOPA_PLANOS=pieza`, con las láminas de pieza).
        if let Some(v) = std::env::var_os("GARLOPA_PLANOS") {
            app.abrir_dialogo_planos();
            if v == "pieza"
                && let Some(d) = &mut app.dialogo_planos
            {
                d.con_laminas_de_pieza();
            }
        }
        // Solo para desarrollo: arrancar en otra vista (`GARLOPA_VISTA=Fr`, con el nombre
        // corto del botón).
        if let Ok(nombre) = std::env::var("GARLOPA_VISTA")
            && let Some(vista) = Vista::TODAS
                .into_iter()
                .find(|v| nombre_corto_vista(*v) == nombre)
        {
            app.visor.aplicar(AccionCamara::Vista(vista), &app.doc);
        }
        // Solo para desarrollo: `GARLOPA_CARGAS=kg` pone esos kg (20 si no es un número)
        // sobre el estante del módulo de demostración y trae el panel Simulación al frente.
        if let Ok(valor) = std::env::var("GARLOPA_CARGAS") {
            let kg = valor.parse::<f64>().unwrap_or(20.0);
            let estante = app
                .doc
                .proyecto
                .piezas
                .values()
                .find(|p| p.nombre == "Estante")
                .map(|p| p.id);
            if let Some(pieza) = estante {
                let carga = nucleo::Carga {
                    id: app.doc.proyecto.reservar_id_carga(),
                    pieza,
                    tipo: nucleo::TipoCarga::Distribuida { kg },
                    sostenida: true,
                    nombre: String::new(),
                };
                app.doc
                    .ejecutar(Comando::CrearCargas(vec![carga]), t::ACCION_CARGAR);
            }
            disposicion::mostrar(&mut app.dock, Pestana::Simulacion);
        }
        // Solo para desarrollo: `GARLOPA_ETIQUETAS` pone la etiqueta «Frentes» a puertas y
        // frentes, pinta y elige el estante, y trae el panel Etiquetas al frente
        // (`GARLOPA_ETIQUETAS=apagada`, con «Frentes» apagada).
        if let Ok(valor) = std::env::var("GARLOPA_ETIQUETAS")
            && let Some(frentes) = app.doc.crear_etiqueta()
        {
            app.doc.renombrar_etiqueta(frentes, "Frentes");
            let ids: Vec<IdPieza> = app
                .doc
                .proyecto
                .piezas
                .values()
                .filter(|p| p.nombre.starts_with("Puerta") || p.nombre.starts_with("Frente"))
                .map(|p| p.id)
                .collect();
            app.doc.poner_etiqueta(&ids, Some(frentes));
            app.doc.crear_etiqueta();
            let estante: Vec<IdPieza> = app
                .doc
                .proyecto
                .piezas
                .values()
                .filter(|p| p.nombre == "Estante")
                .map(|p| p.id)
                .collect();
            app.doc
                .poner_color(&estante, Some(tema::COLORES_IDENTIFICACION[5]));
            if valor == "apagada" {
                app.doc.poner_etiqueta_visible(frentes, false);
            }
            app.doc.seleccionar(estante, false);
            disposicion::mostrar(&mut app.dock, Pestana::Etiquetas);
        }
        // Solo para desarrollo: `GARLOPA_HABITACION` pone la habitación de ejemplo
        // alrededor del mueble (`GARLOPA_HABITACION=ventana` abre también su ventana).
        if let Ok(valor) = std::env::var("GARLOPA_HABITACION") {
            let h = nucleo::Habitacion::alrededor(app.doc.proyecto.caja_envolvente());
            app.doc.ejecutar(
                Comando::CambiarHabitacion(Some(Box::new(h))),
                t::ACCION_HABITACION_CREAR,
            );
            if valor == "ventana" {
                app.ventana_habitacion = Some(VentanaHabitacion::default());
            }
        }
        // Solo para desarrollo: `GARLOPA_PLANTILLA=nuevo|insertar` abre el asistente de
        // plantillas; `crear` arma la primera con sus valores por defecto y `todas` arma
        // todas una al lado de la otra.
        if std::env::var("GARLOPA_PLANTILLA").is_ok_and(|v| v == "todas") {
            cargar_todas_las_plantillas(&mut app.doc);
        } else if std::env::var("GARLOPA_PLANTILLA").is_ok_and(|v| v == "crear") {
            if let Some(p) = nucleo::plantillas::incluidas()
                .ok()
                .and_then(|v| v.into_iter().next())
            {
                let material = IdMaterial::from("melamina");
                if let Err(e) = app
                    .doc
                    .insertar_plantilla(&p, &p.valores_por_defecto(), &material)
                {
                    app.doc
                        .avisar_error(ventana_plantilla::mensaje_error(&p, &e));
                }
            }
        } else if let Ok(valor) = std::env::var("GARLOPA_PLANTILLA") {
            let destino = if valor == "insertar" {
                Destino::Insertar
            } else {
                Destino::Nuevo
            };
            app.ventana_plantilla = Some(VentanaPlantilla::nueva(destino, &app.doc));
        }
        // Solo para desarrollo: `GARLOPA_SECCION=x|y|z` prende el plano de sección en ese
        // eje, en el medio del mueble.
        if let Ok(valor) = std::env::var("GARLOPA_SECCION") {
            app.seccion.eje = match valor.as_str() {
                "x" => 0,
                "z" => 2,
                _ => 1,
            };
            app.seccion.alternar(app.doc.proyecto.caja_envolvente());
        }
        // Solo para desarrollo: `GARLOPA_VUELCO` trae el panel Simulación al frente y marca
        // escenarios de vuelco por letra: `a` abiertos, `c` carga en el cajón, `f` fuerza
        // arriba, `u` cargas de uso (por ejemplo, `GARLOPA_VUELCO=ac`).
        if let Ok(valor) = std::env::var("GARLOPA_VUELCO") {
            let e = &mut app.doc.escenarios_vuelco;
            e.abiertos = valor.contains('a');
            e.carga_cajon = valor.contains('c');
            e.fuerza_arriba = valor.contains('f');
            e.cargas_uso = valor.contains('u');
            disposicion::mostrar(&mut app.dock, Pestana::Simulacion);
        }
        // Solo para desarrollo: `GARLOPA_VER_VUELCO=1` arranca la animación del vuelco en
        // cuanto está calculada (con `GARLOPA_DEMO=comoda` y `GARLOPA_VUELCO`).
        app.vuelco_al_arrancar = std::env::var_os("GARLOPA_VER_VUELCO").is_some();
        // Solo para desarrollo: `GARLOPA_PROBAR=1` arranca con Probar y todo abierto
        // (`GARLOPA_PROBAR=0.5`, todo abierto a la mitad).
        if let Ok(valor) = std::env::var("GARLOPA_PROBAR") {
            app.herramienta = Herramienta::probar();
            app.doc.actualizar_moviles();
            let f: f64 = valor.replace(',', ".").parse().unwrap_or(1.0);
            let uniones: Vec<_> = app.doc.moviles().moviles.iter().map(|m| m.union).collect();
            for u in uniones {
                app.doc.abrir(u, f);
            }
        }
        // Solo para desarrollo: arrancar con la pestaña Despiece al frente
        // (`GARLOPA_DESPIECE=1`, o `compras` para la lista de compras).
        if let Ok(valor) = std::env::var("GARLOPA_DESPIECE") {
            disposicion::mostrar(&mut app.dock, Pestana::Despiece);
            app.paneles.despiece.ver_compras(valor == "compras");
        }
        if !app.doc.proyecto.piezas.is_empty() {
            app.visor.aplicar(AccionCamara::ZoomATodo, &app.doc);
        }
        if app.captura.is_some() {
            app.archivo.salir_sin_preguntar();
        }
        app
    }

    fn cambiar_tema(&mut self, ctx: &egui::Context, tema: Tema) {
        self.tema = tema;
        self.paleta = tema.paleta();
        tema::aplicar(ctx, &self.paleta);
        self.visor.poner_paleta(&self.paleta);
    }

    /// El modelo cambió entero (proyecto nuevo, abierto, recuperado o una versión
    /// restaurada): lo que se estaba haciendo ya no vale.
    fn al_cambiar_proyecto(&mut self) {
        self.herramienta.cancelar();
        self.dialogo_planos = None;
        self.caja.limpiar();
        self.paneles = EstadoPaneles::default();
        self.camara(AccionCamara::ZoomATodo);
    }

    fn camara(&mut self, accion: AccionCamara) {
        self.visor.aplicar(accion, &self.doc);
    }

    fn elegir_herramienta(&mut self, h: Herramienta) {
        self.caja.limpiar();
        self.herramienta = h;
    }

    fn deshacer(&mut self) {
        self.herramienta.cancelar();
        self.doc.deshacer();
    }

    fn rehacer(&mut self) {
        self.herramienta.cancelar();
        self.doc.rehacer();
    }

    fn atajos(&mut self, ctx: &egui::Context) {
        // Solo un campo de texto con foco se queda con el teclado. (`egui_wants_keyboard_input`
        // también da verdadero con un botón o el visor enfocados después de un clic, y los
        // atajos dejarían de andar.)
        if ctx.text_edit_focused() || self.archivo.ocupado() {
            return;
        }
        if self.atajos.activo().linea_comandos {
            // Con la línea de comandos, todo lo que se escribe va a ella (también los
            // números: hace de caja de medidas).
            match self.linea.leer_teclado(ctx) {
                EventoLinea::Enter(texto) => self.ejecutar_linea(&texto),
                EventoLinea::Cancelar => self.cancelar_linea(),
                EventoLinea::Nada => {}
            }
        } else {
            // Primero la caja de medidas: si se está escribiendo un número, se lleva las teclas.
            match self.caja.leer_teclado(ctx) {
                EventoCaja::Aplicar(texto) => self.aplicar_texto(&texto),
                EventoCaja::Cancelar => self.escape(),
                EventoCaja::Nada => {}
            }
            if self.caja.escribiendo() {
                return;
            }
        }
        let disparadas = ctx.input_mut(|i| self.atajos.activo().disparadas(i));
        for accion in disparadas {
            self.hacer(accion);
        }
    }

    /// Lo escrito en la caja de medidas (o un número en la línea de comandos).
    fn aplicar_texto(&mut self, texto: &str) {
        if self.visor.editor_ref().elegido().is_some() {
            // Con un elemento de una unión elegido, el número es su distancia.
            match nucleo::medida::leer(texto) {
                Ok(nucleo::medida::Entrada::Valores(v)) if v.len() == 1 => {
                    self.visor.editor().poner_distancia(&mut self.doc, v[0]);
                }
                _ => self.doc.avisar_error(t::ERROR_MEDIDA_DISTANCIA.to_owned()),
            }
        } else {
            self.herramienta.aplicar_medida(texto, &mut self.doc);
        }
    }

    /// Esc: primero suelta el elemento de unión elegido, después cancela lo que está a medio
    /// hacer, después sale del grupo abierto, después vuelve a Seleccionar y por último
    /// deselecciona.
    fn escape(&mut self) {
        if !self.visor.editor().soltar() && !self.herramienta.cancelar() && !self.doc.cerrar_grupo()
        {
            if self.herramienta.es_seleccionar() {
                self.doc.deseleccionar_todo();
            } else {
                self.elegir_herramienta(Herramienta::seleccionar());
            }
        }
    }

    /// Supr: con un elemento de unión elegido saca ese elemento, no las piezas; con una cota
    /// o guía elegida, la borra.
    fn borrar(&mut self) {
        if !self.visor.editor().sacar_elegido(&mut self.doc) && !self.doc.borrar_anotacion() {
            self.herramienta.cancelar();
            self.doc.borrar_seleccion();
        }
    }

    /// Lo que hace cada atajo.
    fn hacer(&mut self, accion: Accion) {
        match accion {
            Accion::Nuevo => self.archivo.pedir(Pedido::Nuevo),
            Accion::Abrir => self.archivo.pedir(Pedido::Abrir),
            Accion::Guardar => self.archivo.pedir(Pedido::Guardar),
            Accion::GuardarComo => self.archivo.pedir(Pedido::GuardarComo),
            Accion::Deshacer => self.deshacer(),
            Accion::Rehacer => self.rehacer(),
            Accion::SeleccionarTodo => self.doc.seleccionar_todo(),
            Accion::Borrar => self.borrar(),
            Accion::Ocultar => self.doc.ocultar_seleccion(),
            Accion::Aislar => self.doc.aislar_seleccion(),
            Accion::MostrarTodo => self.doc.mostrar_todo(),
            Accion::CrearGrupo => self.doc.agrupar(false),
            Accion::CrearComponente => self.doc.agrupar(true),
            Accion::Desagrupar => self.doc.desagrupar(),
            Accion::Seleccionar => self.elegir_herramienta(Herramienta::seleccionar()),
            Accion::PiezaNueva => self.elegir_herramienta(Herramienta::pieza_nueva()),
            Accion::Mover => self.elegir_herramienta(Herramienta::mover()),
            Accion::Rotar => self.elegir_herramienta(Herramienta::rotar()),
            // Las piezas de madera no se estiran (ESPECIFICACION 3.3).
            Accion::Escalar => self.doc.avisar(t::MENSAJE_ESCALAR.to_owned()),
            Accion::Cinta => self.elegir_herramienta(Herramienta::cinta()),
            Accion::Acotar => self.elegir_herramienta(Herramienta::acotar()),
            Accion::Cargas => self.elegir_herramienta(Herramienta::cargas()),
            Accion::Probar => self.elegir_herramienta(Herramienta::probar()),
            Accion::ZoomATodo => self.camara(AccionCamara::ZoomATodo),
            Accion::ZoomASeleccion => self.camara(AccionCamara::ZoomASeleccion),
            Accion::Realista => self.alternar_realista(),
            Accion::Rendimiento => self.mostrar_rendimiento = !self.mostrar_rendimiento,
        }
    }

    fn alternar_realista(&mut self) {
        let mut modo = self.visor.modo();
        modo.realista = !modo.realista;
        self.visor.poner_modo(modo);
    }

    /// La tecla de una acción en el perfil activo, para los menús.
    fn tecla(&self, accion: Accion) -> String {
        self.atajos.activo().texto(accion)
    }

    /// «Mover (M)», o «Mover» si no tiene tecla.
    fn con_tecla(&self, nombre: &str, accion: Accion) -> String {
        match self.tecla(accion) {
            tecla if tecla.is_empty() => nombre.to_owned(),
            tecla => format!("{nombre} ({tecla})"),
        }
    }

    // --- Línea de comandos ---

    fn pregunta_linea(&self) -> String {
        linea::pregunta(
            self.linea.activa(),
            self.linea.eje_espejo(),
            self.herramienta.instruccion(),
        )
    }

    fn ejecutar_linea(&mut self, texto: &str) {
        let pregunta = self.pregunta_linea();
        let texto = texto.trim();
        self.linea.anotar(if texto.is_empty() {
            pregunta
        } else {
            format!("{pregunta} {texto}")
        });
        match self.linea.interpretar(texto) {
            Interpretacion::Vacio => self.enter_vacio(),
            Interpretacion::Orden(orden, opcion) => self.ejecutar_orden(orden, opcion.as_deref()),
            Interpretacion::OpcionZoom(opcion) => {
                self.zoom(opcion);
                self.linea.terminar();
            }
            Interpretacion::EjeEspejo(eje) => self.linea.elegir_eje_espejo(eje),
            Interpretacion::DejarOriginal(copiar) => {
                if let Some(eje) = self.linea.eje_espejo() {
                    self.doc.espejar_seleccion(eje, copiar);
                }
                self.linea.terminar();
            }
            Interpretacion::Relativa(r) => self.herramienta.desplazar(&r, &mut self.doc),
            Interpretacion::Medida(m) => self.aplicar_texto(&m),
            Interpretacion::Desconocida(d) => {
                self.doc
                    .avisar_error(format!("{} {}", t::LINEA_DESCONOCIDO, d.to_uppercase()))
            }
        }
    }

    /// Enter vacío: termina el comando que anda o, si no hay ninguno, repite el último.
    fn enter_vacio(&mut self) {
        match self.linea.activa() {
            Some(Orden::Borrar) => {
                self.borrar();
                self.linea.terminar();
            }
            Some(Orden::Zoom) => {
                self.zoom(OpcionZoom::Todo);
                self.linea.terminar();
            }
            // MIRROR: Enter elige lo que va entre <>: eje X, y después dejar el original.
            Some(Orden::Espejo) => match self.linea.eje_espejo() {
                None => self.linea.elegir_eje_espejo(0),
                Some(eje) => {
                    self.doc.espejar_seleccion(eje, true);
                    self.linea.terminar();
                }
            },
            Some(_) => {
                self.herramienta.cancelar();
                self.elegir_herramienta(Herramienta::seleccionar());
                self.linea.terminar();
            }
            None => {
                if let Some(orden) = self.linea.ultima() {
                    self.linea.anotar(orden.nombre().to_owned());
                    self.ejecutar_orden(orden, None);
                }
            }
        }
    }

    fn ejecutar_orden(&mut self, orden: Orden, opcion: Option<&str>) {
        // Un comando nuevo corta el que estaba andando.
        if self.linea.activa().is_some() {
            self.herramienta.cancelar();
            self.linea.terminar();
        }
        match orden {
            Orden::Mover => self.elegir_herramienta(Herramienta::mover()),
            Orden::Copiar => self.elegir_herramienta(Herramienta::copiar()),
            Orden::Matriz => {
                self.elegir_herramienta(Herramienta::copiar());
                self.doc.avisar(t::LINEA_MATRIZ.to_owned());
            }
            Orden::Rotar => self.elegir_herramienta(Herramienta::rotar()),
            Orden::Distancia => self.elegir_herramienta(Herramienta::cinta()),
            Orden::Acotar => self.elegir_herramienta(Herramienta::acotar()),
            Orden::Caja => self.elegir_herramienta(Herramienta::pieza_nueva()),
            Orden::Capas => {
                disposicion::mostrar(&mut self.dock, Pestana::Etiquetas);
                self.doc.avisar(t::LINEA_CAPAS.to_owned());
            }
            Orden::Espejo => {}
            Orden::Deshacer => self.deshacer(),
            Orden::Rehacer => self.rehacer(),
            Orden::Realista => self.alternar_realista(),
            Orden::Zoom | Orden::Borrar => {}
        }
        self.linea.empezar(orden, self.herramienta.hechas());
        match orden {
            Orden::Zoom => {
                if let Some(o) = opcion.and_then(OpcionZoom::desde_texto) {
                    self.zoom(o);
                    self.linea.terminar();
                }
            }
            Orden::Espejo if self.doc.seleccion().is_empty() => {
                self.doc.avisar_error(t::LINEA_ESPEJO_ELEGI.to_owned());
                self.linea.terminar();
            }
            // Con algo elegido, ERASE borra enseguida (como en AutoCAD).
            Orden::Borrar if !self.doc.seleccion().is_empty() || self.doc.anotacion().is_some() => {
                self.borrar();
                self.linea.terminar();
            }
            _ => {}
        }
    }

    /// Esc con la línea vacía: cancela el comando entero (como en AutoCAD) o, sin comando,
    /// hace lo de siempre.
    fn cancelar_linea(&mut self) {
        if self.linea.activa().is_some() {
            self.herramienta.cancelar();
            if !self.herramienta.es_seleccionar() {
                self.elegir_herramienta(Herramienta::seleccionar());
            }
            self.linea.terminar();
            self.linea.anotar(t::LINEA_CANCELADO.to_owned());
        } else {
            self.escape();
        }
    }

    fn zoom(&mut self, opcion: OpcionZoom) {
        match opcion {
            OpcionZoom::Todo => self.camara(AccionCamara::ZoomATodo),
            OpcionZoom::Seleccion => self.camara(AccionCamara::ZoomASeleccion),
        }
    }

    /// Una vez por cuadro: la línea sigue a la herramienta. Si se eligió otra herramienta
    /// (con la barra o con Esc), el comando terminó; MOVE termina después de un movimiento.
    fn actualizar_linea(&mut self) {
        if !self.atajos.activo().linea_comandos {
            self.linea.limpiar();
            return;
        }
        self.caja.limpiar();
        let Some(orden) = self.linea.activa() else {
            return;
        };
        let h = &self.herramienta;
        let sigue = match orden {
            Orden::Mover | Orden::Copiar | Orden::Matriz => h.es_mover(),
            Orden::Rotar => h.es_rotar(),
            Orden::Distancia => h.es_cinta(),
            Orden::Acotar => h.es_acotar(),
            Orden::Caja => h.es_pieza_nueva(),
            _ => true,
        };
        if !sigue {
            self.linea.terminar();
        } else if orden == Orden::Mover && h.hechas() > self.linea.hechas_al_empezar() {
            self.elegir_herramienta(Herramienta::seleccionar());
            self.linea.terminar();
        }
    }

    /// La línea de comandos, arriba de la barra de estado.
    fn panel_linea(&mut self, ui: &mut egui::Ui) {
        let pregunta = self.pregunta_linea();
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for l in self.linea.historial() {
                ui.label(RichText::new(l).monospace().color(self.paleta.texto_tenue));
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(pregunta).monospace().color(self.paleta.texto));
                ui.label(
                    RichText::new(format!("{}_", self.linea.texto()))
                        .monospace()
                        .color(self.paleta.acento),
                );
            });
        })
        .response
        .on_hover_text(t::LINEA_AYUDA);
    }

    fn menu(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t::MENU_ARCHIVO, |ui| {
                for (texto, atajo, pedido) in [
                    (t::ARCHIVO_NUEVO, Accion::Nuevo, Pedido::Nuevo),
                    (t::ARCHIVO_ABRIR, Accion::Abrir, Pedido::Abrir),
                    (t::ARCHIVO_GUARDAR, Accion::Guardar, Pedido::Guardar),
                    (
                        t::ARCHIVO_GUARDAR_COMO,
                        Accion::GuardarComo,
                        Pedido::GuardarComo,
                    ),
                ] {
                    if ui
                        .add(Button::new(texto).shortcut_text(self.tecla(atajo)))
                        .clicked()
                    {
                        self.archivo.pedir(pedido);
                    }
                }
                ui.separator();
                if ui.button(t::ARCHIVO_NUEVO_PLANTILLA).clicked() {
                    self.ventana_plantilla =
                        Some(VentanaPlantilla::nueva(Destino::Nuevo, &self.doc));
                }
                if ui.button(t::ARCHIVO_INSERTAR_PLANTILLA).clicked() {
                    self.ventana_plantilla =
                        Some(VentanaPlantilla::nueva(Destino::Insertar, &self.doc));
                }
                ui.separator();
                if ui
                    .add_enabled(
                        !self.doc.seleccion().is_empty(),
                        Button::new(t::ARCHIVO_GUARDAR_BIBLIOTECA),
                    )
                    .on_hover_text(t::BIBLIOTECA_AYUDA)
                    .on_disabled_hover_text(t::ERROR_BIBLIOTECA_SIN_SELECCION)
                    .clicked()
                {
                    biblioteca::guardar_seleccion(&mut self.doc);
                }
                ui.menu_button(t::ARCHIVO_INSERTAR_BIBLIOTECA, |ui| {
                    let elementos = biblioteca::elementos();
                    if elementos.is_empty() {
                        ui.label(t::BIBLIOTECA_VACIA);
                    }
                    for ruta in &elementos {
                        if ui
                            .button(biblioteca::nombre(ruta))
                            .on_hover_text(ruta.display().to_string())
                            .clicked()
                        {
                            biblioteca::insertar(ruta, &mut self.doc);
                        }
                    }
                    ui.separator();
                    if ui.button(t::BIBLIOTECA_OTRO).clicked() {
                        biblioteca::insertar_otro(frame, &mut self.doc);
                    }
                });
                ui.separator();
                ui.menu_button(t::ARCHIVO_RECIENTES, |ui| {
                    if self.archivo.recientes().is_empty() {
                        ui.label(t::ARCHIVO_SIN_RECIENTES);
                    }
                    let mut abrir = None;
                    for (i, ruta) in self.archivo.recientes().iter().enumerate() {
                        let nombre = ruta.file_stem().map_or_else(
                            || ruta.display().to_string(),
                            |n| n.to_string_lossy().into_owned(),
                        );
                        if ui
                            .button(format!("{}  {nombre}", i + 1))
                            .on_hover_text(ruta.display().to_string())
                            .clicked()
                        {
                            abrir = Some(ruta.clone());
                        }
                    }
                    if !self.archivo.recientes().is_empty() {
                        ui.separator();
                        if ui.button(t::PREF_LIMPIAR_RECIENTES).clicked() {
                            self.archivo.limpiar_recientes();
                        }
                    }
                    if let Some(ruta) = abrir {
                        self.archivo.pedir(Pedido::AbrirRuta(ruta));
                    }
                });
                ui.separator();
                if ui.button(t::ARCHIVO_DATOS).clicked() {
                    self.dialogo_datos = Some(DialogoDatos::nuevo(&self.doc, &self.recordado));
                }
                if ui.button(t::ARCHIVO_VERSIONES).clicked() {
                    self.dialogo_versiones = Some(DialogoVersiones::default());
                }
                if ui
                    .button(t::ARCHIVO_REFERENCIAS)
                    .on_hover_text(t::REFERENCIAS_AYUDA)
                    .clicked()
                {
                    let mut v = VentanaReferencias::default();
                    // Sin referencias, lo primero es elegir el archivo.
                    if self.doc.proyecto.referencias.is_empty() {
                        v.elegir_archivo(frame, &mut self.doc);
                    }
                    self.ventana_referencias = Some(v);
                }
                ui.separator();
                ui.menu_button(t::MENU_EXPORTAR, |ui| {
                    if ui.button(t::ARCHIVO_EXPORTAR_PLANOS).clicked() {
                        self.abrir_dialogo_planos();
                    }
                    let libre = !self.exportaciones.ocupado();
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_PIEZAS_DXF))
                        .clicked()
                    {
                        self.exportaciones.piezas_dxf(&mut self.doc, frame);
                    }
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_STL))
                        .clicked()
                    {
                        self.exportaciones.modelo(&mut self.doc, frame, Modelo::Stl);
                    }
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_OBJ))
                        .clicked()
                    {
                        self.exportaciones.modelo(&mut self.doc, frame, Modelo::Obj);
                    }
                    ui.separator();
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_CORTES_PDF))
                        .on_hover_text(t::EXPORTAR_CORTES_AYUDA)
                        .clicked()
                    {
                        self.exportaciones.cortes_pdf(&mut self.doc, frame);
                    }
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_ARMADO_PDF))
                        .clicked()
                    {
                        self.exportaciones.instrucciones_pdf(&mut self.doc, frame);
                    }
                    ui.separator();
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_PAQUETE))
                        .on_hover_text(t::EXPORTAR_PAQUETE_AYUDA)
                        .clicked()
                    {
                        self.exportaciones
                            .paquete(&mut self.doc, frame, &self.simulador);
                    }
                    if ui
                        .add_enabled(libre, Button::new(t::EXPORTAR_BLENDER))
                        .on_hover_text(t::EXPORTAR_BLENDER_AYUDA)
                        .clicked()
                    {
                        let opciones = self.render_elegido.opciones();
                        self.exportaciones.blender(
                            &mut self.doc,
                            frame,
                            self.visor.camara(),
                            opciones,
                        );
                    }
                });
                ui.separator();
                if ui.button(t::ARCHIVO_SALIR).clicked() {
                    // Pasa por la pregunta de cambios sin guardar (ver `archivo.rs`).
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(t::MENU_EDITAR, |ui| self.menu_editar(ui));
            ui.menu_button(t::MENU_HERRAMIENTAS, |ui| self.menu_herramientas(ui));
            ui.menu_button(t::MENU_VER, |ui| self.menu_ver(ui));
            ui.menu_button(t::MENU_AYUDA, |ui| {
                if ui.button(t::AYUDA_TOUR).clicked() {
                    self.bienvenida = Some(Bienvenida::tour());
                }
                if ui.button(t::AYUDA_BUSCAR_ACTUALIZACIONES).clicked() {
                    self.actualizacion = Some(VentanaActualizacion::buscar(true, None, ui.ctx()));
                }
                if ui.button(t::AYUDA_ACERCA_DE).clicked() {
                    self.mostrar_acerca_de = true;
                }
            });
        });
    }

    fn menu_editar(&mut self, ui: &mut egui::Ui) {
        let deshacer = self
            .doc
            .descripcion_deshacer()
            .map(|d| format!("{} «{d}»", t::EDITAR_DESHACER));
        let rehacer = self
            .doc
            .descripcion_rehacer()
            .map(|d| format!("{} «{d}»", t::EDITAR_REHACER));
        if ui
            .add_enabled(
                deshacer.is_some(),
                Button::new(deshacer.as_deref().unwrap_or(t::EDITAR_DESHACER))
                    .shortcut_text(self.tecla(Accion::Deshacer)),
            )
            .clicked()
        {
            self.deshacer();
        }
        if ui
            .add_enabled(
                rehacer.is_some(),
                Button::new(rehacer.as_deref().unwrap_or(t::EDITAR_REHACER))
                    .shortcut_text(self.tecla(Accion::Rehacer)),
            )
            .clicked()
        {
            self.rehacer();
        }
        ui.separator();
        let hay_seleccion = !self.doc.seleccion().is_empty() || self.doc.anotacion().is_some();
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_BORRAR).shortcut_text(self.tecla(Accion::Borrar)),
            )
            .clicked()
            && !self.doc.borrar_anotacion()
        {
            self.doc.borrar_seleccion();
        }
        if ui
            .add_enabled(
                !self.doc.proyecto.guias.is_empty(),
                Button::new(t::EDITAR_BORRAR_GUIAS),
            )
            .clicked()
        {
            self.doc.borrar_guias();
        }
        if ui
            .add(
                Button::new(t::EDITAR_SELECCIONAR_TODO)
                    .shortcut_text(self.tecla(Accion::SeleccionarTodo)),
            )
            .clicked()
        {
            self.doc.seleccionar_todo();
        }
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_DESELECCIONAR).shortcut_text(t::ATAJO_ESC),
            )
            .clicked()
        {
            self.doc.deseleccionar_todo();
        }
        ui.separator();
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_OCULTAR).shortcut_text(self.tecla(Accion::Ocultar)),
            )
            .clicked()
        {
            self.doc.ocultar_seleccion();
        }
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_AISLAR).shortcut_text(self.tecla(Accion::Aislar)),
            )
            .clicked()
        {
            self.doc.aislar_seleccion();
        }
        if ui
            .add(Button::new(t::EDITAR_MOSTRAR_TODO).shortcut_text(self.tecla(Accion::MostrarTodo)))
            .clicked()
        {
            self.doc.mostrar_todo();
        }
        let bloqueadas = self.doc.hay_bloqueadas_en_seleccion();
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(if bloqueadas {
                    t::EDITAR_DESBLOQUEAR
                } else {
                    t::EDITAR_BLOQUEAR
                }),
            )
            .on_hover_text(t::AYUDA_BLOQUEAR)
            .clicked()
        {
            self.doc.bloquear_seleccion(!bloqueadas);
        }
        ui.separator();
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_CREAR_GRUPO).shortcut_text(self.tecla(Accion::CrearGrupo)),
            )
            .clicked()
        {
            self.doc.agrupar(false);
        }
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_CREAR_COMPONENTE)
                    .shortcut_text(self.tecla(Accion::CrearComponente)),
            )
            .clicked()
        {
            self.doc.agrupar(true);
        }
        if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_DESAGRUPAR).shortcut_text(self.tecla(Accion::Desagrupar)),
            )
            .clicked()
        {
            self.doc.desagrupar();
        }
        if ui
            .add_enabled(
                self.doc.se_puede_hacer_unica(),
                Button::new(t::EDITAR_HACER_UNICA),
            )
            .on_disabled_hover_text(t::ERROR_HACER_UNICA)
            .on_hover_text(t::AYUDA_HACER_UNICA)
            .clicked()
        {
            self.doc.hacer_unica();
        }
        let en_grupo = self.doc.grupo_abierto().is_some();
        if en_grupo {
            if ui
                .add(Button::new(t::EDITAR_SALIR_GRUPO).shortcut_text(t::ATAJO_ESC))
                .clicked()
            {
                self.doc.cerrar_grupo();
            }
        } else if ui
            .add_enabled(
                hay_seleccion,
                Button::new(t::EDITAR_ENTRAR_GRUPO).shortcut_text(t::ATAJO_ENTRAR_GRUPO),
            )
            .clicked()
        {
            let primera = self.doc.seleccion().iter().next().copied();
            if !primera.is_some_and(|id| self.doc.abrir_grupo_de(id)) {
                self.doc.avisar(t::ERROR_ENTRAR_GRUPO.to_owned());
            }
        }
        ui.separator();
        ui.add_enabled_ui(hay_seleccion, |ui| self.menu_acomodar(ui));
        ui.separator();
        ui.menu_button(t::MENU_PERFIL_ATAJOS, |ui| {
            let mut elegido = None;
            for (i, p) in self.atajos.perfiles().iter().enumerate() {
                if ui
                    .radio(i == self.atajos.indice_activo(), &p.nombre)
                    .clicked()
                {
                    elegido = Some(i);
                }
            }
            if let Some(i) = elegido {
                self.atajos.elegir(i);
            }
        });
        if ui.button(t::EDITAR_ATAJOS).clicked() {
            self.editor_atajos = Some(EditorAtajos::default());
        }
        ui.separator();
        if ui.button(t::EDITAR_PREFERENCIAS).clicked() {
            self.mostrar_preferencias = true;
        }
    }

    /// Espejo, Alinear y Distribuir (en el menú Editar).
    fn menu_acomodar(&mut self, ui: &mut egui::Ui) {
        const EJES_ESPEJO: [(usize, &str); 3] =
            [(0, t::ESPEJO_X), (1, t::ESPEJO_Y), (2, t::ESPEJO_Z)];
        ui.menu_button(t::EDITAR_ESPEJO, |ui| {
            ui.label(RichText::new(t::ESPEJO_EN_EL_LUGAR).strong());
            for (eje, texto) in EJES_ESPEJO {
                if ui.button(texto).clicked() {
                    self.doc.espejar_seleccion(eje, false);
                }
            }
            ui.separator();
            ui.label(RichText::new(t::ESPEJO_COPIA).strong())
                .on_hover_text(t::AYUDA_ESPEJO_COPIA);
            for (eje, texto) in EJES_ESPEJO {
                if ui
                    .button(texto)
                    .on_hover_text(t::AYUDA_ESPEJO_COPIA)
                    .clicked()
                {
                    self.doc.espejar_seleccion(eje, true);
                }
            }
        });
        ui.menu_button(t::EDITAR_ALINEAR, |ui| {
            let filas = [
                [
                    (0, Alineacion::Minimo, t::ALINEAR_IZQUIERDA),
                    (0, Alineacion::Centro, t::ALINEAR_CENTRO_X),
                    (0, Alineacion::Maximo, t::ALINEAR_DERECHA),
                ],
                [
                    (1, Alineacion::Minimo, t::ALINEAR_ADELANTE),
                    (1, Alineacion::Centro, t::ALINEAR_CENTRO_Y),
                    (1, Alineacion::Maximo, t::ALINEAR_ATRAS),
                ],
                [
                    (2, Alineacion::Minimo, t::ALINEAR_ABAJO),
                    (2, Alineacion::Centro, t::ALINEAR_CENTRO_Z),
                    (2, Alineacion::Maximo, t::ALINEAR_ARRIBA),
                ],
            ];
            for (i, fila) in filas.into_iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                for (eje, como, texto) in fila {
                    if ui.button(texto).clicked() {
                        self.doc.alinear_seleccion(eje, como);
                    }
                }
            }
        });
        ui.menu_button(t::EDITAR_DISTRIBUIR, |ui| {
            for (eje, texto) in [
                (0, t::DISTRIBUIR_X),
                (1, t::DISTRIBUIR_Y),
                (2, t::DISTRIBUIR_Z),
            ] {
                if ui
                    .button(texto)
                    .on_hover_text(t::AYUDA_DISTRIBUIR)
                    .clicked()
                {
                    self.doc.distribuir_seleccion(eje);
                }
            }
        });
    }

    /// Editar → Preferencias…: muestra la ventana y aplica lo que cambió.
    fn ventana_preferencias(&mut self, ctx: &egui::Context) {
        let fijo = std::env::var_os("GARLOPA_AUTOGUARDADO").is_some();
        let antes = preferencias::Valores {
            tema: self.tema,
            calidad: self.visor.modo().calidad,
            minutos_autoguardado: (self.archivo.intervalo_autoguardado().as_secs() / 60).clamp(
                u64::from(preferencias::MINUTOS_MIN),
                u64::from(preferencias::MINUTOS_MAX),
            ) as u32,
            autoguardado_fijo: fijo,
            autor: self.recordado.autor.clone(),
            escuela: self.recordado.escuela.clone(),
            profesor: self.recordado.profesor.clone(),
            buscar_actualizaciones: self.buscar_actualizaciones,
        };
        let mut v = antes.clone();
        let hay_recientes = !self.archivo.recientes().is_empty();
        let (abierta, pedidos) = preferencias::mostrar(ctx, &mut v, &self.paleta, hay_recientes);
        self.mostrar_preferencias = abierta;
        if v.tema != antes.tema {
            self.cambiar_tema(ctx, v.tema);
        }
        if v.calidad != antes.calidad {
            let mut modo = self.visor.modo();
            modo.calidad = v.calidad;
            self.visor.poner_modo(modo);
        }
        if v.minutos_autoguardado != antes.minutos_autoguardado && !fijo {
            self.archivo
                .poner_intervalo_autoguardado(Duration::from_secs(
                    u64::from(v.minutos_autoguardado) * 60,
                ));
        }
        self.recordado.autor = v.autor.trim().to_owned();
        self.recordado.escuela = v.escuela.trim().to_owned();
        self.recordado.profesor = v.profesor.trim().to_owned();
        self.buscar_actualizaciones = v.buscar_actualizaciones;
        for p in pedidos {
            match p {
                preferencias::Pedido::PerfilTaller => {
                    self.asistente_taller = Some(AsistenteTaller::new(&self.doc.taller, false));
                }
                preferencias::Pedido::Atajos => {
                    self.editor_atajos = Some(EditorAtajos::default());
                }
                preferencias::Pedido::LimpiarRecientes => self.archivo.limpiar_recientes(),
            }
        }
    }

    fn menu_herramientas(&mut self, ui: &mut egui::Ui) {
        if ui
            .add(
                Button::selectable(
                    self.herramienta.es_seleccionar(),
                    t::HERRAMIENTA_SELECCIONAR,
                )
                .shortcut_text(self.tecla(Accion::Seleccionar)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::seleccionar());
        }
        if ui
            .add(
                Button::selectable(
                    self.herramienta.es_pieza_nueva(),
                    t::HERRAMIENTA_PIEZA_NUEVA,
                )
                .shortcut_text(self.tecla(Accion::PiezaNueva)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::pieza_nueva());
        }
        if ui
            .add(
                Button::selectable(self.herramienta.es_mover(), t::HERRAMIENTA_MOVER)
                    .shortcut_text(self.tecla(Accion::Mover)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::mover());
        }
        if ui
            .add(
                Button::selectable(self.herramienta.es_rotar(), t::HERRAMIENTA_ROTAR)
                    .shortcut_text(self.tecla(Accion::Rotar)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::rotar());
        }
        ui.separator();
        if ui
            .add(
                Button::selectable(self.herramienta.es_cinta(), t::HERRAMIENTA_CINTA)
                    .shortcut_text(self.tecla(Accion::Cinta)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::cinta());
        }
        if ui
            .add(
                Button::selectable(self.herramienta.es_acotar(), t::HERRAMIENTA_ACOTAR)
                    .shortcut_text(self.tecla(Accion::Acotar)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::acotar());
        }
        if ui
            .add(
                Button::selectable(self.herramienta.es_cargas(), t::HERRAMIENTA_CARGAS)
                    .shortcut_text(self.tecla(Accion::Cargas)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::cargas());
        }
        if ui
            .add(
                Button::selectable(self.herramienta.es_probar(), t::HERRAMIENTA_PROBAR)
                    .shortcut_text(self.tecla(Accion::Probar)),
            )
            .clicked()
        {
            self.elegir_herramienta(Herramienta::probar());
        }
        ui.separator();
        if ui.button(t::HERRAMIENTA_PIEZA_CON_MEDIDAS).clicked() {
            self.abrir_dialogo_pieza();
        }
        ui.separator();
        if ui.button(t::MENU_PERFIL_TALLER).clicked() {
            self.asistente_taller = Some(AsistenteTaller::new(&self.doc.taller, false));
        }
    }

    fn menu_ver(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(t::VER_TEMA, |ui| {
            for tema in Tema::TODOS {
                if ui.radio(self.tema == tema, tema.nombre()).clicked() {
                    let ctx = ui.ctx().clone();
                    self.cambiar_tema(&ctx, tema);
                }
            }
        });
        ui.menu_button(t::VER_PANELES, |ui| {
            for pestana in Pestana::TODAS.into_iter().filter(|p| p.se_cierra()) {
                let mut abierta = disposicion::abierta(&self.dock, pestana);
                if ui.checkbox(&mut abierta, pestana.nombre()).clicked() {
                    if abierta {
                        disposicion::mostrar(&mut self.dock, pestana);
                    } else {
                        disposicion::cerrar(&mut self.dock, pestana);
                    }
                }
            }
            ui.separator();
            if ui
                .button(t::VER_RESTABLECER_PANELES)
                .on_hover_text(t::AYUDA_RESTABLECER_PANELES)
                .clicked()
            {
                self.dock = disposicion::inicial();
            }
        });
        ui.separator();
        ui.menu_button(t::VER_VISTAS, |ui| {
            for vista in Vista::TODAS {
                if ui.button(nombre_vista(vista)).clicked() {
                    self.camara(AccionCamara::Vista(vista));
                }
            }
        });
        let mut perspectiva = self.visor.camara().proyeccion == Proyeccion::Perspectiva;
        if ui.checkbox(&mut perspectiva, t::VER_PERSPECTIVA).clicked() {
            self.camara(AccionCamara::AlternarProyeccion);
        }
        let mut rayos_x = self.visor.rayos_x();
        if ui
            .checkbox(&mut rayos_x, t::VER_RAYOS_X)
            .on_hover_text(t::AYUDA_RAYOS_X)
            .clicked()
        {
            self.visor.alternar_rayos_x();
        }
        let mut modo = self.visor.modo();
        if ui
            .add(
                Button::selectable(modo.realista, t::VER_REALISTA)
                    .shortcut_text(self.tecla(Accion::Realista)),
            )
            .on_hover_text(t::AYUDA_REALISTA)
            .clicked()
        {
            modo.realista = !modo.realista;
        }
        ui.menu_button(t::VER_CALIDAD, |ui| {
            for (calidad, texto) in [
                (render::Calidad::Baja, t::CALIDAD_BAJA),
                (render::Calidad::Media, t::CALIDAD_MEDIA),
                (render::Calidad::Alta, t::CALIDAD_ALTA),
            ] {
                if ui.radio(modo.calidad == calidad, texto).clicked() {
                    modo.calidad = calidad;
                }
            }
        });
        ui.checkbox(&mut modo.solo_aristas, t::VER_SOLO_ARISTAS);
        self.visor.poner_modo(modo);
        if ui
            .button(t::VER_RENDER_BLENDER)
            .on_hover_text(t::VER_RENDER_BLENDER_AYUDA)
            .clicked()
        {
            self.render_blender = Some(VentanaRender::new(self.render_elegido));
        }
        let mut flechas = self.visor.flechas_veta();
        if ui
            .checkbox(&mut flechas, t::VER_FLECHAS_VETA)
            .on_hover_text(t::AYUDA_FLECHAS_VETA)
            .clicked()
        {
            self.visor.alternar_flechas_veta();
        }
        if ui.button(t::VER_HABITACION).clicked() {
            self.ventana_habitacion = Some(VentanaHabitacion::default());
        }
        if let Some(h) = self.doc.proyecto.habitacion.clone() {
            let mut visible = h.visible;
            if ui
                .checkbox(&mut visible, t::VER_MOSTRAR_HABITACION)
                .clicked()
            {
                let h = nucleo::Habitacion { visible, ..h };
                self.doc.ejecutar(
                    Comando::CambiarHabitacion(Some(Box::new(h))),
                    t::ACCION_HABITACION,
                );
            }
        }
        ui.checkbox(&mut self.ver_simulacion, t::VER_SIMULACION)
            .on_hover_text(t::AYUDA_VER_SIMULACION);
        let mut seccion = self.seccion.activo;
        if ui
            .checkbox(&mut seccion, t::VER_SECCION)
            .on_hover_text(t::AYUDA_SECCION)
            .clicked()
        {
            self.seccion.alternar(self.doc.proyecto.caja_envolvente());
        }
        if ui
            .add(Button::new(t::VER_ZOOM_TODO).shortcut_text(self.tecla(Accion::ZoomATodo)))
            .clicked()
        {
            self.camara(AccionCamara::ZoomATodo);
        }
        if ui
            .add_enabled(
                !self.doc.seleccion().is_empty(),
                Button::new(t::VER_ZOOM_SELECCION)
                    .shortcut_text(self.tecla(Accion::ZoomASeleccion)),
            )
            .clicked()
        {
            self.camara(AccionCamara::ZoomASeleccion);
        }
        ui.separator();
        let texto = format!(
            "{}    {}",
            t::VER_RENDIMIENTO,
            self.tecla(Accion::Rendimiento)
        );
        ui.checkbox(&mut self.mostrar_rendimiento, texto);
    }

    /// La barra de herramientas. Si la ventana es angosta, sigue en otra fila (en las
    /// pantallas chicas de las PCs de la escuela no entra en una).
    fn barra_herramientas(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(32.0);
            if ui
                .add(Button::selectable(
                    self.herramienta.es_seleccionar(),
                    t::HERRAMIENTA_SELECCIONAR,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_SELECCIONAR, Accion::Seleccionar))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::seleccionar());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_pieza_nueva(),
                    t::HERRAMIENTA_PIEZA_NUEVA,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_PIEZA_NUEVA, Accion::PiezaNueva))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::pieza_nueva());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_mover(),
                    t::HERRAMIENTA_MOVER,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_MOVER, Accion::Mover))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::mover());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_rotar(),
                    t::HERRAMIENTA_ROTAR,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_ROTAR, Accion::Rotar))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::rotar());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_cinta(),
                    t::HERRAMIENTA_CINTA,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_CINTA, Accion::Cinta))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::cinta());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_acotar(),
                    t::HERRAMIENTA_ACOTAR,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_ACOTAR, Accion::Acotar))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::acotar());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_cargas(),
                    t::HERRAMIENTA_CARGAS,
                ))
                .on_hover_text(self.con_tecla(t::HERRAMIENTA_CARGAS, Accion::Cargas))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::cargas());
            }
            if ui
                .add(Button::selectable(
                    self.herramienta.es_probar(),
                    t::HERRAMIENTA_PROBAR,
                ))
                .on_hover_text(format!(
                    "{}. {}",
                    self.con_tecla(t::HERRAMIENTA_PROBAR, Accion::Probar),
                    t::PROBAR_AYUDA
                ))
                .clicked()
            {
                self.elegir_herramienta(Herramienta::probar());
            }
            if self.herramienta.es_probar() || self.doc.hay_abiertos() {
                if ui
                    .add_enabled(
                        !self.doc.moviles().moviles.is_empty(),
                        Button::new(t::PROBAR_ABRIR_TODO),
                    )
                    .clicked()
                {
                    self.doc.abrir_todo();
                }
                if ui
                    .add_enabled(self.doc.hay_abiertos(), Button::new(t::PROBAR_CERRAR_TODO))
                    .clicked()
                {
                    self.doc.cerrar_todo();
                }
            }
            ui.separator();
            ui.label(RichText::new(t::HERRAMIENTAS_MATERIAL).color(self.paleta.texto_tenue));
            self.selector_material(ui);
            ui.separator();

            ui.label(RichText::new(t::HERRAMIENTAS_VISTAS).color(self.paleta.texto_tenue));
            for vista in Vista::TODAS {
                if ui
                    .button(nombre_corto_vista(vista))
                    .on_hover_text(nombre_vista(vista))
                    .clicked()
                {
                    self.camara(AccionCamara::Vista(vista));
                }
            }
            ui.separator();
            let perspectiva = self.visor.camara().proyeccion == Proyeccion::Perspectiva;
            let texto = if perspectiva {
                t::PROYECCION_PERSPECTIVA
            } else {
                t::PROYECCION_ORTOGRAFICA
            };
            if ui
                .button(texto)
                .on_hover_text(t::AYUDA_PROYECCION)
                .clicked()
            {
                self.camara(AccionCamara::AlternarProyeccion);
            }
            if ui
                .button(t::VER_ZOOM_TODO)
                .on_hover_text(self.con_tecla(t::VER_ZOOM_TODO, Accion::ZoomATodo))
                .clicked()
            {
                self.camara(AccionCamara::ZoomATodo);
            }
            if ui
                .add(Button::selectable(self.visor.rayos_x(), t::VER_RAYOS_X))
                .on_hover_text(t::AYUDA_RAYOS_X)
                .clicked()
            {
                self.visor.alternar_rayos_x();
            }
            if ui
                .add(Button::selectable(
                    self.visor.modo().realista,
                    t::BOTON_REALISTA,
                ))
                .on_hover_text(format!(
                    "{}. {}",
                    self.con_tecla(t::VER_REALISTA, Accion::Realista),
                    t::AYUDA_REALISTA
                ))
                .clicked()
            {
                self.alternar_realista();
            }
            if ui
                .add(Button::selectable(self.ver_simulacion, t::VER_SIMULACION))
                .on_hover_text(t::AYUDA_VER_SIMULACION)
                .clicked()
            {
                self.ver_simulacion = !self.ver_simulacion;
            }
            ui.separator();
            if ui
                .add(Button::selectable(self.seccion.activo, t::VER_SECCION))
                .on_hover_text(t::AYUDA_SECCION)
                .clicked()
            {
                self.seccion.alternar(self.doc.proyecto.caja_envolvente());
            }
            if self.seccion.activo {
                let caja = self.doc.proyecto.caja_envolvente();
                self.seccion.controles(ui, caja);
            }
        });
        self.visor.poner_seccion(self.seccion.para_render());
    }

    /// Lista desplegable con el material de las piezas nuevas.
    fn selector_material(&mut self, ui: &mut egui::Ui) {
        let actual = self.doc.material(&self.doc.material_actual).map_or_else(
            || self.doc.material_actual.to_string(),
            |m| m.nombre().to_owned(),
        );
        let mut elegido = None;
        egui::ComboBox::from_id_salt("material_actual")
            .selected_text(actual)
            .width(190.0)
            .height(420.0)
            .show_ui(ui, |ui| {
                elegido =
                    lista_materiales(ui, &self.doc, Some(&self.doc.material_actual), &self.paleta);
            });
        if let Some(id) = elegido {
            self.doc.material_actual = id;
        }
    }

    /// «Ver cómo vuelca»: pone en el visor el cuadro que toca. Al terminar (con un rato
    /// quieto en el último cuadro), o si el resultado cambió, vuelve todo a su lugar.
    fn actualizar_animacion_vuelco(&mut self, ctx: &egui::Context) {
        if self.vuelco_al_arrancar && self.simulador.animacion().is_some() {
            self.vuelco_al_arrancar = false;
            self.doc.reproducir_vuelco = Some(Instant::now());
        }
        let cuadro = self.doc.reproducir_vuelco.and_then(|inicio| {
            let a = self.simulador.animacion()?;
            let t = inicio.elapsed().as_secs_f64();
            (t <= a.duracion() + QUIETO_AL_FINAL).then_some((a, t))
        });
        let Some((a, t)) = cuadro else {
            self.doc.reproducir_vuelco = None;
            self.visor.poner_vuelco(None);
            return;
        };
        ctx.request_repaint();
        let i = ((t / a.paso) as usize).min(a.cuadros.len().saturating_sub(1));
        if self.visor.cuadro_vuelco() == Some(i) {
            return;
        }
        let piezas = self
            .doc
            .proyecto
            .piezas_visibles()
            .filter_map(|p| Some(a.movimiento_de(p.id, t)?.aplicar(p)))
            .collect();
        self.visor.poner_vuelco(Some((i, piezas)));
    }

    /// Rearma la escena de «Ver simulación» si cambió el resultado, el modelo, la selección
    /// o la exageración (si no, no hace nada: es barato llamarla en cada cuadro).
    fn actualizar_escena_simulacion(&mut self) {
        // Mientras se ve cómo vuelca, la escena de la simulación se saca.
        if !self.ver_simulacion || self.doc.reproducir_vuelco.is_some() {
            if self.visor.clave_simulacion().is_some() {
                self.visor.poner_simulacion(None);
            }
            return;
        }
        let resultados = self.simulador.resultados();
        let exageracion = self
            .exageracion
            .unwrap_or_else(|| crate::escena_simulacion::exageracion_automatica(resultados));
        let clave = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.doc.modelo().hash(&mut h);
            self.simulador.modelo_resultado().hash(&mut h);
            self.doc.seleccion().hash(&mut h);
            self.paleta.aristas.hash(&mut h);
            (h.finish(), exageracion.to_bits())
        };
        if self.visor.clave_simulacion() == Some(clave) {
            return;
        }
        let piezas: Vec<_> = resultados
            .iter()
            .filter_map(|r| {
                let c = r.resultado.as_ref().ok()?;
                Some((self.doc.proyecto.pieza(r.pieza)?, c))
            })
            .collect();
        let vuelco = match self.simulador.vuelco() {
            Some(Ok(r)) => Some(r),
            _ => None,
        };
        let uniones: Vec<_> = self
            .simulador
            .uniones()
            .iter()
            .filter_map(|r| Some((r.union, r.semaforo()?)))
            .collect();
        let escena = crate::escena_simulacion::armar(
            &piezas,
            exageracion,
            &self.paleta,
            clave,
            &self.doc,
            vuelco,
            &uniones,
        );
        self.visor.poner_simulacion(Some(escena));
    }

    /// Encima del visor, con «Ver simulación»: la exageración y la leyenda de colores.
    fn controles_simulacion(&mut self, ctx: &egui::Context) {
        use crate::escena_simulacion::{
            EXAGERACION_MAXIMA, EXAGERACION_MINIMA, exageracion_automatica, paradas,
        };
        if !self.ver_simulacion {
            return;
        }
        let Some(rect) = self.visor.rect() else {
            return;
        };
        let resultados = self.simulador.resultados();
        let hay = resultados.iter().any(|r| r.resultado.is_ok());
        let hay_vuelco = matches!(self.simulador.vuelco(), Some(Ok(_)));
        let automatica = exageracion_automatica(resultados);
        let paleta = &self.paleta;
        let exageracion = &mut self.exageracion;
        egui::Area::new(egui::Id::unique("controles_simulacion"))
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(rect.left_bottom() + egui::vec2(10.0, -10.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(paleta.fondo_ventana.gamma_multiply(0.92))
                    .show(ui, |ui| {
                        ui.set_max_width(380.0);
                        if hay_vuelco {
                            ui.label(RichText::new(t::SIM_LEYENDA_VUELCO).small());
                        }
                        if !hay {
                            if !hay_vuelco {
                                ui.label(
                                    RichText::new(t::SIM_VISOR_SIN_RESULTADOS)
                                        .color(paleta.texto_tenue),
                                );
                            }
                            return;
                        }
                        ui.horizontal(|ui| {
                            ui.label(t::SIM_EXAGERACION);
                            let mut valor = exageracion.unwrap_or(automatica);
                            let r = ui.add(
                                egui::Slider::new(
                                    &mut valor,
                                    EXAGERACION_MINIMA..=EXAGERACION_MAXIMA,
                                )
                                .logarithmic(true)
                                .custom_formatter(|v, _| t::exageracion(v))
                                .custom_parser(|s| {
                                    s.trim()
                                        .trim_start_matches(['×', 'x'])
                                        .replace(',', ".")
                                        .parse()
                                        .ok()
                                }),
                            );
                            if r.changed() {
                                *exageracion = Some(valor);
                            }
                            if ui
                                .add(egui::Button::selectable(
                                    exageracion.is_none(),
                                    t::SIM_AUTOMATICA,
                                ))
                                .on_hover_text(t::AYUDA_SIM_AUTOMATICA)
                                .clicked()
                            {
                                *exageracion = None;
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new(t::SIM_LEYENDA).small());
                        leyenda_tension(ui, &paradas(), paleta);
                        ui.label(
                            RichText::new(t::SIM_VISOR_ORIENTATIVO)
                                .color(paleta.aviso)
                                .small(),
                        );
                    });
            });
    }

    fn panel_rendimiento(&self, ctx: &egui::Context) {
        let Some(rect) = self.visor.rect() else {
            return;
        };
        let info = self.visor.info();
        egui::Area::new(egui::Id::unique("panel_rendimiento"))
            .fixed_pos(rect.min + egui::vec2(10.0, 10.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(self.paleta.fondo_ventana.gamma_multiply(0.92))
                    .show(ui, |ui| {
                        let r = &self.rendimiento;
                        egui::Grid::new("grilla_rendimiento")
                            .num_columns(2)
                            .spacing([16.0, 2.0])
                            .show(ui, |ui| {
                                let mut fila = |nombre: &str, valor: String| {
                                    ui.label(RichText::new(nombre).color(self.paleta.texto_tenue));
                                    ui.monospace(valor);
                                    ui.end_row();
                                };
                                fila(t::REND_FPS, format!("{:.0}", r.fps()));
                                fila(t::REND_CUADRO, format!("{:.2} ms", r.ms_cuadro));
                                fila(t::REND_RENDER_3D, format!("{:.2} ms", info.ms_render));
                                fila(t::REND_ESCENA, format!("{:.2} ms", info.ms_escena));
                                fila(t::REND_COLORES, format!("{:.2} ms", info.ms_colores));
                                fila(t::REND_CSG, format!("{:.1} ms", info.ms_csg));
                                fila(
                                    t::REND_PIEZAS,
                                    format!("{} ({} △)", info.piezas, info.triangulos),
                                );
                                fila(
                                    t::REND_RESOLUCION,
                                    format!("{} × {}", info.tamano_px[0], info.tamano_px[1]),
                                );
                                fila(t::REND_ANTIALIASING, format!("MSAA x{}", info.muestras));
                                fila(t::REND_PLACA, info.placa.clone());
                                fila(t::REND_BACKEND, info.backend.clone());
                            });
                    });
            });
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t::ESTADO_HERRAMIENTA).color(self.paleta.texto_tenue));
            ui.strong(self.herramienta.nombre());
            ui.separator();
            match self.doc.mensaje() {
                Some(m) if m.tipo == TipoMensaje::Error => {
                    ui.label(RichText::new(&m.texto).color(self.paleta.error));
                }
                Some(m) if m.tipo == TipoMensaje::Exito => {
                    ui.label(RichText::new(format!("✔ {}", m.texto)).color(self.paleta.bien));
                }
                Some(m) => {
                    ui.label(&m.texto);
                }
                None => {
                    ui.label(self.herramienta.instruccion());
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Caja de medidas (como el VCB de SketchUp): muestra lo que se escribe o, si
                // no se escribe nada, las medidas que da el mouse.
                let (rotulo, valor) = match self.visor.editor_ref().medida(&self.doc) {
                    Some(valor) => (t::MEDIDAS_DISTANCIA, valor),
                    None => self.herramienta.medidas(),
                };
                let escribiendo = self.caja.escribiendo();
                let texto = if escribiendo {
                    self.caja.texto().to_owned()
                } else {
                    valor
                };
                let color = if escribiendo {
                    self.paleta.acento
                } else {
                    self.paleta.texto
                };
                egui::Frame::new()
                    .fill(self.paleta.fondo_campo)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if escribiendo {
                            self.paleta.acento
                        } else {
                            self.paleta.borde
                        },
                    ))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        ui.set_min_width(150.0);
                        ui.add(
                            egui::Label::new(RichText::new(texto).monospace().color(color))
                                .selectable(false),
                        );
                    })
                    .response
                    .on_hover_text(t::AYUDA_CAJA_MEDIDAS);
                ui.label(RichText::new(rotulo).color(self.paleta.texto_tenue));
                self.contador_de_avisos(ui);
            });
        });
    }

    /// «⚠ n avisos» en la barra de estado: lleva al primero en el panel de uniones.
    fn contador_de_avisos(&mut self, ui: &mut egui::Ui) {
        let n = self.doc.avisos().len();
        if n == 0 {
            return;
        }
        ui.separator();
        let texto = if n == 1 {
            t::AVISOS_UNO.to_owned()
        } else {
            t::AVISOS_VARIOS.replace("{}", &n.to_string())
        };
        let boton = egui::Button::new(RichText::new(format!("⚠ {texto}")).color(self.paleta.aviso))
            .frame(false);
        if ui.add(boton).on_hover_text(t::AVISOS_BARRA_AYUDA).clicked() {
            let piezas = self.doc.avisos().first().map(|a| a.piezas);
            if let Some(piezas) = piezas {
                self.doc.seleccionar(piezas, false);
            }
            disposicion::mostrar(&mut self.dock, Pestana::Uniones);
        }
    }

    fn abrir_dialogo_planos(&mut self) {
        match DialogoPlanos::nuevo(&self.doc, &self.recordado) {
            Ok(d) => self.dialogo_planos = Some(d),
            Err(e) => self.doc.avisar_error(e),
        }
    }

    fn abrir_dialogo_pieza(&mut self) {
        self.dialogo_pieza = Some(DialogoPieza {
            largo: 600.0,
            ancho: 400.0,
            espesor: 18.0,
            material: self.doc.material_actual.clone(),
        });
    }

    fn ventana_pieza(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.dialogo_pieza else {
            return;
        };
        let mut abierta = true;
        let mut crear = false;
        let mut cancelar = false;
        egui::Window::new(t::HERRAMIENTA_PIEZA_CON_MEDIDAS)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("grilla_pieza")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        for (nombre, valor) in [
                            (t::MEDIDA_LARGO, &mut d.largo),
                            (t::MEDIDA_ANCHO, &mut d.ancho),
                            (t::MEDIDA_ESPESOR, &mut d.espesor),
                        ] {
                            ui.label(nombre);
                            ui.add(
                                egui::DragValue::new(valor)
                                    .range(nucleo::pieza::MEDIDA_MINIMA..=100_000.0)
                                    .speed(1.0)
                                    .max_decimals(1)
                                    .suffix(t::UNIDAD_MM),
                            );
                            ui.end_row();
                        }
                        ui.label(t::PROPIEDAD_MATERIAL);
                        let actual = self
                            .doc
                            .material(&d.material)
                            .map_or_else(|| d.material.to_string(), |m| m.nombre().to_owned());
                        egui::ComboBox::from_id_salt("material_dialogo")
                            .selected_text(actual)
                            .width(190.0)
                            .height(380.0)
                            .show_ui(ui, |ui| {
                                if let Some(id) =
                                    lista_materiales(ui, &self.doc, Some(&d.material), &self.paleta)
                                {
                                    d.material = id;
                                }
                            });
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.label(RichText::new(t::AYUDA_DIALOGO_PIEZA).color(self.paleta.texto_tenue));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(t::BOTON_CREAR).clicked() {
                        crear = true;
                    }
                    if ui.button(t::BOTON_CANCELAR).clicked() {
                        cancelar = true;
                    }
                });
            });
        if crear {
            let d = d.clone();
            self.crear_pieza_dialogo(&d);
        }
        if crear || cancelar || !abierta {
            self.dialogo_pieza = None;
        }
    }

    /// Crea la pieza del diálogo acostada en el piso, a la derecha de lo que ya hay.
    fn crear_pieza_dialogo(&mut self, d: &DialogoPieza) {
        let x = self
            .doc
            .proyecto
            .caja_envolvente()
            .map_or(0.0, |(_, max)| max.x + SEPARACION_PIEZA_DIALOGO);
        let id = self.doc.proyecto.reservar_id();
        let Some(mut pieza) = Pieza::desde_caja(
            id,
            DVec3::new(x, 0.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [d.largo, d.ancho, d.espesor],
            d.material.clone(),
        ) else {
            self.doc.avisar_error(t::ERROR_MEDIDAS_INVALIDAS.to_owned());
            return;
        };
        pieza.nombre = format!("{} {}", t::NOMBRE_PIEZA, id.0);
        if self
            .doc
            .material(&pieza.material)
            .is_some_and(Material::sin_veta)
        {
            pieza.veta = nucleo::pieza::Veta::SinVeta;
        }
        let texto = format!(
            "{} {} × {} × {}",
            t::MENSAJE_PIEZA_CREADA,
            mm(pieza.medidas.largo),
            mm(pieza.medidas.ancho),
            mm(pieza.medidas.espesor)
        );
        if self.doc.crear_piezas(vec![pieza], t::ACCION_PIEZA_NUEVA) {
            self.doc.material_actual = d.material.clone();
            self.doc.seleccionar([id], false);
            self.doc.avisar(texto);
            self.camara(AccionCamara::ZoomATodo);
        }
    }

    fn crear_desde_plantilla(&mut self, destino: Destino, e: ventana_plantilla::Eleccion) {
        match destino {
            Destino::Nuevo => self.archivo.pedir(Pedido::NuevoDesde(Box::new(e))),
            Destino::Insertar => {
                match self
                    .doc
                    .insertar_plantilla(&e.plantilla, &e.valores, &e.material)
                {
                    Ok(()) => self.camara(AccionCamara::ZoomATodo),
                    Err(error) => self
                        .doc
                        .avisar_error(ventana_plantilla::mensaje_error(&e.plantilla, &error)),
                }
            }
        }
    }

    fn ventana_acerca_de(&mut self, ctx: &egui::Context) {
        let mut abierta = self.mostrar_acerca_de;
        let mut cerrar = false;
        egui::Window::new(t::AYUDA_ACERCA_DE)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading(t::NOMBRE_APP);
                ui.label(format!(
                    "{} {}",
                    t::ACERCA_DE_VERSION,
                    env!("CARGO_PKG_VERSION")
                ));
                ui.add_space(6.0);
                ui.label(t::ACERCA_DE_DESCRIPCION);
                ui.add_space(6.0);
                if ui.button(t::BOTON_CERRAR).clicked() {
                    cerrar = true;
                }
            });
        self.mostrar_acerca_de = abierta && !cerrar;
    }
}

impl eframe::App for AppGarlopa {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.rendimiento.registrar_cuadro();
        self.doc.actualizar_avisos();
        self.doc.actualizar_moviles();
        // Con una ventana de bienvenida o del taller abierta, las teclas son de ella.
        if let Some(editor) = self.editor_atajos.as_mut().filter(|e| e.capturando()) {
            // El editor de atajos espera una tecla: es de él.
            editor.capturar(&ctx, &mut self.atajos);
        } else if self.bienvenida.is_none() && self.asistente_taller.is_none() {
            self.atajos(&ctx);
        }
        self.actualizar_linea();

        self.zonas.menu = egui::Panel::top("menu")
            .show(ui, |ui| self.menu(ui, frame))
            .response
            .rect;
        self.zonas.herramientas = egui::Panel::top("herramientas")
            .show(ui, |ui| self.barra_herramientas(ui))
            .response
            .rect;
        self.zonas.estado = egui::Panel::bottom("estado")
            .show(ui, |ui| self.barra_estado(ui))
            .response
            .rect;
        if self.atajos.activo().linea_comandos {
            egui::Panel::bottom("linea_comandos").show(ui, |ui| self.panel_linea(ui));
        }

        self.actualizar_animacion_vuelco(ui.ctx());
        self.actualizar_escena_simulacion();
        let central = egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let estilo = self.paleta.estilo_dock(ui.style());
                let mut visor = VisorDePestanas {
                    paleta: &self.paleta,
                    visor: &mut self.visor,
                    doc: &mut self.doc,
                    herramienta: &mut self.herramienta,
                    paneles: &mut self.paneles,
                    simulador: &self.simulador,
                    frame,
                };
                DockArea::new(&mut self.dock)
                    .style(estilo)
                    // Las cerradas vuelven desde Ver → Paneles.
                    .show_close_buttons(true)
                    .show_leaf_close_all_buttons(false)
                    .show_leaf_collapse_buttons(false)
                    .show_inside(ui, &mut visor);
            })
            .response
            .rect;
        if std::mem::take(&mut self.paneles.armado.pedir_pdf) && !self.exportaciones.ocupado() {
            self.exportaciones.instrucciones_pdf(&mut self.doc, frame);
        }
        self.zonas.visor = self.visor.rect().unwrap_or(egui::Rect::NOTHING);
        // Los paneles acoplados, a la derecha del visor.
        self.zonas.paneles = if self.zonas.visor.is_positive() {
            egui::Rect::from_min_max(
                egui::pos2(self.zonas.visor.max.x, central.min.y),
                central.max,
            )
        } else {
            egui::Rect::NOTHING
        };

        if self
            .archivo
            .cuadro(&ctx, frame, &mut self.doc, self.visor.rect())
        {
            // Proyecto nuevo, abierto o recuperado.
            self.al_cambiar_proyecto();
            self.dialogo_versiones = None;
            self.ventana_referencias = None;
        }

        self.controles_simulacion(&ctx);
        if self.mostrar_rendimiento {
            self.panel_rendimiento(&ctx);
            // Para medir hay que dibujar sin parar; si no, la app solo redibuja cuando hay
            // movimiento y no gasta CPU de más en PCs viejas.
            ctx.request_repaint();
        }
        if self.dialogo_pieza.is_some() {
            self.ventana_pieza(&ctx);
        }
        self.exportaciones.recibir(&ctx, &mut self.doc);
        self.simulador.actualizar(&ctx, &self.doc);
        if let Some(d) = &mut self.dialogo_planos
            && !d.mostrar(
                &ctx,
                &mut self.doc,
                frame,
                &self.paleta,
                &mut self.recordado,
            )
        {
            self.dialogo_planos = None;
        }
        paneles::materiales::ventana_comparacion(
            &ctx,
            &self.doc,
            &self.paleta,
            &mut self.paneles.materiales,
        );
        if self.mostrar_acerca_de {
            self.ventana_acerca_de(&ctx);
        }
        if let Some(v) = &mut self.render_blender {
            let (abierta, pedido) =
                v.mostrar(&ctx, &self.doc, self.visor.camara(), &self.paleta, frame);
            self.render_elegido = v.elegido;
            if let Some(render_blender::PedidoVentana::Exportar(opciones)) = pedido {
                self.exportaciones
                    .blender(&mut self.doc, frame, self.visor.camara(), opciones);
            }
            if !abierta {
                self.render_blender = None;
            }
        }
        if let Some(v) = &mut self.actualizacion {
            let p = v.mostrar(&ctx, &self.paleta, self.doc.hay_cambios());
            if let Some(version) = p.saltear {
                self.version_salteada = Some(version);
            }
            if p.cerrar_app {
                // El instalador ya corre: la app se cierra para que pueda reemplazarla.
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if p.cerrada || p.cerrar_app {
                self.actualizacion = None;
            }
        }
        if let Some(editor) = &mut self.editor_atajos
            && !editor.mostrar(&ctx, &mut self.atajos, &mut self.doc, &self.paleta, frame)
        {
            self.editor_atajos = None;
        }
        if let Some(d) = &mut self.dialogo_datos
            && !d.mostrar(&ctx, &mut self.doc, &mut self.recordado, &self.paleta)
        {
            self.dialogo_datos = None;
        }
        if let Some(d) = &mut self.dialogo_versiones {
            match d.mostrar(&ctx, &mut self.doc, &self.paleta) {
                dialogo_versiones::Resultado::Sigue => {}
                dialogo_versiones::Resultado::Cerrada => self.dialogo_versiones = None,
                dialogo_versiones::Resultado::Guardar => self.archivo.pedir(Pedido::Guardar),
                dialogo_versiones::Resultado::Restaurada => self.al_cambiar_proyecto(),
            }
        }
        if let Some(v) = &mut self.ventana_referencias
            && !v.mostrar(&ctx, frame, &mut self.doc, &self.paleta)
        {
            self.ventana_referencias = None;
        }
        if self.mostrar_preferencias {
            self.ventana_preferencias(&ctx);
        }
        if let Some(v) = &mut self.ventana_habitacion
            && !v.mostrar(&ctx, &mut self.doc, &self.paleta)
        {
            self.ventana_habitacion = None;
        }
        if let Some(v) = &mut self.ventana_plantilla {
            match v.mostrar(&ctx, &self.doc, &self.paleta) {
                ResultadoPlantilla::Abierta => {}
                ResultadoPlantilla::Cerrada => self.ventana_plantilla = None,
                ResultadoPlantilla::Crear(destino, e) => {
                    self.ventana_plantilla = None;
                    self.crear_desde_plantilla(destino, e);
                }
            }
        }
        if let Some(b) = &mut self.bienvenida {
            match b.mostrar(
                &ctx,
                &self.zonas,
                &self.doc.herrajes,
                &self.doc.taller,
                &self.paleta,
            ) {
                EventoBienvenida::Nada => {}
                EventoBienvenida::GuardarTaller(taller) => self.doc.taller = taller,
                EventoBienvenida::Cerrar => self.bienvenida = None,
            }
        }
        if let Some(asistente) = &mut self.asistente_taller {
            match asistente.mostrar(&ctx, &self.doc.herrajes, &self.paleta) {
                ResultadoAsistente::Sigue => {}
                ResultadoAsistente::Guardar(taller) => {
                    self.doc.taller = taller;
                    self.asistente_taller = None;
                }
                ResultadoAsistente::Cerrar => self.asistente_taller = None,
            }
        }
        // Un éxito que conviene que se vea (guardar en la biblioteca, por ejemplo): un cartel
        // arriba, al centro, mientras dura el mensaje.
        if let Some(m) = self.doc.mensaje().filter(|m| m.tipo == TipoMensaje::Exito) {
            egui::Area::new(egui::Id::unique("aviso_exito"))
                .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 80.0))
                .order(egui::Order::Foreground)
                .interactable(false)
                .show(&ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .stroke(egui::Stroke::new(1.5, self.paleta.bien))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("✔ {}", m.texto))
                                    .color(self.paleta.bien)
                                    .size(16.0),
                            );
                        });
                });
        }
        if self.doc.mensaje().is_some() {
            // Para que el mensaje desaparezca a tiempo aunque no se mueva el mouse.
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        if let Some(captura) = &mut self.captura {
            captura.cuadro(&ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.captura.is_some() || std::env::var_os("GARLOPA_TEMA").is_some() {
            // Ejecución de prueba: no pisar las preferencias del usuario.
            return;
        }
        storage.set_string(CLAVE_TEMA, self.tema.clave().to_owned());
        match disposicion::guardar(&self.dock) {
            Ok(json) => storage.set_string(CLAVE_DISPOSICION, json),
            Err(e) => log::warn!("no se pudo guardar la disposición de los paneles: {e}"),
        }
        storage.set_string(CLAVE_ESCUELA, self.recordado.escuela.clone());
        storage.set_string(CLAVE_AUTOR, self.recordado.autor.clone());
        let recientes: Vec<&Path> = self
            .archivo
            .recientes()
            .iter()
            .map(PathBuf::as_path)
            .collect();
        match serde_json::to_string(&recientes) {
            Ok(json) => storage.set_string(CLAVE_RECIENTES, json),
            Err(e) => log::warn!("no se pudieron guardar los archivos recientes: {e}"),
        }
        if std::env::var_os("GARLOPA_AUTOGUARDADO").is_none() {
            let min = self.archivo.intervalo_autoguardado().as_secs() / 60;
            storage.set_string(CLAVE_AUTOGUARDADO, min.to_string());
        }
        storage.set_string(CLAVE_PROFESOR, self.recordado.profesor.clone());
        storage.set_string(
            CLAVE_BUSCAR_ACTUALIZACIONES,
            if self.buscar_actualizaciones {
                "1"
            } else {
                "0"
            }
            .to_owned(),
        );
        storage.set_string(
            CLAVE_VERSION_SALTEADA,
            self.version_salteada.clone().unwrap_or_default(),
        );
        let modo = self.visor.modo();
        if std::env::var_os("GARLOPA_REALISTA").is_none() {
            storage.set_string(
                CLAVE_REALISTA,
                if modo.realista { "1" } else { "0" }.to_owned(),
            );
        }
        if std::env::var_os("GARLOPA_CALIDAD").is_none() {
            storage.set_string(CLAVE_CALIDAD, clave_calidad(modo.calidad).to_owned());
        }
        if std::env::var_os("GARLOPA_ATAJOS").is_none() {
            match self.atajos.guardar() {
                Ok(json) => storage.set_string(CLAVE_ATAJOS, json),
                Err(e) => log::warn!("no se pudieron guardar los atajos: {e}"),
            }
        }
        if self.taller_visto {
            match serde_json::to_string(&self.doc.taller) {
                Ok(json) => storage.set_string(CLAVE_TALLER, json),
                Err(e) => log::warn!("no se pudo guardar el perfil de taller: {e}"),
            }
        }
    }

    fn on_exit(&mut self) {
        self.archivo.al_salir();
    }
}

/// Solo para desarrollo y para medir (`GARLOPA_DEMO=1`, `GARLOPA_DEMO=500`,
/// `GARLOPA_DEMO=modulo` o `modulo100`, `GARLOPA_DEMO=caja` o `GARLOPA_DEMO=comoda`):
/// carga una mesa simple, una grilla de N piezas, módulos con uniones, cajas y un marco de
/// macizo, o una cómoda alta con cajones (para el vuelco). `GARLOPA_RAYOS_X` arranca con los rayos X prendidos.
/// Solo para desarrollo: todas las plantillas, una al lado de la otra. Las medidas sin
/// dato llevan valores de prueba (no son datos: solo para verlas armadas).
fn cargar_todas_las_plantillas(doc: &mut Documento) {
    const DE_PRUEBA: &[(&str, f64)] = &[
        ("alto", 700.0),
        ("ancho", 1200.0),
        ("profundidad", 400.0),
        ("alto_colchon", 200.0),
        ("luz_colchon", 10.0),
    ];
    let Ok(plantillas) = nucleo::plantillas::incluidas() else {
        return;
    };
    for p in plantillas {
        let mut valores = p.valores_por_defecto();
        let material = if p.tipo == nucleo::plantillas::TipoPlantilla::Macizo {
            if let Some((_, extra)) = crate::documento::MACIZO_DE_PRUEBA
                .iter()
                .find(|(id, _)| *id == p.id)
            {
                for (k, v) in *extra {
                    valores.insert((*k).to_owned(), *v);
                }
            }
            IdMaterial::from("pino_elliottii_taeda")
        } else {
            IdMaterial::from("melamina")
        };
        for q in &p.parametros {
            if q.valor.is_none()
                && !q.opcional
                && let Some((_, v)) = DE_PRUEBA.iter().find(|(id, _)| *id == q.id)
            {
                let v = match (p.id.as_str(), q.id.as_str()) {
                    ("placard", "alto") => 2400.0,
                    ("rack_tv", "alto") => 500.0,
                    ("escritorio", "profundidad") => 600.0,
                    _ => *v,
                };
                valores.insert(q.id.clone(), v);
            }
        }
        if let Err(e) = doc.insertar_plantilla(&p, &valores, &material) {
            doc.avisar_error(ventana_plantilla::mensaje_error(&p, &e));
        }
    }
}

pub(crate) fn cargar_demo(doc: &mut Documento) {
    let valor = std::env::var("GARLOPA_DEMO").unwrap_or_default();
    if valor == "caja" {
        cargar_demo_cajas(doc);
        return;
    }
    if valor == "comoda" {
        cargar_demo_comoda(doc);
        return;
    }
    if valor == "esquina" {
        cargar_demo_esquina(doc);
        return;
    }
    if let Some(resto) = valor.strip_prefix("modulo") {
        // `modulo` o `modulo100` (cien módulos en fila, para medir).
        let modulos: u32 = resto.parse().unwrap_or(1);
        for k in 0..modulos.max(1) {
            cargar_demo_modulo(doc, f64::from(k % 10) * 700.0, f64::from(k / 10) * 600.0);
        }
        return;
    }
    let cantidad: usize = valor.parse().unwrap_or(1);
    let ejes = [DVec3::X, DVec3::Y, DVec3::Z];
    let mut piezas = Vec::new();
    let mut agregar = |doc: &mut Documento, origen: DVec3, tam: [f64; 3], material: &str| {
        let id = doc.proyecto.reservar_id();
        if let Some(mut p) = Pieza::desde_caja(id, origen, ejes, tam, IdMaterial::from(material)) {
            p.nombre = format!("{} {}", t::NOMBRE_PIEZA, id.0);
            piezas.push(p);
        }
    };
    if cantidad <= 1 {
        // Mesa de 1200 × 700 × 750: cuatro patas de 70 × 70 y una tapa de 25 mm.
        for (x, y) in [(0.0, 0.0), (1130.0, 0.0), (0.0, 630.0), (1130.0, 630.0)] {
            agregar(doc, DVec3::new(x, y, 0.0), [70.0, 70.0, 725.0], "algarrobo");
        }
        agregar(
            doc,
            DVec3::new(0.0, 0.0, 725.0),
            [1200.0, 700.0, 25.0],
            "algarrobo",
        );
    } else {
        let lado = (cantidad as f64).sqrt().ceil() as usize;
        for i in 0..cantidad {
            let (x, y) = ((i % lado) as f64 * 700.0, (i / lado) as f64 * 500.0);
            // Mitad de placa y mitad de madera, para medir también la veta del modo
            // realista.
            let material = if i % 2 == 0 {
                "melamina"
            } else {
                "pino_elliottii_taeda"
            };
            agregar(doc, DVec3::new(x, y, 0.0), [600.0, 400.0, 18.0], material);
        }
    }
    doc.ejecutar(Comando::CrearPiezas(piezas), t::ACCION_PIEZA_NUEVA);
}

/// Módulo de 600 × 400 × 718: dos laterales, piso con tarugos, estante regulable sobre
/// soportes del sistema 32, techo con minifix y fondo en ranuras, con las medidas que
/// proponen los datos.
fn cargar_demo_modulo(doc: &mut Documento, x: f64, y: f64) {
    let ejes = [DVec3::X, DVec3::Y, DVec3::Z];
    // El fondo de 3 mm va metido 8 mm en ranuras de los laterales, el piso y el techo, a
    // 10 mm del borde de atrás; el estante es menos profundo para no tocarlo. Adelante, dos
    // puertas superpuestas (cada una cubre el canto de su lateral) y, abajo, el frente de
    // un cajón cuyos costados corren a 12,7 mm de los laterales (la luz de la corredera).
    let cajas: [(&str, [f64; 3], [f64; 3]); 11] = [
        ("Lateral izquierdo", [0.0, 0.0, 0.0], [18.0, 400.0, 700.0]),
        ("Lateral derecho", [582.0, 0.0, 0.0], [18.0, 400.0, 700.0]),
        ("Piso", [18.0, 0.0, 0.0], [564.0, 400.0, 18.0]),
        ("Estante", [18.0, 0.0, 340.0], [564.0, 380.0, 18.0]),
        ("Techo", [0.0, 0.0, 700.0], [600.0, 400.0, 18.0]),
        ("Fondo", [10.0, 387.0, 10.0], [580.0, 3.0, 698.0]),
        (
            "Puerta izquierda",
            [0.0, -18.0, 202.0],
            [299.0, 18.0, 516.0],
        ),
        (
            "Puerta derecha",
            [301.0, -18.0, 202.0],
            [299.0, 18.0, 516.0],
        ),
        ("Frente del cajón", [0.0, -18.0, 0.0], [600.0, 18.0, 200.0]),
        ("Costado izquierdo", [30.7, 0.0, 40.0], [18.0, 380.0, 150.0]),
        ("Costado derecho", [551.3, 0.0, 40.0], [18.0, 380.0, 150.0]),
    ];
    let mut piezas = Vec::new();
    let mut ids = Vec::new();
    for (nombre, origen, tam) in cajas {
        let id = doc.proyecto.reservar_id();
        let material = IdMaterial::from("melamina");
        let origen = DVec3::from(origen) + DVec3::new(x, y, 0.0);
        if let Some(mut p) = Pieza::desde_caja(id, origen, ejes, tam, material) {
            p.nombre = nombre.to_owned();
            piezas.push(p);
        }
        ids.push(id);
    }
    doc.ejecutar(Comando::CrearPiezas(piezas), t::ACCION_PIEZA_NUEVA);
    // Medidas de los datos con fuentes, para placas de melamina de 18.
    let melamina = PiezasDeLaUnion {
        espesor_base: 18.0,
        espesor_entrante: 18.0,
        material_base: TipoMaterial::Tablero,
        material_entrante: TipoMaterial::Tablero,
        largo_contacto: 0.0,
        cubre: 0.0,
        profundidad: 0.0,
    };
    // Las puertas, de 516 de alto, cubren los 18 mm del canto; los costados miden 380.
    let puerta = PiezasDeLaUnion {
        largo_contacto: 516.0,
        cubre: 18.0,
        ..melamina
    };
    let costado = PiezasDeLaUnion {
        largo_contacto: 380.0,
        ..melamina
    };
    let (Some(tarugos), Some(minifix), Some(sistema_32), Some(bisagras), Some(correderas)) = (
        doc.herrajes.propuesta(TipoUnion::Tarugos, &melamina),
        doc.herrajes.propuesta(TipoUnion::Minifix, &melamina),
        doc.herrajes.propuesta(TipoUnion::Sistema32, &melamina),
        doc.herrajes.propuesta(TipoUnion::Bisagras, &puerta),
        doc.herrajes.propuesta(TipoUnion::Correderas, &costado),
    ) else {
        return;
    };
    // Estante regulable: dos agujeros más arriba y abajo de cada soporte.
    let sistema_32 = match sistema_32 {
        nucleo::union::Parametros::Sistema32 {
            cantidad,
            margen,
            diametro,
            profundidad,
            largo_soporte,
            paso,
            ..
        } => nucleo::union::Parametros::Sistema32 {
            cantidad,
            margen,
            diametro,
            profundidad,
            largo_soporte,
            hilera: 2,
            paso,
        },
        otro => otro,
    };
    let ranura = nucleo::union::Parametros::Ranura { holgura: 0.0 };
    let cola = nucleo::union::Parametros::Encolado;
    let pares: [(usize, usize, &nucleo::union::Parametros); 16] = [
        (2, 0, &tarugos),
        (2, 1, &tarugos),
        (3, 0, &sistema_32),
        (3, 1, &sistema_32),
        (4, 0, &minifix),
        (4, 1, &minifix),
        (5, 0, &ranura),
        (5, 1, &ranura),
        (5, 2, &ranura),
        (5, 4, &ranura),
        (6, 0, &bisagras),
        (7, 1, &bisagras),
        (0, 9, &correderas),
        (1, 10, &correderas),
        (8, 9, &cola),
        (8, 10, &cola),
    ];
    let mut uniones = Vec::new();
    for (a, b, parametros) in pares {
        let (Some(&a), Some(&b)) = (ids.get(a), ids.get(b)) else {
            continue;
        };
        uniones.push(Union {
            id: doc.proyecto.reservar_id_union(),
            piezas: [a, b],
            parametros: parametros.clone(),
            posiciones: None,
        });
    }
    doc.ejecutar(Comando::CrearUniones(uniones), t::ACCION_PIEZA_NUEVA);
    // Tiradores en las puertas y el cajón, si los datos traen algún modelo.
    let frentes: Vec<IdPieza> = [6, 7, 8]
        .iter()
        .filter_map(|i| ids.get(*i).copied())
        .collect();
    doc.poner_tiradores(&frentes);
}

/// Dos módulos en esquina (el criterio de cierre de la Fase 5): el segundo, girado 90°, con
/// su frente mirando a −X y 22 mm a la derecha del primero. Al abrirse, la puerta derecha
/// del primero choca con el tirador de la puerta izquierda del segundo.
fn cargar_demo_esquina(doc: &mut Documento) {
    use nucleo::pieza::Movimiento;
    cargar_demo_modulo(doc, 0.0, 0.0);
    let antes: std::collections::BTreeSet<IdPieza> = doc.proyecto.piezas.keys().copied().collect();
    cargar_demo_modulo(doc, 0.0, 0.0);
    // Girado −90° alrededor del eje Z (el frente pasa de −Y a −X) y corrido: el frente
    // queda en x = 622 (a 22 mm del lateral del primero) y el módulo, de y = −640 a −40.
    let mut giro = Movimiento::rotacion(DVec3::ZERO, DVec3::Z, -std::f64::consts::FRAC_PI_2);
    giro.traslacion = DVec3::new(640.0, -40.0, 0.0);
    let movidas: Vec<Pieza> = doc
        .proyecto
        .piezas
        .values()
        .filter(|p| !antes.contains(&p.id))
        .map(|p| {
            let mut q = giro.aplicar(p);
            q.nombre = format!("{} {}", p.nombre, t::DEMO_SEGUNDO_MODULO);
            q
        })
        .collect();
    doc.ejecutar(Comando::ReemplazarPiezas(movidas), t::ACCION_PIEZA_NUEVA);
}

/// Cómoda alta y angosta de melamina de 18, de 500 × 450 × 1400, con cinco cajones de
/// frente superpuesto. Cada cajón: frente, dos costados con corredera (a 12,7 mm de los
/// laterales), trasera y piso, encolados entre sí. Sirve para el criterio de cierre de la
/// Fase 4: vacía no vuelca y con los cajones abiertos y carga, sí.
fn cargar_demo_comoda(doc: &mut Documento) {
    use nucleo::union::Parametros;
    let ejes = [DVec3::X, DVec3::Y, DVec3::Z];
    let mut cajas: Vec<(String, [f64; 3], [f64; 3])> = vec![
        (
            "Lateral izquierdo".into(),
            [0.0, 0.0, 0.0],
            [18.0, 450.0, 1400.0],
        ),
        (
            "Lateral derecho".into(),
            [482.0, 0.0, 0.0],
            [18.0, 450.0, 1400.0],
        ),
        ("Piso".into(), [18.0, 0.0, 0.0], [464.0, 450.0, 18.0]),
        ("Techo".into(), [18.0, 0.0, 1382.0], [464.0, 450.0, 18.0]),
        ("Fondo".into(), [0.0, 450.0, 0.0], [500.0, 3.0, 1400.0]),
    ];
    const CAJONES: usize = 5;
    for k in 0..CAJONES {
        let z = k as f64 * 280.0;
        let n = k + 1;
        cajas.extend([
            (
                format!("Frente {n}"),
                [0.0, -18.0, z + 1.0],
                [500.0, 18.0, 278.0],
            ),
            (
                format!("Costado izquierdo {n}"),
                [30.7, 0.0, z + 50.0],
                [18.0, 420.0, 180.0],
            ),
            (
                format!("Costado derecho {n}"),
                [451.3, 0.0, z + 50.0],
                [18.0, 420.0, 180.0],
            ),
            (
                format!("Trasera {n}"),
                [48.7, 402.0, z + 50.0],
                [402.6, 18.0, 180.0],
            ),
            (
                format!("Piso del cajón {n}"),
                [48.7, 0.0, z + 50.0],
                [402.6, 402.0, 12.0],
            ),
        ]);
    }
    let mut piezas = Vec::new();
    let mut ids = Vec::new();
    for (nombre, origen, tam) in cajas {
        let id = doc.proyecto.reservar_id();
        let material = IdMaterial::from("melamina");
        if let Some(mut p) = Pieza::desde_caja(id, DVec3::from(origen), ejes, tam, material) {
            p.nombre = nombre;
            piezas.push(p);
        }
        ids.push(id);
    }
    doc.ejecutar(Comando::CrearPiezas(piezas), t::ACCION_PIEZA_NUEVA);
    let melamina = PiezasDeLaUnion {
        espesor_base: 18.0,
        espesor_entrante: 18.0,
        material_base: TipoMaterial::Tablero,
        material_entrante: TipoMaterial::Tablero,
        largo_contacto: 0.0,
        cubre: 0.0,
        profundidad: 0.0,
    };
    let costado = PiezasDeLaUnion {
        largo_contacto: 420.0,
        ..melamina
    };
    let (Some(tarugos), Some(minifix), Some(correderas)) = (
        doc.herrajes.propuesta(TipoUnion::Tarugos, &melamina),
        doc.herrajes.propuesta(TipoUnion::Minifix, &melamina),
        doc.herrajes.propuesta(TipoUnion::Correderas, &costado),
    ) else {
        return;
    };
    let cola = Parametros::Encolado;
    let mut pares: Vec<(usize, usize, &Parametros)> = vec![
        (2, 0, &tarugos),
        (2, 1, &tarugos),
        (3, 0, &minifix),
        (3, 1, &minifix),
        (4, 0, &cola),
        (4, 1, &cola),
    ];
    for k in 0..CAJONES {
        let i = 5 + k * 5;
        let (frente, izq, der, trasera, piso) = (i, i + 1, i + 2, i + 3, i + 4);
        pares.extend([
            (frente, izq, &cola),
            (frente, der, &cola),
            (izq, trasera, &cola),
            (der, trasera, &cola),
            (izq, piso, &cola),
            (der, piso, &cola),
            (0, izq, &correderas),
            (1, der, &correderas),
        ]);
    }
    let mut uniones = Vec::new();
    for (a, b, parametros) in pares {
        let (Some(&a), Some(&b)) = (ids.get(a), ids.get(b)) else {
            continue;
        };
        uniones.push(Union {
            id: doc.proyecto.reservar_id_union(),
            piezas: [a, b],
            parametros: parametros.clone(),
            posiciones: None,
        });
    }
    doc.ejecutar(Comando::CrearUniones(uniones), t::ACCION_PIEZA_NUEVA);
    let frentes: Vec<IdPieza> = (0..CAJONES)
        .filter_map(|k| ids.get(5 + k * 5).copied())
        .collect();
    doc.poner_tiradores(&frentes);
}

/// Dos cajas de algarrobo de 400 × 250 × 120 con tablas de 18 (las esquinas
/// superpuestas, como se dibujan para estas uniones): una con colas de milano (ciegas
/// adelante, pasantes atrás) y otra con ingletes (simple, con lengüeta, con estaquillas) y
/// una esquina de dedos. Detrás, un marco de listones de 45 × 22 con horquillas.
fn cargar_demo_cajas(doc: &mut Documento) {
    use nucleo::union::Parametros;
    let ejes = [DVec3::X, DVec3::Y, DVec3::Z];
    let caja = |x: f64| -> [(&'static str, [f64; 3], [f64; 3]); 4] {
        [
            ("Frente", [x, 0.0, 0.0], [400.0, 18.0, 120.0]),
            ("Fondo", [x, 232.0, 0.0], [400.0, 18.0, 120.0]),
            ("Costado izquierdo", [x, 0.0, 0.0], [18.0, 250.0, 120.0]),
            (
                "Costado derecho",
                [x + 382.0, 0.0, 0.0],
                [18.0, 250.0, 120.0],
            ),
        ]
    };
    let marco: [(&str, [f64; 3], [f64; 3]); 4] = [
        ("Travesaño de abajo", [0.0, 400.0, 0.0], [500.0, 45.0, 22.0]),
        (
            "Travesaño de arriba",
            [0.0, 755.0, 0.0],
            [500.0, 45.0, 22.0],
        ),
        ("Larguero izquierdo", [0.0, 400.0, 0.0], [45.0, 400.0, 22.0]),
        ("Larguero derecho", [455.0, 400.0, 0.0], [45.0, 400.0, 22.0]),
    ];
    let mut piezas = Vec::new();
    let mut ids = Vec::new();
    for (nombre, origen, tam) in caja(0.0).into_iter().chain(caja(600.0)).chain(marco) {
        let id = doc.proyecto.reservar_id();
        let material = IdMaterial::from("algarrobo");
        if let Some(mut p) = Pieza::desde_caja(id, DVec3::from(origen), ejes, tam, material) {
            p.nombre = nombre.to_owned();
            piezas.push(p);
        }
        ids.push(id);
    }
    doc.ejecutar(Comando::CrearPiezas(piezas), t::ACCION_PIEZA_NUEVA);
    let tabla = PiezasDeLaUnion {
        espesor_base: 18.0,
        espesor_entrante: 18.0,
        material_base: TipoMaterial::MaderaDura,
        material_entrante: TipoMaterial::MaderaDura,
        largo_contacto: 120.0,
        cubre: 0.0,
        profundidad: 0.0,
    };
    let liston = PiezasDeLaUnion {
        espesor_base: 22.0,
        espesor_entrante: 22.0,
        largo_contacto: 45.0,
        ..tabla
    };
    let propuesta = |tipo, piezas| doc.herrajes.propuesta(tipo, piezas);
    let (
        Some(ciega),
        Some(pasante),
        Some(lengueta),
        Some(estaquillas),
        Some(dedos),
        Some(horquilla),
    ) = (
        propuesta(TipoUnion::ColaMilanoCiega, &tabla),
        propuesta(TipoUnion::ColaMilanoPasante, &tabla),
        propuesta(TipoUnion::IngleteLengueta, &tabla),
        propuesta(TipoUnion::IngleteEstaquillas, &tabla),
        propuesta(TipoUnion::UnionDedos, &tabla),
        propuesta(TipoUnion::Horquilla, &liston),
    )
    else {
        return;
    };
    // Como en un cajón: las colas en los costados y los pines en el frente y el fondo.
    let pares: [(usize, usize, &Parametros); 12] = [
        (2, 0, &ciega),
        (3, 0, &ciega),
        (2, 1, &pasante),
        (3, 1, &pasante),
        (6, 4, &Parametros::IngleteSimple),
        (7, 4, &lengueta),
        (6, 5, &estaquillas),
        (7, 5, &dedos),
        (10, 8, &horquilla),
        (11, 8, &horquilla),
        (10, 9, &horquilla),
        (11, 9, &horquilla),
    ];
    let mut uniones = Vec::new();
    for (a, b, parametros) in pares {
        let (Some(&a), Some(&b)) = (ids.get(a), ids.get(b)) else {
            continue;
        };
        uniones.push(Union {
            id: doc.proyecto.reservar_id_union(),
            piezas: [a, b],
            parametros: parametros.clone(),
            posiciones: None,
        });
    }
    doc.ejecutar(Comando::CrearUniones(uniones), t::ACCION_PIEZA_NUEVA);
}

fn leer_pref(cc: &eframe::CreationContext<'_>, clave: &str) -> Option<String> {
    cc.storage.and_then(|s| s.get_string(clave))
}

/// La disposición de la última vez, o la inicial (siempre la inicial en las corridas de
/// prueba, para que las capturas salgan iguales).
fn disposicion_inicial(
    storage: Option<&dyn eframe::Storage>,
    de_prueba: bool,
) -> DockState<Pestana> {
    storage
        .filter(|_| !de_prueba)
        .and_then(|s| s.get_string(CLAVE_DISPOSICION))
        .and_then(|json| disposicion::leer(&json))
        .unwrap_or_else(disposicion::inicial)
}

fn nombre_vista(vista: Vista) -> &'static str {
    match vista {
        Vista::Frontal => t::VISTA_FRONTAL,
        Vista::Posterior => t::VISTA_POSTERIOR,
        Vista::Izquierda => t::VISTA_IZQUIERDA,
        Vista::Derecha => t::VISTA_DERECHA,
        Vista::Superior => t::VISTA_SUPERIOR,
        Vista::Inferior => t::VISTA_INFERIOR,
        Vista::Isometrica => t::VISTA_ISOMETRICA,
    }
}

fn nombre_corto_vista(vista: Vista) -> &'static str {
    match vista {
        Vista::Frontal => t::VISTA_CORTA_FRONTAL,
        Vista::Posterior => t::VISTA_CORTA_POSTERIOR,
        Vista::Izquierda => t::VISTA_CORTA_IZQUIERDA,
        Vista::Derecha => t::VISTA_CORTA_DERECHA,
        Vista::Superior => t::VISTA_CORTA_SUPERIOR,
        Vista::Inferior => t::VISTA_CORTA_INFERIOR,
        Vista::Isometrica => t::VISTA_CORTA_ISOMETRICA,
    }
}

/// La barra de colores del mapa de tensión, con las marcas de los factores de seguridad.
fn leyenda_tension(ui: &mut egui::Ui, paradas: &[(f64, [u8; 3])], paleta: &Paleta) {
    const ANCHO: f32 = 220.0;
    const ALTO: f32 = 12.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ANCHO, ALTO + 14.0), egui::Sense::hover());
    let barra = egui::Rect::from_min_size(rect.min, egui::vec2(ANCHO, ALTO));
    let Some(&(maximo, _)) = paradas.last() else {
        return;
    };
    // La barra va de 0 a la última parada; un poco más, para que se vea el rojo.
    let fin = maximo * 1.15;
    let x = |r: f64| barra.min.x + (r / fin) as f32 * ANCHO;
    let painter = ui.painter();
    let mut malla = egui::Mesh::default();
    let mut tramo = |a: f64, ca: [u8; 3], b: f64, cb: [u8; 3]| {
        let i = malla.vertices.len() as u32;
        let col = |c: [u8; 3]| egui::Color32::from_rgb(c[0], c[1], c[2]);
        malla.colored_vertex(egui::pos2(x(a), barra.min.y), col(ca));
        malla.colored_vertex(egui::pos2(x(b), barra.min.y), col(cb));
        malla.colored_vertex(egui::pos2(x(b), barra.max.y), col(cb));
        malla.colored_vertex(egui::pos2(x(a), barra.max.y), col(ca));
        malla.add_triangle(i, i + 1, i + 2);
        malla.add_triangle(i, i + 2, i + 3);
    };
    for w in paradas.windows(2) {
        tramo(w[0].0, w[0].1, w[1].0, w[1].1);
    }
    let ultimo = paradas[paradas.len() - 1];
    tramo(ultimo.0, ultimo.1, fin, ultimo.1);
    painter.add(egui::Shape::mesh(malla));
    let marcas = [
        (paradas[0].0, t::SIM_LEYENDA_CERO, egui::Align2::LEFT_TOP),
        (paradas[2].0, t::SIM_LEYENDA_FS3, egui::Align2::CENTER_TOP),
        (maximo, t::SIM_LEYENDA_FS2, egui::Align2::CENTER_TOP),
    ];
    for (r, texto, alinear) in marcas {
        let px = x(r);
        painter.line_segment(
            [
                egui::pos2(px, barra.min.y),
                egui::pos2(px, barra.max.y + 2.0),
            ],
            egui::Stroke::new(1.0, paleta.texto),
        );
        painter.text(
            egui::pos2(px, barra.max.y + 2.0),
            alinear,
            texto,
            egui::FontId::proportional(11.0),
            paleta.texto_tenue,
        );
    }
}

/// Dibuja el contenido de cada pestaña.
struct VisorDePestanas<'a> {
    paleta: &'a Paleta,
    visor: &'a mut Visor,
    doc: &'a mut Documento,
    herramienta: &'a mut Herramienta,
    paneles: &'a mut EstadoPaneles,
    simulador: &'a Simulador,
    frame: &'a eframe::Frame,
}

impl TabViewer for VisorDePestanas<'_> {
    type Tab = Pestana;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        egui::Id::unique(("pestana", *tab))
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        tab.nombre().into()
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        match tab {
            Pestana::Visor => {
                self.visor
                    .ui(ui, self.frame, self.paleta, self.doc, self.herramienta);
            }
            Pestana::Propiedades => {
                paneles::propiedades::ui(ui, self.doc, self.paleta, &mut self.paneles.propiedades)
            }
            Pestana::Arbol => {
                paneles::arbol::ui(ui, self.doc, self.paleta, &mut self.paneles.arbol);
            }
            Pestana::Materiales => {
                paneles::materiales::ui(ui, self.doc, self.paleta, &mut self.paneles.materiales)
            }
            Pestana::Uniones => {
                paneles::uniones::ui(
                    ui,
                    self.doc,
                    self.paleta,
                    &mut self.paneles.uniones,
                    self.simulador.uniones(),
                );
            }
            Pestana::Simulacion => {
                paneles::simulacion::ui(
                    ui,
                    self.doc,
                    self.paleta,
                    &mut self.paneles.simulacion,
                    self.simulador,
                );
            }
            Pestana::Etiquetas => {
                paneles::etiquetas::ui(ui, self.doc, self.paleta, &mut self.paneles.etiquetas);
            }
            Pestana::Armado => {
                paneles::armado::ui(ui, self.doc, self.paleta, &mut self.paneles.armado);
            }
            Pestana::Despiece => {
                paneles::despiece::ui(
                    ui,
                    self.doc,
                    self.paleta,
                    &mut self.paneles.despiece,
                    self.frame,
                );
            }
        }
    }

    fn is_closeable(&self, tab: &Self::Tab) -> bool {
        // Las cerradas vuelven desde Ver → Paneles.
        tab.se_cierra()
    }

    fn allowed_in_windows(&self, tab: &mut Self::Tab) -> bool {
        // El visor siempre queda en la ventana principal.
        *tab != Pestana::Visor
    }

    fn clear_background(&self, tab: &Self::Tab) -> bool {
        *tab != Pestana::Visor
    }

    fn scroll_bars(&self, tab: &Self::Tab) -> [bool; 2] {
        // El visor no se desplaza; el despiece tiene su propio desplazamiento.
        if matches!(tab, Pestana::Visor | Pestana::Despiece) {
            [false, false]
        } else {
            [false, true]
        }
    }
}

/// Nombre estable de la calidad para las preferencias. No traducir.
fn clave_calidad(c: render::Calidad) -> &'static str {
    match c {
        render::Calidad::Baja => "baja",
        render::Calidad::Media => "media",
        render::Calidad::Alta => "alta",
    }
}

fn calidad_desde_clave(clave: &str) -> Option<render::Calidad> {
    match clave {
        "baja" => Some(render::Calidad::Baja),
        "media" => Some(render::Calidad::Media),
        "alta" => Some(render::Calidad::Alta),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn documento_con_datos() -> Documento {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.herrajes = DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        doc.insumos = nucleo::insumos::Insumos::incluidos().unwrap_or_else(|e| panic!("{e}"));
        doc.datos_simulacion = nucleo::datos_simulacion::DatosSimulacion::incluidos()
            .unwrap_or_else(|e| panic!("{e}"));
        doc
    }

    /// El módulo de demostración (minifix, tarugos, bisagras, correderas): el despiece
    /// junta los laterales (en espejo), las puertas y los costados, y el informe se
    /// exporta a PDF y CSV.
    #[test]
    fn despiece_de_la_mesa_de_demo() {
        let mut doc = documento_con_datos();
        cargar_demo(&mut doc);
        let (d, c) = crate::informe_despiece::calcular(&doc);
        assert!(!d.filas.is_empty());
        // Todo sale de alguna tabla comercial y los datos de insumos están completos.
        assert!(c.no_entran.is_empty());
        assert!(!c.maderas.is_empty());
        assert!(d.faltan.is_empty() && c.faltan.is_empty());
        let informe = crate::informe_despiece::informe(&doc, &d, &c);
        if let Some(dir) = std::env::var_os("GARLOPA_MUESTRAS") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(
                dir.join("despiece_mesa.csv"),
                exportar::csv::informe_a_csv(&informe),
            )
            .ok();
        }
    }

    #[test]
    fn despiece_del_modulo_de_demo() {
        let mut doc = documento_con_datos();
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        let (d, c) = crate::informe_despiece::calcular(&doc);
        // 11 piezas en 8 filas: laterales, puertas y costados van de a dos.
        assert_eq!(d.filas.len(), 8);
        let laterales = d
            .filas
            .iter()
            .find(|f| f.nombres.iter().any(|n| n == "Lateral izquierdo"))
            .unwrap_or_else(|| panic!("no están los laterales"));
        assert_eq!(laterales.cantidad(), 2);
        assert_eq!(laterales.en_espejo, 1);
        // Herrajes: 4 bisagras, 2 correderas, 4 minifix (perno y excéntrica).
        let cantidad = |f: &dyn Fn(&nucleo::compras::ClaseHerraje) -> bool| -> u32 {
            c.herrajes
                .iter()
                .filter(|i| f(&i.clase))
                .map(|i| i.cantidad)
                .sum()
        };
        use nucleo::compras::ClaseHerraje as H;
        assert_eq!(cantidad(&|h| matches!(h, H::Bisagra { .. })), 4);
        assert_eq!(cantidad(&|h| matches!(h, H::Corredera { .. })), 2);
        assert_eq!(cantidad(&|h| matches!(h, H::Excentrica { .. })), 4);
        let informe = crate::informe_despiece::informe(&doc, &d, &c);
        let pdf = exportar::pdf::informe_a_pdf(&informe).unwrap_or_else(|e| panic!("{e}"));
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(!exportar::csv::informe_a_csv(&informe).is_empty());
        if let Some(dir) = std::env::var_os("GARLOPA_MUESTRAS") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join("despiece_modulo.pdf"), &pdf).ok();
            std::fs::write(
                dir.join("despiece_modulo.csv"),
                exportar::csv::informe_a_csv(&informe),
            )
            .ok();
        }
    }

    /// Los planos del módulo: el rótulo lleva el material y la fecha, las vistas tienen
    /// líneas ocultas (los agujeros de los tarugos y los minifix) y ejes, y el PDF se arma.
    #[test]
    fn planos_del_modulo_de_demo() {
        let mut doc = documento_con_datos();
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        let mut planos = doc.proyecto.planos.clone();
        planos.rotulo.alumno = "Juana Pérez".into();
        let rotulo = crate::dialogo_planos::valores_rotulo(&doc, &planos);
        assert!(!rotulo["material"].is_empty());
        assert_eq!(rotulo["titulo"], doc.nombre_visible());
        let dibujo = nucleo::dibujo::Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        for formato in ["A3", "A4"] {
            planos.formato = formato.into();
            let armado = exportar::planos::armar(
                &exportar::planos::EntradaPlanos {
                    proyecto: &doc.proyecto,
                    dibujo: &dibujo,
                    planos: &planos,
                    rotulo: rotulo.clone(),
                    por_pieza: Some(exportar::planos::PorPieza {
                        fichas: crate::informe_despiece::fichas_planos(&doc),
                        textos: crate::informe_despiece::textos_lamina(),
                    }),
                },
                &medidor,
            )
            .unwrap_or_else(|e| panic!("{e}"));
            assert!(!armado.no_entra);
            // La del conjunto y una por fila del despiece (8).
            assert_eq!(armado.laminas.len(), 9);
            let l = &armado.laminas[0];
            use exportar::lamina::TipoLinea;
            assert!(l.trazos.iter().any(|t| t.tipo == TipoLinea::Oculta));
            assert!(l.trazos.iter().any(|t| t.tipo == TipoLinea::Eje));
            let pdf = exportar::planos::laminas_a_pdf(&armado.laminas, &dibujo, "Módulo", &medidor)
                .unwrap_or_else(|e| panic!("{e}"));
            assert!(pdf.starts_with(b"%PDF-"));
            // Las vistas en DXF, a tamaño real: el ancho del módulo (600) mide 600.
            let dxf = exportar::dxf::lamina_a_dxf(l, &dibujo, armado.escala.0)
                .unwrap_or_else(|e| panic!("{e}"));
            let d = ::dxf::Drawing::load(&mut std::io::Cursor::new(&dxf))
                .unwrap_or_else(|e| panic!("{e}"));
            for capa in ["VISIBLE", "OCULTA", "EJES", "COTAS", "MARCO", "TEXTOS"] {
                assert!(d.layers().any(|c| c.name == capa), "falta la capa {capa}");
            }
            assert!(d.entities().any(|e| matches!(&e.specific,
                ::dxf::entities::EntityType::Text(t) if t.value == "600")));
            if let Some(dir) = std::env::var_os("GARLOPA_MUESTRAS") {
                let dir = std::path::PathBuf::from(dir);
                std::fs::write(dir.join(format!("planos_modulo_{formato}.pdf")), &pdf).ok();
                std::fs::write(dir.join(format!("vistas_modulo_{formato}.dxf")), &dxf).ok();
            }
        }
    }

    /// Los DXF de las piezas del módulo (uno por fila del despiece) y el modelo en STL y
    /// OBJ: los archivos se escriben y el DXF se vuelve a leer.
    #[test]
    fn exportar_piezas_y_modelo_del_modulo() {
        let mut doc = documento_con_datos();
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        let dir = std::env::var_os("GARLOPA_MUESTRAS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::env::temp_dir().join(format!("garlopa_{}", std::process::id()))
            });
        let carpeta = dir.join("piezas_dxf");
        std::fs::create_dir_all(&carpeta).unwrap_or_else(|e| panic!("{e}"));
        let fichas = crate::informe_despiece::fichas_planos(&doc);
        let piezas: Vec<_> = fichas.iter().map(|f| (f.pieza, f.titulo.clone())).collect();
        let aviso = crate::exportaciones::escribir_piezas_dxf(&doc.proyecto, &piezas, &carpeta)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(aviso.starts_with("8 "), "{aviso}");
        let lateral = carpeta.join("01 Lateral izquierdo, Lateral derecho.dxf");
        let d = ::dxf::Drawing::load_file(&lateral).unwrap_or_else(|e| panic!("{e}"));
        // Las 24 perforaciones de los soportes de estante, en la cara A (la pieza se da
        // vuelta: en el modelo están en la cara de adentro, la de abajo).
        assert!(d.layers().any(|c| c.name == "CARA_A_AGUJERO_D5_P8"));
        let aspecto = std::collections::HashMap::new();
        for (formato, archivo) in [
            (crate::exportaciones::Modelo::Stl, "modulo.stl"),
            (crate::exportaciones::Modelo::Obj, "modulo.obj"),
        ] {
            let ruta = dir.join(archivo);
            crate::exportaciones::escribir_modelo(&doc.proyecto, &aspecto, &ruta, formato)
                .unwrap_or_else(|e| panic!("{e}"));
            assert!(std::fs::metadata(&ruta).is_ok_and(|m| m.len() > 1000));
        }
        assert!(dir.join("modulo.mtl").exists());
        // Las bisagras de la puerta y los tarugos van en el OBJ, como objetos aparte.
        let obj = std::fs::read_to_string(dir.join("modulo.obj")).unwrap_or_default();
        let objetos = |nombre: &str| {
            obj.lines()
                .filter(|l| l.starts_with(&format!("o {nombre}")))
                .count()
        };
        assert!(objetos("Bisagra_de_cazoleta") >= 2);
        assert!(objetos("Tarugo_de_madera") > 0);
        if std::env::var_os("GARLOPA_MUESTRAS").is_none() {
            std::fs::remove_dir_all(&dir).ok();
        }
    }

    /// El estante del módulo de demostración (564 × 380 × 18 de melamina, sobre soportes
    /// del sistema 32 en los laterales) con 20 kg: los laterales son sus apoyos, la luz es
    /// el largo del estante y da un resultado con semáforo. Con 200 kg pasa a rojo.
    #[test]
    fn flexion_del_estante_del_modulo() {
        let mut doc = documento_con_datos();
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        let estante = doc
            .proyecto
            .piezas
            .values()
            .find(|p| p.nombre == "Estante")
            .map(|p| p.id)
            .unwrap_or_else(|| panic!("el módulo tiene un estante"));
        let mut carga = nucleo::Carga {
            id: doc.proyecto.reservar_id_carga(),
            pieza: estante,
            tipo: nucleo::TipoCarga::Distribuida { kg: 20.0 },
            sostenida: true,
            nombre: String::new(),
        };
        assert!(doc.ejecutar(Comando::CrearCargas(vec![carga.clone()]), "cargar"));
        let calcular = |doc: &Documento| {
            let r =
                simulacion::flexion::flexion(&doc.proyecto, &crate::simulador::propiedades(doc));
            assert_eq!(r.len(), 1);
            r.into_iter()
                .next()
                .map(|r| r.resultado)
                .unwrap_or_else(|| panic!("hay un resultado"))
                .unwrap_or_else(|e| panic!("{e:?}"))
        };
        let c = calcular(&doc);
        assert!((c.luz - 564.0).abs() < 1.0, "luz {}", c.luz);
        assert!(c.flecha > 0.0 && c.factor_seguridad.is_some());
        let texto = t::explicacion_flexion("Estante", &c);
        assert!(texto.starts_with("«Estante» flexa"), "{texto}");

        carga.tipo = nucleo::TipoCarga::Distribuida { kg: 200.0 };
        assert!(doc.ejecutar(Comando::ReemplazarCargas(vec![carga]), "cambiar"));
        let c = calcular(&doc);
        assert_eq!(c.semaforo, simulacion::flexion::Semaforo::Rojo);
        // Borrar el estante se lleva su carga en el mismo paso.
        doc.seleccionar([estante], false);
        doc.borrar_seleccion();
        assert!(doc.proyecto.cargas.is_empty());
    }

    /// Modo Probar y tiradores en el módulo: con un modelo de tirador (inventado para el
    /// test, no está en los datos), cada puerta lleva el suyo cerca del canto libre y el
    /// cajón al centro; «Abrir todo» abre las dos puertas y el cajón, y «Cerrar todo» los
    /// vuelve a su lugar.
    /// El módulo con 20 kg en el estante (melamina de 680 kg/m³, con fuente):
    /// - Estante de 564 × 380 × 18: pesa 0,00385776 m³ × 680 = 2,623 kg. Cada lado
    ///   sostiene la mitad de 22,623 kg: 110,97 N. Dos soportes por lado aguantan
    ///   2 × 196,2 = 392,4 N (Häfele): usa el 28 %, verde.
    /// - Puerta de 299 × 18 × 516: 1,888 kg = 18,53 N (el tirador no se pesa). Con 2
    ///   bisagras Blum admite 6,8 kg = 66,71 N: verde.
    /// - Cajón (frente de 600 × 18 × 200 y dos costados de 18 × 380 × 150): 2,864 kg =
    ///   28,10 N, la mitad en cada corredera; el par aguanta 45,5 kg (Accuride), cada una
    ///   223,18 N: verde.
    ///
    /// Las demás uniones (tarugos del piso, minifix del techo, ranuras del fondo y el frente
    /// encolado) no sostienen nada.
    #[test]
    fn el_modulo_cargado_tiene_semaforo_en_sus_uniones() {
        use simulacion::flexion::Semaforo;
        use simulacion::uniones::{Estado, uniones};
        let mut doc = documento_con_datos();
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        let estante = doc
            .proyecto
            .piezas
            .values()
            .find(|p| p.nombre == "Estante")
            .map(|p| p.id)
            .unwrap_or_else(|| panic!("estante"));
        let carga = nucleo::Carga {
            id: doc.proyecto.reservar_id_carga(),
            pieza: estante,
            tipo: nucleo::TipoCarga::Distribuida { kg: 20.0 },
            sostenida: true,
            nombre: String::new(),
        };
        doc.proyecto.cargas.insert(carga.id, carga);
        let flexion =
            simulacion::flexion::flexion(&doc.proyecto, &crate::simulador::propiedades(&doc));
        let moviles = simulacion::cinematica::moviles(&doc.proyecto);
        let datos = crate::simulador::datos_uniones(&doc, &crate::simulador::datos_vuelco(&doc));
        let r = uniones(&doc.proyecto, &flexion, &moviles, &datos);
        assert_eq!(r.len(), doc.proyecto.uniones.len());
        let g = simulacion::flexion::GRAVEDAD;
        let esperado = |tipo: TipoUnion| match tipo {
            TipoUnion::Sistema32 => Some((22.6232768 * g / 2.0, 2.0 * 196.2)),
            TipoUnion::Bisagras => Some((0.299 * 0.018 * 0.516 * 680.0 * g, 6.8 * g)),
            TipoUnion::Correderas => Some((
                (0.6 * 0.018 * 0.2 + 2.0 * 0.018 * 0.38 * 0.15) * 680.0 * g / 2.0,
                45.5 * g / 2.0,
            )),
            _ => None,
        };
        for u in &r {
            match (esperado(u.tipo), u.estado) {
                (
                    Some((fuerza, capacidad)),
                    Estado::Calculada {
                        capacidad_n,
                        semaforo,
                        ..
                    },
                ) => {
                    assert!(
                        (u.fuerza_n - fuerza).abs() < 1e-3,
                        "{:?}: {}",
                        u.tipo,
                        u.fuerza_n
                    );
                    assert!((capacidad_n - capacidad).abs() < 1e-6, "{:?}", u.tipo);
                    assert_eq!(semaforo, Semaforo::Verde);
                }
                (None, Estado::SinCarga) => {}
                otro => panic!("{:?}: {otro:?}", u.tipo),
            }
        }
    }

    #[test]
    fn el_modulo_lleva_tiradores_y_se_abre_todo() {
        use nucleo::herrajes::ModeloTirador;
        use nucleo::material::Dato;
        let mut doc = documento_con_datos();
        let mm = |v: f64| Dato {
            valor: Some(v),
            ..Dato::default()
        };
        doc.herrajes.tiradores = vec![ModeloTirador {
            id: "prueba".into(),
            nombre: "Prueba".into(),
            tipo: nucleo::TipoTirador::Barra,
            entre_agujeros_mm: mm(128.0),
            largo_mm: mm(148.0),
            sobresale_mm: mm(35.0),
            diametro_mm: mm(12.0),
            fuente_general: String::new(),
        }];
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        doc.actualizar_moviles();
        assert_eq!(doc.moviles().moviles.len(), 3, "{:?}", doc.moviles());
        assert_eq!(doc.proyecto.tiradores.len(), 3);
        let en_modelo = |doc: &Documento, nombre: &str| {
            let p = doc
                .proyecto
                .piezas
                .values()
                .find(|p| p.nombre == nombre)
                .unwrap_or_else(|| panic!("{nombre}"));
            let t = doc
                .proyecto
                .tiradores_de(p.id)
                .next()
                .unwrap_or_else(|| panic!("tirador de {nombre}"));
            (
                p.transformacion.aplicar(t.centro),
                p.transformacion.rotacion * t.direccion,
            )
        };
        // Puerta izquierda (x de 0 a 299, bisagras a la izquierda): canto libre en 299,
        // tirador vertical en x = 249, a media altura (202 + 258 = 460), en la cara de afuera.
        let (c, d) = en_modelo(&doc, "Puerta izquierda");
        assert!(c.distance(DVec3::new(249.0, -18.0, 460.0)) < 1e-6, "{c}");
        assert!(d.z.abs() > 0.999);
        // Puerta derecha (x de 301 a 600): canto libre en 301, tirador en 351.
        let (c, _) = en_modelo(&doc, "Puerta derecha");
        assert!((c.x - 351.0).abs() < 1e-6, "{c}");
        // Cajón: al centro del frente, horizontal.
        let (c, d) = en_modelo(&doc, "Frente del cajón");
        assert!(c.distance(DVec3::new(300.0, -18.0, 100.0)) < 1e-6, "{c}");
        assert!(d.z.abs() < 1e-9);

        doc.abrir_todo();
        let abiertas = doc.piezas_abiertas();
        assert_eq!(
            abiertas.len(),
            5,
            "dos puertas y el cajón (frente y costados)"
        );
        let frente = abiertas
            .iter()
            .find(|p| p.nombre == "Frente del cajón")
            .unwrap_or_else(|| panic!("frente"));
        assert!(frente.transformacion.aplicar(DVec3::ZERO).y < -18.0 - 100.0);
        let modelo = doc.modelo();
        doc.cerrar_todo();
        assert!(!doc.hay_abiertos() && doc.piezas_abiertas().is_empty());
        assert_eq!(doc.modelo(), modelo, "abrir no cambia el modelo");
    }

    /// Con una puerta abierta, el mouse elige lo que estaba detrás de ella (la puerta se
    /// elige donde se ve, abierta).
    #[test]
    fn con_la_puerta_abierta_se_elige_lo_de_atras() {
        use geometria::picking::{self, MallasPiezas, Rayo};
        let mut doc = documento_con_datos();
        cargar_demo_modulo(&mut doc, 0.0, 0.0);
        doc.actualizar_moviles();
        let nombre = |doc: &Documento| {
            // De frente, a la altura de la puerta izquierda (x = 150, z = 460).
            let rayo = Rayo::nuevo(DVec3::new(150.0, -2000.0, 460.0), DVec3::Y);
            picking::pieza_bajo_rayo(&rayo, doc.piezas_elegibles(), &MallasPiezas::new())
                .and_then(|(id, _)| doc.proyecto.pieza(id))
                .map(|p| p.nombre.clone())
        };
        assert_eq!(nombre(&doc).as_deref(), Some("Puerta izquierda"));
        doc.abrir_todo();
        let detras = nombre(&doc);
        assert!(
            detras.as_deref().is_some_and(|n| n != "Puerta izquierda"),
            "{detras:?}"
        );
        doc.cerrar_todo();
        assert_eq!(nombre(&doc).as_deref(), Some("Puerta izquierda"));
    }

    /// El criterio de cierre de la Fase 5 (choques): en la esquina, los frentes de los dos
    /// módulos se encuentran. Al abrirse, la puerta derecha del primero choca, con su
    /// tirador, con la puerta izquierda del segundo (y al revés), y cada cajón con el
    /// tirador del cajón vecino. Abierta hasta el choque, lo que choca queda en rojo.
    #[test]
    fn en_la_esquina_chocan_los_tiradores() {
        use simulacion::choques::{Cosa, barrido};
        let mut doc = documento_con_datos();
        cargar_demo_esquina(&mut doc);
        assert!(
            !doc.proyecto.tiradores.is_empty(),
            "los datos traen tiradores"
        );
        doc.actualizar_moviles();
        assert_eq!(doc.moviles().moviles.len(), 6);
        let choques = barrido(&doc.proyecto, doc.moviles());
        let mensajes: Vec<String> = choques.iter().map(|c| doc.mensaje_choque(c)).collect();
        for m in &mensajes {
            eprintln!("{m}");
        }
        assert_eq!(choques.len(), 4, "{mensajes:?}");
        // Cada choque es de un tirador (propio o del vecino).
        for c in &choques {
            let tirador = |v: &[Cosa]| v.iter().any(|x| matches!(x, Cosa::Tirador(_)));
            assert!(tirador(&c.propias) || tirador(&c.contra), "{c:?}");
        }
        let puerta = choques
            .iter()
            .zip(&mensajes)
            .find(|(_, m)| {
                m.starts_with("El tirador de Puerta derecha choca con Puerta izquierda (módulo 2)")
            })
            .map(|(c, _)| c.clone())
            .unwrap_or_else(|| panic!("{mensajes:?}"));
        // A mano (vista de arriba): la puerta gira alrededor de (600, −18). Su tirador está
        // a 249 ± 6 mm del eje y sobresale 35 (achicado: de 243,25 a 254,75 y hasta 34,75).
        // Girada θ, la esquina del tirador más cerca del eje y más afuera está en
        // x = 600 − 243,25 cos θ + 34,75 sen θ. La cara de la puerta del módulo 2 está en
        // x = 622 (622,25 achicada): se tocan a θ = 87,07°.
        assert!(
            puerta.valor >= 87.07 - 1e-6 && puerta.valor <= 87.07 + 0.1,
            "{}",
            puerta.valor
        );
        assert!(
            mensajes.iter().any(|m| m
                .starts_with("Frente del cajón choca con tirador de Frente del cajón (módulo 2)")),
            "{mensajes:?}"
        );
        // Abierta hasta ahí, la puerta del vecino y el tirador se ven en rojo.
        doc.abrir(puerta.movil, puerta.fraccion);
        let rojas = doc.chocando();
        assert!(
            puerta.propias.iter().all(|x| rojas.contains(x)),
            "{rojas:?}"
        );
        assert!(puerta.contra.iter().all(|x| rojas.contains(x)), "{rojas:?}");
    }

    /// El criterio de cierre de la Fase 4: la cómoda alta y angosta vacía no vuelca; con
    /// los cajones abiertos y la carga del ensayo, vuelca; con el anclaje, no.
    #[test]
    fn la_comoda_vuelca_con_los_cajones_abiertos_y_se_ancla() {
        use simulacion::vuelco::{Escenarios, Estado, vuelco};
        let mut doc = documento_con_datos();
        cargar_demo_comoda(&mut doc);
        for u in doc.proyecto.uniones.values() {
            let estado = geometria::uniones::calcular_en(u, &doc.proyecto).estado;
            assert_eq!(estado, geometria::uniones::Estado::Bien, "{:?}", u.piezas);
        }
        let datos = crate::simulador::datos_vuelco(&doc);
        let calcular = |doc: &Documento, e: Escenarios| {
            vuelco(&doc.proyecto, &datos, e).unwrap_or_else(|e| panic!("{e:?}"))
        };
        let vacia = calcular(&doc, Escenarios::default());
        assert_eq!(vacia.estado, Estado::NoVuelca, "{vacia:?}");
        assert!(vacia.avisos.is_empty(), "{:?}", vacia.avisos);
        let abiertos = Escenarios {
            abiertos: true,
            ..Escenarios::default()
        };
        let r = calcular(&doc, abiertos);
        assert_eq!(r.moviles.len(), 5, "cinco cajones");
        eprintln!(
            "cajones abiertos: margen {:.1} mm, masa {:.1} kg",
            r.margen, r.masa_kg
        );
        let con_carga = Escenarios {
            carga_cajon: true,
            ..abiertos
        };
        let r = calcular(&doc, con_carga);
        assert_eq!(r.estado, Estado::Vuelca);
        assert!(r.carga_cajon.is_some());
        let texto = t::explicacion_vuelco(&r, con_carga);
        assert!(
            texto.contains("vuelca") && texto.contains("Anclalo"),
            "{texto}"
        );

        assert!(crate::paneles::simulacion::agregar_anclaje(&mut doc));
        assert_eq!(calcular(&doc, con_carga).estado, Estado::Anclado);
        doc.deshacer();
        assert_eq!(calcular(&doc, con_carga).estado, Estado::Vuelca);
    }

    /// Para medir (no corre con `cargo test`): los planos de 50 módulos (550 piezas).
    /// `cargo test --release -p garlopa medir_planos -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn medir_planos_de_50_modulos() {
        let mut doc = documento_con_datos();
        for k in 0..50_u32 {
            cargar_demo_modulo(
                &mut doc,
                f64::from(k % 10) * 700.0,
                f64::from(k / 10) * 600.0,
            );
        }
        let planos = doc.proyecto.planos.clone();
        let dibujo = nucleo::dibujo::Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let inicio = std::time::Instant::now();
        let armado = exportar::planos::armar(
            &exportar::planos::EntradaPlanos {
                proyecto: &doc.proyecto,
                dibujo: &dibujo,
                planos: &planos,
                rotulo: std::collections::HashMap::new(),
                por_pieza: None,
            },
            &medidor,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        println!(
            "{} piezas: {:?}, {} trazos",
            doc.proyecto.piezas.len(),
            inicio.elapsed(),
            armado.laminas[0].trazos.len()
        );
    }
}
