//! Lista de materiales y compras, sin precios (especificación 7.2).
//!
//! Sale del despiece (las medidas de corte) y de los herrajes de las uniones. Las tablas
//! y placas a comprar son una **estimación**: se acomodan las piezas con un método simple
//! (de la más grande a la más chica); el optimizador de cortes de verdad llega en la
//! Fase 8.

use glam::DVec3;

use crate::despiece::{DatoFaltante, Despiece, Mecanizados};
use crate::insumos::Insumos;
use crate::material::{IdMaterial, Material, MedidasComerciales};
use crate::pieza::{Medidas, Tapacanto, Veta};
use crate::proyecto::Proyecto;
use crate::union::{Parametros, TipoHerraje, TipoUnion, Union};

/// Volumen de un pie tablar en mm³: 1 pie × 1 pie × 1 pulgada (docs/MADERAS.md):
/// 304,8 × 304,8 × 25,4 = 2 359 737 mm³.
const PIE_TABLAR_MM3: f64 = 304.8 * 304.8 * 25.4;

/// Pies tablares de una tabla o pieza de estas medidas (en mm).
pub fn pies_tablares(largo: f64, ancho: f64, espesor: f64) -> f64 {
    largo * ancho * espesor / PIE_TABLAR_MM3
}

/// Qué uniones llevan cola. Criterio del proyecto (no es un dato técnico): las que se
/// arman encoladas en el taller. Los herrajes desarmables (minifix, bisagras,
/// correderas, soportes), los tornillos solos y el fondo en su ranura (que tiene que
/// poder moverse) van sin cola.
pub fn lleva_cola(tipo: TipoUnion) -> bool {
    !matches!(
        tipo,
        TipoUnion::Tornillos
            | TipoUnion::TornilloOculto
            | TipoUnion::Minifix
            | TipoUnion::Sistema32
            | TipoUnion::Bisagras
            | TipoUnion::Correderas
            | TipoUnion::Ranura
    )
}

/// Una tabla comercial sugerida: sección (espesor × ancho, o un listón) y largo.
#[derive(Clone, Debug, PartialEq)]
pub struct TablaSugerida {
    /// Nombre del espesor (por ejemplo `1"`).
    pub espesor: String,
    /// Nombre del ancho (por ejemplo `6"`) o del listón (`2"×2"`), según `liston`.
    pub ancho: String,
    pub liston: bool,
    pub espesor_mm: f64,
    pub ancho_mm: f64,
    pub largo_mm: f64,
    pub cantidad: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompraMadera {
    pub material: IdMaterial,
    /// Pies tablares de las piezas en bruto.
    pub pies_tablares_piezas: f64,
    pub tablas: Vec<TablaSugerida>,
    /// Pies tablares de las tablas sugeridas (lo que se compra).
    pub pies_tablares_tablas: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompraPlaca {
    pub material: IdMaterial,
    pub espesor: f64,
    /// Medidas de la placa (largo × ancho, mm).
    pub placa: [f64; 2],
    pub cantidad: u32,
    pub area_piezas_m2: f64,
    /// Área de las piezas sobre el área de las placas (0 a 1).
    pub aprovechamiento: f64,
}

/// Un herraje para la lista de compras, con sus medidas en mm.
#[derive(Clone, Debug, PartialEq)]
pub enum ClaseHerraje {
    Tarugo {
        diametro: f64,
        largo: f64,
    },
    Tornillo {
        diametro: f64,
        largo: f64,
    },
    Perno {
        diametro: f64,
        largo: f64,
    },
    Excentrica {
        diametro: f64,
    },
    Bisagra {
        codo: u32,
    },
    Corredera {
        largo: f64,
    },
    /// Lengüeta, galleta o estaquilla: largo × ancho × espesor.
    Taco {
        largo: f64,
        ancho: f64,
        espesor: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemHerraje {
    /// De qué unión sale (para nombrarlo: un tornillo de tornillo oculto no es igual a
    /// uno común; un perno puede ser de minifix o un soporte de estante).
    pub union: TipoUnion,
    pub clase: ClaseHerraje,
    pub cantidad: u32,
}

/// Tiradores de un mismo modelo.
#[derive(Clone, Debug, PartialEq)]
pub struct CompraTirador {
    /// Id del modelo en los datos.
    pub modelo: String,
    pub tipo: crate::tirador::TipoTirador,
    pub entre_agujeros: f64,
    pub cantidad: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompraTapacanto {
    pub tipo: Tapacanto,
    pub metros: f64,
    pub cantos: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompraCola {
    pub area_m2: f64,
    /// `None` si falta el consumo en los datos.
    pub gramos: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Compras {
    pub maderas: Vec<CompraMadera>,
    pub placas: Vec<CompraPlaca>,
    pub herrajes: Vec<ItemHerraje>,
    /// Tiradores por modelo (visibles o no: se compran igual que los herrajes).
    pub tiradores: Vec<CompraTirador>,
    pub tapacantos: Vec<CompraTapacanto>,
    pub cola: Option<CompraCola>,
    /// Piezas que no salen de ninguna tabla o placa comercial (más grandes que todas).
    pub no_entran: Vec<crate::pieza::IdPieza>,
    pub faltan: Vec<DatoFaltante>,
}

pub fn compras<'m>(
    proyecto: &Proyecto,
    despiece: &Despiece,
    mecanizados: &Mecanizados,
    material: &dyn Fn(&IdMaterial) -> Option<&'m Material>,
    comerciales: &MedidasComerciales,
    insumos: &Insumos,
) -> Compras {
    let v = &despiece.valores;
    let mut c = Compras::default();
    let mut faltan: Vec<DatoFaltante> = despiece.faltan.clone();
    let falta_hoja = |dato: DatoFaltante, faltan: &mut Vec<DatoFaltante>| {
        if v.faltan.contains(&dato) {
            faltan.push(dato);
        }
    };

    // Madera maciza y placas, agrupadas por material.
    let mut materiales: Vec<&IdMaterial> = Vec::new();
    for f in &despiece.filas {
        if !materiales.contains(&&f.material) {
            materiales.push(&f.material);
        }
    }
    for id in materiales {
        let filas: Vec<_> = despiece
            .filas
            .iter()
            .filter(|f| &f.material == id)
            .collect();
        let Some(m) = material(id) else { continue };
        match m {
            Material::Madera(_) => {
                falta_hoja(DatoFaltante::HojaMacizo, &mut faltan);
                // Cada pieza en bruto; una encolada a lo ancho, como varias tablas.
                let mut piezas = Vec::new();
                for f in &filas {
                    let tabla = Medidas {
                        ancho: f.ancho_de_cada_tabla(v.sobremedida_ancho),
                        ..f.corte
                    };
                    for p in &f.piezas {
                        for _ in 0..f.tablas_a_lo_ancho.max(1) {
                            piezas.push((*p, tabla));
                        }
                    }
                }
                let (compra, no_entran) = comprar_madera(id, &piezas, comerciales, v.hoja_macizo);
                c.maderas.push(compra);
                c.no_entran.extend(no_entran);
            }
            Material::Tablero(t) => {
                falta_hoja(DatoFaltante::HojaPlaca, &mut faltan);
                let Some(placa) = t.medidas_placa_mm.first().copied() else {
                    c.no_entran
                        .extend(filas.iter().flat_map(|f| f.piezas.iter().copied()));
                    continue;
                };
                let mut espesores: Vec<f64> = Vec::new();
                for f in &filas {
                    if !espesores
                        .iter()
                        .any(|e| (e - f.medidas.espesor).abs() < 0.01)
                    {
                        espesores.push(f.medidas.espesor);
                    }
                }
                for e in espesores {
                    let mut piezas = Vec::new();
                    for f in filas
                        .iter()
                        .filter(|f| (f.medidas.espesor - e).abs() < 0.01)
                    {
                        let gira = t.sin_veta || f.veta == Veta::SinVeta;
                        for p in &f.piezas {
                            piezas.push((*p, f.corte, gira, f.veta));
                        }
                    }
                    let (compra, no_entran) =
                        comprar_placas(id, e, [placa[0], placa[1]], &piezas, v.hoja_placa);
                    c.placas.push(compra);
                    c.no_entran.extend(no_entran);
                }
            }
        }
    }

    c.herrajes = contar_herrajes(proyecto, mecanizados);
    for t in proyecto.tiradores.values() {
        match c.tiradores.iter_mut().find(|x| x.modelo == t.modelo) {
            Some(x) => x.cantidad += 1,
            None => c.tiradores.push(CompraTirador {
                modelo: t.modelo.clone(),
                tipo: t.tipo,
                entre_agujeros: t.entre_agujeros,
                cantidad: 1,
            }),
        }
    }
    c.tapacantos = contar_tapacantos(despiece, insumos, &mut faltan);

    let area_mm2: f64 = mecanizados.encolado_mm2.iter().map(|(_, a)| a).sum();
    if area_mm2 > 0.0 {
        let area_m2 = area_mm2 / 1e6;
        let consumo = insumos
            .cola_vinilica()
            .and_then(|cola| cola.consumo_g_m2.valor_o_centro());
        if consumo.is_none() {
            faltan.push(DatoFaltante::ConsumoCola);
        }
        c.cola = Some(CompraCola {
            area_m2,
            gramos: consumo.map(|g| g * area_m2),
        });
    }

    faltan.sort();
    faltan.dedup();
    c.faltan = faltan;
    c
}

// --- Madera maciza --------------------------------------------------------------------

/// Una sección comercial: espesor bruto, ancho bruto, y sus nombres.
#[derive(Clone, Debug)]
struct Seccion {
    espesor: String,
    ancho: String,
    liston: bool,
    espesor_mm: f64,
    ancho_mm: f64,
}

/// Las secciones en que viene un espesor: con todos los anchos de tabla, y los listones
/// que tienen ese espesor en alguna de sus dos medidas.
fn secciones_de(espesor_mm: f64, comerciales: &MedidasComerciales) -> Vec<Seccion> {
    let Some(e) = comerciales
        .espesores
        .iter()
        .find(|e| (e.bruto_mm - espesor_mm).abs() < 0.01)
    else {
        return Vec::new();
    };
    let mut v: Vec<Seccion> = comerciales
        .anchos
        .iter()
        .filter(|a| a.bruto_mm + 0.01 >= e.bruto_mm)
        .map(|a| Seccion {
            espesor: e.nombre.clone(),
            ancho: a.nombre.clone(),
            liston: false,
            espesor_mm: e.bruto_mm,
            ancho_mm: a.bruto_mm,
        })
        .collect();
    for l in &comerciales.listones_y_tirantes {
        let [x, y] = l.bruto_mm;
        let otro = if (x - e.bruto_mm).abs() < 0.01 {
            Some(y)
        } else if (y - e.bruto_mm).abs() < 0.01 {
            Some(x)
        } else {
            None
        };
        if let Some(ancho) = otro {
            v.push(Seccion {
                espesor: e.nombre.clone(),
                ancho: l.nombre.clone(),
                liston: true,
                espesor_mm: e.bruto_mm,
                ancho_mm: ancho,
            });
        }
    }
    v.sort_by(|a, b| a.ancho_mm.total_cmp(&b.ancho_mm));
    v
}

/// Las piezas en bruto de una madera, acomodadas en tablas comerciales: para cada pieza,
/// la sección más angosta que la contiene; y en cada sección, los largos de mayor a
/// menor en la primera tabla donde entran (más la hoja de sierra), o en una nueva del
/// largo comercial más corto que alcance. Al final, cada tabla se achica al largo
/// comercial más corto que alcance para lo que tiene.
fn comprar_madera(
    material: &IdMaterial,
    piezas: &[(crate::pieza::IdPieza, Medidas)],
    comerciales: &MedidasComerciales,
    hoja: f64,
) -> (CompraMadera, Vec<crate::pieza::IdPieza>) {
    let mut largos: Vec<f64> = comerciales.largos_m.iter().map(|m| m * 1000.0).collect();
    largos.sort_by(f64::total_cmp);
    let mut no_entran = Vec::new();
    let mut pies_piezas = 0.0;
    // Piezas por sección (índice en `secciones`).
    let mut secciones: Vec<(Seccion, Vec<f64>)> = Vec::new();
    for (id, m) in piezas {
        pies_piezas += pies_tablares(m.largo, m.ancho, m.espesor);
        let candidata = secciones_de(m.espesor, comerciales)
            .into_iter()
            .find(|s| s.ancho_mm + 0.01 >= m.ancho);
        let entra_largo = largos.last().is_some_and(|l| *l + 0.01 >= m.largo);
        match candidata {
            Some(s) if entra_largo => {
                match secciones.iter_mut().find(|(x, _)| {
                    x.espesor == s.espesor && x.ancho == s.ancho && x.liston == s.liston
                }) {
                    Some((_, v)) => v.push(m.largo),
                    None => secciones.push((s, vec![m.largo])),
                }
            }
            _ => {
                if !no_entran.contains(id) {
                    no_entran.push(*id);
                }
            }
        }
    }
    let mut tablas: Vec<TablaSugerida> = Vec::new();
    for (s, mut ls) in secciones {
        ls.sort_by(|a, b| b.total_cmp(a));
        let abiertas = mejor_reparto(&ls, &largos, hoja);
        for largo in abiertas {
            match tablas.iter_mut().find(|t| {
                t.espesor == s.espesor
                    && t.ancho == s.ancho
                    && t.liston == s.liston
                    && (t.largo_mm - largo).abs() < 0.01
            }) {
                Some(t) => t.cantidad += 1,
                None => tablas.push(TablaSugerida {
                    espesor: s.espesor.clone(),
                    ancho: s.ancho.clone(),
                    liston: s.liston,
                    espesor_mm: s.espesor_mm,
                    ancho_mm: s.ancho_mm,
                    largo_mm: largo,
                    cantidad: 1,
                }),
            }
        }
    }
    let pies_tablas = tablas
        .iter()
        .map(|t| f64::from(t.cantidad) * pies_tablares(t.largo_mm, t.ancho_mm, t.espesor_mm))
        .sum();
    (
        CompraMadera {
            material: material.clone(),
            pies_tablares_piezas: pies_piezas,
            tablas,
            pies_tablares_tablas: pies_tablas,
        },
        no_entran,
    )
}

/// Reparte los largos (de mayor a menor) en tablas: prueba con cada largo comercial
/// como tabla «de compra» (cada largo en la primera tabla donde entra con la hoja de
/// sierra, o en una nueva), achica cada tabla al largo comercial más corto que alcanza
/// para lo que lleva, y se queda con el reparto que compra menos metros (y, si empatan,
/// menos tablas). Devuelve el largo de cada tabla.
fn mejor_reparto(largos_piezas: &[f64], largos: &[f64], hoja: f64) -> Vec<f64> {
    let mut mejor: Option<Vec<f64>> = None;
    let maximo = largos_piezas.first().copied().unwrap_or(0.0);
    for &largo_compra in largos.iter().filter(|l| **l + 0.01 >= maximo) {
        // Lo usado en cada tabla abierta.
        let mut usado: Vec<f64> = Vec::new();
        for &l in largos_piezas {
            match usado
                .iter_mut()
                .find(|u| **u + hoja + l <= largo_compra + 0.01)
            {
                Some(u) => *u += hoja + l,
                None => usado.push(l),
            }
        }
        let reparto: Vec<f64> = usado
            .iter()
            .map(|u| {
                largos
                    .iter()
                    .find(|x| **x + 0.01 >= *u)
                    .copied()
                    .unwrap_or(largo_compra)
            })
            .collect();
        let total = |r: &[f64]| r.iter().sum::<f64>();
        let es_mejor = mejor.as_ref().is_none_or(|m| {
            total(&reparto) < total(m) - 0.01
                || ((total(&reparto) - total(m)).abs() < 0.01 && reparto.len() < m.len())
        });
        if es_mejor {
            mejor = Some(reparto);
        }
    }
    mejor.unwrap_or_default()
}

// --- Placas ---------------------------------------------------------------------------

/// Las piezas de un tablero y espesor acomodadas en placas, en franjas a lo largo de la
/// placa (como se corta en una escuadradora): las piezas, de la más alta a la más baja,
/// van en la primera franja donde entran; si no, en una franja nueva; si no hay lugar,
/// en una placa nueva. Una pieza con veta va con la veta a lo largo de la placa; sin
/// veta, puede girar.
fn comprar_placas(
    material: &IdMaterial,
    espesor: f64,
    placa: [f64; 2],
    piezas: &[(crate::pieza::IdPieza, Medidas, bool, Veta)],
    hoja: f64,
) -> (CompraPlaca, Vec<crate::pieza::IdPieza>) {
    let [largo_placa, ancho_placa] = placa;
    let mut no_entran = Vec::new();
    // (a lo largo de la placa, a lo ancho)
    let mut rect: Vec<(f64, f64)> = Vec::new();
    let mut area = 0.0;
    for (id, m, gira, veta) in piezas {
        let derecha = match veta {
            Veta::Ancho => (m.ancho, m.largo),
            _ => (m.largo, m.ancho),
        };
        let entra = |(w, h): (f64, f64)| w <= largo_placa + 0.01 && h <= ancho_placa + 0.01;
        let elegido = if entra(derecha) {
            Some(derecha)
        } else if *gira && entra((derecha.1, derecha.0)) {
            Some((derecha.1, derecha.0))
        } else {
            None
        };
        match elegido {
            Some(r) => {
                area += r.0 * r.1;
                rect.push(r);
            }
            None => no_entran.push(*id),
        }
    }
    rect.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.total_cmp(&a.0)));
    // Cada placa: franjas (alto, usado a lo largo) y alto usado.
    let mut placas: Vec<(Vec<(f64, f64)>, f64)> = Vec::new();
    for (w, h) in rect {
        let mut puesta = false;
        for (franjas, alto_usado) in placas.iter_mut() {
            if let Some((_, usado)) = franjas
                .iter_mut()
                .find(|(alto, usado)| h <= *alto + 0.01 && *usado + hoja + w <= largo_placa + 0.01)
            {
                *usado += hoja + w;
                puesta = true;
                break;
            }
            if *alto_usado + hoja + h <= ancho_placa + 0.01 {
                franjas.push((h, w));
                *alto_usado += hoja + h;
                puesta = true;
                break;
            }
        }
        if !puesta {
            placas.push((vec![(h, w)], h));
        }
    }
    let cantidad = u32::try_from(placas.len()).unwrap_or(u32::MAX);
    let total = f64::from(cantidad) * largo_placa * ancho_placa;
    (
        CompraPlaca {
            material: material.clone(),
            espesor,
            placa,
            cantidad,
            area_piezas_m2: area / 1e6,
            aprovechamiento: if total > 0.0 { area / total } else { 0.0 },
        },
        no_entran,
    )
}

// --- Herrajes, tapacanto --------------------------------------------------------------

/// Medio milímetro: para juntar herrajes de la misma medida.
fn igual(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.25
}

fn misma_clase(a: &ClaseHerraje, b: &ClaseHerraje) -> bool {
    use ClaseHerraje as C;
    match (a, b) {
        (
            C::Tarugo {
                diametro: d1,
                largo: l1,
            },
            C::Tarugo {
                diametro: d2,
                largo: l2,
            },
        )
        | (
            C::Tornillo {
                diametro: d1,
                largo: l1,
            },
            C::Tornillo {
                diametro: d2,
                largo: l2,
            },
        )
        | (
            C::Perno {
                diametro: d1,
                largo: l1,
            },
            C::Perno {
                diametro: d2,
                largo: l2,
            },
        ) => igual(*d1, *d2) && igual(*l1, *l2),
        (C::Excentrica { diametro: d1 }, C::Excentrica { diametro: d2 }) => igual(*d1, *d2),
        (C::Bisagra { codo: a }, C::Bisagra { codo: b }) => a == b,
        (C::Corredera { largo: a }, C::Corredera { largo: b }) => igual(*a, *b),
        (
            C::Taco {
                largo: l1,
                ancho: a1,
                espesor: e1,
            },
            C::Taco {
                largo: l2,
                ancho: a2,
                espesor: e2,
            },
        ) => igual(*l1, *l2) && igual(*a1, *a2) && igual(*e1, *e2),
        _ => false,
    }
}

/// Largo, ancho y espesor de un taco (un prisma de cara cuadrilátera, o triangular con
/// un vértice repetido), de mayor a menor.
fn medidas_taco(cara: &[DVec3; 4], hondo: DVec3) -> [f64; 3] {
    let a = (cara[1] - cara[0]).length();
    let b = (cara[3] - cara[0]).length();
    let b = if b < 1e-6 {
        (cara[2] - cara[0]).length()
    } else {
        b
    };
    let mut m = [a, b, hondo.length()];
    m.sort_by(|x, y| y.total_cmp(x));
    m
}

/// Cómo se compra un herraje de la unión `u` (con su medida comercial).
pub fn clase_herraje(u: &Union, tipo: &TipoHerraje) -> ClaseHerraje {
    match tipo {
        TipoHerraje::Tarugo { diametro, largo } => ClaseHerraje::Tarugo {
            diametro: *diametro,
            largo: *largo,
        },
        TipoHerraje::Tornillo {
            diametro, largo, ..
        } => ClaseHerraje::Tornillo {
            diametro: *diametro,
            largo: *largo,
        },
        TipoHerraje::Perno { diametro, largo } => ClaseHerraje::Perno {
            diametro: *diametro,
            largo: *largo,
        },
        TipoHerraje::Excentrica { diametro, .. } => ClaseHerraje::Excentrica {
            diametro: *diametro,
        },
        TipoHerraje::Cazoleta { .. } => ClaseHerraje::Bisagra {
            codo: match &u.parametros {
                Parametros::Bisagras { codo, .. } => *codo,
                _ => 0,
            },
        },
        TipoHerraje::Corredera { largo, .. } => ClaseHerraje::Corredera { largo: *largo },
        TipoHerraje::Taco { cara, hondo } => {
            let [largo, ancho, espesor] = medidas_taco(cara, *hondo);
            ClaseHerraje::Taco {
                largo,
                ancho,
                espesor,
            }
        }
    }
}

fn contar_herrajes(proyecto: &Proyecto, mecanizados: &Mecanizados) -> Vec<ItemHerraje> {
    let mut v: Vec<ItemHerraje> = Vec::new();
    for h in &mecanizados.herrajes {
        let Some(u) = proyecto.uniones.get(&h.union) else {
            continue;
        };
        let clase = clase_herraje(u, &h.tipo);
        let tipo = u.tipo();
        match v
            .iter_mut()
            .find(|i| i.union == tipo && misma_clase(&i.clase, &clase))
        {
            Some(i) => i.cantidad += 1,
            None => v.push(ItemHerraje {
                union: tipo,
                clase,
                cantidad: 1,
            }),
        }
    }
    let orden = |t: TipoUnion| TipoUnion::TODAS.iter().position(|x| *x == t);
    v.sort_by_key(|i| orden(i.union));
    v
}

fn contar_tapacantos(
    despiece: &Despiece,
    insumos: &Insumos,
    faltan: &mut Vec<DatoFaltante>,
) -> Vec<CompraTapacanto> {
    let mut v: Vec<CompraTapacanto> = Vec::new();
    for f in &despiece.filas {
        let n = f.cantidad() as f64;
        let t = f.tapacantos;
        let cantos = [
            (t.largo_1, f.medidas.largo),
            (t.largo_2, f.medidas.largo),
            (t.ancho_1, f.medidas.ancho),
            (t.ancho_2, f.medidas.ancho),
        ];
        for (tipo, largo) in cantos {
            if tipo == Tapacanto::Ninguno {
                continue;
            }
            let sobrante = insumos
                .tapacanto(tipo)
                .and_then(|d| d.sobrante_por_canto_mm.valor_o_centro())
                .unwrap_or_else(|| {
                    faltan.push(DatoFaltante::SobranteTapacanto(tipo));
                    0.0
                });
            let metros = n * (largo + sobrante) / 1000.0;
            let cantos = f.cantidad() as u32;
            match v.iter_mut().find(|c| c.tipo == tipo) {
                Some(c) => {
                    c.metros += metros;
                    c.cantos += cantos;
                }
                None => v.push(CompraTapacanto {
                    tipo,
                    metros,
                    cantos,
                }),
            }
        }
    }
    v
}

#[cfg(test)]
mod tests;
