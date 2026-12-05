//! Todos los textos de la interfaz, en un único lugar.
//!
//! Nada de cadenas visibles sueltas en el resto del código: así, el día que se traduzca la
//! app, alcanza con reemplazar este módulo (o cargarlo desde un archivo).

pub const NOMBRE_APP: &str = "Garlopa";
pub const TITULO_VENTANA: &str = "Garlopa: diseño de muebles";

// --- Menús ---
pub const MENU_ARCHIVO: &str = "Archivo";
pub const MENU_EDITAR: &str = "Editar";
pub const MENU_VER: &str = "Ver";
pub const MENU_AYUDA: &str = "Ayuda";

pub const ARCHIVO_NUEVO: &str = "Nuevo";
pub const ARCHIVO_ABRIR: &str = "Abrir…";
pub const ARCHIVO_GUARDAR: &str = "Guardar";
pub const ARCHIVO_GUARDAR_COMO: &str = "Guardar como…";
pub const ARCHIVO_SALIR: &str = "Salir";

pub const EDITAR_DESHACER: &str = "Deshacer";
pub const EDITAR_REHACER: &str = "Rehacer";

pub const VER_TEMA: &str = "Tema";
pub const VER_PROXIMAMENTE: &str = "Vistas y cámara (próximamente)";

// --- Temas ---
pub const TEMA_OSCURO: &str = "Oscuro";
pub const TEMA_CLARO_SKETCHUP: &str = "Claro (tipo SketchUp)";

pub const AYUDA_ACERCA_DE: &str = "Acerca de Garlopa";

// --- Atajos que se muestran en los menús ---
pub const ATAJO_NUEVO: &str = "Ctrl+N";
pub const ATAJO_ABRIR: &str = "Ctrl+O";
pub const ATAJO_GUARDAR: &str = "Ctrl+S";
pub const ATAJO_DESHACER: &str = "Ctrl+Z";
pub const ATAJO_REHACER: &str = "Ctrl+Y";

// --- Pestañas ---
pub const PESTANA_VISOR: &str = "Visor 3D";
pub const PESTANA_PROPIEDADES: &str = "Propiedades";
pub const PESTANA_ARBOL: &str = "Árbol de piezas";
pub const PESTANA_MATERIALES: &str = "Materiales";

pub const PROPIEDADES_VACIO: &str = "Seleccioná una pieza para ver y editar sus propiedades.";
pub const ARBOL_VACIO: &str = "Todavía no hay piezas en el proyecto.";
pub const MATERIALES_VACIO: &str = "El catálogo de maderas y tableros llega en la Fase 1.";

// --- Barra de herramientas ---
pub const HERRAMIENTAS_VACIO: &str = "Las herramientas de modelado llegan en la Fase 1.";

// --- Barra de estado ---
pub const ESTADO_HERRAMIENTA: &str = "Herramienta:";
pub const HERRAMIENTA_NINGUNA: &str = "ninguna";
pub const ESTADO_INSTRUCCION_INICIAL: &str = "Bienvenido a Garlopa.";
pub const ESTADO_MEDIDAS: &str = "Medidas:";

// --- Acerca de ---
pub const ACERCA_DE_DESCRIPCION: &str = "App gratuita y de código abierto para diseñar muebles de carpintería, pensada para escuelas técnicas.";
pub const ACERCA_DE_VERSION: &str = "Versión";
pub const BOTON_CERRAR: &str = "Cerrar";

// --- Errores ---
pub const ERROR_ARRANQUE: &str = "Garlopa no pudo arrancar.";
pub const ERROR_ARRANQUE_AYUDA: &str = "Puede ser un problema con la placa de video o sus controladores. \
Probá actualizar los controladores de video. Si sigue fallando, abrí Garlopa con la variable \
WGPU_BACKEND=gl para usar el modo de compatibilidad.";
pub const ERROR_DETALLE: &str = "Detalle técnico:";
