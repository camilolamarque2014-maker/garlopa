//! La escena para Blender: `escena.json` con las mallas, los materiales de madera, la
//! cámara y las opciones del render, y el script `garlopa_blender.py` que la arma en
//! Blender (y, si se pide, la renderiza con Cycles). Ver ESPECIFICACION 7.4.1.
//!
//! - **Mallas en milímetros, en los ejes de cada pieza** (X largo, Y ancho, Z espesor),
//!   con la posición y la rotación de la pieza aparte. Así las coordenadas de objeto de
//!   Blender son las mismas que usa el modo realista para dibujar la veta, y la veta queda
//!   orientada igual. En Blender cada objeto lleva escala 0,001 (la escena queda en metros).
//! - **Z hacia arriba**, como Garlopa y como Blender: no hay que girar nada.
//! - **Colores en sRGB** (como en los JSON de maderas); el script los pasa a lineal.
//!
//! El script es el mismo para renderizar en segundo plano y para abrir la escena a mano:
//! `blender --background --python garlopa_blender.py -- escena.json render salida.png`, o
//! desde Blender (Scripting → Abrir → Ejecutar), que busca `escena.json` al lado.

use std::path::Path;

use serde::Serialize;

/// El script de Blender (Python, con `bpy`).
pub const SCRIPT: &str = include_str!("garlopa_blender.py");
pub const NOMBRE_SCRIPT: &str = "garlopa_blender.py";
pub const NOMBRE_ESCENA: &str = "escena.json";
pub const NOMBRE_LEEME: &str = "LEEME.txt";

/// Lo que se exporta.
#[derive(Clone, Debug, Serialize)]
pub struct Escena {
    pub objetos: Vec<Objeto>,
    pub camara: Camara,
    pub opciones: Opciones,
}

/// Una pieza o un herraje.
#[derive(Clone, Debug, Serialize)]
pub struct Objeto {
    pub nombre: String,
    /// Vértices en mm, en los ejes del objeto, de corrido (x, y, z, x, y, z…).
    pub vertices: Vec<f32>,
    /// Índices de los triángulos, de a tres.
    pub triangulos: Vec<u32>,
    /// Posición en mm.
    pub posicion: [f64; 3],
    /// Rotación como cuaternión (x, y, z, w).
    pub rotacion: [f64; 4],
    pub material: Material,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Material {
    /// Madera maciza con veta (datos del catálogo, como el modo realista).
    Madera {
        nombre: String,
        /// sRGB.
        color_base: [u8; 3],
        color_veta: [u8; 3],
        escala_veta_mm: f64,
        /// La veta corre a lo largo de Y local (si no, de X local).
        a_lo_ancho: bool,
        /// `recta`, `entrelazada`, `ondulada` o `jaspeada`.
        figura: String,
        /// Para que cada pieza tenga su dibujo.
        semilla: u8,
    },
    /// Un color parejo: tableros, piezas sin veta, con color de identificación, herrajes.
    Liso {
        nombre: String,
        color: [u8; 3],
        metal: bool,
    },
}

/// La cámara del visor.
#[derive(Clone, Debug, Serialize)]
pub struct Camara {
    /// Posición del ojo, en mm.
    pub ojo: [f64; 3],
    /// Hacia dónde mira y qué es arriba (unitarios).
    pub adelante: [f64; 3],
    pub arriba: [f64; 3],
    pub perspectiva: bool,
    /// Ángulo de visión vertical, en radianes (perspectiva).
    pub fov_vertical: f64,
    /// Alto visible en mm (ortográfica).
    pub alto_visible: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fondo {
    Blanco,
    Gris,
    /// Fondo transparente: el piso solo recibe las sombras.
    Transparente,
}

#[derive(Clone, Debug, Serialize)]
pub struct Opciones {
    pub ancho: u32,
    pub alto: u32,
    /// Muestras de Cycles por píxel: más, menos granulado y más lento.
    pub muestras: u32,
    pub fondo: Fondo,
}

impl Escena {
    pub fn a_json(&self) -> String {
        // Sin sangría: con cientos de piezas, el archivo queda mucho más chico.
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_owned())
    }

    /// Escribe `escena.json`, el script y un `LEEME.txt` en `carpeta` (que se crea).
    pub fn escribir_carpeta(&self, carpeta: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(carpeta)?;
        std::fs::write(carpeta.join(NOMBRE_ESCENA), self.a_json())?;
        std::fs::write(carpeta.join(NOMBRE_SCRIPT), SCRIPT)?;
        std::fs::write(carpeta.join(NOMBRE_LEEME), LEEME)?;
        Ok(())
    }
}

/// Lee el PNG que devuelve Blender: (ancho, alto, píxeles RGBA de 8 bits).
pub fn leer_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decodificador = png::Decoder::new(std::io::Cursor::new(bytes));
    decodificador.set_transformations(png::Transformations::normalize_to_color8());
    let mut lector = decodificador.read_info().map_err(|e| e.to_string())?;
    let tamano = lector
        .output_buffer_size()
        .ok_or_else(|| "imagen demasiado grande".to_owned())?;
    let mut datos = vec![0; tamano];
    let info = lector.next_frame(&mut datos).map_err(|e| e.to_string())?;
    datos.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => datos,
        png::ColorType::Rgb => datos
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => datos
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[g, a]| [g, g, g, a])
            .collect(),
        png::ColorType::Grayscale => datos.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("PNG con paleta".to_owned()),
    };
    Ok((info.width, info.height, rgba))
}

const LEEME: &str = "\
Escena de Garlopa para Blender
==============================

Para abrirla y retocarla:
1. Abrí Blender (blender.org, gratis; anda la 3.6 o más nueva).
2. Andá a la pestaña «Scripting», tocá «Abrir» (Open) y elegí garlopa_blender.py, que
   está en esta carpeta.
3. Tocá el botón ▶ («Ejecutar script» / Run Script). Se arma la escena: las piezas con
   su madera, el piso, la luz y la cámara como estaba en Garlopa.
4. Para la imagen: F12 (Render → Render Image). Las opciones (tamaño, muestras) ya
   quedan puestas.

Desde una terminal, para renderizar sin abrir la ventana:
  blender --background --python garlopa_blender.py -- escena.json render imagen.png

Las medidas quedan en metros. Cada pieza se llama como en Garlopa.
";

#[cfg(test)]
mod tests {
    use super::*;

    fn escena() -> Escena {
        Escena {
            objetos: vec![Objeto {
                nombre: "Tapa".into(),
                vertices: vec![0.0, 0.0, 0.0, 800.0, 0.0, 0.0, 0.0, 400.0, 0.0],
                triangulos: vec![0, 1, 2],
                posicion: [0.0, 0.0, 720.0],
                rotacion: [0.0, 0.0, 0.0, 1.0],
                material: Material::Madera {
                    nombre: "Pino".into(),
                    color_base: [200, 160, 110],
                    color_veta: [150, 110, 70],
                    escala_veta_mm: 4.0,
                    a_lo_ancho: false,
                    figura: "recta".into(),
                    semilla: 7,
                },
            }],
            camara: Camara {
                ojo: [-2000.0, -2000.0, 1500.0],
                adelante: [0.6, 0.6, -0.5],
                arriba: [0.0, 0.0, 1.0],
                perspectiva: true,
                fov_vertical: 0.61,
                alto_visible: 1500.0,
            },
            opciones: Opciones {
                ancho: 1280,
                alto: 720,
                muestras: 64,
                fondo: Fondo::Transparente,
            },
        }
    }

    /// El JSON tiene las claves que lee el script.
    #[test]
    fn json_con_lo_que_lee_el_script() {
        let json = escena().a_json();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
        assert_eq!(v["objetos"][0]["material"]["tipo"], "madera");
        assert_eq!(v["objetos"][0]["material"]["figura"], "recta");
        assert_eq!(
            v["objetos"][0]["triangulos"].as_array().map(Vec::len),
            Some(3)
        );
        assert_eq!(v["camara"]["perspectiva"], true);
        assert_eq!(v["opciones"]["fondo"], "transparente");
        for clave in [
            "\"objetos\"",
            "\"vertices\"",
            "\"posicion\"",
            "\"rotacion\"",
            "\"color_base\"",
            "\"color_veta\"",
            "\"escala_veta_mm\"",
            "\"a_lo_ancho\"",
            "\"semilla\"",
            "\"ojo\"",
            "\"adelante\"",
            "\"arriba\"",
            "\"fov_vertical\"",
            "\"alto_visible\"",
            "\"muestras\"",
        ] {
            assert!(json.contains(clave), "falta {clave}");
            // Y el script la usa (en el script, las claves van entre comillas dobles).
            assert!(SCRIPT.contains(clave), "el script no lee {clave}");
        }
    }

    #[test]
    fn escribe_la_carpeta() {
        let dir = std::env::temp_dir().join(format!("garlopa_blender_{}", std::process::id()));
        escena()
            .escribir_carpeta(&dir)
            .unwrap_or_else(|e| panic!("{e}"));
        for n in [NOMBRE_ESCENA, NOMBRE_SCRIPT, NOMBRE_LEEME] {
            assert!(dir.join(n).is_file(), "falta {n}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
