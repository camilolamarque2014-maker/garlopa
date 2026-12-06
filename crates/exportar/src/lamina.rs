//! Una lámina de planos como dibujo en 2D, en milímetros de papel (origen abajo a la
//! izquierda, `y` hacia arriba): trazos con su tipo de línea, textos y flechas. Se arma
//! una vez y se escribe en PDF (o se muestra en la vista previa de la app) sin volver a
//! calcular nada.

use glam::DVec2;
use nucleo::dibujo::Dibujo;

/// Tipos de línea de IRAM 4502 que usa la app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TipoLinea {
    /// Contornos y aristas visibles: continua gruesa.
    Visible,
    /// Aristas ocultas: de trazos, fina.
    Oculta,
    /// Ejes: trazo largo y punto, fina.
    Eje,
    /// Líneas de cota, auxiliares y divisiones del rótulo: continua fina.
    Cota,
    /// Recuadro de la lámina y contorno del rótulo.
    Marco,
}

impl TipoLinea {
    pub const TODOS: [TipoLinea; 5] = [
        TipoLinea::Marco,
        TipoLinea::Visible,
        TipoLinea::Oculta,
        TipoLinea::Eje,
        TipoLinea::Cota,
    ];

    fn id(self) -> &'static str {
        match self {
            TipoLinea::Visible => "visible",
            TipoLinea::Oculta => "oculta",
            TipoLinea::Eje => "eje",
            TipoLinea::Cota => "cota",
            TipoLinea::Marco => "marco",
        }
    }
}

/// Espesor y patrón (trazo, espacio, …) de un tipo de línea, en mm de papel.
#[derive(Clone, Debug, PartialEq)]
pub struct EstiloLinea {
    pub espesor: f64,
    pub patron: Vec<f64>,
}

/// El estilo de un tipo de línea según los datos de dibujo. Si falta el espesor, 0,25 mm
/// (la línea fina de la serie), y continua.
pub fn estilo(dibujo: &Dibujo, tipo: TipoLinea) -> EstiloLinea {
    let linea = dibujo.linea(tipo.id());
    EstiloLinea {
        espesor: linea
            .and_then(|l| l.espesor_mm.valor_o_centro())
            .unwrap_or(0.25),
        patron: linea
            .map(|l| l.patron_mm.valores.clone())
            .unwrap_or_default(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trazo {
    pub a: DVec2,
    pub b: DVec2,
    pub tipo: TipoLinea,
}

/// Dónde está el punto de un texto respecto del texto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alineacion {
    /// El punto es la esquina de abajo a la izquierda (sobre la línea de base).
    AbajoIzquierda,
    /// El punto es el medio de la línea de base.
    AbajoCentro,
    /// El punto es el centro del texto (a lo ancho y a media altura de las mayúsculas).
    Centro,
    /// El punto es la esquina de arriba a la izquierda (a la altura de las mayúsculas).
    ArribaIzquierda,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Texto {
    pub punto: DVec2,
    /// Altura de las mayúsculas, en mm (la de IRAM 4503).
    pub alto: f64,
    pub texto: String,
    pub alineacion: Alineacion,
    /// Giro en grados, contra las agujas del reloj (90: se lee de abajo hacia arriba).
    pub angulo: f64,
}

/// Una lámina lista para escribir.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lamina {
    /// Tamaño de la hoja, en mm.
    pub ancho: f64,
    pub alto: f64,
    pub trazos: Vec<Trazo>,
    pub textos: Vec<Texto>,
    /// Triángulos llenos (las flechas de cota).
    pub rellenos: Vec<[DVec2; 3]>,
}

impl Lamina {
    pub fn trazo(&mut self, a: DVec2, b: DVec2, tipo: TipoLinea) {
        self.trazos.push(Trazo { a, b, tipo });
    }

    pub fn rectangulo(&mut self, min: DVec2, max: DVec2, tipo: TipoLinea) {
        let (a, b, c, d) = (min, DVec2::new(max.x, min.y), max, DVec2::new(min.x, max.y));
        self.trazo(a, b, tipo);
        self.trazo(b, c, tipo);
        self.trazo(c, d, tipo);
        self.trazo(d, a, tipo);
    }

    pub fn texto(&mut self, punto: DVec2, alto: f64, texto: &str, alineacion: Alineacion) {
        self.texto_girado(punto, alto, texto, alineacion, 0.0);
    }

    pub fn texto_girado(
        &mut self,
        punto: DVec2,
        alto: f64,
        texto: &str,
        alineacion: Alineacion,
        angulo: f64,
    ) {
        if texto.trim().is_empty() {
            return;
        }
        self.textos.push(Texto {
            punto,
            alto,
            texto: texto.to_owned(),
            alineacion,
            angulo,
        });
    }

    /// Una circunferencia como polígono de `lados` lados.
    pub fn circulo(&mut self, centro: DVec2, radio: f64, lados: u32, tipo: TipoLinea) {
        let n = lados.max(8);
        let punto = |k: u32| {
            let a = std::f64::consts::TAU * f64::from(k) / f64::from(n);
            centro + DVec2::new(a.cos(), a.sin()) * radio
        };
        for k in 0..n {
            self.trazo(punto(k), punto(k + 1), tipo);
        }
    }
}
