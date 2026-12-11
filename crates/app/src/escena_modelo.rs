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
use render::{ColoresPieza, Escena, Figura, Veta};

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
/// Colores de la habitación (solo para dibujar): paredes blanco tiza, zócalo blanco, piso
/// de madera clara y aristas grises, que no compiten con las del mueble.
const COLOR_PARED: [u8; 3] = [228, 225, 218];
const COLOR_ZOCALO: [u8; 3] = [245, 245, 242];
const COLOR_PISO: [u8; 3] = [176, 150, 118];
const COLOR_ARISTA_HABITACION: [u8; 3] = [120, 120, 124];
/// Las referencias importadas: un gris azulado claro, que no se confunde con una madera.
const COLOR_REFERENCIA: [u8; 3] = [168, 184, 204];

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
    flechas_veta: bool,
    flecha: Color,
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
            doc.proyecto
                .piezas
                .get(id)
                .is_some_and(|p| doc.proyecto.se_ve(p))
                && !reemplazadas.contains(id)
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
        g.escena.veta = veta_de(doc, p);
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
    g.escena.veta = None;
    if flechas_veta {
        agregar_flechas_veta(&mut g.escena, doc, reemplazadas, flecha);
    }
    if let Some(h) = doc.proyecto.habitacion.as_ref().filter(|h| h.visible) {
        agregar_habitacion(&mut g.escena, h);
    }
    for r in doc.proyecto.referencias.iter().filter(|r| r.visible) {
        agregar_referencia(&mut g.escena, r);
    }
    for h in &herrajes {
        agregar_herraje(&mut g.escena, h, None);
    }
    for t in doc.proyecto.tiradores.values() {
        // Los que chocan van en rojo en la capa de móviles.
        if reemplazadas.contains(&t.pieza) || tiradores_rojos.contains(&t.id) {
            continue;
        }
        if let Some(p) = doc
            .proyecto
            .pieza(t.pieza)
            .filter(|p| doc.proyecto.se_ve(p))
        {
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
        e.veta = veta_de(doc, p);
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
        e.veta = veta_de(doc, p);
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
    e.veta = None;
    // Los tiradores quietos que chocan (los de lo abierto ya van arriba).
    for id in &ajustes.tiradores_rojos {
        let Some(t) = doc.proyecto.tiradores.get(id) else {
            continue;
        };
        if ajustes.reemplazadas.contains(&t.pieza) {
            continue;
        }
        if let Some(p) = doc
            .proyecto
            .pieza(t.pieza)
            .filter(|p| doc.proyecto.se_ve(p))
        {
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
        let ocultas = union.piezas.iter().any(|id| {
            doc.proyecto
                .pieza(*id)
                .is_none_or(|p| !doc.proyecto.se_ve(p))
        });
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

/// Paredes, zócalo y piso. No se eligen con el mouse (van sin pieza).
fn agregar_habitacion(e: &mut Escena, h: &nucleo::Habitacion) {
    use nucleo::habitacion::Parte;
    for c in h.cajas() {
        let color = srgb(match c.parte {
            Parte::Pared(_) => COLOR_PARED,
            Parte::Zocalo(_) => COLOR_ZOCALO,
            Parte::Piso => COLOR_PISO,
        });
        agregar_caja(e, c.min.as_vec3(), c.max.as_vec3(), color);
        // El zócalo y el piso con todas sus aristas; las paredes, con su contorno.
        if c.parte != Parte::Piso && !matches!(c.parte, Parte::Pared(_)) {
            for (a, b) in aristas_caja(c.min.as_vec3(), c.max.as_vec3()) {
                e.agregar_linea(a, b, srgb(COLOR_ARISTA_HABITACION));
            }
        }
    }
    for (a, b) in h.aristas() {
        e.agregar_linea(a.as_vec3(), b.as_vec3(), srgb(COLOR_ARISTA_HABITACION));
    }
}

/// Una referencia importada, de las dos caras (el archivo no garantiza para dónde mira
/// cada triángulo) y sin aristas: no es una pieza.
fn agregar_referencia(e: &mut Escena, r: &nucleo::referencia::Referencia) {
    let color = srgb(COLOR_REFERENCIA);
    let origen = r.origen.as_vec3();
    for t in &r.malla.triangulos {
        let [a, b, c] = t.map(|v| origen + Vec3::from_array(v));
        e.agregar_triangulo([a, b, c], color);
        e.agregar_triangulo([a, c, b], color);
    }
}

/// Una caja alineada con los ejes, con sus seis caras hacia afuera.
fn agregar_caja(e: &mut Escena, a: Vec3, b: Vec3, color: Color) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let caras = [
        (
            [
                p(a.x, a.y, a.z),
                p(a.x, b.y, a.z),
                p(b.x, b.y, a.z),
                p(b.x, a.y, a.z),
            ],
            Vec3::NEG_Z,
        ),
        (
            [
                p(a.x, a.y, b.z),
                p(b.x, a.y, b.z),
                p(b.x, b.y, b.z),
                p(a.x, b.y, b.z),
            ],
            Vec3::Z,
        ),
        (
            [
                p(a.x, a.y, a.z),
                p(b.x, a.y, a.z),
                p(b.x, a.y, b.z),
                p(a.x, a.y, b.z),
            ],
            Vec3::NEG_Y,
        ),
        (
            [
                p(a.x, b.y, a.z),
                p(a.x, b.y, b.z),
                p(b.x, b.y, b.z),
                p(b.x, b.y, a.z),
            ],
            Vec3::Y,
        ),
        (
            [
                p(a.x, a.y, a.z),
                p(a.x, a.y, b.z),
                p(a.x, b.y, b.z),
                p(a.x, b.y, a.z),
            ],
            Vec3::NEG_X,
        ),
        (
            [
                p(b.x, a.y, a.z),
                p(b.x, b.y, a.z),
                p(b.x, b.y, b.z),
                p(b.x, a.y, b.z),
            ],
            Vec3::X,
        ),
    ];
    for (esquinas, normal) in caras {
        e.agregar_cuadrilatero(esquinas, normal, color);
    }
}

/// Las doce aristas de una caja alineada con los ejes.
fn aristas_caja(a: Vec3, b: Vec3) -> Vec<(Vec3, Vec3)> {
    let esquina = |i: usize| {
        Vec3::new(
            if i & 1 == 0 { a.x } else { b.x },
            if i & 2 == 0 { a.y } else { b.y },
            if i & 4 == 0 { a.z } else { b.z },
        )
    };
    let mut v = Vec::new();
    for i in 0..8 {
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                v.push((esquina(i), esquina(i | bit)));
            }
        }
    }
    v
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

/// La veta de una pieza para el modo realista, con los datos de su madera (`color_veta`,
/// `escala_veta_mm` y `figura` del JSON). Los tableros, las piezas «sin veta» y las maderas
/// sin esos datos van lisas.
pub fn veta_de(doc: &Documento, p: &Pieza) -> Option<Veta> {
    // Con color de identificación se ve el color, no la madera.
    if p.veta == nucleo::pieza::Veta::SinVeta || p.color.is_some() {
        return None;
    }
    let nucleo::Material::Madera(m) = doc.material(&p.material)? else {
        return None;
    };
    let veta = nucleo::material::color_desde_hex(m.color_veta.as_deref()?)?;
    let escala = m.escala_veta_mm.filter(|e| *e > 0.0)?;
    let base = nucleo::material::color_desde_hex(&m.color_base)?;
    let tono = std::array::from_fn(|i| f32::from(veta[i]) / f32::from(base[i].max(1)));
    let t = &p.transformacion;
    let a_mundo =
        glam::Affine3A::from_rotation_translation(t.rotacion.as_quat(), t.posicion.as_vec3());
    Some(Veta {
        a_local: a_mundo.inverse(),
        escala_mm: escala as f32,
        a_lo_ancho: p.veta == nucleo::pieza::Veta::Ancho,
        figura: Figura::desde_texto(m.figura.as_deref().unwrap_or_default()),
        // Del número de la pieza: cada una con su dibujo, siempre el mismo.
        semilla: (p.id.0.wrapping_mul(2_654_435_761) >> 24) as u8,
        tono,
    })
}

/// Flechas sobre las dos caras grandes de cada pieza con veta, en la dirección de la veta.
fn agregar_flechas_veta(
    e: &mut Escena,
    doc: &Documento,
    reemplazadas: &BTreeSet<IdPieza>,
    color: Color,
) {
    for p in doc.proyecto.piezas_visibles() {
        if reemplazadas.contains(&p.id) || veta_de(doc, p).is_none() {
            continue;
        }
        let m = &p.medidas;
        let (eje, otro, largo) = if p.veta == nucleo::pieza::Veta::Ancho {
            (DVec3::Y, DVec3::X, m.ancho)
        } else {
            (DVec3::X, DVec3::Y, m.largo)
        };
        let ancho_otro = if p.veta == nucleo::pieza::Veta::Ancho {
            m.largo
        } else {
            m.ancho
        };
        let mitad = largo * 0.3;
        let punta = (largo * 0.08).min(ancho_otro * 0.3);
        // Un poquito afuera de cada cara, para que no se pierda dentro de la madera.
        for z in [-0.5, m.espesor + 0.5] {
            let centro = DVec3::new(m.largo / 2.0, m.ancho / 2.0, z);
            let a = centro - eje * mitad;
            let b = centro + eje * mitad;
            let mundo = |v: DVec3| p.transformacion.aplicar(v).as_vec3();
            e.agregar_linea(mundo(a), mundo(b), color);
            for lado in [-1.0, 1.0] {
                let c = b - eje * punta + otro * punta * 0.6 * lado;
                e.agregar_linea(mundo(b), mundo(c), color);
            }
        }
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
    fn solo_la_madera_con_datos_lleva_veta() {
        let mut doc =
            Documento::new(nucleo::Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        let pieza = |doc: &mut Documento, material: &str| {
            let id = doc.proyecto.reservar_id();
            Pieza::desde_caja(
                id,
                DVec3::new(100.0, 0.0, 0.0),
                [DVec3::X, DVec3::Y, DVec3::Z],
                [600.0, 300.0, 20.0],
                nucleo::IdMaterial::from(material),
            )
            .unwrap_or_else(|| panic!("medidas válidas"))
        };
        let mut pino = pieza(&mut doc, "pino_elliottii_taeda");
        let v = veta_de(&doc, &pino).unwrap_or_else(|| panic!("el pino tiene veta"));
        // data/maderas.json: 8 mm entre anillos, veta recta, a lo largo.
        assert_eq!(v.escala_mm, 8.0);
        assert_eq!(v.figura, Figura::Recta);
        assert!(!v.a_lo_ancho);
        // El origen de la pieza es el (0, 0, 0) de sus coordenadas.
        assert!(
            v.a_local
                .transform_point3(Vec3::new(100.0, 0.0, 0.0))
                .length()
                < 1e-4
        );
        assert!(
            v.tono.iter().all(|c| *c > 0.0 && *c < 1.0),
            "la veta es más oscura"
        );
        pino.veta = nucleo::pieza::Veta::Ancho;
        assert!(veta_de(&doc, &pino).is_some_and(|v| v.a_lo_ancho));
        pino.veta = nucleo::pieza::Veta::SinVeta;
        assert!(veta_de(&doc, &pino).is_none());
        let melamina = pieza(&mut doc, "melamina");
        assert!(veta_de(&doc, &melamina).is_none(), "los tableros van lisos");
    }

    #[test]
    fn mezclar_va_de_un_color_al_otro() {
        let a = [0.0, 0.0, 0.0, 1.0];
        let b = [1.0, 0.5, 0.0, 1.0];
        assert_eq!(mezclar(a, b, 0.0), a);
        assert_eq!(mezclar(a, b, 1.0), b);
        assert_eq!(mezclar(a, b, 0.5), [0.5, 0.25, 0.0, 1.0]);
    }
}
