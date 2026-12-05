//! Todos los textos de la interfaz, en un único lugar.
//!
//! Nada de cadenas visibles sueltas en el resto del código: así, el día que se traduzca la
//! app, alcanza con reemplazar este módulo (o cargarlo desde un archivo).

pub const NOMBRE_APP: &str = "Garlopa";
pub const TITULO_VENTANA: &str = "Garlopa: diseño de muebles";

// --- Menús ---
pub const MENU_ARCHIVO: &str = "Archivo";
pub const MENU_EDITAR: &str = "Editar";
pub const MENU_HERRAMIENTAS: &str = "Herramientas";
pub const MENU_VER: &str = "Ver";
pub const MENU_AYUDA: &str = "Ayuda";

pub const ARCHIVO_NUEVO: &str = "Nuevo";
pub const ARCHIVO_ABRIR: &str = "Abrir…";
pub const ARCHIVO_GUARDAR: &str = "Guardar";
pub const ARCHIVO_GUARDAR_COMO: &str = "Guardar como…";
pub const ARCHIVO_SALIR: &str = "Salir";

pub const EDITAR_DESHACER: &str = "Deshacer";
pub const EDITAR_REHACER: &str = "Rehacer";
pub const EDITAR_BORRAR: &str = "Borrar";
pub const EDITAR_SELECCIONAR_TODO: &str = "Seleccionar todo";
pub const EDITAR_DESELECCIONAR: &str = "Deseleccionar";

pub const VER_TEMA: &str = "Tema";
pub const VER_VISTAS: &str = "Vistas";
pub const VER_PERSPECTIVA: &str = "Perspectiva";
pub const VER_ZOOM_TODO: &str = "Zoom a todo";
pub const VER_ZOOM_SELECCION: &str = "Zoom a la selección";
pub const VER_RENDIMIENTO: &str = "Rendimiento";

// --- Vistas de cámara ---
pub const VISTA_FRONTAL: &str = "Frontal";
pub const VISTA_POSTERIOR: &str = "Posterior";
pub const VISTA_IZQUIERDA: &str = "Izquierda";
pub const VISTA_DERECHA: &str = "Derecha";
pub const VISTA_SUPERIOR: &str = "Superior";
pub const VISTA_INFERIOR: &str = "Inferior";
pub const VISTA_ISOMETRICA: &str = "Isométrica";
// Rótulos cortos para la barra de herramientas (hasta que haya íconos).
pub const VISTA_CORTA_FRONTAL: &str = "Fr";
pub const VISTA_CORTA_POSTERIOR: &str = "Po";
pub const VISTA_CORTA_IZQUIERDA: &str = "Iz";
pub const VISTA_CORTA_DERECHA: &str = "De";
pub const VISTA_CORTA_SUPERIOR: &str = "Su";
pub const VISTA_CORTA_INFERIOR: &str = "In";
pub const VISTA_CORTA_ISOMETRICA: &str = "Iso";
pub const PROYECCION_PERSPECTIVA: &str = "Perspectiva";
pub const PROYECCION_ORTOGRAFICA: &str = "Ortográfica";
pub const AYUDA_PROYECCION: &str = "Alternar entre perspectiva y ortográfica";

// --- Panel de rendimiento (F12) ---
pub const REND_FPS: &str = "FPS";
pub const REND_CUADRO: &str = "Tiempo por cuadro";
pub const REND_RENDER_3D: &str = "Render 3D (CPU)";
pub const REND_ESCENA: &str = "Armar escena (CPU)";
pub const REND_PIEZAS: &str = "Piezas";
pub const REND_RESOLUCION: &str = "Resolución del visor";
pub const REND_ANTIALIASING: &str = "Antialiasing";
pub const REND_PLACA: &str = "Placa de video";
pub const REND_BACKEND: &str = "Backend";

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
pub const ATAJO_ZOOM_TODO: &str = "Shift+Z";
pub const ATAJO_RENDIMIENTO: &str = "F12";
pub const ATAJO_BORRAR: &str = "Supr";
pub const ATAJO_SELECCIONAR_TODO: &str = "Ctrl+A";
pub const ATAJO_ESC: &str = "Esc";
pub const ATAJO_SELECCIONAR: &str = "Espacio";
pub const ATAJO_PIEZA_NUEVA: &str = "P";

// --- Pestañas ---
pub const PESTANA_VISOR: &str = "Visor 3D";
pub const PESTANA_PROPIEDADES: &str = "Propiedades";
pub const PESTANA_ARBOL: &str = "Árbol de piezas";
pub const PESTANA_MATERIALES: &str = "Materiales";

pub const PROPIEDADES_VACIO: &str = "Seleccioná una pieza para ver y editar sus propiedades.";
pub const ARBOL_VACIO: &str = "Todavía no hay piezas en el proyecto.";
pub const MATERIALES_VACIO: &str = "La ficha y la comparación de materiales llegan en la próxima entrega. Por ahora, el material de las piezas nuevas se elige en la barra de herramientas.";

// --- Barra de herramientas ---
pub const HERRAMIENTAS_VISTAS: &str = "Vistas:";
pub const HERRAMIENTAS_MATERIAL: &str = "Material:";

// --- Barra de estado ---
pub const ESTADO_HERRAMIENTA: &str = "Herramienta:";
pub const ESTADO_MEDIDAS: &str = "Medidas:";
pub const AYUDA_CAJA_MEDIDAS: &str = "Caja de medidas: escribí un valor (sin hacer clic acá) y apretá Enter. \
Varios valores van separados con punto y coma: 600;400. Se aceptan mm, cm, m y pulgadas (\").";

// --- Herramientas ---
pub const HERRAMIENTA_SELECCIONAR: &str = "Seleccionar";
pub const HERRAMIENTA_PIEZA_NUEVA: &str = "Pieza nueva";
pub const HERRAMIENTA_PIEZA_CON_MEDIDAS: &str = "Pieza con medidas…";
pub const INSTRUCCION_SELECCIONAR: &str = "Clic en una pieza para seleccionarla. Ctrl o Shift + clic suma o saca. \
Arrastrá a la derecha para una ventana o a la izquierda para un cruce.";
pub const INSTRUCCION_VENTANA: &str =
    "Ventana: se seleccionan las piezas que queden enteras adentro.";
pub const INSTRUCCION_CRUCE: &str = "Cruce: se selecciona todo lo que toque el rectángulo.";
pub const INSTRUCCION_PIEZA_ESQUINA: &str =
    "Clic en la primera esquina, sobre el piso o sobre la cara de otra pieza.";
pub const INSTRUCCION_PIEZA_OPUESTA: &str =
    "Clic en la esquina opuesta, o escribí largo;ancho y Enter. Esc cancela.";
pub const INSTRUCCION_PIEZA_ESPESOR: &str =
    "Mové el mouse para darle espesor y hacé clic, o escribí el espesor y Enter.";
pub const MEDIDAS_LARGO_ANCHO: &str = "Largo; ancho:";
pub const MEDIDAS_ESPESOR: &str = "Espesor:";
pub const NOMBRE_PIEZA: &str = "Pieza";

// --- Acciones (lo que aparece en Editar → Deshacer) ---
pub const ACCION_PIEZA_NUEVA: &str = "Pieza nueva";
pub const ACCION_BORRAR: &str = "Borrar";

// --- Mensajes de la barra de estado ---
pub const MENSAJE_DESHECHO: &str = "Deshecho:";
pub const MENSAJE_REHECHO: &str = "Rehecho:";
pub const MENSAJE_NADA_PARA_DESHACER: &str = "No hay nada para deshacer.";
pub const MENSAJE_NADA_PARA_REHACER: &str = "No hay nada para rehacer.";
pub const MENSAJE_NADA_SELECCIONADO: &str = "No hay nada seleccionado.";
pub const MENSAJE_PIEZA_CREADA: &str = "Pieza creada:";
pub const MENSAJE_RECTANGULO_VACIO: &str =
    "El rectángulo no tiene superficie: mové el mouse o escribí largo;ancho.";
pub const MENSAJE_ESPESOR_VACIO: &str =
    "Falta el espesor: mové el mouse o escribilo y apretá Enter.";
pub const MENSAJE_PRIMERO_ESQUINA: &str =
    "Primero hacé clic en la primera esquina; después podés escribir las medidas.";
pub const MENSAJE_MEDIDA_SIN_HERRAMIENTA: &str =
    "Para escribir medidas, elegí una herramienta (por ejemplo Pieza nueva, P).";

// --- Medidas ---
pub const MEDIDA_LARGO: &str = "Largo";
pub const MEDIDA_ANCHO: &str = "Ancho";
pub const MEDIDA_ESPESOR: &str = "Espesor";
pub const UNIDAD_MM: &str = " mm";
pub const PROPIEDAD_MATERIAL: &str = "Material";
pub const AYUDA_DIALOGO_PIEZA: &str =
    "La pieza se crea acostada en el piso, al lado de las que ya hay.";

// --- Categorías de materiales ---
pub const CATEGORIA_DURA: &str = "MADERAS DURAS";
pub const CATEGORIA_SEMIDURA: &str = "MADERAS SEMIDURAS";
pub const CATEGORIA_BLANDA: &str = "MADERAS BLANDAS";
pub const CATEGORIA_TABLERO: &str = "TABLEROS";

// --- Acerca de ---
pub const ACERCA_DE_DESCRIPCION: &str = "App gratuita y de código abierto para diseñar muebles de carpintería, pensada para escuelas técnicas.";
pub const ACERCA_DE_VERSION: &str = "Versión";
pub const BOTON_CERRAR: &str = "Cerrar";
pub const BOTON_CREAR: &str = "Crear";
pub const BOTON_CANCELAR: &str = "Cancelar";

// --- Errores ---
pub const ERROR_ARRANQUE: &str = "Garlopa no pudo arrancar.";
pub const ERROR_ARRANQUE_AYUDA: &str = "Puede ser un problema con la placa de video o sus controladores. \
Probá actualizar los controladores de video. Si sigue fallando, abrí Garlopa con la variable \
WGPU_BACKEND=gl para usar el modo de compatibilidad.";
pub const ERROR_DETALLE: &str = "Detalle técnico:";
pub const ERROR_VISOR_SIN_GPU: &str = "No se pudo usar la placa de video para el visor 3D.";
pub const ERROR_CATALOGO: &str = "No se pudo cargar el catálogo de materiales:";
pub const ERROR_COMANDO: &str = "No se pudo hacer el cambio:";
pub const ERROR_MEDIDA: &str = "No entendí la medida:";
pub const ERROR_MEDIDA_VACIA: &str = "falta un valor.";
pub const ERROR_MEDIDA_NO_NUMERO: &str = "no es un número:";
pub const ERROR_MEDIDA_UNIDAD: &str = "la unidad no se reconoce (usá mm, cm, m o \"):";
pub const ERROR_MEDIDA_CANTIDAD: &str =
    "la cantidad tiene que ser un número entero mayor que cero.";
pub const ERROR_MEDIDA_ARREGLO_SIN_COPIA: &str =
    "x4 y /4 sirven para repetir copias, con la herramienta Mover.";
pub const ERROR_MEDIDA_LARGO_ANCHO: &str =
    "Escribí largo y ancho separados con punto y coma, por ejemplo 600;400.";
pub const ERROR_MEDIDA_ESPESOR: &str = "Escribí un solo valor: el espesor, por ejemplo 18.";
pub const ERROR_MEDIDAS_INVALIDAS: &str = "Las medidas tienen que ser mayores que cero.";
