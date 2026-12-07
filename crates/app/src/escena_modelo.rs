//! Arma la escena del visor (render) a partir del modelo (nucleo + geometria).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use egui::Color32;
use geometria::cache::{CacheMallas, MallaPieza};
use geometria::herrajes::{self, Clase, Lado};
use geometria::picking::MallasPiezas;
use geometria::pieza::{Cara, aristas, esquinas_de_cara, normal};
use geometria::uniones::calcular_en;
use glam::{DVec3, Vec3};
use nucleo::union::{Herraje, Operacion};
use nucleo::{IdPieza, Pieza};
use render::escena::{Color, SIN_PIEZA};
use render::{ColoresPieza, Escena};

use crate::documento::Documento;
use crate::herramientas::AjustesEscena;
use crate::tema::Paleta;

/// Cuánto se tiñen las caras de una pieza seleccionada con el color de selección.
const TINTE_SELECCION: f32 = 0.35;
/// Cuánto se tiñe de rojo lo que choca.
const TINTE_CHOQUE: f32 = 0.6;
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
const COLOR_METAL: [u8; 3] = [150, 154, 160];

/// La geometría del modelo, armada solo cuando cambia el modelo (no con la selección).
#[derive(Default)]
pub struct GeometriaModelo {
    pub escena: Escena,
    /// De qué pieza es cada entrada de la tabla de colores: `piezas[i]` es la entrada
    /// `i + 1` (la 0 es "sin pieza").
    pub piezas: Vec<IdPieza>,
    /// Los cortes de cada pieza, para dibujar con los suyos a las que se mueven.
    operaciones: HashMap<IdPieza, Vec<Operacion>>,
    /// Las mallas cortadas que se dibujaron, para elegir con el mouse lo que se ve.
    pub mallas: Arc<MallasPiezas>,
}

/// Con una unión en vista previa, los rayos X se prenden solos: los herrajes quedan adentro
/// de las piezas.
pub fn con_rayos_x(doc: &Documento, rayos_x: bool) -> bool {
    rayos_x || doc.previa_union().is_some()
}

/// Todas las piezas visibles menos las `reemplazadas` (las que se están moviendo), con sus
/// cortes (de la caché, que los calcula en otro hilo; mientras tanto va la caja lisa) y los
/// herrajes de sus uniones. Las piezas no llevan color: lo toman de la tabla que arma
/// [`colores_del_proyecto`].
pub fn geometria_del_proyecto(
    doc: &Documento,
    reemplazadas: &BTreeSet<IdPieza>,
    tiradores_rojos: &BTreeSet<nucleo::IdTirador>,
    sin_herrajes: &BTreeSet<nucleo::IdUnion>,
    cache: &mut CacheMallas,
) -> GeometriaModelo {
    let previa = doc.previa_union();
    let mut g = GeometriaModelo::default();

    // Cada unión se calcula una sola vez: da los cortes de las dos piezas y los herrajes.
    let mut herrajes: Vec<Herraje> = Vec::new();
    for union in doc.proyecto.uniones.values() {
        // La que se está editando se ve como vista previa.
        if previa.is_some_and(|p| p.id == union.id) {
            continue;
        }
        let r = calcular_en(union, &doc.proyecto);
        for (id, op) in r.operaciones {
            g.operaciones.entry(id).or_default().push(op);
        }
        let visibles = union.piezas.iter().all(|id| {
            doc.proyecto.piezas.get(id).is_some_and(|p| !p.oculta) && !reemplazadas.contains(id)
        });
        // Los de `sin_herrajes` los dibuja «Ver simulación», con el color de su semáforo.
        if visibles && !sin_herrajes.contains(&union.id) {
            herrajes.extend(r.herrajes);
        }
    }

    let sin_color = [0.0; 4];
    let mut mallas = MallasPiezas::new();
    for p in doc.proyecto.piezas_visibles() {
        if reemplazadas.contains(&p.id) {
            continue;
        }
        g.piezas.push(p.id);
        g.escena.pieza = u32::try_from(g.piezas.len()).unwrap_or(SIN_PIEZA);
        let malla = g
            .operaciones
            .get(&p.id)
            .and_then(|ops| cache.malla(p.id, &p.medidas, ops));
        match malla {
            Some(m) => {
                agregar_pieza_cortada(&mut g.escena, p, &m, sin_color, sin_color);
                mallas.insert(p.id, m);
            }
            None => agregar_pieza(&mut g.escena, p, sin_color, sin_color),
        }
    }
    g.mallas = Arc::new(mallas);
    g.escena.pieza = SIN_PIEZA;
    for h in &herrajes {
        agregar_herraje(&mut g.escena, h, None);
    }
    for t in doc.proyecto.tiradores.values() {
        // Los que chocan van en rojo en la capa de móviles.
        if reemplazadas.contains(&t.pieza) || tiradores_rojos.contains(&t.id) {
            continue;
        }
        if let Some(p) = doc.proyecto.pieza(t.pieza).filter(|p| !p.oculta) {
            agregar_tirador(&mut g.escena, t, p, None);
        }
    }
    let vivas: HashSet<IdPieza> = doc.proyecto.piezas.keys().copied().collect();
    cache.retener(&vivas);
    g
}

/// El color de cada pieza de la geometría: el de su material, con la selección y lo que está
/// bajo el mouse resaltados, y las de afuera del grupo abierto atenuadas. En rayos X, las
/// caras son casi transparentes.
pub fn colores_del_proyecto(
    doc: &Documento,
    paleta: &Paleta,
    geometria: &GeometriaModelo,
    ajustes: &AjustesEscena,
    rayos_x: bool,
) -> Vec<ColoresPieza> {
    let seleccion = color(paleta.seleccion_visor);
    let rojo = color(paleta.error);
    let aristas = color(paleta.aristas);
    let fondo = color(paleta.fondo_visor);
    let opacidad = if rayos_x { OPACIDAD_RAYOS_X } else { 1.0 };
    geometria
        .piezas
        .iter()
        .map(|id| {
            let Some(p) = doc.proyecto.piezas.get(id) else {
                return ColoresPieza {
                    cara: [0.0; 4],
                    arista: [0.0; 4],
                };
            };
            let base = srgb(doc.color_de_pieza(p));
            let (cara, arista) = if ajustes.rojas.contains(&p.id) {
                (mezclar(base, rojo, TINTE_CHOQUE), rojo)
            } else if doc.esta_seleccionada(p.id) {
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
            ColoresPieza {
                cara: con_opacidad(cara, opacidad),
                arista,
            }
        })
        .collect()
}

/// Lo que cambia con el mouse: las piezas provisorias de la herramienta (movidas o copias),
/// dibujadas como seleccionadas, y los herrajes de la unión en vista previa. Son pocas
/// cosas, así que llevan sus colores en los vértices.
pub fn moviles(
    doc: &Documento,
    paleta: &Paleta,
    geometria: &GeometriaModelo,
    ajustes: &AjustesEscena,
    rayos_x: bool,
    cache: &mut CacheMallas,
) -> Escena {
    let mut e = Escena::default();
    let seleccion = color(paleta.seleccion_visor);
    let opacidad = if rayos_x { OPACIDAD_RAYOS_X } else { 1.0 };
    for p in &ajustes.extra {
        let base = srgb(doc.color_de_pieza(p));
        let cara = con_opacidad(mezclar(base, seleccion, TINTE_SELECCION), opacidad);
        let malla = geometria
            .operaciones
            .get(&p.id)
            .and_then(|ops| cache.malla(p.id, &p.medidas, ops));
        match malla {
            Some(m) => agregar_pieza_cortada(&mut e, p, &m, cara, seleccion),
            None => agregar_pieza(&mut e, p, cara, seleccion),
        }
        // Los tiradores van con su pieza.
        for t in doc.proyecto.tiradores_de(p.id) {
            agregar_tirador(&mut e, t, p, None);
        }
    }
    let rojo = color(paleta.error);
    for p in &ajustes.abiertas {
        let base = srgb(doc.color_de_pieza(p));
        let (cara, arista) = if ajustes.rojas.contains(&p.id) {
            (mezclar(base, rojo, TINTE_CHOQUE), rojo)
        } else if doc.esta_seleccionada(p.id) {
            (mezclar(base, seleccion, TINTE_SELECCION), seleccion)
        } else {
            (base, color(paleta.aristas))
        };
        let cara = con_opacidad(cara, opacidad);
        let malla = geometria
            .operaciones
            .get(&p.id)
            .and_then(|ops| cache.malla(p.id, &p.medidas, ops));
        match malla {
            Some(m) => agregar_pieza_cortada(&mut e, p, &m, cara, arista),
            None => agregar_pieza(&mut e, p, cara, arista),
        }
        for t in doc.proyecto.tiradores_de(p.id) {
            let c = ajustes.tiradores_rojos.contains(&t.id).then_some(rojo);
            agregar_tirador(&mut e, t, p, c);
        }
    }
    // Los tiradores quietos que chocan (los de lo abierto ya van arriba).
    for id in &ajustes.tiradores_rojos {
        let Some(t) = doc.proyecto.tiradores.get(id) else {
            continue;
        };
        if ajustes.reemplazadas.contains(&t.pieza) {
            continue;
        }
        if let Some(p) = doc.proyecto.pieza(t.pieza).filter(|p| !p.oculta) {
            agregar_tirador(&mut e, t, p, Some(rojo));
        }
    }
    agregar_herrajes_abiertos(&mut e, doc);
    if let Some(u) = doc.previa_union() {
        for h in &calcular_en(u, &doc.proyecto).herrajes {
            agregar_herraje(&mut e, h, Some(seleccion));
        }
    }
    e
}

/// Los herrajes de las uniones de los cajones y puertas abiertos (la geometría los saca,
/// porque tienen una pieza movida). Cada parte va con su pieza: la cazoleta y el brazo con
/// la puerta, el riel del cajón con el cajón, el del medio a mitad de camino y lo que está
/// en el lateral, quieto. Las uniones de adentro del cajón (entre dos piezas que se mueven
/// juntas) van enteras con él.
fn agregar_herrajes_abiertos(e: &mut Escena, doc: &Documento) {
    use simulacion::cinematica::Tipo;
    let abiertos = doc.abiertos();
    if abiertos.is_empty() {
        return;
    }
    for union in doc.proyecto.uniones.values() {
        if doc.previa_union().is_some_and(|p| p.id == union.id) {
            continue;
        }
        let ocultas = union
            .piezas
            .iter()
            .any(|id| doc.proyecto.pieza(*id).is_none_or(|p| p.oculta));
        if ocultas {
            continue;
        }
        let de = |id| abiertos.iter().find(|(m, _)| m.piezas.contains(id));
        let (a, b) = (de(&union.piezas[0]), de(&union.piezas[1]));
        let (movil, f, entera) = match (a, b) {
            (Some(x), Some(y)) if x.0.union == y.0.union => (x.0, x.1, true),
            (Some(x), None) | (None, Some(x)) => (x.0, x.1, false),
            _ => continue,
        };
        let total = movil.movimiento(f);
        let medio = match movil.tipo {
            Tipo::Cajon { .. } => movil.movimiento(f / 2.0),
            Tipo::Puerta { .. } => movil.movimiento(f),
        };
        for h in &calcular_en(union, &doc.proyecto).herrajes {
            let c = srgb(color_herraje(herrajes::clase(&h.tipo)));
            for (lado, tris) in herrajes::partes(h) {
                let mov = match (entera, lado) {
                    (true, _) | (false, Lado::Movil) => Some(&total),
                    (false, Lado::Medio) => Some(&medio),
                    (false, Lado::Fijo) => None,
                    // El brazo va de la cazoleta movida a la base quieta.
                    (false, Lado::Brazo) => {
                        let mover = |p: DVec3| total.aplicar_punto(p);
                        for t in herrajes::brazo_movido(h, &mover) {
                            e.agregar_triangulo_herraje(t.map(DVec3::as_vec3), c);
                        }
                        continue;
                    }
                };
                for t in tris {
                    let t = mov.map_or(t, |m| t.map(|v| m.aplicar_punto(v)));
                    e.agregar_triangulo_herraje(t.map(DVec3::as_vec3), c);
                }
            }
        }
    }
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

/// Un herraje con las formas de [`geometria::herrajes`]. Con `color`, todo de ese color
/// (vista previa); si no, el de su clase.
pub fn agregar_herraje(e: &mut Escena, h: &Herraje, color: Option<Color>) {
    let c = color.unwrap_or_else(|| srgb(color_herraje(herrajes::clase(&h.tipo))));
    for t in herrajes::triangulos(h) {
        e.agregar_triangulo_herraje(t.map(DVec3::as_vec3), c);
    }
}

/// Un tirador sobre su pieza (que puede estar movida). Con `color`, todo de ese color.
pub fn agregar_tirador(e: &mut Escena, t: &nucleo::Tirador, p: &Pieza, color: Option<Color>) {
    let c = color.unwrap_or_else(|| srgb(color_herraje(Clase::Metal)));
    for tri in herrajes::triangulos_tirador(t, p) {
        e.agregar_triangulo_herraje(tri.map(DVec3::as_vec3), c);
    }
}

/// El color sRGB con que se ve un herraje (también en el OBJ).
pub fn color_herraje(c: Clase) -> [u8; 3] {
    match c {
        Clase::Madera => COLOR_TARUGO,
        Clase::Metal => COLOR_METAL,
        Clase::Excentrica => COLOR_EXCENTRICA,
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
