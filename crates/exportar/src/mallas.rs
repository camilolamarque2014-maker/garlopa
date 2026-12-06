//! STL y OBJ (con su MTL) de las piezas, con las mallas cortadas por las uniones.
//!
//! Los dos formatos son simples y se escriben a mano.
//! - **STL:** en milímetros y con Z hacia arriba, como lo esperan los programas para
//!   imprimir en 3D. Blender lo toma en metros: hay que importarlo con escala 0,001.
//! - **OBJ:** en metros y con Y hacia arriba, como lo leen Blender y casi todos los
//!   programas de 3D. El modelo (x, y, z) en mm pasa a (x, z, −y) / 1000.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use geometria::Malla;
use glam::DVec3;
use nucleo::Pieza;

/// Una pieza con su malla (en los ejes de la pieza) y lo que hace falta para el OBJ.
pub struct PiezaMalla<'a> {
    pub pieza: &'a Pieza,
    pub malla: &'a Malla,
    /// Nombre del material (para el MTL).
    pub material: &'a str,
    /// Color sRGB con que se ve la pieza.
    pub color: [u8; 3],
}

/// Un objeto que no es una pieza (un herraje): sus triángulos, ya en coordenadas del
/// modelo.
pub struct Suelto {
    pub nombre: String,
    pub material: String,
    pub color: [u8; 3],
    pub triangulos: Vec<[DVec3; 3]>,
}

/// Un punto del modelo (mm, Z arriba) en el OBJ (m, Y arriba).
fn a_obj_punto(v: DVec3) -> DVec3 {
    DVec3::new(v.x, v.z, -v.y) / 1000.0
}

/// Los triángulos de una pieza en coordenadas del modelo.
fn triangulos_en_el_modelo(p: &PiezaMalla) -> impl Iterator<Item = [DVec3; 3]> {
    let t = &p.pieza.transformacion;
    let v = |i: u32| {
        p.malla
            .vertices
            .get(i as usize)
            .map(|v| t.aplicar(DVec3::from_array(*v)))
    };
    p.malla
        .triangulos
        .iter()
        .filter_map(move |tri| Some([v(tri[0])?, v(tri[1])?, v(tri[2])?]))
}

/// STL binario: encabezado de 80 bytes, la cantidad de triángulos y, por cada uno, su
/// normal, sus tres vértices (en `f32`) y dos bytes de atributos en cero.
pub fn a_stl(piezas: &[PiezaMalla], sueltos: &[Suelto]) -> Vec<u8> {
    let triangulos: Vec<[DVec3; 3]> = piezas
        .iter()
        .flat_map(triangulos_en_el_modelo)
        .chain(sueltos.iter().flat_map(|s| s.triangulos.iter().copied()))
        .collect();
    let mut b = Vec::with_capacity(84 + triangulos.len() * 50);
    let mut encabezado = [0u8; 80];
    let texto = b"Garlopa - STL binario en milimetros";
    encabezado[..texto.len()].copy_from_slice(texto);
    b.extend_from_slice(&encabezado);
    let n = u32::try_from(triangulos.len()).unwrap_or(u32::MAX);
    b.extend_from_slice(&n.to_le_bytes());
    for [a, c, d] in triangulos.iter().take(n as usize) {
        let normal = (*c - *a).cross(*d - *a).normalize_or_zero();
        for v in [normal, *a, *c, *d] {
            for x in v.to_array() {
                b.extend_from_slice(&(x as f32).to_le_bytes());
            }
        }
        b.extend_from_slice(&[0, 0]);
    }
    b
}

/// El nombre de un objeto o material del OBJ: sin espacios (que cortan el nombre).
fn nombre_obj(s: &str) -> String {
    let limpio: String = s
        .trim()
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect();
    if limpio.is_empty() {
        "pieza".to_owned()
    } else {
        limpio
    }
}

/// OBJ y MTL: un objeto por pieza y por herraje, con el material y el color con que se
/// ve. `mtl` es el nombre del archivo MTL (que va al lado del OBJ). Devuelve los dos textos.
pub fn a_obj(piezas: &[PiezaMalla], sueltos: &[Suelto], mtl: &str) -> (String, String) {
    // Un material del MTL por cada par (material, color).
    let mut materiales: BTreeMap<(String, [u8; 3]), String> = BTreeMap::new();
    let pares = piezas
        .iter()
        .map(|p| (p.material, p.color))
        .chain(sueltos.iter().map(|s| (s.material.as_str(), s.color)));
    for (material, color) in pares {
        let clave = (material.to_owned(), color);
        if !materiales.contains_key(&clave) {
            let n = materiales.len() + 1;
            materiales.insert(clave, format!("{}_{n}", nombre_obj(material)));
        }
    }
    let mut obj = String::new();
    let _ = writeln!(obj, "# Garlopa - medidas en metros, Y hacia arriba");
    let _ = writeln!(obj, "mtllib {mtl}");
    let mut base = 1usize;
    let mut objeto = |obj: &mut String,
                      nombre: &str,
                      material: (&str, [u8; 3]),
                      vertices: &[DVec3],
                      caras: &[[usize; 3]]| {
        let _ = writeln!(obj, "o {nombre}");
        if let Some(m) = materiales.get(&(material.0.to_owned(), material.1)) {
            let _ = writeln!(obj, "usemtl {m}");
        }
        for v in vertices {
            let w = a_obj_punto(*v);
            let _ = writeln!(obj, "v {:.6} {:.6} {:.6}", w.x, w.y, w.z);
        }
        for c in caras {
            let _ = writeln!(obj, "f {} {} {}", c[0] + base, c[1] + base, c[2] + base);
        }
        base += vertices.len();
    };
    for (i, p) in piezas.iter().enumerate() {
        let t = &p.pieza.transformacion;
        let vertices: Vec<DVec3> = p
            .malla
            .vertices
            .iter()
            .map(|v| t.aplicar(DVec3::from_array(*v)))
            .collect();
        let caras: Vec<[usize; 3]> = p
            .malla
            .triangulos
            .iter()
            .map(|t| t.map(|i| i as usize))
            .collect();
        let nombre = format!("{}_{}", nombre_obj(&p.pieza.nombre), i + 1);
        objeto(&mut obj, &nombre, (p.material, p.color), &vertices, &caras);
    }
    for (i, s) in sueltos.iter().enumerate() {
        let (vertices, caras) = indexar(&s.triangulos);
        let nombre = format!("{}_{}", nombre_obj(&s.nombre), i + 1);
        objeto(&mut obj, &nombre, (&s.material, s.color), &vertices, &caras);
    }
    let mut m = String::new();
    let _ = writeln!(m, "# Garlopa - materiales");
    for ((_, color), nombre) in &materiales {
        let c = color.map(|x| f64::from(x) / 255.0);
        let _ = writeln!(m, "newmtl {nombre}");
        let _ = writeln!(m, "Ka 0 0 0");
        let _ = writeln!(m, "Kd {:.4} {:.4} {:.4}", c[0], c[1], c[2]);
        let _ = writeln!(m, "Ks 0 0 0");
        let _ = writeln!(m, "d 1");
        let _ = writeln!(m, "illum 1");
        let _ = writeln!(m);
    }
    (obj, m)
}

/// Triángulos sueltos a vértices compartidos (los iguales bit a bit se juntan), así el
/// objeto queda cerrado en el programa que lo abre.
fn indexar(triangulos: &[[DVec3; 3]]) -> (Vec<DVec3>, Vec<[usize; 3]>) {
    let mut vertices = Vec::new();
    let mut indice: HashMap<[u64; 3], usize> = HashMap::new();
    let caras = triangulos
        .iter()
        .map(|t| {
            t.map(|v| {
                *indice
                    .entry(v.to_array().map(f64::to_bits))
                    .or_insert_with(|| {
                        vertices.push(v);
                        vertices.len() - 1
                    })
            })
        })
        .collect();
    (vertices, caras)
}

#[cfg(test)]
mod tests {
    use super::*;
    use geometria::csg::pieza_con_cortes;
    use nucleo::union::Operacion;
    use nucleo::{IdMaterial, IdPieza};

    fn pieza() -> Pieza {
        Pieza::desde_caja(
            IdPieza(1),
            DVec3::new(100.0, 0.0, 0.0),
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("melamina_blanca"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    #[test]
    fn el_stl_de_una_placa_tiene_12_triangulos() {
        // Una caja sin cortes: 6 caras de 2 triángulos. 84 + 12 × 50 = 684 bytes.
        let p = pieza();
        let m = pieza_con_cortes(&p.medidas, &[]);
        let stl = a_stl(
            &[PiezaMalla {
                pieza: &p,
                malla: &m,
                material: "Melamina",
                color: [240, 240, 240],
            }],
            &[],
        );
        assert_eq!(stl.len(), 684);
        assert_eq!(u32::from_le_bytes([stl[80], stl[81], stl[82], stl[83]]), 12);
        // Todos los vértices, corridos 100 mm en X (la posición de la pieza).
        let xs: Vec<f32> = (0..12)
            .flat_map(|t| (1..4).map(move |v| 84 + t * 50 + v * 12))
            .map(|o| f32::from_le_bytes([stl[o], stl[o + 1], stl[o + 2], stl[o + 3]]))
            .collect();
        assert!(xs.iter().all(|x| (100.0..=700.0).contains(x)));
    }

    #[test]
    fn el_obj_tiene_un_objeto_por_pieza_y_su_material() {
        let p = pieza();
        let m = pieza_con_cortes(
            &p.medidas,
            &[Operacion::Agujero {
                boca: DVec3::new(50.0, 50.0, 18.0),
                eje: DVec3::NEG_Z,
                diametro: 8.0,
                profundidad: 12.0,
            }],
        );
        let piezas = [
            PiezaMalla {
                pieza: &p,
                malla: &m,
                material: "Melamina blanca",
                color: [240, 240, 240],
            },
            PiezaMalla {
                pieza: &p,
                malla: &m,
                material: "Melamina blanca",
                color: [240, 240, 240],
            },
        ];
        let tarugo = Suelto {
            nombre: "Tarugo de madera".to_owned(),
            material: "Madera".to_owned(),
            color: [214, 178, 120],
            // Un tetraedro: 4 triángulos con 4 vértices compartidos.
            triangulos: vec![
                [DVec3::ZERO, DVec3::Y, DVec3::X],
                [DVec3::ZERO, DVec3::X, DVec3::Z],
                [DVec3::ZERO, DVec3::Z, DVec3::Y],
                [DVec3::X, DVec3::Y, DVec3::Z],
            ],
        };
        let (obj, mtl) = a_obj(&piezas, std::slice::from_ref(&tarugo), "mueble.mtl");
        assert!(obj.contains("mtllib mueble.mtl"));
        assert_eq!(obj.lines().filter(|l| l.starts_with("o ")).count(), 3);
        assert!(obj.contains("o Tarugo_de_madera_1"));
        let n = m.vertices.len();
        assert_eq!(
            obj.lines().filter(|l| l.starts_with("v ")).count(),
            2 * n + 4
        );
        // Cada objeto usa los vértices que siguen a los del anterior: la última cara (del
        // tarugo) va de 2n + 1 a 2n + 4.
        let ultima_cara = obj.lines().rfind(|l| l.starts_with("f ")).unwrap_or("");
        let indices: Vec<usize> = ultima_cara
            .split_whitespace()
            .skip(1)
            .filter_map(|n| n.parse().ok())
            .collect();
        assert!(indices.iter().all(|i| (2 * n + 1..=2 * n + 4).contains(i)));
        // Dos materiales (las dos piezas son iguales), sin espacios en el nombre.
        assert_eq!(mtl.matches("newmtl ").count(), 2);
        assert!(mtl.contains("newmtl Melamina_blanca_1"));
        assert!(mtl.contains("Kd 0.9412 0.9412 0.9412"));
    }

    #[test]
    fn el_obj_va_en_metros_con_y_arriba() {
        // La pieza va de x = 100 a 700, y = 0 a 400, z = 0 a 18 (mm). En el OBJ: x de
        // 0,1 a 0,7; la altura (Y) de 0 a 0,018; y la profundidad (Z) de −0,4 a 0 (m).
        let p = pieza();
        let m = pieza_con_cortes(&p.medidas, &[]);
        let (obj, _) = a_obj(
            &[PiezaMalla {
                pieza: &p,
                malla: &m,
                material: "Melamina",
                color: [240, 240, 240],
            }],
            &[],
            "m.mtl",
        );
        let v: Vec<[f64; 3]> = obj
            .lines()
            .filter_map(|l| l.strip_prefix("v "))
            .map(|l| {
                let x: Vec<f64> = l
                    .split_whitespace()
                    .filter_map(|n| n.parse().ok())
                    .collect();
                [x[0], x[1], x[2]]
            })
            .collect();
        let rango = |k: usize| {
            let min = v.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
            let max = v.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
            (min, max)
        };
        let cerca =
            |(a, b): (f64, f64), (c, d): (f64, f64)| (a - c).abs() < 1e-9 && (b - d).abs() < 1e-9;
        assert!(cerca(rango(0), (0.1, 0.7)));
        assert!(cerca(rango(1), (0.0, 0.018)));
        assert!(cerca(rango(2), (-0.4, 0.0)));
    }
}
