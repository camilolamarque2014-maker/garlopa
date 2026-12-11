//! Optimizador de cortes de placas (ESPECIFICACION 7.5): acomoda las piezas en placas con
//! cortes de guillotina (cada corte va de lado a lado del pedazo que se corta, como en
//! una escuadradora o una seccionadora), dejando el espesor de la hoja de sierra entre
//! piezas, respetando la veta y girando solo las piezas que pueden girar.
//!
//! Es una heurística (el problema exacto es NP-difícil): rápida y buena para las cantidades
//! de un mueble, no necesariamente la mejor posible.

use crate::compras::{Seccion, secciones_de};
use crate::despiece::Despiece;
use crate::material::{IdMaterial, Material, MedidasComerciales};
use crate::pieza::{IdPieza, Veta};

/// Un criterio para ordenar las piezas (de mayor a menor: primero el primer número).
type Clave = fn(&PiezaACortar) -> (f64, f64);

/// Diferencia que se tolera al comparar medidas (mm).
const TOLERANCIA: f64 = 0.01;

/// Una pieza para acomodar. `largo` va a lo largo de la placa (en la dirección de su veta)
/// salvo que `gira` permita darla vuelta.
#[derive(Clone, Debug, PartialEq)]
pub struct PiezaACortar {
    pub id: IdPieza,
    pub nombre: String,
    pub largo: f64,
    pub ancho: f64,
    pub gira: bool,
}

/// Una pieza ya ubicada: su esquina (x a lo largo de la placa, y a lo ancho) y lo que
/// ocupa en cada dirección.
#[derive(Clone, Debug, PartialEq)]
pub struct Colocada {
    pub id: IdPieza,
    pub nombre: String,
    pub x: f64,
    pub y: f64,
    pub largo: f64,
    pub ancho: f64,
    pub girada: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacaCortada {
    pub piezas: Vec<Colocada>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acomodo {
    pub placas: Vec<PlacaCortada>,
    /// Piezas más grandes que la placa (en la orientación permitida).
    pub no_entran: Vec<IdPieza>,
}

impl Acomodo {
    /// Área de las piezas sobre el área de las placas (0 a 1).
    pub fn aprovechamiento(&self, placa: [f64; 2]) -> f64 {
        let total = self.placas.len() as f64 * placa[0] * placa[1];
        let piezas: f64 = self
            .placas
            .iter()
            .flat_map(|p| &p.piezas)
            .map(|c| c.largo * c.ancho)
            .sum();
        if total > 0.0 { piezas / total } else { 0.0 }
    }
}

/// Un rectángulo libre, en el espacio «agrandado»: cada pieza ocupa su medida más una
/// hoja, y la placa mide lo suyo más una hoja. Así el corte queda solo entre piezas, y
/// una pieza puede ir pegada al borde de la placa.
#[derive(Clone, Copy, Debug)]
struct Libre {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Acomoda las piezas en placas de `placa` (largo × ancho, mm) con una hoja de `hoja` mm.
///
/// Cómo: las piezas se ordenan de mayor a menor (se prueban tres órdenes: por área, por
/// largo y por ancho, y gana el que usa menos placas). Cada una va en el hueco libre de
/// cualquier placa abierta donde sobre menos por el lado más corto; si no entra en
/// ninguna, se abre una placa. El hueco usado se parte en dos con un corte de guillotina,
/// a lo largo del lado donde sobra menos, así el pedazo grande queda entero.
pub fn guillotina(piezas: &[PiezaACortar], placa: [f64; 2], hoja: f64) -> Acomodo {
    let hoja = hoja.max(0.0);
    let (entran, no_entran): (Vec<&PiezaACortar>, Vec<&PiezaACortar>) = piezas
        .iter()
        .partition(|p| orientaciones(p, placa).next().is_some());
    let ordenes: [Clave; 3] = [
        |p| (p.largo * p.ancho, p.largo.max(p.ancho)),
        |p| (p.largo, p.ancho),
        |p| (p.ancho, p.largo),
    ];
    let mut mejor: Option<Vec<PlacaCortada>> = None;
    for clave in ordenes {
        let mut orden = entran.clone();
        orden.sort_by(|a, b| {
            let (a, b) = (clave(a), clave(b));
            b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1))
        });
        let placas = acomodar(&orden, placa, hoja);
        if mejor.as_ref().is_none_or(|m| placas.len() < m.len()) {
            mejor = Some(placas);
        }
    }
    Acomodo {
        placas: mejor.unwrap_or_default(),
        no_entran: no_entran.iter().map(|p| p.id).collect(),
    }
}

/// Las orientaciones en que la pieza entra en la placa: (a lo largo, a lo ancho, girada).
fn orientaciones(p: &PiezaACortar, placa: [f64; 2]) -> impl Iterator<Item = (f64, f64, bool)> {
    let derecha = (p.largo, p.ancho, false);
    let girada = (p.ancho, p.largo, true);
    let cuadrada = (p.largo - p.ancho).abs() < TOLERANCIA;
    [Some(derecha), (p.gira && !cuadrada).then_some(girada)]
        .into_iter()
        .flatten()
        .filter(move |(w, h, _)| {
            *w <= placa[0] + TOLERANCIA && *h <= placa[1] + TOLERANCIA && *w > 0.0 && *h > 0.0
        })
}

fn acomodar(piezas: &[&PiezaACortar], placa: [f64; 2], hoja: f64) -> Vec<PlacaCortada> {
    let mut placas: Vec<(PlacaCortada, Vec<Libre>)> = Vec::new();
    for p in piezas {
        // (placa, hueco, w, h, girada, lo que sobra por el lado corto)
        let mut elegido: Option<(usize, usize, f64, f64, bool, f64)> = None;
        for (i, (_, libres)) in placas.iter().enumerate() {
            for (j, l) in libres.iter().enumerate() {
                for (w, h, girada) in orientaciones(p, placa) {
                    let (ow, oh) = (w + hoja, h + hoja);
                    if ow <= l.w + TOLERANCIA && oh <= l.h + TOLERANCIA {
                        let sobra = (l.w - ow).min(l.h - oh);
                        if elegido.is_none_or(|e| sobra < e.5 - TOLERANCIA) {
                            elegido = Some((i, j, w, h, girada, sobra));
                        }
                    }
                }
            }
        }
        let (i, j, w, h, girada) = match elegido {
            Some((i, j, w, h, girada, _)) => (i, j, w, h, girada),
            None => {
                let Some((w, h, girada)) = orientaciones(p, placa).next() else {
                    continue;
                };
                placas.push((
                    PlacaCortada::default(),
                    vec![Libre {
                        x: 0.0,
                        y: 0.0,
                        w: placa[0] + hoja,
                        h: placa[1] + hoja,
                    }],
                ));
                (placas.len() - 1, 0, w, h, girada)
            }
        };
        let (cortada, libres) = &mut placas[i];
        let l = libres.swap_remove(j);
        cortada.piezas.push(Colocada {
            id: p.id,
            nombre: p.nombre.clone(),
            x: l.x,
            y: l.y,
            largo: w,
            ancho: h,
            girada,
        });
        let (ow, oh) = (w + hoja, h + hoja);
        let (sobra_w, sobra_h) = (l.w - ow, l.h - oh);
        let (derecha, arriba) = if sobra_w < sobra_h {
            // Corte a lo largo: la franja de arriba queda entera.
            (
                Libre {
                    x: l.x + ow,
                    y: l.y,
                    w: sobra_w,
                    h: oh,
                },
                Libre {
                    x: l.x,
                    y: l.y + oh,
                    w: l.w,
                    h: sobra_h,
                },
            )
        } else {
            // Corte a lo ancho: la franja de la derecha queda entera.
            (
                Libre {
                    x: l.x + ow,
                    y: l.y,
                    w: sobra_w,
                    h: l.h,
                },
                Libre {
                    x: l.x,
                    y: l.y + oh,
                    w: ow,
                    h: sobra_h,
                },
            )
        };
        for r in [derecha, arriba] {
            if r.w > hoja + TOLERANCIA && r.h > hoja + TOLERANCIA {
                libres.push(r);
            }
        }
    }
    placas.into_iter().map(|(p, _)| p).collect()
}

/// Los cortes de un tablero en un espesor.
#[derive(Clone, Debug, PartialEq)]
pub struct CortesPlaca {
    pub material: IdMaterial,
    pub espesor: f64,
    /// Largo × ancho de la placa, mm.
    pub placa: [f64; 2],
    pub hoja: f64,
    pub acomodo: Acomodo,
}

/// Las piezas de placa del despiece, por tablero y espesor, a la medida de corte. La placa
/// es la primera medida comercial del tablero (como en la lista de compras). Una pieza con
/// veta va con la veta a lo largo de la placa; sin veta (o en un tablero sin veta) puede
/// girar.
pub fn cortes_de_placas<'m>(
    despiece: &Despiece,
    material: &dyn Fn(&IdMaterial) -> Option<&'m Material>,
) -> Vec<CortesPlaca> {
    let hoja = despiece.valores.hoja_placa;
    let mut grupos: Vec<(IdMaterial, f64, [f64; 2], Vec<PiezaACortar>)> = Vec::new();
    for f in &despiece.filas {
        let Some(Material::Tablero(t)) = material(&f.material) else {
            continue;
        };
        let Some(placa) = t.medidas_placa_mm.first().copied() else {
            continue;
        };
        let gira = t.sin_veta || f.veta == Veta::SinVeta;
        let (largo, ancho) = match f.veta {
            Veta::Ancho => (f.corte.ancho, f.corte.largo),
            _ => (f.corte.largo, f.corte.ancho),
        };
        let espesor = f.medidas.espesor;
        let i = match grupos
            .iter()
            .position(|g| g.0 == f.material && (g.1 - espesor).abs() < TOLERANCIA)
        {
            Some(i) => i,
            None => {
                grupos.push((f.material.clone(), espesor, placa, Vec::new()));
                grupos.len() - 1
            }
        };
        let nombre = f.nombres.first().cloned().unwrap_or_default();
        for id in &f.piezas {
            grupos[i].3.push(PiezaACortar {
                id: *id,
                nombre: nombre.clone(),
                largo,
                ancho,
                gira,
            });
        }
    }
    grupos
        .into_iter()
        .map(|(material, espesor, placa, piezas)| CortesPlaca {
            acomodo: guillotina(&piezas, placa, hoja),
            material,
            espesor,
            placa,
            hoja,
        })
        .collect()
}

// --- Tablas y listones (1D) -------------------------------------------------------------

/// Una tabla comercial cortada: su largo y las piezas a lo largo (`x` desde la punta; `y`
/// es 0 y `ancho` es el de la pieza, para dibujarla).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TablaCortada {
    pub largo: f64,
    pub piezas: Vec<Colocada>,
}

/// Reparte las piezas a lo largo de tablas de los largos comerciales `largos` (mm), con
/// `hoja` mm de corte entre piezas (no en las puntas).
///
/// Cómo (el mismo criterio que tenía la lista de compras): las piezas, de la más larga a
/// la más corta; para cada largo comercial que alcanza para la más larga, se lo usa como
/// tabla «de compra» y cada pieza va en la primera tabla donde entra, o en una nueva. Cada
/// tabla se achica al largo comercial más corto que alcanza para lo que lleva. Gana el
/// reparto que compra menos metros y, si empatan, menos tablas. Las piezas más largas que
/// la tabla más larga van a `no_entran`.
pub fn lineal(
    piezas: &[PiezaACortar],
    largos: &[f64],
    hoja: f64,
) -> (Vec<TablaCortada>, Vec<IdPieza>) {
    let hoja = hoja.max(0.0);
    let mut largos: Vec<f64> = largos.iter().copied().filter(|l| *l > 0.0).collect();
    largos.sort_by(f64::total_cmp);
    let maximo_comercial = largos.last().copied().unwrap_or(0.0);
    let (mut entran, no_entran): (Vec<&PiezaACortar>, Vec<&PiezaACortar>) = piezas
        .iter()
        .partition(|p| p.largo > 0.0 && p.largo <= maximo_comercial + TOLERANCIA);
    entran.sort_by(|a, b| b.largo.total_cmp(&a.largo));
    let mas_larga = entran.first().map_or(0.0, |p| p.largo);
    let mut mejor: Option<Vec<TablaCortada>> = None;
    for &compra in largos.iter().filter(|l| **l + TOLERANCIA >= mas_larga) {
        // Cada tabla abierta: lo usado y las piezas.
        let mut tablas: Vec<(f64, Vec<Colocada>)> = Vec::new();
        for p in &entran {
            let i = match tablas
                .iter()
                .position(|(usado, _)| *usado + hoja + p.largo <= compra + TOLERANCIA)
            {
                Some(i) => i,
                None => {
                    tablas.push((-hoja, Vec::new()));
                    tablas.len() - 1
                }
            };
            let (usado, colocadas) = &mut tablas[i];
            let x = *usado + hoja;
            colocadas.push(Colocada {
                id: p.id,
                nombre: p.nombre.clone(),
                x,
                y: 0.0,
                largo: p.largo,
                ancho: p.ancho,
                girada: false,
            });
            *usado = x + p.largo;
        }
        let reparto: Vec<TablaCortada> = tablas
            .into_iter()
            .map(|(usado, piezas)| TablaCortada {
                largo: largos
                    .iter()
                    .find(|l| **l + TOLERANCIA >= usado)
                    .copied()
                    .unwrap_or(compra),
                piezas,
            })
            .collect();
        let total = |r: &[TablaCortada]| r.iter().map(|t| t.largo).sum::<f64>();
        let es_mejor = mejor.as_ref().is_none_or(|m| {
            total(&reparto) < total(m) - TOLERANCIA
                || ((total(&reparto) - total(m)).abs() < TOLERANCIA && reparto.len() < m.len())
        });
        if es_mejor {
            mejor = Some(reparto);
        }
    }
    (
        mejor.unwrap_or_default(),
        no_entran.iter().map(|p| p.id).collect(),
    )
}

/// Los cortes de una sección comercial de una madera (por ejemplo, tablas de 1" × 6").
#[derive(Clone, Debug, PartialEq)]
pub struct CortesTablas {
    pub material: IdMaterial,
    /// Nombres del espesor y del ancho (o del listón), como en la lista de compras.
    pub espesor: String,
    pub ancho: String,
    pub liston: bool,
    pub espesor_mm: f64,
    pub ancho_mm: f64,
    pub hoja: f64,
    pub tablas: Vec<TablaCortada>,
}

/// Las piezas de madera maciza del despiece, en bruto, repartidas en tablas: cada pieza en
/// la sección comercial más angosta que la contiene (como la lista de compras; una pieza
/// encolada a lo ancho cuenta como varias tablas angostas). Devuelve también las piezas
/// que no salen de ninguna tabla comercial.
pub fn cortes_de_tablas<'m>(
    despiece: &Despiece,
    material: &dyn Fn(&IdMaterial) -> Option<&'m Material>,
    comerciales: &MedidasComerciales,
) -> (Vec<CortesTablas>, Vec<IdPieza>) {
    let v = &despiece.valores;
    let largos: Vec<f64> = comerciales.largos_m.iter().map(|m| m * 1000.0).collect();
    let mas_largo = largos.iter().copied().fold(0.0, f64::max);
    let mut grupos: Vec<(IdMaterial, Seccion, Vec<PiezaACortar>)> = Vec::new();
    let mut no_entran = Vec::new();
    for f in &despiece.filas {
        let Some(Material::Madera(_)) = material(&f.material) else {
            continue;
        };
        let ancho = f.ancho_de_cada_tabla(v.sobremedida_ancho);
        let seccion = secciones_de(f.corte.espesor, comerciales)
            .into_iter()
            .find(|s| s.ancho_mm + TOLERANCIA >= ancho);
        let Some(s) = seccion.filter(|_| f.corte.largo <= mas_largo + TOLERANCIA) else {
            no_entran.extend(f.piezas.iter().copied());
            continue;
        };
        let i = match grupos.iter().position(|(m, x, _)| {
            *m == f.material && x.espesor == s.espesor && x.ancho == s.ancho && x.liston == s.liston
        }) {
            Some(i) => i,
            None => {
                grupos.push((f.material.clone(), s, Vec::new()));
                grupos.len() - 1
            }
        };
        let nombre = f.nombres.first().cloned().unwrap_or_default();
        for id in &f.piezas {
            for _ in 0..f.tablas_a_lo_ancho.max(1) {
                grupos[i].2.push(PiezaACortar {
                    id: *id,
                    nombre: nombre.clone(),
                    largo: f.corte.largo,
                    ancho,
                    gira: false,
                });
            }
        }
    }
    let mut cortes = Vec::new();
    for (material, s, piezas) in grupos {
        let (tablas, sin_lugar) = lineal(&piezas, &largos, v.hoja_macizo);
        no_entran.extend(sin_lugar);
        cortes.push(CortesTablas {
            material,
            espesor: s.espesor,
            ancho: s.ancho,
            liston: s.liston,
            espesor_mm: s.espesor_mm,
            ancho_mm: s.ancho_mm,
            hoja: v.hoja_macizo,
            tablas,
        });
    }
    no_entran.sort();
    no_entran.dedup();
    (cortes, no_entran)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieza(n: u64, largo: f64, ancho: f64, gira: bool) -> PiezaACortar {
        PiezaACortar {
            id: IdPieza(n),
            nombre: format!("P{n}"),
            largo,
            ancho,
            gira,
        }
    }

    /// Ninguna pieza se pisa con otra (con la hoja entre medio) ni sale de la placa.
    fn sin_choques(a: &Acomodo, placa: [f64; 2], hoja: f64) {
        for p in &a.placas {
            for (i, c) in p.piezas.iter().enumerate() {
                assert!(c.x >= -TOLERANCIA && c.y >= -TOLERANCIA, "{c:?}");
                assert!(c.x + c.largo <= placa[0] + TOLERANCIA, "{c:?}");
                assert!(c.y + c.ancho <= placa[1] + TOLERANCIA, "{c:?}");
                for d in &p.piezas[i + 1..] {
                    let separadas = c.x + c.largo + hoja <= d.x + TOLERANCIA
                        || d.x + d.largo + hoja <= c.x + TOLERANCIA
                        || c.y + c.ancho + hoja <= d.y + TOLERANCIA
                        || d.y + d.ancho + hoja <= c.y + TOLERANCIA;
                    assert!(separadas, "{c:?} pisa {d:?}");
                }
            }
        }
    }

    /// Cuatro piezas de 500 × 250 llenan justo una placa de 1000 × 500 sin hoja: una placa,
    /// aprovechamiento 4 · 125.000 / 500.000 = 1.
    #[test]
    fn cuatro_cuartos_llenan_una_placa() {
        let piezas: Vec<_> = (1..=4).map(|n| pieza(n, 500.0, 250.0, false)).collect();
        let a = guillotina(&piezas, [1000.0, 500.0], 0.0);
        assert_eq!(a.placas.len(), 1);
        assert!((a.aprovechamiento([1000.0, 500.0]) - 1.0).abs() < 1e-9);
        sin_choques(&a, [1000.0, 500.0], 0.0);
    }

    /// Con hoja de 4 mm, dos piezas de 498 de largo entran en 1000 (498 + 4 + 498 = 1000);
    /// dos de 499 no (499 + 4 + 499 = 1002) y van en dos placas. La hoja no se descuenta
    /// contra el borde de la placa.
    #[test]
    fn la_hoja_va_solo_entre_piezas() {
        let placa = [1000.0, 500.0];
        let justas = [pieza(1, 498.0, 500.0, false), pieza(2, 498.0, 500.0, false)];
        let a = guillotina(&justas, placa, 4.0);
        assert_eq!(a.placas.len(), 1);
        sin_choques(&a, placa, 4.0);
        let largas = [pieza(1, 499.0, 500.0, false), pieza(2, 499.0, 500.0, false)];
        assert_eq!(guillotina(&largas, placa, 4.0).placas.len(), 2);
    }

    /// Una pieza de 600 × 900 con veta a lo largo no entra en una placa de 1000 × 500 (900
    /// de ancho > 500); si puede girar, entra como 900 × 600… tampoco (600 > 500). Una de
    /// 400 × 900 que gira entra como 900 × 400; con veta, no.
    #[test]
    fn la_veta_manda_y_solo_gira_lo_que_puede() {
        let placa = [1000.0, 500.0];
        let a = guillotina(&[pieza(1, 600.0, 900.0, true)], placa, 0.0);
        assert_eq!(a.no_entran, vec![IdPieza(1)]);
        let con_veta = guillotina(&[pieza(2, 400.0, 900.0, false)], placa, 0.0);
        assert_eq!(con_veta.no_entran, vec![IdPieza(2)]);
        let gira = guillotina(&[pieza(3, 400.0, 900.0, true)], placa, 0.0);
        assert!(gira.no_entran.is_empty());
        let c = &gira.placas[0].piezas[0];
        assert!(c.girada && (c.largo - 900.0).abs() < 1e-9);
    }

    /// Las piezas de un bajo mesada de 800 en melamina de 18 en una placa de 2750 × 1830
    /// con hoja de 4: laterales 720 × 560 (×2), piso y techo 764 × 560 (×2), estante
    /// 764 × 530, puertas 716 × 397 (×2). Área = 2·403.200 + 2·427.840 + 404.920 +
    /// 2·284.252 = 2.635.504 mm², el 52 % de una placa (5.032.500): entran en una sola.
    #[test]
    fn un_bajo_mesada_sale_de_una_placa() {
        let placa = [2750.0, 1830.0];
        let piezas = vec![
            pieza(1, 720.0, 560.0, false),
            pieza(2, 720.0, 560.0, false),
            pieza(3, 764.0, 560.0, false),
            pieza(4, 764.0, 560.0, false),
            pieza(5, 764.0, 530.0, false),
            pieza(6, 716.0, 397.0, false),
            pieza(7, 716.0, 397.0, false),
        ];
        let a = guillotina(&piezas, placa, 4.0);
        assert_eq!(a.placas.len(), 1);
        assert_eq!(a.placas[0].piezas.len(), 7);
        sin_choques(&a, placa, 4.0);
    }

    /// Muchas piezas de medidas variadas, que pueden girar: ninguna se pisa ni sale de la
    /// placa, todas quedan ubicadas y las placas usadas no son más que el doble de la
    /// cota inferior (área total / área de una placa, redondeada para arriba).
    #[test]
    fn muchas_piezas_sin_choques() {
        let placa = [2600.0, 1830.0];
        let mut piezas = Vec::new();
        for n in 0..60u64 {
            let largo = 200.0 + ((n * 137) % 900) as f64;
            let ancho = 80.0 + ((n * 61) % 500) as f64;
            piezas.push(pieza(n + 1, largo, ancho, n % 3 != 0));
        }
        let a = guillotina(&piezas, placa, 3.2);
        sin_choques(&a, placa, 3.2);
        let ubicadas: usize = a.placas.iter().map(|p| p.piezas.len()).sum();
        assert_eq!(ubicadas, 60);
        let area: f64 = piezas.iter().map(|p| p.largo * p.ancho).sum();
        let cota = (area / (placa[0] * placa[1])).ceil() as usize;
        assert!(
            a.placas.len() <= 2 * cota,
            "{} placas, cota {cota}",
            a.placas.len()
        );
    }
}

#[cfg(test)]
mod tests_lineal {
    use super::*;

    fn pieza(n: u64, largo: f64) -> PiezaACortar {
        PiezaACortar {
            id: IdPieza(n),
            nombre: format!("P{n}"),
            largo,
            ancho: 100.0,
            gira: false,
        }
    }

    /// Tres piezas de 900 sin hoja, con tablas de 1, 2 y 3 m. Comprando de a 1 m: tres
    /// tablas (3 m). De a 2 m: 900 + 900 en una (1800, queda de 2 m) y 900 en otra (se
    /// achica a 1 m): 3 m en dos tablas. De a 3 m: las tres en una (2700): 3 m en una
    /// tabla. Empatan en metros y gana la de menos tablas: una de 3 m.
    #[test]
    fn a_igual_metros_gana_menos_tablas() {
        let piezas: Vec<_> = (1..=3).map(|n| pieza(n, 900.0)).collect();
        let (tablas, no_entran) = lineal(&piezas, &[1000.0, 2000.0, 3000.0], 0.0);
        assert!(no_entran.is_empty());
        assert_eq!(tablas.len(), 1);
        assert!((tablas[0].largo - 3000.0).abs() < 1e-9);
        let x: Vec<f64> = tablas[0].piezas.iter().map(|c| c.x).collect();
        assert_eq!(x, [0.0, 900.0, 1800.0]);
    }

    /// Dos piezas de 1000 con hoja de 5 y tablas de 2 y 3 m: 1000 + 5 + 1000 = 2005 no
    /// entra en 2 m, así que de a 2 m son dos tablas (4 m); de a 3 m, una (3 m), con la
    /// segunda pieza en x = 1005.
    #[test]
    fn la_hoja_cuenta_entre_piezas() {
        let piezas = [pieza(1, 1000.0), pieza(2, 1000.0)];
        let (tablas, _) = lineal(&piezas, &[2000.0, 3000.0], 5.0);
        assert_eq!(tablas.len(), 1);
        assert!((tablas[0].largo - 3000.0).abs() < 1e-9);
        assert!((tablas[0].piezas[1].x - 1005.0).abs() < 1e-9);
    }

    /// Una pieza de 3500 no sale de tablas de hasta 3 m; la de 800 sí (en una de 1 m).
    #[test]
    fn la_pieza_mas_larga_que_todas_no_entra() {
        let (tablas, no_entran) =
            lineal(&[pieza(1, 3500.0), pieza(2, 800.0)], &[1000.0, 3000.0], 3.0);
        assert_eq!(no_entran, vec![IdPieza(1)]);
        assert_eq!(tablas.len(), 1);
        assert!((tablas[0].largo - 1000.0).abs() < 1e-9);
    }
}
