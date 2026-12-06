//! Un informe de tablas (despiece, lista de compras) listo para escribir en CSV o PDF.
//!
//! La app lo arma con los textos de su módulo de cadenas y los números ya formateados
//! (con coma decimal); este crate solo lo escribe.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Alineacion {
    #[default]
    Izquierda,
    Derecha,
    Centro,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Columna {
    pub titulo: String,
    /// Ancho relativo en el PDF (los anchos se reparten en proporción).
    pub peso: f32,
    pub alineacion: Alineacion,
}

impl Columna {
    pub fn new(titulo: impl Into<String>, peso: f32, alineacion: Alineacion) -> Self {
        Self {
            titulo: titulo.into(),
            peso,
            alineacion,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seccion {
    pub titulo: String,
    pub columnas: Vec<Columna>,
    /// Cada fila tiene una celda por columna (las que falten quedan vacías).
    pub filas: Vec<Vec<String>>,
    /// Aclaraciones al pie de la tabla.
    pub notas: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Informe {
    pub titulo: String,
    /// Líneas debajo del título (proyecto, fecha…).
    pub encabezado: Vec<String>,
    pub secciones: Vec<Seccion>,
    /// Pie de cada página del PDF: `{pagina}` y `{total}` se reemplazan por los números.
    pub pie: String,
}
