//! Medidas comerciales: si una pieza sale de una tabla o placa que se consigue, y qué
//! espesores sugerir para un material (especificación 3.1).
//!
//! Los datos salen del catálogo: `medidas_placa_mm` y `espesores_mm` de cada tablero, y
//! `medidas_comerciales` de maderas.json para la madera maciza (fuente: docs/MADERAS.md).

use crate::material::{Material, MedidasComerciales};
use crate::pieza::Medidas;

/// Margen para comparar espesores de tablero (un 18 escrito como 18,2 sigue siendo 18).
const MARGEN_ESPESOR_MM: f64 = 0.5;

/// Por qué una pieza no sale de una medida comercial. La app arma el texto.
#[derive(Clone, Debug, PartialEq)]
pub enum AvisoComercial {
    /// Más larga que la placa más larga (en mm).
    MasLargaQuePlaca { maximo: f64 },
    /// Entra a lo largo pero no a lo ancho en ninguna placa (ancho máximo en mm).
    MasAnchaQuePlaca { maximo: f64 },
    /// El tablero no viene en ese espesor.
    EspesorDeTablero { espesor: f64, hay: Vec<f64> },
    /// Más larga que la tabla más larga (en mm).
    MasLargaQueTabla { maximo: f64 },
    /// Más ancha que la tabla más ancha (nombre en pulgadas y mm brutos).
    MasAnchaQueTabla { nombre: String, maximo: f64 },
    /// Más gruesa que la tabla más gruesa, cepillada.
    MasGruesaQueTabla { nombre: String, maximo: f64 },
}

/// Los avisos de una pieza con ese material (vacío si sale de una medida comercial).
pub fn avisos(
    medidas: &Medidas,
    material: &Material,
    comerciales: &MedidasComerciales,
) -> Vec<AvisoComercial> {
    let (largo, ancho, espesor) = (medidas.largo, medidas.ancho, medidas.espesor);
    let mut avisos = Vec::new();
    match material {
        Material::Tablero(t) => {
            if !t.medidas_placa_mm.is_empty() {
                // Una pieza entra si cabe en alguna placa, derecha o girada.
                let entra = t.medidas_placa_mm.iter().any(|[a, b]| {
                    let (l, w) = (a.max(*b), a.min(*b));
                    largo <= l && ancho <= w
                });
                if !entra {
                    let largo_max = t
                        .medidas_placa_mm
                        .iter()
                        .map(|[a, b]| a.max(*b))
                        .fold(0.0, f64::max);
                    if largo > largo_max {
                        avisos.push(AvisoComercial::MasLargaQuePlaca { maximo: largo_max });
                    } else {
                        let ancho_max = t
                            .medidas_placa_mm
                            .iter()
                            .filter(|[a, b]| largo <= a.max(*b))
                            .map(|[a, b]| a.min(*b))
                            .fold(0.0, f64::max);
                        avisos.push(AvisoComercial::MasAnchaQuePlaca { maximo: ancho_max });
                    }
                }
            }
            if !t.espesores_mm.is_empty()
                && !t
                    .espesores_mm
                    .iter()
                    .any(|e| (e - espesor).abs() <= MARGEN_ESPESOR_MM)
            {
                avisos.push(AvisoComercial::EspesorDeTablero {
                    espesor,
                    hay: t.espesores_mm.clone(),
                });
            }
        }
        Material::Madera(_) => {
            let c = comerciales;
            if let Some(max) = c.largos_m.iter().copied().reduce(f64::max) {
                let maximo = max * 1000.0;
                if largo > maximo {
                    avisos.push(AvisoComercial::MasLargaQueTabla { maximo });
                }
            }
            if let Some(a) = c
                .anchos
                .iter()
                .max_by(|a, b| a.bruto_mm.total_cmp(&b.bruto_mm))
                && ancho > a.bruto_mm
            {
                avisos.push(AvisoComercial::MasAnchaQueTabla {
                    nombre: a.nombre.clone(),
                    maximo: a.bruto_mm,
                });
            }
            // El espesor máximo se compara con la tabla más gruesa ya cepillada.
            if let Some(e) = c
                .espesores
                .iter()
                .max_by(|a, b| a.cepillado_mm_max.total_cmp(&b.cepillado_mm_max))
                && espesor > e.cepillado_mm_max
            {
                avisos.push(AvisoComercial::MasGruesaQueTabla {
                    nombre: e.nombre.clone(),
                    maximo: e.cepillado_mm_max,
                });
            }
        }
    }
    avisos
}

/// Un espesor sugerido para el material: el valor en mm y, para la madera maciza, de qué
/// tabla sale.
#[derive(Clone, Debug, PartialEq)]
pub struct EspesorSugerido {
    pub mm: f64,
    /// Para madera maciza: la tabla nominal ("1\"") y el rango cepillado.
    pub tabla: Option<(String, f64, f64)>,
}

/// Espesores comerciales para sugerir al elegir el material.
pub fn espesores_sugeridos(
    material: &Material,
    comerciales: &MedidasComerciales,
) -> Vec<EspesorSugerido> {
    match material {
        Material::Tablero(t) => t
            .espesores_mm
            .iter()
            .map(|e| EspesorSugerido {
                mm: *e,
                tabla: None,
            })
            .collect(),
        Material::Madera(_) => comerciales
            .espesores
            .iter()
            .map(|e| EspesorSugerido {
                // El más grueso que sale cepillado, redondeado a mm hacia abajo.
                mm: e.cepillado_mm_max.floor(),
                tabla: Some((e.nombre.clone(), e.cepillado_mm_min, e.cepillado_mm_max)),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Catalogo, IdMaterial, MATERIAL_POR_DEFECTO};

    fn catalogo() -> Catalogo {
        Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"))
    }

    fn material<'a>(c: &'a Catalogo, id: &str) -> &'a Material {
        c.get(&IdMaterial::from(id))
            .unwrap_or_else(|| panic!("{id} existe"))
    }

    fn medidas(largo: f64, ancho: f64, espesor: f64) -> Medidas {
        Medidas {
            largo,
            ancho,
            espesor,
        }
    }

    #[test]
    fn melamina_comun_no_avisa() {
        // Lateral de placard: 2000 × 550 × 18 entra en una placa de 2750 × 1830.
        let c = catalogo();
        let m = material(&c, "melamina");
        assert!(avisos(&medidas(2000.0, 550.0, 18.0), m, c.comerciales()).is_empty());
    }

    #[test]
    fn melamina_demasiado_larga_y_de_espesor_que_no_existe() {
        // La placa de melamina más larga es de 2750 mm y viene en 15, 18 y 25 mm.
        let c = catalogo();
        let m = material(&c, "melamina");
        let a = avisos(&medidas(2800.0, 400.0, 20.0), m, c.comerciales());
        assert_eq!(a.len(), 2);
        assert_eq!(a[0], AvisoComercial::MasLargaQuePlaca { maximo: 2750.0 });
        assert!(
            matches!(&a[1], AvisoComercial::EspesorDeTablero { espesor, .. } if *espesor == 20.0)
        );
    }

    #[test]
    fn placa_que_entra_a_lo_largo_pero_no_a_lo_ancho() {
        // Fenólico: placas de 2440 × 1220. Una pieza de 2000 × 1300 no entra.
        let c = catalogo();
        let m = material(&c, "fenolico");
        let a = avisos(&medidas(2000.0, 1300.0, 18.0), m, c.comerciales());
        assert_eq!(a, vec![AvisoComercial::MasAnchaQuePlaca { maximo: 1220.0 }]);
    }

    #[test]
    fn madera_maciza_mas_ancha_que_una_tabla_de_12() {
        // La tabla más ancha es de 12" (304,8 mm brutos); la más larga, de 4,27 m; la más
        // gruesa, de 3" (cepillada hasta 73,2 mm).
        let c = catalogo();
        let m = material(&c, MATERIAL_POR_DEFECTO);
        assert!(avisos(&medidas(1200.0, 300.0, 19.0), m, c.comerciales()).is_empty());
        let a = avisos(&medidas(4500.0, 400.0, 80.0), m, c.comerciales());
        assert_eq!(a.len(), 3);
        assert_eq!(a[0], AvisoComercial::MasLargaQueTabla { maximo: 4270.0 });
        assert!(
            matches!(&a[1], AvisoComercial::MasAnchaQueTabla { nombre, maximo } if nombre == "12\"" && *maximo == 304.8)
        );
        assert!(
            matches!(&a[2], AvisoComercial::MasGruesaQueTabla { maximo, .. } if *maximo == 73.2)
        );
    }

    #[test]
    fn espesores_que_se_sugieren() {
        let c = catalogo();
        let melamina = espesores_sugeridos(material(&c, "melamina"), c.comerciales());
        assert_eq!(
            melamina.iter().map(|e| e.mm).collect::<Vec<_>>(),
            [15.0, 18.0, 25.0]
        );
        // Tabla de 1": cepillada da de 19,4 a 22,4 mm; se sugiere 22.
        let pino = espesores_sugeridos(material(&c, MATERIAL_POR_DEFECTO), c.comerciales());
        let una_pulgada = pino
            .iter()
            .find(|e| e.tabla.as_ref().is_some_and(|t| t.0 == "1\""))
            .unwrap_or_else(|| panic!("hay tabla de 1\""));
        assert_eq!(una_pulgada.mm, 22.0);
    }
}
