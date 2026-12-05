//! Arma la escena del visor (render) a partir del modelo (nucleo + geometria).

use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;

use egui::Color32;
use geometria::cache::{CacheMallas, MallaPieza};
use geometria::pieza::{Cara, aristas, esquinas_de_cara, normal};
use geometria::uniones::calcular_en;
use glam::{DVec3, Vec3};
use nucleo::union::{Herraje, Operacion, TipoHerraje};
use nucleo::{IdPieza, Pieza};
use render::Escena;
use render::escena::Color;

use crate::documento::Documento;
use crate::herramientas::AjustesEscena;
use crate::tema::Paleta;

/// Cuánto se tiñen las caras de una pieza seleccionada con el color de selección.
const TINTE_SELECCION: f32 = 0.35;
/// Lo mismo para la pieza bajo el mouse: caras apenas teñidas y aristas a mitad de camino.
const TINTE_RESALTADO: f32 = 0.12;
const ARISTAS_RESALTADO: f32 = 0.6;
/// Cuánto se acercan al fondo las piezas de afuera del grupo que se está editando.
const ATENUADO: f32 = 0.65;
/// Opacidad de las caras de las piezas en rayos X.
const OPACIDAD_RAYOS_X: f32 = 0.25;
/// Colores de los herrajes en el visor (solo para dibujar, no son datos técnicos).
const COLOR_TARUGO: [u8; 3] = [214, 178, 120];
/// La excéntrica del minifix suele ser de zamak, más clara que los tornillos.
const COLOR_EXCENTRICA: [u8; 3] = [190, 192, 196];
/// Radio del brazo de una bisagra, solo para dibujarlo (mm).
const RADIO_BRAZO: f32 = 6.0;
const COLOR_METAL: [u8; 3] = [150, 154, 160];
/// Lados de los cilindros de los herrajes: son chicos y hay muchos, alcanza con pocos.
const LADOS_HERRAJE: u32 = 12;

/// Lo que se le pide al visor además del modelo.
pub struct Opciones<'a> {
    pub ajustes: &'a AjustesEscena,
    pub rayos_x: bool,
}

/// Todas las piezas visibles, con su color de material, la selección y lo que está bajo el
/// mouse resaltados, y los cambios provisorios de la herramienta (piezas que se mueven).
/// Las piezas con uniones se dibujan con sus cortes (de la caché, que los calcula en otro
/// hilo; mientras tanto va la caja lisa) y con sus herrajes.
pub fn escena_del_proyecto(
    doc: &Documento,
    paleta: &Paleta,
    opciones: &Opciones<'_>,
    cache: &mut CacheMallas,
) -> Escena {
    let ajustes = opciones.ajustes;
    // Con una unión en vista previa, los rayos X se prenden solos: los herrajes quedan
    // adentro de las piezas.
    let previa = doc.previa_union();
    let rayos_x = opciones.rayos_x || previa.is_some();
    let mut e = Escena {
        rayos_x,
        ..Escena::default()
    };
    let seleccion = color(paleta.seleccion_visor);
    let aristas = color(paleta.aristas);
    let fondo = color(paleta.fondo_visor);
    let opacidad = if rayos_x { OPACIDAD_RAYOS_X } else { 1.0 };

    // Cada unión se calcula una sola vez: da los cortes de las dos piezas y los herrajes.
    let mut operaciones: HashMap<IdPieza, Vec<Operacion>> = HashMap::new();
    let mut herrajes: Vec<Herraje> = Vec::new();
    for union in doc.proyecto.uniones.values() {
        // La que se está editando se ve como vista previa.
        if previa.is_some_and(|p| p.id == union.id) {
            continue;
        }
        let r = calcular_en(union, &doc.proyecto);
        for (id, op) in r.operaciones {
            operaciones.entry(id).or_default().push(op);
        }
        let visibles = union.piezas.iter().all(|id| {
            doc.proyecto.piezas.get(id).is_some_and(|p| !p.oculta)
                && !ajustes.reemplazadas.contains(id)
        });
        if visibles {
            herrajes.extend(r.herrajes);
        }
    }
    let mut malla_de = |p: &Pieza| {
        operaciones
            .get(&p.id)
            .and_then(|ops| cache.malla(p.id, &p.medidas, ops))
    };

    for p in doc.proyecto.piezas_visibles() {
        if ajustes.reemplazadas.contains(&p.id) {
            continue;
        }
        let base = srgb(doc.color_de_pieza(p));
        let (cara, arista) = if doc.esta_seleccionada(p.id) {
            (mezclar(base, seleccion, TINTE_SELECCION), seleccion)
        } else if ajustes.resaltadas.contains(&p.id) {
            (
                mezclar(base, seleccion, TINTE_RESALTADO),
                mezclar(aristas, seleccion, ARISTAS_RESALTADO),
            )
        } else if doc.esta_atenuada(p.id) {
            (
                mezclar(base, fondo, ATENUADO),
                mezclar(aristas, fondo, ATENUADO),
            )
        } else {
            (base, aristas)
        };
        let cara = con_opacidad(cara, opacidad);
        match malla_de(p) {
            Some(m) => agregar_pieza_cortada(&mut e, p, &m, cara, arista),
            None => agregar_pieza(&mut e, p, cara, arista),
        }
    }
    for p in &ajustes.extra {
        let base = srgb(doc.color_de_pieza(p));
        let cara = con_opacidad(mezclar(base, seleccion, TINTE_SELECCION), opacidad);
        match malla_de(p) {
            Some(m) => agregar_pieza_cortada(&mut e, p, &m, cara, seleccion),
            None => agregar_pieza(&mut e, p, cara, seleccion),
        }
    }
    for h in &herrajes {
        agregar_herraje(&mut e, h, None);
    }
    if let Some(u) = previa {
        for h in &calcular_en(u, &doc.proyecto).herrajes {
            agregar_herraje(&mut e, h, Some(seleccion));
        }
    }
    let vivas: HashSet<IdPieza> = doc.proyecto.piezas.keys().copied().collect();
    cache.retener(&vivas);
    e
}

/// Una pieza con sus cortes: la malla está en las coordenadas de la pieza.
fn agregar_pieza_cortada(
    e: &mut Escena,
    p: &Pieza,
    m: &MallaPieza,
    color_cara: Color,
    color_arista: Color,
) {
    let mundo = |v: DVec3| p.transformacion.aplicar(v).as_vec3();
    let vertices: Vec<Vec3> = m
        .malla
        .vertices
        .iter()
        .map(|&v| mundo(DVec3::from(v)))
        .collect();
    for t in &m.malla.triangulos {
        let v = t.map(|i| vertices.get(i as usize).copied());
        if let [Some(a), Some(b), Some(c)] = v {
            e.agregar_triangulo([a, b, c], color_cara);
        }
    }
    for &(a, b) in &m.aristas {
        e.agregar_linea(mundo(a), mundo(b), color_arista);
    }
}

/// Un herraje como formas simples: el tarugo es un cilindro; el tornillo, un cono de 90°
/// en la cabeza (si se conoce su diámetro) y un cilindro en el resto del largo. Con
/// `color`, todo de ese color (vista previa).
fn agregar_herraje(e: &mut Escena, h: &Herraje, color: Option<Color>) {
    let inicio = h.inicio.as_vec3();
    let eje = h.eje.as_vec3().normalize_or_zero();
    if eje == Vec3::ZERO {
        return;
    }
    match h.tipo {
        TipoHerraje::Tarugo { diametro, largo } => {
            let r = (diametro / 2.0) as f32;
            let c = color.unwrap_or(srgb(COLOR_TARUGO));
            agregar_cilindro(e, inicio, eje, r, r, largo as f32, c);
        }
        TipoHerraje::Tornillo {
            diametro,
            largo,
            cabeza,
        } => {
            let metal = color.unwrap_or(srgb(COLOR_METAL));
            let r = (diametro / 2.0) as f32;
            let rc = (cabeza / 2.0) as f32;
            let largo = largo as f32;
            // Cabeza fresada de 90°: baja tanto como se achica el radio.
            let alto_cabeza = if rc > r { (rc - r).min(largo) } else { 0.0 };
            if alto_cabeza > 0.0 {
                agregar_cilindro(e, inicio, eje, rc, r, alto_cabeza, metal);
            }
            let resto = largo - alto_cabeza;
            if resto > 0.0 {
                agregar_cilindro(e, inicio + eje * alto_cabeza, eje, r, r, resto, metal);
            }
        }
        TipoHerraje::Perno { diametro, largo } => {
            let r = (diametro / 2.0) as f32;
            let metal = color.unwrap_or(srgb(COLOR_METAL));
            agregar_cilindro(e, inicio, eje, r, r, largo as f32, metal);
        }
        TipoHerraje::Excentrica { diametro, alto } => {
            let r = (diametro / 2.0) as f32;
            let c = color.unwrap_or(srgb(COLOR_EXCENTRICA));
            agregar_cilindro(e, inicio, eje, r, r, alto as f32, c);
        }
        TipoHerraje::Cazoleta {
            diametro,
            alto,
            brazo,
        } => {
            let metal = color.unwrap_or(srgb(COLOR_METAL));
            let r = (diametro / 2.0) as f32;
            agregar_cilindro(e, inicio, eje, r, r, alto as f32, metal);
            // El brazo, de la cazoleta a la base, por afuera de la puerta.
            let hasta = brazo.as_vec3() - inicio;
            let largo = hasta.length();
            if largo > 0.0 {
                agregar_cilindro(
                    e,
                    inicio,
                    hasta / largo,
                    RADIO_BRAZO,
                    RADIO_BRAZO,
                    largo,
                    metal,
                );
            }
        }
        TipoHerraje::Corredera {
            largo,
            alto,
            espesor,
            arriba,
            costado,
        } => {
            let metal = color.unwrap_or(srgb(COLOR_METAL));
            agregar_caja_herraje(
                e,
                inicio,
                [
                    eje * largo as f32,
                    arriba.as_vec3() * alto as f32,
                    costado.as_vec3() * espesor as f32,
                ],
                metal,
            );
        }
    }
}

/// Una caja de herraje: una esquina y sus tres aristas (en cualquier orden).
fn agregar_caja_herraje(e: &mut Escena, o: Vec3, aristas: [Vec3; 3], color: Color) {
    let centro = o + (aristas[0] + aristas[1] + aristas[2]) / 2.0;
    for k in 0..3 {
        let (a, b) = (aristas[(k + 1) % 3], aristas[(k + 2) % 3]);
        for desde in [o, o + aristas[k]] {
            let mut q = [desde, desde + a, desde + a + b, desde + b];
            // Que la cara mire hacia afuera.
            let medio = desde + (a + b) / 2.0;
            if (q[1] - q[0]).cross(q[2] - q[0]).dot(medio - centro) < 0.0 {
                q.reverse();
            }
            e.agregar_triangulo_herraje([q[0], q[1], q[2]], color);
            e.agregar_triangulo_herraje([q[0], q[2], q[3]], color);
        }
    }
}

/// Cilindro (o tronco de cono) de herraje, con sus dos tapas.
fn agregar_cilindro(
    e: &mut Escena,
    base: Vec3,
    eje: Vec3,
    radio_base: f32,
    radio_fin: f32,
    alto: f32,
    color: Color,
) {
    // x, y, eje forman una base de mano derecha.
    let x = eje.any_orthonormal_vector();
    let y = eje.cross(x);
    let fin = base + eje * alto;
    let punto = |centro: Vec3, radio: f32, i: u32| {
        let a = TAU * i as f32 / LADOS_HERRAJE as f32;
        centro + (x * a.cos() + y * a.sin()) * radio
    };
    for i in 0..LADOS_HERRAJE {
        let (b0, b1) = (punto(base, radio_base, i), punto(base, radio_base, i + 1));
        let (f0, f1) = (punto(fin, radio_fin, i), punto(fin, radio_fin, i + 1));
        // Costado (x, y, eje es mano derecha: el giro va antihorario visto desde la punta).
        e.agregar_triangulo_herraje([b0, b1, f1], color);
        e.agregar_triangulo_herraje([b0, f1, f0], color);
        // Tapas: la de la base mira hacia -eje y la del fin hacia +eje.
        e.agregar_triangulo_herraje([base, b1, b0], color);
        e.agregar_triangulo_herraje([fin, f0, f1], color);
    }
}

pub fn agregar_pieza(e: &mut Escena, p: &Pieza, color_cara: Color, color_arista: Color) {
    for cara in Cara::TODAS {
        let esquinas = esquinas_de_cara(p, cara).map(|v| v.as_vec3());
        e.agregar_cuadrilatero(esquinas, normal(p, cara).as_vec3(), color_cara);
    }
    for (a, b) in aristas(p) {
        e.agregar_linea(a.as_vec3(), b.as_vec3(), color_arista);
    }
}

pub fn color(c: Color32) -> Color {
    c.to_normalized_gamma_f32()
}

pub fn srgb(c: [u8; 3]) -> Color {
    color(Color32::from_rgb(c[0], c[1], c[2]))
}

fn con_opacidad(c: Color, opacidad: f32) -> Color {
    [c[0], c[1], c[2], c[3] * opacidad]
}

fn mezclar(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mezclar_va_de_un_color_al_otro() {
        let a = [0.0, 0.0, 0.0, 1.0];
        let b = [1.0, 0.5, 0.0, 1.0];
        assert_eq!(mezclar(a, b, 0.0), a);
        assert_eq!(mezclar(a, b, 1.0), b);
        assert_eq!(mezclar(a, b, 0.5), [0.5, 0.25, 0.0, 1.0]);
    }
}
