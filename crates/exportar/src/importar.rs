//! Leer OBJ y STL para usarlos como referencia (ESPECIFICACION 10). Solo importa la
//! geometría: triángulos, sin unidades (el usuario dice en qué están), materiales ni
//! texturas. Los dos formatos son simples y públicos; se leen acá, sin dependencias.
//!
//! - STL binario: 80 bytes de encabezado, la cantidad de triángulos (u32) y 50 bytes por
//!   triángulo (normal y tres vértices en f32, y 2 bytes de atributos).
//! - STL de texto: `facet … outer loop / vertex x y z ×3 / endloop / endfacet`.
//! - OBJ: `v x y z` (vértices) y `f a b c …` (caras, índices desde 1, negativos desde el
//!   final, con `/` para textura y normal). Las caras de más de tres lados se abren en
//!   abanico.

use nucleo::referencia::MallaReferencia;

/// Un triángulo leído, en las unidades del archivo.
pub type Triangulo = [[f64; 3]; 3];

/// Más que esto ya no es una referencia para calcar, y la PC de referencia (4 GB, UHD 620)
/// sufre: cada triángulo se dibuja de las dos caras (el archivo no garantiza el sentido de
/// los vértices), unos 360 bytes por triángulo en el visor.
pub const MAX_TRIANGULOS: usize = 300_000;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ErrorImportar {
    #[error("no tiene ningún triángulo")]
    Vacio,
    #[error(
        "tiene más de {MAX_TRIANGULOS} triángulos, demasiados para una referencia (simplificalo antes, por ejemplo con «Decimate» en Blender)"
    )]
    Grande,
    #[error("el STL está incompleto o dañado")]
    StlDañado,
    #[error("la línea {0} del OBJ está dañada")]
    ObjDañado(usize),
    #[error("no es un OBJ ni un STL")]
    Formato,
}

/// Lee un OBJ o un STL según la extensión (`obj` o `stl`, sin importar mayúsculas).
pub fn leer(extension: &str, bytes: &[u8]) -> Result<Vec<Triangulo>, ErrorImportar> {
    let t = match extension.to_ascii_lowercase().as_str() {
        "stl" => leer_stl(bytes)?,
        "obj" => leer_obj(&String::from_utf8_lossy(bytes))?,
        _ => return Err(ErrorImportar::Formato),
    };
    if t.is_empty() {
        return Err(ErrorImportar::Vacio);
    }
    Ok(t)
}

pub fn leer_stl(bytes: &[u8]) -> Result<Vec<Triangulo>, ErrorImportar> {
    // Binario si el tamaño cierra con la cantidad declarada (hay binarios que empiezan
    // con «solid», así que eso solo no alcanza).
    if bytes.len() >= 84 {
        let n = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if n.checked_mul(50).and_then(|b| b.checked_add(84)) == Some(bytes.len()) {
            if n > MAX_TRIANGULOS {
                return Err(ErrorImportar::Grande);
            }
            return Ok(bytes[84..]
                .as_chunks::<50>()
                .0
                .iter()
                .map(|c| {
                    let f = |i: usize| {
                        let o = 12 + i * 4;
                        f64::from(f32::from_le_bytes([c[o], c[o + 1], c[o + 2], c[o + 3]]))
                    };
                    [[f(0), f(1), f(2)], [f(3), f(4), f(5)], [f(6), f(7), f(8)]]
                })
                .collect());
        }
    }
    let texto = String::from_utf8_lossy(bytes);
    if !texto.trim_start().starts_with("solid") {
        return Err(ErrorImportar::StlDañado);
    }
    let mut vertices = Vec::new();
    for linea in texto.lines() {
        let mut partes = linea.split_whitespace();
        if partes.next() == Some("vertex") {
            let v: Vec<f64> = partes.filter_map(|s| s.parse().ok()).collect();
            if v.len() != 3 {
                return Err(ErrorImportar::StlDañado);
            }
            vertices.push([v[0], v[1], v[2]]);
        }
    }
    if vertices.len() % 3 != 0 {
        return Err(ErrorImportar::StlDañado);
    }
    if vertices.len() / 3 > MAX_TRIANGULOS {
        return Err(ErrorImportar::Grande);
    }
    Ok(vertices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| [c[0], c[1], c[2]])
        .collect())
}

pub fn leer_obj(texto: &str) -> Result<Vec<Triangulo>, ErrorImportar> {
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut triangulos = Vec::new();
    for (n, linea) in texto.lines().enumerate() {
        let dañada = || ErrorImportar::ObjDañado(n + 1);
        let mut partes = linea.split_whitespace();
        match partes.next() {
            Some("v") => {
                let v: Vec<f64> = partes
                    .take(3)
                    .map(|s| s.parse().map_err(|_| dañada()))
                    .collect::<Result<_, _>>()?;
                if v.len() != 3 {
                    return Err(dañada());
                }
                vertices.push([v[0], v[1], v[2]]);
            }
            Some("f") => {
                let cara: Vec<[f64; 3]> = partes
                    .map(|s| {
                        let i: i64 = s
                            .split('/')
                            .next()
                            .and_then(|i| i.parse().ok())
                            .ok_or_else(dañada)?;
                        let k = if i < 0 {
                            vertices.len() as i64 + i
                        } else {
                            i - 1
                        };
                        usize::try_from(k)
                            .ok()
                            .and_then(|k| vertices.get(k))
                            .copied()
                            .ok_or_else(dañada)
                    })
                    .collect::<Result<_, _>>()?;
                if cara.len() < 3 {
                    return Err(dañada());
                }
                for i in 1..cara.len() - 1 {
                    triangulos.push([cara[0], cara[i], cara[i + 1]]);
                }
                if triangulos.len() > MAX_TRIANGULOS {
                    return Err(ErrorImportar::Grande);
                }
            }
            _ => {}
        }
    }
    Ok(triangulos)
}

/// La malla de una referencia como STL binario (así se guarda dentro del `.garlopa`).
pub fn a_stl(malla: &MallaReferencia) -> Vec<u8> {
    let mut b = Vec::with_capacity(84 + 50 * malla.triangulos.len());
    b.extend_from_slice(&[0u8; 80]);
    b.extend_from_slice(&(malla.triangulos.len() as u32).to_le_bytes());
    for t in &malla.triangulos {
        // La normal va en cero: los lectores la calculan con el orden de los vértices.
        b.extend_from_slice(&[0u8; 12]);
        for v in t {
            for c in v {
                b.extend_from_slice(&c.to_le_bytes());
            }
        }
        b.extend_from_slice(&[0u8; 2]);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un cuadrado de 2 × 2 en OBJ, con índices con barras y uno negativo: dos
    /// triángulos en abanico desde el primer vértice.
    #[test]
    fn obj_con_un_cuadrado() {
        let obj =
            "# cuadrado\nv 0 0 0\nv 2 0 0\nv 2 2 0\nv 0 2 0\nvn 0 0 1\nf 1/1/1 2/2/1 3//1 -1\n";
        let t = leer("OBJ", obj.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(t.len(), 2);
        assert_eq!(t[0], [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0]]);
        assert_eq!(t[1], [[0.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]]);
        assert_eq!(
            leer_obj("v 0 0 0\nf 1 2 3\n"),
            Err(ErrorImportar::ObjDañado(2))
        );
    }

    #[test]
    fn stl_de_texto() {
        let stl = "solid prueba\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\n\
                   vertex 0 1 0\nendloop\nendfacet\nendsolid prueba\n";
        let t = leer("stl", stl.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(t, vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]]);
        assert_eq!(
            leer("stl", b"solid vacio\nendsolid\n"),
            Err(ErrorImportar::Vacio)
        );
    }

    /// Lo que escribe `a_stl` se vuelve a leer igual (binario, aunque el encabezado
    /// empezara con «solid»).
    #[test]
    fn stl_binario_ida_y_vuelta() {
        let t = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 5.0, 2.5]];
        let m = MallaReferencia::nueva(&[t], 1.0, false).unwrap_or_else(|| panic!("malla"));
        let mut bytes = a_stl(&m);
        assert_eq!(bytes.len(), 84 + 50);
        bytes[..5].copy_from_slice(b"solid");
        assert_eq!(leer_stl(&bytes), Ok(vec![t]));
        // Cortado ya no cierra como binario; y como texto no tiene ningún triángulo.
        assert!(leer("stl", &bytes[..100]).is_err());
        assert_eq!(leer_stl(&bytes[1..]), Err(ErrorImportar::StlDañado));
    }
}
