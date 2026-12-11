//! Instrucciones de armado en láminas (ESPECIFICACION 7.6): una hoja A4 apaisada por paso,
//! con la vista explosionada a la izquierda (lo de antes en línea fina, lo nuevo en línea
//! gruesa y corrido hacia afuera, con una línea de trazo y punto hasta su lugar) y el texto
//! a la derecha. Los textos los arma la app; acá solo se acomodan.

use std::collections::HashMap;

use geometria::csg::pieza_con_cortes;
use geometria::malla::Malla;
use geometria::mecanizados::mecanizados;
use geometria::vistas::{self, OpcionesVista, PiezaVista, Tramo, Vista};
use glam::{DVec2, DVec3};
use nucleo::instrucciones::{explosion, piezas_antes, piezas_del_paso};
use nucleo::{IdPieza, Pieza, Proyecto};

use crate::lamina::{Alineacion, Lamina, TipoLinea};
use crate::planos::Medidor;

/// A4 apaisada, en mm.
const HOJA: [f64; 2] = [297.0, 210.0];
const MARGEN: f64 = 10.0;
const ALTO_TITULO: f64 = 6.0;
const ALTO_TEXTO: f64 = 3.0;
/// Renglón: alto del texto más el espacio entre renglones.
const RENGLON: f64 = 5.0;
/// Ancho de la columna del texto, a la derecha.
const COLUMNA_TEXTO: f64 = 95.0;
/// Separación entre la imagen y el texto.
const HUECO: f64 = 6.0;
/// Distancia (mm del modelo) para decidir que un tramo del dibujo es de una pieza nueva.
const TOLERANCIA_TRAMO: f64 = 0.5;

/// Los textos de un paso.
#[derive(Clone, Debug, PartialEq)]
pub struct HojaPaso {
    /// Por ejemplo «Paso 2 de 5».
    pub titulo: String,
    pub texto: String,
    /// Bloques que van después del texto (piezas, herrajes…): un título y sus renglones.
    pub listas: Vec<(String, Vec<String>)>,
    /// Al pie (por ejemplo, que la imagen es orientativa).
    pub pie: String,
}

/// Una lámina por paso: `hojas[i]` es el texto del paso `i` de `proyecto.instrucciones`.
pub fn laminas(proyecto: &Proyecto, hojas: &[HojaPaso], medidor: &Medidor) -> Vec<Lamina> {
    let operaciones = mecanizados(proyecto).operaciones;
    hojas
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let mut l = Lamina {
                ancho: HOJA[0],
                alto: HOJA[1],
                ..Lamina::default()
            };
            let arriba = HOJA[1] - MARGEN;
            l.texto(
                DVec2::new(MARGEN, arriba),
                ALTO_TITULO,
                &h.titulo,
                Alineacion::ArribaIzquierda,
            );
            let techo = arriba - ALTO_TITULO - 6.0;
            let x_texto = HOJA[0] - MARGEN - COLUMNA_TEXTO;
            let region_min = DVec2::new(MARGEN, MARGEN + RENGLON);
            let region_max = DVec2::new(x_texto - HUECO, techo);
            imagen(&mut l, proyecto, &operaciones, i, region_min, region_max);
            columna(&mut l, medidor, h, x_texto, techo);
            l.texto(
                DVec2::new(MARGEN, MARGEN),
                ALTO_TEXTO * 0.8,
                &h.pie,
                Alineacion::AbajoIzquierda,
            );
            l
        })
        .collect()
}

/// El texto del paso, partido en renglones, y las listas.
fn columna(l: &mut Lamina, medidor: &Medidor, h: &HojaPaso, x: f64, techo: f64) {
    let mut y = techo;
    let renglon = |l: &mut Lamina, texto: &str, y: &mut f64| {
        if *y < MARGEN + RENGLON {
            return;
        }
        l.texto(
            DVec2::new(x, *y),
            ALTO_TEXTO,
            texto,
            Alineacion::ArribaIzquierda,
        );
        *y -= RENGLON;
    };
    for parrafo in h.texto.lines() {
        for r in partir(medidor, parrafo, COLUMNA_TEXTO, ALTO_TEXTO) {
            renglon(l, &r, &mut y);
        }
        if parrafo.trim().is_empty() {
            y -= RENGLON * 0.5;
        }
    }
    for (titulo, items) in &h.listas {
        if items.is_empty() {
            continue;
        }
        y -= RENGLON * 0.5;
        renglon(l, titulo, &mut y);
        for item in items {
            for (k, r) in partir(medidor, item, COLUMNA_TEXTO - 4.0, ALTO_TEXTO)
                .into_iter()
                .enumerate()
            {
                let con_vineta = if k == 0 {
                    format!("- {r}")
                } else {
                    format!("  {r}")
                };
                renglon(l, &con_vineta, &mut y);
            }
        }
    }
}

/// Parte un párrafo en renglones que entran en `ancho` mm (por palabras; una palabra más
/// larga que el renglón queda sola).
pub(crate) fn partir(medidor: &Medidor, parrafo: &str, ancho: f64, alto: f64) -> Vec<String> {
    let mut renglones = Vec::new();
    let mut actual = String::new();
    for palabra in parrafo.split_whitespace() {
        let probado = if actual.is_empty() {
            palabra.to_owned()
        } else {
            format!("{actual} {palabra}")
        };
        if medidor.ancho(&probado, alto) > ancho && !actual.is_empty() {
            renglones.push(std::mem::replace(&mut actual, palabra.to_owned()));
        } else {
            actual = probado;
        }
    }
    if !actual.is_empty() {
        renglones.push(actual);
    }
    renglones
}

/// La isométrica explosionada del paso `i`, a escala dentro de la región.
fn imagen(
    l: &mut Lamina,
    proyecto: &Proyecto,
    operaciones: &HashMap<IdPieza, Vec<nucleo::union::Operacion>>,
    i: usize,
    region_min: DVec2,
    region_max: DVec2,
) {
    let pasos = &proyecto.instrucciones;
    let nuevas = piezas_del_paso(proyecto, pasos, i);
    let antes = piezas_antes(proyecto, pasos, i);
    let corrimiento = explosion(proyecto, pasos, i);
    let piezas: Vec<Pieza> = antes
        .iter()
        .chain(&nuevas)
        .filter_map(|id| proyecto.pieza(*id))
        .map(|p| {
            let mut p = p.clone();
            p.transformacion.posicion += corrimiento.get(&p.id).copied().unwrap_or(DVec3::ZERO);
            p
        })
        .collect();
    if piezas.is_empty() {
        return;
    }
    let mallas: Vec<Malla> = piezas
        .iter()
        .map(|p| {
            let ops = operaciones.get(&p.id).map_or(&[][..], Vec::as_slice);
            pieza_con_cortes(&p.medidas, ops)
        })
        .collect();
    let vista = |solo_nuevas: bool| {
        let pvs: Vec<PiezaVista> = piezas
            .iter()
            .zip(&mallas)
            .filter(|(p, _)| !solo_nuevas || nuevas.contains(&p.id))
            .map(|(p, m)| PiezaVista {
                pieza: p,
                malla: m,
                operaciones: operaciones.get(&p.id).map_or(&[][..], Vec::as_slice),
            })
            .collect();
        vistas::dibujar(
            &pvs,
            Vista::Isometrica,
            OpcionesVista {
                ocultas: false,
                extension_ejes: 0.0,
            },
        )
    };
    let todo = vista(false);
    let de_nuevas = vista(true);
    let ejes = Vista::Isometrica.ejes();
    // De dónde a dónde va cada pieza nueva (de su centro corrido a su lugar).
    let recorridos: Vec<Tramo> = nuevas
        .iter()
        .filter_map(|id| {
            let d = corrimiento.get(id)?;
            let (a, b) = proyecto.pieza(*id)?.caja_envolvente();
            let centro = (a + b) / 2.0;
            Some((ejes.proyectar(centro + *d), ejes.proyectar(centro)))
        })
        .filter(|(a, b)| a.distance(*b) > 1e-6)
        .collect();
    let Some((mut min, mut max)) = todo.caja else {
        return;
    };
    for (a, b) in &recorridos {
        min = min.min(*a).min(*b);
        max = max.max(*a).max(*b);
    }
    let tam = max - min;
    let region = region_max - region_min;
    if tam.x <= 0.0 || tam.y <= 0.0 || region.x <= 0.0 || region.y <= 0.0 {
        return;
    }
    let s = (region.x / tam.x).min(region.y / tam.y);
    let en = region_min + (region - tam * s) * 0.5;
    let a_papel = |p: DVec2| en + (p - min) * s;
    for (a, b) in &recorridos {
        l.trazo(a_papel(*a), a_papel(*b), TipoLinea::Eje);
    }
    for (a, b) in &todo.visibles {
        let medio = (*a + *b) / 2.0;
        let es_nueva = de_nuevas
            .visibles
            .iter()
            .any(|t| distancia_a_tramo(medio, *t) < TOLERANCIA_TRAMO);
        let tipo = if es_nueva {
            TipoLinea::Visible
        } else {
            TipoLinea::Cota
        };
        l.trazo(a_papel(*a), a_papel(*b), tipo);
    }
}

fn distancia_a_tramo(p: DVec2, (a, b): Tramo) -> f64 {
    let ab = b - a;
    let largo2 = ab.length_squared();
    if largo2 < 1e-12 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / largo2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::Comando;
    use nucleo::instrucciones::Paso;

    fn tabla(p: &mut Proyecto, origen: DVec3, tam: [f64; 3]) -> IdPieza {
        let id = p.reservar_id();
        let pieza = Pieza::desde_caja(
            id,
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            tam,
            nucleo::IdMaterial::from("melamina"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        Comando::CrearPiezas(vec![pieza])
            .aplicar(p)
            .unwrap_or_else(|e| panic!("{e:?}"));
        id
    }

    /// Dos pasos: un piso, y después un lateral encima. En la hoja del paso 2 hay trazos
    /// finos (el piso, de antes), gruesos (el lateral) y una línea de trazo y punto (su
    /// recorrido), todo dentro de la hoja; el texto largo se parte en varios renglones.
    #[test]
    fn hoja_de_un_paso() {
        let mut p = Proyecto::nuevo();
        let piso = tabla(&mut p, DVec3::ZERO, [600.0, 400.0, 18.0]);
        let lateral = tabla(&mut p, DVec3::new(0.0, 0.0, 18.0), [18.0, 400.0, 500.0]);
        p.instrucciones = vec![
            Paso {
                texto: "Apoyá el piso.".into(),
                piezas: vec![piso],
            },
            Paso {
                texto: "Encastrá el lateral sobre el piso con los tarugos, golpeando suave con una maza de goma hasta que asiente parejo.".into(),
                piezas: vec![lateral],
            },
        ];
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let hojas: Vec<HojaPaso> = (1..=2)
            .map(|n| HojaPaso {
                titulo: format!("Paso {n} de 2"),
                texto: p.instrucciones[n - 1].texto.clone(),
                listas: vec![("Piezas".into(), vec!["Lateral".into()])],
                pie: String::new(),
            })
            .collect();
        let l = laminas(&p, &hojas, &medidor);
        assert_eq!(l.len(), 2);
        let tipos = |k: usize, t: TipoLinea| l[k].trazos.iter().filter(|x| x.tipo == t).count();
        assert!(tipos(1, TipoLinea::Cota) > 0, "el piso, fino");
        assert!(tipos(1, TipoLinea::Visible) > 0, "el lateral, grueso");
        assert_eq!(tipos(1, TipoLinea::Eje), 1, "el recorrido del lateral");
        // En el paso 1 todo es nuevo: nada fino.
        assert_eq!(tipos(0, TipoLinea::Cota), 0);
        for t in &l[1].trazos {
            for q in [t.a, t.b] {
                assert!(q.x >= 0.0 && q.x <= HOJA[0] && q.y >= 0.0 && q.y <= HOJA[1]);
            }
        }
        let renglones = l[1].textos.len();
        // Título, al menos dos renglones de texto, el título de la lista y su ítem.
        assert!(renglones >= 5, "{renglones}");
    }
}
