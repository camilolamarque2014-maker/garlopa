//! Despiece o lista de corte (especificación 7.1): las piezas agrupadas, con medida
//! terminada y de corte, veta, tapacantos y un resumen de sus mecanizados.
//!
//! Es lógica pura. Los mecanizados de cada pieza (agujeros, ranuras…) los calcula
//! `geometria` a partir de las uniones y llegan en [`Mecanizados`].
//!
//! **Piezas iguales:** dos piezas van en la misma fila si tienen el mismo material, las
//! mismas medidas, la misma veta y, dando vuelta una de ellas (girándola media vuelta
//! sobre alguno de sus ejes), los mismos mecanizados y tapacantos. Si para que coincidan
//! hay que reflejarla (como el lateral izquierdo y el derecho de un módulo), también van
//! juntas, marcadas «en espejo»: en el taller se cortan igual pero se perforan al revés.

use std::collections::HashMap;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::insumos::Insumos;
use crate::material::{EspesorComercial, IdMaterial, Material, MedidasComerciales};
use crate::pieza::{IdPieza, Medidas, Pieza, Tapacanto, Tapacantos, Veta};
use crate::proyecto::Proyecto;
use crate::union::{Herraje, IdUnion, Operacion};

/// Lo que el usuario puede cambiar del despiece. Se guarda con el proyecto. `None` quiere
/// decir «usar el valor de `data/insumos.json`».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpcionesDespiece {
    pub sobremedida_largo_mm: Option<f64>,
    pub sobremedida_ancho_mm: Option<f64>,
    pub hoja_placa_mm: Option<f64>,
    pub hoja_macizo_mm: Option<f64>,
    /// En placas, cortar más chico el espesor del tapacanto de cada canto, para que con
    /// el canto pegado la pieza quede a medida.
    pub descontar_tapacanto: bool,
}

impl Default for OpcionesDespiece {
    fn default() -> Self {
        Self {
            sobremedida_largo_mm: None,
            sobremedida_ancho_mm: None,
            hoja_placa_mm: None,
            hoja_macizo_mm: None,
            descontar_tapacanto: true,
        }
    }
}

/// Un dato que hace falta y no está en los datos ni en las opciones. La interfaz arma el
/// texto y dice dónde ponerlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DatoFaltante {
    SobremedidaLargo,
    SobremedidaAncho,
    HojaPlaca,
    HojaMacizo,
    ConsumoCola,
    EspesorTapacanto(Tapacanto),
    SobranteTapacanto(Tapacanto),
}

/// Los valores que se usan: el del usuario, si no el de los datos, y si no 0 (con el
/// faltante anotado).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Valores {
    pub sobremedida_largo: f64,
    pub sobremedida_ancho: f64,
    pub hoja_placa: f64,
    pub hoja_macizo: f64,
    pub descontar_tapacanto: bool,
    pub faltan: Vec<DatoFaltante>,
}

impl OpcionesDespiece {
    pub fn valores(&self, insumos: &Insumos) -> Valores {
        let mut faltan = Vec::new();
        let mut elegir = |propio: Option<f64>, dato: Option<f64>, falta: DatoFaltante| {
            propio.or(dato).unwrap_or_else(|| {
                faltan.push(falta);
                0.0
            })
        };
        let sm = &insumos.sobremedidas_macizo;
        let hs = &insumos.hoja_de_sierra_mm;
        let sobremedida_largo = elegir(
            self.sobremedida_largo_mm,
            sm.largo_mm.valor_o_centro(),
            DatoFaltante::SobremedidaLargo,
        );
        let sobremedida_ancho = elegir(
            self.sobremedida_ancho_mm,
            sm.ancho_mm.valor_o_centro(),
            DatoFaltante::SobremedidaAncho,
        );
        let hoja_placa = elegir(
            self.hoja_placa_mm,
            hs.placa.valor_o_centro(),
            DatoFaltante::HojaPlaca,
        );
        let hoja_macizo = elegir(
            self.hoja_macizo_mm,
            hs.macizo.valor_o_centro(),
            DatoFaltante::HojaMacizo,
        );
        Valores {
            sobremedida_largo,
            sobremedida_ancho,
            hoja_placa,
            hoja_macizo,
            descontar_tapacanto: self.descontar_tapacanto,
            faltan,
        }
    }
}

/// Lo que sale de las uniones para el despiece y las compras (lo calcula `geometria`).
#[derive(Clone, Debug, Default)]
pub struct Mecanizados {
    /// Operaciones de cada pieza, en sus coordenadas, de las uniones que están bien.
    pub operaciones: HashMap<IdPieza, Vec<Operacion>>,
    pub herrajes: Vec<Herraje>,
    /// Superficie encolada de cada unión que lleva cola, en mm².
    pub encolado_mm2: Vec<(IdUnion, f64)>,
}

/// Agujeros iguales de una pieza.
#[derive(Clone, Debug, PartialEq)]
pub struct GrupoAgujeros {
    pub diametro: f64,
    pub profundidad: f64,
    /// Atraviesa la pieza.
    pub pasante: bool,
    pub cantidad: u32,
}

/// Cortes rectos iguales (ranuras, rebajes o cajas): medidas en mm.
#[derive(Clone, Debug, PartialEq)]
pub struct GrupoCortes {
    /// A lo largo del corte (en una ranura o un rebaje, lo que recorre la pieza).
    pub largo: f64,
    /// De costado.
    pub ancho: f64,
    pub profundidad: f64,
    pub cantidad: u32,
}

/// Qué mecanizados tiene una pieza, contados por tipo y medida.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResumenOperaciones {
    pub agujeros: Vec<GrupoAgujeros>,
    pub avellanados: u32,
    /// Atraviesan la pieza de punta a punta y se abren a una sola cara.
    pub ranuras: Vec<GrupoCortes>,
    /// Se abren a dos caras (en un canto) o sacan una franja entera.
    pub rebajes: Vec<GrupoCortes>,
    /// Cortes rectos que no llegan de punta a punta (cajas de espiga, ranuras ciegas).
    pub cajas: Vec<GrupoCortes>,
    /// Cortes inclinados: colas de milano, ingletes.
    pub inclinados: u32,
}

impl ResumenOperaciones {
    pub fn esta_vacio(&self) -> bool {
        self.agujeros.is_empty()
            && self.avellanados == 0
            && self.ranuras.is_empty()
            && self.rebajes.is_empty()
            && self.cajas.is_empty()
            && self.inclinados == 0
    }
}

/// Una fila del despiece: piezas iguales.
#[derive(Clone, Debug, PartialEq)]
pub struct FilaDespiece {
    pub piezas: Vec<IdPieza>,
    /// Los nombres distintos de las piezas de la fila, en orden de creación.
    pub nombres: Vec<String>,
    /// Cuántas de las piezas son la imagen en espejo de la primera.
    pub en_espejo: usize,
    pub material: IdMaterial,
    pub tablero: bool,
    pub medidas: Medidas,
    /// Medida a la que se corta: en placas, la terminada menos el tapacanto (si se
    /// descuenta); en macizo, en bruto: con sobremedida y el espesor comercial.
    pub corte: Medidas,
    /// En macizo, el espesor comercial del que sale (por ejemplo, 1"). `None` en placas o
    /// si es más gruesa que todos.
    pub espesor_comercial: Option<EspesorComercial>,
    /// En macizo, cuántas tablas encoladas a lo ancho hacen falta (1 si sale de una
    /// sola). Una tapa más ancha que la tabla comercial más ancha se arma con varias.
    pub tablas_a_lo_ancho: u32,
    pub veta: Veta,
    pub tapacantos: Tapacantos,
    pub operaciones: ResumenOperaciones,
}

impl FilaDespiece {
    pub fn cantidad(&self) -> usize {
        self.piezas.len()
    }

    /// Ancho en bruto de cada tabla de una pieza encolada a lo ancho: su parte del ancho
    /// terminado más la sobremedida (cada tabla se cepilla de canto antes de encolar).
    pub fn ancho_de_cada_tabla(&self, sobremedida_ancho: f64) -> f64 {
        self.medidas.ancho / f64::from(self.tablas_a_lo_ancho.max(1)) + sobremedida_ancho
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Despiece {
    pub filas: Vec<FilaDespiece>,
    /// Piezas cuyo material no se encontró (no entran en el despiece).
    pub sin_material: Vec<IdPieza>,
    /// Los valores usados; `valores.faltan` tiene todos los que faltan en los datos.
    pub valores: Valores,
    /// Los datos que faltan y este despiece usa.
    pub faltan: Vec<DatoFaltante>,
}

/// Arma el despiece de todo el proyecto (también las piezas ocultas: siguen siendo parte
/// del mueble).
pub fn despiece<'m>(
    proyecto: &Proyecto,
    mecanizados: &Mecanizados,
    material: &dyn Fn(&IdMaterial) -> Option<&'m Material>,
    comerciales: &MedidasComerciales,
    insumos: &Insumos,
    opciones: &OpcionesDespiece,
) -> Despiece {
    let valores = opciones.valores(insumos);
    let mut faltan = Vec::new();
    let mut filas: Vec<(FilaDespiece, ClavePieza)> = Vec::new();
    let mut sin_material = Vec::new();
    let vacio = Vec::new();

    for p in proyecto.piezas.values() {
        let Some(m) = material(&p.material) else {
            sin_material.push(p.id);
            continue;
        };
        let ops = mecanizados.operaciones.get(&p.id).unwrap_or(&vacio);
        let clave = ClavePieza::de(p, ops);
        // ¿Es igual a la primera pieza de alguna fila?
        let encontrada = filas
            .iter_mut()
            .find_map(|(fila, k)| coincide(k, &clave).map(|espejo| (fila, espejo)));
        if let Some((fila, espejo)) = encontrada {
            fila.piezas.push(p.id);
            if espejo {
                fila.en_espejo += 1;
            }
            if !fila.nombres.contains(&p.nombre) {
                fila.nombres.push(p.nombre.clone());
            }
            continue;
        }
        let tablero = matches!(m, Material::Tablero(_));
        let (corte, espesor_comercial, tablas_a_lo_ancho) = if tablero {
            (
                medida_corte_placa(p, &valores, insumos, &mut faltan),
                None,
                1,
            )
        } else {
            medida_bruta_macizo(&p.medidas, &valores, comerciales)
        };
        let fila = FilaDespiece {
            piezas: vec![p.id],
            nombres: vec![p.nombre.clone()],
            en_espejo: 0,
            material: p.material.clone(),
            tablero,
            medidas: p.medidas,
            corte,
            espesor_comercial,
            tablas_a_lo_ancho,
            veta: p.veta,
            tapacantos: p.tapacantos,
            operaciones: resumir(ops, &p.medidas),
        };
        filas.push((fila, clave));
    }

    let hay_macizo = filas.iter().any(|(f, _)| !f.tablero);
    // Solo cuentan los datos que este despiece usa.
    faltan.extend(valores.faltan.iter().copied().filter(|f| {
        matches!(
            f,
            DatoFaltante::SobremedidaLargo | DatoFaltante::SobremedidaAncho
        ) && hay_macizo
    }));
    faltan.sort();
    faltan.dedup();

    let mut filas: Vec<FilaDespiece> = filas.into_iter().map(|(f, _)| f).collect();
    filas.sort_by(|a, b| {
        a.material
            .0
            .cmp(&b.material.0)
            .then(b.medidas.espesor.total_cmp(&a.medidas.espesor))
            .then(b.medidas.largo.total_cmp(&a.medidas.largo))
            .then(b.medidas.ancho.total_cmp(&a.medidas.ancho))
    });
    Despiece {
        filas,
        sin_material,
        valores,
        faltan,
    }
}

// --- Piezas iguales -------------------------------------------------------------------

/// Para encontrar rápido las candidatas: material, medidas y veta (redondeadas).
#[derive(Clone, Debug, PartialEq)]
struct ClaveBase {
    material: IdMaterial,
    medidas: [i64; 3],
    veta: Veta,
}

#[derive(Clone, Debug)]
struct ClavePieza {
    base: ClaveBase,
    /// Las operaciones, sin redondear (se transforman al comparar).
    ops: Vec<Operacion>,
    /// Las operaciones redondeadas y ordenadas, tal como están.
    huella: Vec<Vec<i64>>,
    tapacantos: Tapacantos,
    medidas: DVec3,
}

impl ClavePieza {
    fn de(p: &Pieza, ops: &[Operacion]) -> Self {
        Self {
            base: ClaveBase {
                material: p.material.clone(),
                medidas: [
                    redondear(p.medidas.largo),
                    redondear(p.medidas.ancho),
                    redondear(p.medidas.espesor),
                ],
                veta: p.veta,
            },
            ops: ops.to_vec(),
            huella: huella(ops, [1.0; 3], p.medidas.como_vector()),
            tapacantos: p.tapacantos,
            medidas: p.medidas.como_vector(),
        }
    }
}

/// Las ocho maneras de poner una caja sobre sí misma sin moverla de lugar: signos de los
/// tres ejes. Con producto +1 son giros de media vuelta (la misma pieza dada vuelta); con
/// −1, reflexiones (la pieza en espejo). Primero los giros.
const SIMETRIAS: [[f64; 3]; 8] = [
    [1.0, 1.0, 1.0],
    [1.0, -1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [-1.0, 1.0, 1.0],
    [1.0, -1.0, 1.0],
    [1.0, 1.0, -1.0],
    [-1.0, -1.0, -1.0],
];

/// Si la pieza `nueva` es igual a `primera`: `Some(false)` si es la misma (quizás dada
/// vuelta), `Some(true)` si es su espejo, `None` si no.
fn coincide(primera: &ClavePieza, nueva: &ClavePieza) -> Option<bool> {
    if primera.base != nueva.base || primera.ops.len() != nueva.ops.len() {
        return None;
    }
    SIMETRIAS.iter().find_map(|s| {
        let igual = tapacantos_con(nueva.tapacantos, *s) == primera.tapacantos
            && huella(&nueva.ops, *s, nueva.medidas) == primera.huella;
        igual.then_some(s[0] * s[1] * s[2] < 0.0)
    })
}

fn huella(ops: &[Operacion], s: [f64; 3], medidas: DVec3) -> Vec<Vec<i64>> {
    let s = DVec3::from(s);
    let c = medidas * 0.5;
    let t = |p: DVec3| c + s * (p - c);
    let mut v: Vec<Vec<i64>> = ops
        .iter()
        .map(|op| match op {
            Operacion::Agujero {
                boca,
                eje,
                diametro,
                profundidad,
            } => {
                let mut k = vec![0];
                k.extend(cuantos(t(*boca)));
                k.extend(cuantos(s * *eje));
                k.push(redondear(*diametro));
                k.push(redondear(*profundidad));
                k
            }
            Operacion::Avellanado {
                boca,
                eje,
                diametro,
                diametro_fondo,
            } => {
                let mut k = vec![1];
                k.extend(cuantos(t(*boca)));
                k.extend(cuantos(s * *eje));
                k.push(redondear(*diametro));
                k.push(redondear(*diametro_fondo));
                k
            }
            Operacion::Caja { min, max } => {
                let (a, b) = (t(*min), t(*max));
                let mut k = vec![2];
                k.extend(cuantos(a.min(b)));
                k.extend(cuantos(a.max(b)));
                k
            }
            Operacion::Prisma { cara, hondo } => {
                // Los ocho vértices ordenados: no importa en qué orden vino la cara.
                let mut vertices: Vec<[i64; 3]> = cara
                    .iter()
                    .flat_map(|q| [t(*q), t(*q + *hondo)])
                    .map(cuantos)
                    .collect();
                vertices.sort_unstable();
                vertices.dedup();
                let mut k = vec![3];
                k.extend(vertices.into_iter().flatten());
                k
            }
        })
        .collect();
    v.sort_unstable();
    v
}

/// Los tapacantos de la pieza vista con la simetría `s`: reflejar a lo ancho cambia un
/// canto largo por el otro; a lo largo, un canto corto por el otro.
fn tapacantos_con(t: Tapacantos, s: [f64; 3]) -> Tapacantos {
    let mut r = t;
    if s[1] < 0.0 {
        std::mem::swap(&mut r.largo_1, &mut r.largo_2);
    }
    if s[0] < 0.0 {
        std::mem::swap(&mut r.ancho_1, &mut r.ancho_2);
    }
    r
}

fn cuantos(v: DVec3) -> [i64; 3] {
    [redondear(v.x), redondear(v.y), redondear(v.z)]
}

/// Centésimas de mm: dos medidas que difieren menos que eso son la misma.
fn redondear(x: f64) -> i64 {
    (x * 100.0).round() as i64
}

// --- Medidas de corte -----------------------------------------------------------------

fn espesor_tapacanto(t: Tapacanto, insumos: &Insumos, faltan: &mut Vec<DatoFaltante>) -> f64 {
    if t == Tapacanto::Ninguno {
        return 0.0;
    }
    match insumos
        .tapacanto(t)
        .and_then(|d| d.espesor_mm.valor_o_centro())
    {
        Some(e) => e,
        None => {
            faltan.push(DatoFaltante::EspesorTapacanto(t));
            0.0
        }
    }
}

/// Placa: la medida terminada menos el tapacanto de cada canto (si se descuenta). Los
/// cantos cortos (`ancho_*`) están en las puntas del largo y le restan al largo; los
/// largos, al ancho.
fn medida_corte_placa(
    p: &Pieza,
    valores: &Valores,
    insumos: &Insumos,
    faltan: &mut Vec<DatoFaltante>,
) -> Medidas {
    let mut m = p.medidas;
    if valores.descontar_tapacanto {
        let t = p.tapacantos;
        m.largo -= espesor_tapacanto(t.ancho_1, insumos, faltan)
            + espesor_tapacanto(t.ancho_2, insumos, faltan);
        m.ancho -= espesor_tapacanto(t.largo_1, insumos, faltan)
            + espesor_tapacanto(t.largo_2, insumos, faltan);
    }
    m
}

/// El espesor comercial más fino que, cepillado, todavía da `espesor`.
pub fn espesor_comercial(
    espesor: f64,
    comerciales: &MedidasComerciales,
) -> Option<&EspesorComercial> {
    comerciales
        .espesores
        .iter()
        .filter(|e| e.cepillado_mm_max + 1e-6 >= espesor)
        .min_by(|a, b| a.bruto_mm.total_cmp(&b.bruto_mm))
}

/// Macizo en bruto: largo y ancho con sobremedida; de espesor, el de la tabla comercial
/// de la que sale (o el terminado, si es más gruesa que todas). Si es más ancha que la
/// tabla comercial más ancha, se arma con varias encoladas a lo ancho: tantas como
/// hagan falta para que cada una (su parte más la sobremedida) entre en esa tabla.
fn medida_bruta_macizo(
    m: &Medidas,
    valores: &Valores,
    comerciales: &MedidasComerciales,
) -> (Medidas, Option<EspesorComercial>, u32) {
    let comercial = espesor_comercial(m.espesor, comerciales).cloned();
    let corte = Medidas {
        largo: m.largo + valores.sobremedida_largo,
        ancho: m.ancho + valores.sobremedida_ancho,
        espesor: comercial.as_ref().map_or(m.espesor, |e| e.bruto_mm),
    };
    let mas_ancha = comerciales
        .anchos
        .iter()
        .map(|a| a.bruto_mm)
        .fold(0.0_f64, f64::max);
    let mut tablas: u32 = 1;
    if mas_ancha > valores.sobremedida_ancho {
        while m.ancho / f64::from(tablas) + valores.sobremedida_ancho > mas_ancha + TOLERANCIA
            && tablas < 100
        {
            tablas += 1;
        }
    }
    (corte, comercial, tablas)
}

// --- Resumen de operaciones -----------------------------------------------------------

const TOLERANCIA: f64 = 0.01;

fn resumir(ops: &[Operacion], medidas: &Medidas) -> ResumenOperaciones {
    let dims = medidas.como_vector();
    let mut r = ResumenOperaciones::default();
    for op in ops {
        match op {
            Operacion::Agujero {
                boca,
                eje,
                diametro,
                profundidad,
            } => {
                let pasante = profundidad_hasta_salir(*boca, *eje, dims)
                    .is_some_and(|sale| *profundidad >= sale - TOLERANCIA);
                sumar_agujero(&mut r.agujeros, *diametro, *profundidad, pasante);
            }
            Operacion::Avellanado { .. } => r.avellanados += 1,
            Operacion::Caja { min, max } => clasificar_caja(&mut r, *min, *max, dims),
            Operacion::Prisma { .. } => r.inclinados += 1,
        }
    }
    r
}

/// Cuánto recorre un rayo desde `boca` en la dirección `eje` hasta salir de la caja.
fn profundidad_hasta_salir(boca: DVec3, eje: DVec3, dims: DVec3) -> Option<f64> {
    let mut t = f64::INFINITY;
    for i in 0..3 {
        if eje[i] > 1e-9 {
            t = t.min((dims[i] - boca[i]) / eje[i]);
        } else if eje[i] < -1e-9 {
            t = t.min(-boca[i] / eje[i]);
        }
    }
    t.is_finite().then_some(t)
}

fn sumar_agujero(v: &mut Vec<GrupoAgujeros>, diametro: f64, profundidad: f64, pasante: bool) {
    let igual = |g: &GrupoAgujeros| {
        g.pasante == pasante
            && (g.diametro - diametro).abs() < TOLERANCIA
            && (pasante || (g.profundidad - profundidad).abs() < TOLERANCIA)
    };
    match v.iter_mut().find(|g| igual(g)) {
        Some(g) => g.cantidad += 1,
        None => v.push(GrupoAgujeros {
            diametro,
            profundidad,
            pasante,
            cantidad: 1,
        }),
    }
}

fn sumar_corte(v: &mut Vec<GrupoCortes>, largo: f64, ancho: f64, profundidad: f64) {
    let igual = |g: &GrupoCortes| {
        (g.largo - largo).abs() < TOLERANCIA
            && (g.ancho - ancho).abs() < TOLERANCIA
            && (g.profundidad - profundidad).abs() < TOLERANCIA
    };
    match v.iter_mut().find(|g| igual(g)) {
        Some(g) => g.cantidad += 1,
        None => v.push(GrupoCortes {
            largo,
            ancho,
            profundidad,
            cantidad: 1,
        }),
    }
}

/// Una caja de corte, recortada a la pieza: según cuántos ejes recorre enteros y a
/// cuántas caras se abre, es ranura, rebaje o caja.
fn clasificar_caja(r: &mut ResumenOperaciones, min: DVec3, max: DVec3, dims: DVec3) {
    let a = min.max(DVec3::ZERO);
    let b = max.min(dims);
    let e = b - a;
    if e.min_element() <= TOLERANCIA {
        return;
    }
    let mut enteros = Vec::new();
    let mut abiertos = Vec::new();
    let mut cerrados = Vec::new();
    for i in 0..3 {
        let toca_0 = a[i] <= TOLERANCIA;
        let toca_1 = b[i] >= dims[i] - TOLERANCIA;
        match (toca_0, toca_1) {
            (true, true) => enteros.push(i),
            (true, false) | (false, true) => abiertos.push(i),
            (false, false) => cerrados.push(i),
        }
    }
    match (enteros.len(), abiertos.len()) {
        // Recorre la pieza y se abre a una cara: ranura (ancho por profundidad).
        (1, 1) => {
            let (l, p) = (enteros[0], abiertos[0]);
            let w = 3 - l - p;
            sumar_corte(&mut r.ranuras, e[l], e[w], e[p]);
        }
        // Se abre a dos caras (un canto), o saca una franja entera: rebaje.
        (1, 2) | (2, _) => {
            let l = enteros[0];
            let otros: Vec<usize> = (0..3).filter(|i| *i != l).collect();
            let (x, y) = (otros[0], otros[1]);
            // La profundidad es lo que entra desde la cara grande de la pieza (el eje Z
            // local, el del espesor) si es uno de los dos; si no, el más chico.
            let (ancho, prof) = if y == 2 {
                (e[x], e[y])
            } else if e[x] <= e[y] {
                (e[y], e[x])
            } else {
                (e[x], e[y])
            };
            sumar_corte(&mut r.rebajes, e[l], ancho, prof);
        }
        _ => {
            // Caja (o ranura que no llega de punta a punta): la profundidad es lo que
            // entra desde una cara. Si se abre por la cara grande (el espesor), es esa;
            // si no, la abierta de menor recorrido.
            let p = if abiertos.contains(&2) {
                2
            } else {
                abiertos
                    .iter()
                    .copied()
                    .min_by(|x, y| e[*x].total_cmp(&e[*y]))
                    .or(cerrados.first().copied())
                    .unwrap_or(2)
            };
            let otros: Vec<usize> = (0..3).filter(|i| *i != p).collect();
            let (l, w) = if e[otros[0]] >= e[otros[1]] {
                (otros[0], otros[1])
            } else {
                (otros[1], otros[0])
            };
            sumar_corte(&mut r.cajas, e[l], e[w], e[p]);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
