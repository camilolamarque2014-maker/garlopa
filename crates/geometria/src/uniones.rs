//! Geometría de las uniones: a partir de cómo se tocan las dos piezas, dónde va cada
//! agujero ([`Operacion`], en coordenadas de cada pieza) y cada herraje ([`Herraje`], en
//! el modelo).

use glam::DVec3;
use nucleo::herrajes::{PiezasDeLaUnion, TipoMaterial};
use nucleo::union::{FormaMediaMadera, Herraje, Operacion, Parametros, TipoHerraje};
use nucleo::{IdPieza, Pieza, Proyecto, Union};

use crate::contacto::{Contacto, TipoContacto, contactos};

/// Cómo quedó una unión con las piezas como están ahora.
#[derive(Clone, Debug, PartialEq)]
pub enum Estado {
    Bien,
    /// Las piezas ya no se tocan (se movió alguna): la unión no corta nada.
    Suelta,
    /// Se tocan, pero de una forma que esta unión no admite.
    NoCompatible(TipoContacto),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resultado {
    pub estado: Estado,
    pub contacto: Option<Contacto>,
    /// Elementos ubicados a mano que quedaron fuera del contacto (por ejemplo, porque la
    /// pieza se achicó). No se dibujan ni cortan, pero se conservan.
    pub fuera: usize,
    pub operaciones: Vec<(IdPieza, Operacion)>,
    pub herrajes: Vec<Herraje>,
}

impl Resultado {
    fn sin_cortes(estado: Estado, contacto: Option<Contacto>) -> Self {
        Self {
            estado,
            contacto,
            fuera: 0,
            operaciones: Vec::new(),
            herrajes: Vec::new(),
        }
    }
}

/// Posiciones de `cantidad` elementos a lo largo de `largo`: el primero y el último a
/// `margen` de los extremos y el resto repartidos parejo. Con uno solo, al medio. Si el
/// margen no entra, se achica para que entren.
pub fn posiciones(largo: f64, cantidad: u32, margen: f64) -> Vec<f64> {
    match cantidad {
        0 => Vec::new(),
        1 => vec![largo / 2.0],
        n => {
            let margen = margen.clamp(0.0, largo / 2.0);
            let paso = (largo - 2.0 * margen) / f64::from(n - 1);
            (0..n).map(|i| margen + paso * f64::from(i)).collect()
        }
    }
}

/// Dónde van los elementos a lo largo de un contacto de `largo` mm: los ubicados a mano
/// que entran en el contacto, o repartidos parejo. También cuántos quedaron afuera.
pub fn posiciones_de(union: &Union, largo: f64) -> (Vec<f64>, usize) {
    match &union.posiciones {
        Some(lista) => {
            let dentro: Vec<f64> = lista
                .iter()
                .copied()
                .filter(|t| (0.0..=largo).contains(t))
                .collect();
            let fuera = lista.len() - dentro.len();
            (dentro, fuera)
        }
        None => (
            posiciones(
                largo,
                union.parametros.cantidad(),
                union.parametros.margen(),
            ),
            0,
        ),
    }
}

/// Qué contactos admite cada unión.
pub fn admite(parametros: &Parametros, tipo: TipoContacto) -> bool {
    match parametros {
        Parametros::Tarugos { .. } | Parametros::Tornillos { .. } => tipo.es_a_tope(),
        Parametros::Minifix { .. } | Parametros::TornilloOculto { .. } => tipo.es_a_tope(),
        Parametros::Sistema32 { .. } => tipo == TipoContacto::ATopeT,
        Parametros::Ranura { .. } => tipo == TipoContacto::Encastrada,
        Parametros::Rebaje { .. } => tipo == TipoContacto::EncastradaAlBorde,
        Parametros::Bisagras { .. } => {
            matches!(tipo, TipoContacto::ATopeL | TipoContacto::ConLuz)
        }
        Parametros::Correderas { .. } => tipo == TipoContacto::ConLuz,
        Parametros::CajaEspiga { pasante: false, .. } => tipo.es_encastre(),
        Parametros::CajaEspiga { pasante: true, .. } => tipo == TipoContacto::Pasante,
        Parametros::MediaMadera { forma, .. } => {
            tipo == match forma {
                FormaMediaMadera::Esquina => TipoContacto::CruzadaEsquina,
                FormaMediaMadera::T => TipoContacto::CruzadaT,
                FormaMediaMadera::Cruz => TipoContacto::CruzadaCruz,
            }
        }
    }
}

/// Cuál de las lecturas de cómo se tocan dos piezas usa una unión.
#[derive(Clone, Debug, PartialEq)]
pub enum ContactoPara {
    /// La primera lectura que la unión admite.
    Sirve(Contacto),
    /// Ninguna sirve: la primera lectura, para decir cómo se tocan.
    NoSirve(Contacto),
    /// No se tocan.
    Ninguno,
}

/// El contacto que usa una unión: la primera lectura de cómo se tocan las piezas que la
/// unión admite.
pub fn contacto_para(parametros: &Parametros, a: &Pieza, b: &Pieza) -> ContactoPara {
    let lista = contactos(a, b);
    if let Some(c) = lista.iter().find(|c| admite(parametros, c.tipo)) {
        return ContactoPara::Sirve(c.clone());
    }
    match lista.into_iter().next() {
        Some(c) => ContactoPara::NoSirve(c),
        None => ContactoPara::Ninguno,
    }
}

/// Calcula una unión con las piezas del proyecto.
pub fn calcular_en(union: &Union, proyecto: &Proyecto) -> Resultado {
    match (
        proyecto.pieza(union.piezas[0]),
        proyecto.pieza(union.piezas[1]),
    ) {
        (Some(a), Some(b)) => calcular(union, a, b),
        _ => Resultado::sin_cortes(Estado::Suelta, None),
    }
}

/// Calcula una unión entre dos piezas.
pub fn calcular(union: &Union, a: &Pieza, b: &Pieza) -> Resultado {
    let c = match contacto_para(&union.parametros, a, b) {
        ContactoPara::Sirve(c) if matches!(union.parametros, Parametros::Bisagras { .. }) => {
            let base = if c.base == a.id { a } else { b };
            a_lo_alto_de_la_puerta(c, base)
        }
        ContactoPara::Sirve(c) => c,
        ContactoPara::Ninguno => return Resultado::sin_cortes(Estado::Suelta, None),
        ContactoPara::NoSirve(c) => {
            return Resultado::sin_cortes(Estado::NoCompatible(c.tipo), Some(c));
        }
    };
    let (base, entrante) = if c.base == a.id { (a, b) } else { (b, a) };
    let mut r = Resultado::sin_cortes(Estado::Bien, None);
    match union.parametros {
        Parametros::Ranura { holgura } | Parametros::Rebaje { holgura } => {
            r.operaciones.push(canaleta(base, &c, holgura));
        }
        Parametros::Correderas { .. } => correderas(&mut r, union, &c, base, entrante),
        Parametros::CajaEspiga {
            espesor_espiga,
            holgura_fondo,
            ..
        } => caja_espiga(&mut r, &c, base, entrante, espesor_espiga, holgura_fondo),
        Parametros::MediaMadera {
            fraccion, invertir, ..
        } => media_madera(&mut r, &c, base, entrante, fraccion, invertir),
        _ => {}
    }
    if !union.parametros.tiene_elementos() {
        r.contacto = Some(c);
        return r;
    }
    // Los elementos van por el medio del ancho del contacto (del espesor de la entrante).
    let (a_lo_largo, fuera) = posiciones_de(union, c.largo);
    r.fuera = fuera;
    if matches!(union.parametros, Parametros::Bisagras { .. }) {
        bisagras(&mut r, union, &c, base, entrante, &a_lo_largo);
        r.contacto = Some(c);
        return r;
    }
    let puntos: Vec<DVec3> = a_lo_largo
        .into_iter()
        .map(|t| c.punto(t, c.ancho / 2.0))
        .collect();
    let n = c.normal;
    match union.parametros {
        Parametros::Tarugos {
            diametro,
            largo,
            profundidad_base,
            holgura,
            ..
        } => {
            for &p in &puntos {
                // En la cara, justo lo que entra el tarugo; la luz para la cola va en el
                // agujero del canto (wolfcraft, «ABC für Holzverbindungen», p. 6).
                r.operaciones
                    .push(agujero(base, p, -n, diametro, profundidad_base));
                r.operaciones.push(agujero(
                    entrante,
                    p,
                    n,
                    diametro,
                    largo - profundidad_base + holgura,
                ));
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Tarugo { diametro, largo },
                    inicio: p - n * profundidad_base,
                    eje: n,
                });
            }
        }
        Parametros::Tornillos {
            diametro,
            largo,
            agujero_paso,
            agujero_guia,
            avellanado,
            ..
        } => {
            // El tornillo entra por la cara de afuera de la base, la atraviesa y muerde en
            // el canto de la entrante.
            let espesor = espesor_segun(base, n);
            for &p in &puntos {
                let cabeza = p - n * espesor;
                r.operaciones
                    .push(agujero(base, cabeza, n, agujero_paso, espesor));
                if avellanado > 0.0 {
                    r.operaciones.push((
                        base.id,
                        Operacion::Avellanado {
                            boca: base.transformacion.invertir(cabeza),
                            eje: direccion_local(base, n),
                            diametro: avellanado,
                            diametro_fondo: agujero_paso,
                        },
                    ));
                }
                // Sin pre-agujero (0: no hay dato), el tornillo muerde directo.
                let rosca = largo - espesor;
                if rosca > 0.0 && agujero_guia > 0.0 {
                    r.operaciones
                        .push(agujero(entrante, p, n, agujero_guia, rosca));
                }
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Tornillo {
                        diametro,
                        largo,
                        cabeza: avellanado,
                    },
                    inicio: cabeza,
                    eje: n,
                });
            }
        }
        Parametros::Minifix {
            diametro_excentrica,
            profundidad_excentrica,
            centro_al_canto,
            diametro_canto,
            diametro_perno,
            profundidad_perno,
            otro_lado,
            ..
        } => {
            // Hacia la cara de la entrante donde va la excéntrica.
            let lado = lado_de_la_cara(base, &c, otro_lado);
            for &p in &puntos {
                r.operaciones
                    .push(agujero(base, p, -n, diametro_perno, profundidad_perno));
                r.operaciones
                    .push(agujero(entrante, p, n, diametro_canto, centro_al_canto));
                let centro = p + n * centro_al_canto + lado * (c.ancho / 2.0);
                r.operaciones.push(agujero(
                    entrante,
                    centro,
                    -lado,
                    diametro_excentrica,
                    profundidad_excentrica,
                ));
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Perno {
                        diametro: diametro_perno,
                        largo: profundidad_perno + centro_al_canto,
                    },
                    inicio: p - n * profundidad_perno,
                    eje: n,
                });
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Excentrica {
                        diametro: diametro_excentrica,
                        alto: profundidad_excentrica,
                    },
                    inicio: centro,
                    eje: -lado,
                });
            }
        }
        Parametros::TornilloOculto {
            diametro,
            largo,
            angulo,
            penetracion,
            diametro_cajera,
            otro_lado,
            ..
        } => {
            let lado = lado_de_la_cara(base, &c, otro_lado);
            let (sen, cos) = angulo.sin_cos();
            // De la cabeza a la punta: hacia la base y hacia el medio del espesor.
            let d = -n * cos - lado * sen;
            for &p in &puntos {
                // Sale por el medio del canto (`p`) y entra `penetracion` en la base.
                let cabeza = p - d * (largo - penetracion);
                // La cajera va de la cabeza hacia atrás hasta salir por la cara: lo que
                // falta hasta la cara, más lo que necesita el borde de abajo del cilindro
                // (radio / tan del ángulo) para salir entero.
                let falta = (c.ancho / 2.0 - (largo - penetracion) * sen).max(0.0) / sen;
                let cajera = falta + diametro_cajera / 2.0 * cos / sen;
                r.operaciones.push(agujero(
                    entrante,
                    cabeza - d * cajera,
                    d,
                    diametro_cajera,
                    cajera,
                ));
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Tornillo {
                        diametro,
                        largo,
                        cabeza: 0.0,
                    },
                    inicio: cabeza,
                    eje: d,
                });
            }
        }
        Parametros::Sistema32 {
            diametro,
            profundidad,
            largo_soporte,
            hilera,
            paso,
            ..
        } => {
            // Los soportes van debajo de la entrante (el estante): del lado de su cara de
            // abajo, tangentes a ella.
            let (abajo, borde) = if c.v.z >= 0.0 {
                (-c.v, 0.0)
            } else {
                (c.v, c.ancho)
            };
            for t in a_lo_largo_de(&puntos, &c) {
                let centro = c.punto(t, borde) + abajo * (diametro / 2.0);
                r.operaciones
                    .push(agujero(base, centro, -n, diametro, profundidad));
                for k in 1..=hilera {
                    for signo in [1.0, -1.0] {
                        let otro = centro + abajo * (signo * f64::from(k) * paso);
                        r.operaciones
                            .push(agujero(base, otro, -n, diametro, profundidad));
                    }
                }
                r.herrajes.push(Herraje {
                    union: union.id,
                    tipo: TipoHerraje::Perno {
                        diametro,
                        largo: largo_soporte,
                    },
                    inicio: centro - n * profundidad,
                    eje: n,
                });
            }
        }
        Parametros::Ranura { .. }
        | Parametros::Rebaje { .. }
        | Parametros::Bisagras { .. }
        | Parametros::Correderas { .. }
        | Parametros::CajaEspiga { .. }
        | Parametros::MediaMadera { .. } => {}
    }
    r.contacto = Some(c);
    r
}

/// En una puerta superpuesta (a tope en L, la base es la puerta), el contacto con el
/// lateral se estira a todo el alto de la puerta: las bisagras se miden desde sus puntas,
/// aunque la puerta siga más allá del lateral (por ejemplo, tapando el canto del techo).
fn a_lo_alto_de_la_puerta(mut c: Contacto, base: &Pieza) -> Contacto {
    if c.tipo == TipoContacto::ATopeL {
        let (desde, hasta) = rango(base, c.u);
        c.origen += c.u * (desde - c.origen.dot(c.u));
        c.largo = hasta - desde;
    }
    c
}

/// Desde dónde hasta dónde llega una pieza en la dirección `d` (unitaria).
pub fn rango(pieza: &Pieza, d: DVec3) -> (f64, f64) {
    pieza
        .esquinas()
        .iter()
        .map(|p| p.dot(d))
        .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
}

/// Bisagras de cazoleta. Dos casos:
/// - puerta superpuesta (a tope en L): la base del contacto es la puerta y la entrante
///   el lateral; la puerta cubre `c.ancho` del canto del lateral;
/// - puerta interior (con luz): la base es el lateral y la entrante la puerta, con su
///   canto a `c.luz` del lateral.
///
/// En los dos, con `adentro` (del canto de la puerta hacia su centro) y `atras` (del
/// frente hacia el fondo del mueble):
/// - la cazoleta, en la cara de atrás de la puerta, con el centro a C + Ø/2 del canto;
/// - los dos agujeros de la base en la cara de adentro del lateral, a `retiro_base` de su
///   frente y a `separacion_base / 2` arriba y abajo de la cazoleta.
fn bisagras(
    r: &mut Resultado,
    union: &Union,
    c: &Contacto,
    base: &Pieza,
    entrante: &Pieza,
    a_lo_largo: &[f64],
) {
    let Parametros::Bisagras {
        distancia_c,
        diametro_cazoleta,
        profundidad_cazoleta,
        diametro_base,
        profundidad_base,
        retiro_base,
        separacion_base,
        ..
    } = union.parametros
    else {
        return;
    };
    let (puerta, lateral, adentro, atras) = if c.tipo == TipoContacto::ConLuz {
        (entrante, base, c.normal, lado_de_la_cara(base, c, false))
    } else {
        // El canto de la puerta es el borde de la franja de contacto que coincide con el
        // borde de la puerta.
        let o = c.origen.dot(c.v);
        let (dmin, dmax) = rango(base, c.v);
        let adentro = if (dmin - o).abs() <= (dmax - o - c.ancho).abs() {
            c.v
        } else {
            -c.v
        };
        (base, entrante, adentro, c.normal)
    };
    let a_cazoleta = rango(puerta, adentro).0 + distancia_c + diametro_cazoleta / 2.0;
    let b_cazoleta = rango(puerta, atras).1;
    let a_base = rango(lateral, adentro).1;
    let b_base = rango(lateral, atras).0 + retiro_base;
    let punto = |s: f64, a: f64, b: f64| c.u * s + adentro * a + atras * b;
    for &t in a_lo_largo {
        let s = c.origen.dot(c.u) + t;
        let cazoleta = punto(s, a_cazoleta, b_cazoleta);
        r.operaciones.push(agujero(
            puerta,
            cazoleta,
            -atras,
            diametro_cazoleta,
            profundidad_cazoleta,
        ));
        for signo in [-1.0, 1.0] {
            let p = punto(s + signo * separacion_base / 2.0, a_base, b_base);
            r.operaciones.push(agujero(
                lateral,
                p,
                -adentro,
                diametro_base,
                profundidad_base,
            ));
        }
        r.herrajes.push(Herraje {
            union: union.id,
            tipo: TipoHerraje::Cazoleta {
                diametro: diametro_cazoleta,
                alto: profundidad_cazoleta,
                brazo: punto(s, a_base, b_base),
            },
            inicio: cazoleta,
            eje: -atras,
        });
    }
}

/// Una corredera entre el lateral (la base del contacto con luz) y el costado del cajón:
/// - a lo largo de la dirección horizontal del contacto, arrancando `retroceso` detrás
///   del frente del costado. El frente del mueble mira a −Y (es lo que muestra la vista
///   Frontal); si el cajón corre en X, el frente es la punta del costado más cerca del
///   borde del lateral;
/// - a la altura del medio del costado (criterio del proyecto);
/// - los agujeros en el lateral, en la línea del medio de la corredera, a
///   `retiro_primer` del frente del lateral y después cada `paso`, mientras caigan
///   dentro de la corredera.
fn correderas(r: &mut Resultado, union: &Union, c: &Contacto, lateral: &Pieza, costado: &Pieza) {
    let Parametros::Correderas {
        largo,
        alto,
        retroceso,
        diametro,
        profundidad,
        retiro_primer,
        paso,
    } = union.parametros
    else {
        return;
    };
    let (largo_dir, mut arriba) = if c.u.z.abs() <= c.v.z.abs() {
        (c.u, c.v)
    } else {
        (c.v, c.u)
    };
    if arriba.z < 0.0 {
        arriba = -arriba;
    }
    let (lmin, lmax) = rango(lateral, largo_dir);
    let (dmin, dmax) = rango(costado, largo_dir);
    let atras = if largo_dir.y.abs() > 0.5 {
        largo_dir * largo_dir.y.signum()
    } else if dmin - lmin <= lmax - dmax {
        largo_dir
    } else {
        -largo_dir
    };
    let frente_costado = rango(costado, atras).0;
    let frente_lateral = rango(lateral, atras).0;
    let (hmin, hmax) = rango(costado, arriba);
    let medio = (hmin + hmax) / 2.0;
    let n = c.normal;
    let cara = c.origen.dot(n);
    let punto = |a: f64, b: f64| n * cara + arriba * a + atras * b;
    let inicio = frente_costado + retroceso;
    let fin = inicio + largo;
    let mut b = frente_lateral + retiro_primer;
    while paso > 0.0 && b <= fin + 1e-9 {
        if b >= inicio - 1e-9 {
            r.operaciones
                .push(agujero(lateral, punto(medio, b), -n, diametro, profundidad));
        }
        b += paso;
    }
    r.herrajes.push(Herraje {
        union: union.id,
        tipo: TipoHerraje::Corredera {
            largo,
            alto,
            espesor: c.luz,
            arriba,
            costado: n,
        },
        inicio: punto(medio - alto / 2.0, inicio),
        eje: atras,
    });
}

/// Caja y espiga: la parte de la entrante metida en la base es la espiga, adelgazada a
/// `espesor` y centrada en su espesor. A la entrante se le sacan los dos costados (las
/// «mejillas») hasta la punta; a la base, la caja, `holgura_fondo` más honda que la
/// espiga.
fn caja_espiga(
    r: &mut Resultado,
    c: &Contacto,
    base: &Pieza,
    entrante: &Pieza,
    espesor: f64,
    holgura_fondo: f64,
) {
    let e = espesor.clamp(0.0, c.ancho);
    let mejilla = (c.ancho - e) / 2.0;
    let (u, v, hacia) = (c.u * c.largo, c.v, -c.normal);
    r.operaciones.extend(caja_en_pieza(
        base,
        c.origen + v * mejilla,
        [u, v * e, hacia * (c.profundidad + holgura_fondo)],
    ));
    // Hasta la punta de la entrante (en la pasante puede sobresalir de la base).
    let punta = rango(entrante, hacia).1 - c.origen.dot(hacia);
    if mejilla > 1e-6 {
        for desde in [0.0, mejilla + e] {
            r.operaciones.extend(caja_en_pieza(
                entrante,
                c.origen + v * desde,
                [u, v * mejilla, hacia * punta],
            ));
        }
    }
}

/// Media madera: el cruce se parte en el espesor. A la base se le saca la parte de
/// arriba (`fraccion` del espesor, del lado de la normal) y a la otra el resto; con
/// `invertir`, al revés.
fn media_madera(
    r: &mut Resultado,
    c: &Contacto,
    base: &Pieza,
    entrante: &Pieza,
    fraccion: f64,
    invertir: bool,
) {
    let h = c.profundidad;
    let f = fraccion.clamp(0.0, 1.0) * h;
    let (de_base, de_entrante) = if invertir {
        ((h - f, h), (0.0, h - f))
    } else {
        ((0.0, f), (f, h))
    };
    for (pieza, (d0, d1)) in [(base, de_base), (entrante, de_entrante)] {
        r.operaciones.extend(caja_en_pieza(
            pieza,
            c.origen - c.normal * d0,
            [c.u * c.largo, c.v * c.ancho, -c.normal * (d1 - d0)],
        ));
    }
}

/// Una caja (en el modelo: una esquina y sus tres aristas) como operación de `pieza`,
/// recortada a la pieza. `None` si no la toca.
fn caja_en_pieza(
    pieza: &Pieza,
    esquina: DVec3,
    aristas: [DVec3; 3],
) -> Option<(IdPieza, Operacion)> {
    let (mut min, mut max) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for i in 0..8 {
        let mut p = esquina;
        for (k, a) in aristas.iter().enumerate() {
            if i & (1 << k) != 0 {
                p += *a;
            }
        }
        let local = pieza.transformacion.invertir(p);
        min = min.min(local);
        max = max.max(local);
    }
    let m = pieza.medidas.como_vector();
    let (min, max) = (min.max(DVec3::ZERO), max.min(m));
    if (max - min).min_element() <= 1e-6 {
        return None;
    }
    Some((pieza.id, Operacion::Caja { min, max }))
}

/// Hacia qué cara de la entrante va un herraje que se pone de un lado (la excéntrica del
/// minifix, la cajera del tornillo oculto): la que mira al centro de la base, que suele
/// ser la de adentro del mueble; con `otro_lado`, la opuesta. Es `±c.v`.
fn lado_de_la_cara(base: &Pieza, c: &Contacto, otro_lado: bool) -> DVec3 {
    let centro_base = base
        .transformacion
        .aplicar(base.medidas.como_vector() / 2.0);
    let centro_contacto = c.punto(c.largo / 2.0, c.ancho / 2.0);
    let hacia = if (centro_base - centro_contacto).dot(c.v) >= 0.0 {
        c.v
    } else {
        -c.v
    };
    if otro_lado { -hacia } else { hacia }
}

/// La distancia a lo largo del contacto de cada punto (que está a lo ancho en el medio).
fn a_lo_largo_de(puntos: &[DVec3], c: &Contacto) -> Vec<f64> {
    puntos.iter().map(|p| (*p - c.origen).dot(c.u)).collect()
}

/// La canaleta de una ranura o un rebaje: el rectángulo del contacto hundido su
/// profundidad, con el ancho agrandado `holgura` (mitad a cada lado), en la base.
fn canaleta(base: &Pieza, c: &Contacto, holgura: f64) -> (IdPieza, Operacion) {
    let inicio = c.origen - c.v * (holgura / 2.0);
    let ancho = c.ancho + holgura;
    let (mut min, mut max) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for (a, b, p) in [
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.0, 1.0, 0.0),
        (0.0, 0.0, 1.0),
        (1.0, 1.0, 1.0),
    ] {
        let mundo =
            inicio + c.u * (a * c.largo) + c.v * (b * ancho) - c.normal * (p * c.profundidad);
        let local = base.transformacion.invertir(mundo);
        min = min.min(local);
        max = max.max(local);
    }
    // Lo que se va de la pieza por la holgura no hace falta cortarlo.
    let m = base.medidas.como_vector();
    (
        base.id,
        Operacion::Caja {
            min: min.max(DVec3::ZERO),
            max: max.min(m),
        },
    )
}

/// Un agujero en `pieza`, con la boca en `boca` (modelo) hacia `eje` (modelo).
fn agujero(
    pieza: &Pieza,
    boca: DVec3,
    eje: DVec3,
    diametro: f64,
    profundidad: f64,
) -> (IdPieza, Operacion) {
    (
        pieza.id,
        Operacion::Agujero {
            boca: pieza.transformacion.invertir(boca),
            eje: direccion_local(pieza, eje),
            diametro,
            profundidad,
        },
    )
}

fn direccion_local(pieza: &Pieza, eje: DVec3) -> DVec3 {
    pieza.transformacion.rotacion.inverse() * eje
}

/// Lo que mide la pieza en la dirección `d` (unitaria).
pub fn espesor_segun(pieza: &Pieza, d: DVec3) -> f64 {
    let local = direccion_local(pieza, d).abs();
    let m = pieza.medidas.como_vector();
    local.dot(m)
}

/// Lo que hace falta saber de las dos piezas para proponer las medidas de una unión
/// (`DatosHerrajes::propuesta`). `material` da el tipo de material de cada pieza.
pub fn piezas_de_la_union(
    c: &Contacto,
    base: &Pieza,
    material_base: TipoMaterial,
    material_entrante: TipoMaterial,
) -> PiezasDeLaUnion {
    PiezasDeLaUnion {
        espesor_base: base.medidas.espesor,
        // El contacto a tope tiene de ancho el espesor de la pieza que apoya el canto.
        espesor_entrante: c.ancho,
        material_base,
        material_entrante,
        largo_contacto: if c.tipo == TipoContacto::ATopeL {
            // El alto de la puerta, aunque siga más allá del lateral.
            let (desde, hasta) = rango(base, c.u);
            hasta - desde
        } else {
            largo_util(c)
        },
        cubre: match c.tipo {
            TipoContacto::ATopeL => c.ancho,
            TipoContacto::ConLuz => -c.luz,
            _ => 0.0,
        },
    }
}

/// El largo que importa del contacto: el alto de la puerta para las bisagras (el lado
/// largo) y, en un contacto con luz, el lado horizontal (lo que mide el costado del cajón
/// de adelante hacia atrás).
pub fn largo_util(c: &Contacto) -> f64 {
    if c.tipo == TipoContacto::ConLuz && c.u.z.abs() > c.v.z.abs() {
        c.ancho
    } else {
        c.largo
    }
}

/// La puerta de una unión con bisagras y su ancho (del canto de las bisagras al otro).
pub fn ancho_de_la_puerta(c: &Contacto, base: &Pieza, entrante: &Pieza) -> f64 {
    let (puerta, d) = if c.tipo == TipoContacto::ConLuz {
        (entrante, c.normal)
    } else {
        (base, c.v)
    };
    let (a, b) = rango(puerta, d);
    b - a
}

/// Todas las operaciones de una pieza, de todas sus uniones que están bien.
pub fn operaciones_de_pieza(proyecto: &Proyecto, pieza: IdPieza) -> Vec<Operacion> {
    proyecto
        .uniones_de(pieza)
        .flat_map(|u| calcular_en(u, proyecto).operaciones)
        .filter(|(id, _)| *id == pieza)
        .map(|(_, op)| op)
        .collect()
}

#[cfg(test)]
mod tests {
    use nucleo::IdUnion;

    use super::*;
    use crate::contacto::tests::{caja, lateral};

    fn tarugos() -> Parametros {
        Parametros::Tarugos {
            cantidad: 3,
            diametro: 8.0,
            largo: 35.0,
            margen: 32.0,
            profundidad_base: 12.0,
            holgura: 1.0,
        }
    }

    fn union(parametros: Parametros) -> Union {
        Union {
            id: IdUnion(1),
            piezas: [IdPieza(1), IdPieza(2)],
            parametros,
            posiciones: None,
        }
    }

    fn boca_en_modelo(p: &Pieza, op: &Operacion) -> (DVec3, DVec3, f64) {
        match op {
            Operacion::Agujero {
                boca,
                eje,
                profundidad,
                ..
            } => (
                p.transformacion.aplicar(*boca),
                p.transformacion.rotacion * *eje,
                *profundidad,
            ),
            Operacion::Avellanado { boca, eje, .. } => (
                p.transformacion.aplicar(*boca),
                p.transformacion.rotacion * *eje,
                0.0,
            ),
            Operacion::Caja { .. } => unreachable!("las uniones con agujeros no hacen cajas"),
        }
    }

    /// Estante de 564 × 400 × 18 a 300 mm, a tope contra la cara del lateral (x = 18).
    fn estante() -> Pieza {
        caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0])
    }

    fn agujeros_en_modelo(r: &Resultado, pieza: &Pieza) -> Vec<(DVec3, DVec3, f64, f64)> {
        r.operaciones
            .iter()
            .filter(|(id, _)| *id == pieza.id)
            .filter_map(|(_, op)| match op {
                Operacion::Agujero {
                    boca,
                    eje,
                    diametro,
                    profundidad,
                } => Some((
                    pieza.transformacion.aplicar(*boca),
                    pieza.transformacion.rotacion * *eje,
                    *diametro,
                    *profundidad,
                )),
                _ => None,
            })
            .collect()
    }

    fn cerca(a: DVec3, b: DVec3) -> bool {
        (a - b).length() < 1e-6
    }

    /// Las cajas que la unión le saca a la pieza, en el modelo (mínimo y máximo).
    fn cajas_en_modelo(r: &Resultado, pieza: &Pieza) -> Vec<(DVec3, DVec3)> {
        r.operaciones
            .iter()
            .filter(|(id, _)| *id == pieza.id)
            .filter_map(|(_, op)| match op {
                Operacion::Caja { min, max } => {
                    let (a, b) = (
                        pieza.transformacion.aplicar(*min),
                        pieza.transformacion.aplicar(*max),
                    );
                    Some((a.min(b), a.max(b)))
                }
                _ => None,
            })
            .collect()
    }

    /// Una sola caja, de `min` a `max`.
    fn caja_igual(cajas: &[(DVec3, DVec3)], min: DVec3, max: DVec3) -> bool {
        matches!(cajas, [(a, b)] if cerca(*a, min) && cerca(*b, max))
    }

    fn bisagras(distancia_c: f64) -> Parametros {
        Parametros::Bisagras {
            cantidad: 2,
            margen: 100.0,
            codo: 0,
            distancia_c,
            diametro_cazoleta: 35.0,
            profundidad_cazoleta: 13.0,
            diametro_base: 5.0,
            profundidad_base: 8.0,
            retiro_base: 37.0,
            separacion_base: 32.0,
        }
    }

    /// Ordena por altura (z) y después por y.
    fn por_altura(mut v: Vec<(DVec3, DVec3, f64, f64)>) -> Vec<(DVec3, DVec3, f64, f64)> {
        v.sort_by(|a, b| {
            (a.0.z, a.0.y)
                .partial_cmp(&(b.0.z, b.0.y))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        v
    }

    #[test]
    fn bisagras_de_puerta_superpuesta_resueltas_a_mano() {
        // Puerta de 450 × 18 × 700 delante del lateral (y de −18 a 0), que le cubre los
        // 18 mm del canto (x de 0 a 18 y sigue hasta 450). Codo 0, C = 7.
        // - Cazoletas: en la cara de atrás de la puerta (y = 0), a 7 + 17,5 = 24,5 del
        //   canto (x = 24,5), a 100 de las puntas (z = 100 y 600), hacia −Y, Ø 35 × 13.
        // - Base: en la cara de adentro del lateral (x = 18), a 37 del frente (y = 37),
        //   a ±16 de cada cazoleta (z = 84, 116, 584, 616), hacia −X, Ø 5 × 8.
        let puerta = caja(2, [0.0, -18.0, 0.0], [450.0, 18.0, 700.0]);
        let r = calcular(&union(bisagras(7.0)), &lateral(), &puerta);
        assert_eq!(r.estado, Estado::Bien);
        let cazoletas = por_altura(agujeros_en_modelo(&r, &puerta));
        assert_eq!(cazoletas.len(), 2);
        for (h, z) in cazoletas.iter().zip([100.0, 600.0]) {
            assert!(cerca(h.0, DVec3::new(24.5, 0.0, z)), "{h:?}");
            assert!(cerca(h.1, -DVec3::Y) && (h.2, h.3) == (35.0, 13.0));
        }
        let base = por_altura(agujeros_en_modelo(&r, &lateral()));
        assert_eq!(base.len(), 4);
        for (h, z) in base.iter().zip([84.0, 116.0, 584.0, 616.0]) {
            assert!(cerca(h.0, DVec3::new(18.0, 37.0, z)), "{h:?}");
            assert!(cerca(h.1, -DVec3::X) && (h.2, h.3) == (5.0, 8.0));
        }
        // El brazo va de la cazoleta a la base.
        assert!(matches!(
            r.herrajes[0].tipo,
            TipoHerraje::Cazoleta { brazo, .. } if cerca(brazo, DVec3::new(18.0, 37.0, 100.0))
                || cerca(brazo, DVec3::new(18.0, 37.0, 600.0))
        ));
    }

    #[test]
    fn bisagras_desde_las_puntas_de_la_puerta() {
        // La puerta tapa también el canto del techo: mide 718 y el lateral 700. Las
        // bisagras van a 100 de las puntas de la puerta (z = 100 y 618), no del lateral.
        let puerta = caja(2, [0.0, -18.0, 0.0], [450.0, 18.0, 718.0]);
        let r = calcular(&union(bisagras(7.0)), &lateral(), &puerta);
        let cazoletas = por_altura(agujeros_en_modelo(&r, &puerta));
        let alturas: Vec<f64> = cazoletas.iter().map(|h| h.0.z).collect();
        assert!(
            (alturas[0] - 100.0).abs() < 1e-6 && (alturas[1] - 618.0).abs() < 1e-6,
            "{alturas:?}"
        );
    }

    #[test]
    fn bisagras_de_puerta_interior_resueltas_a_mano() {
        // Puerta de 400 × 18 × 700 entre los laterales, al ras del frente (y de 0 a 18),
        // con su canto a 2 mm del lateral (x = 20). Codo 18, C = −2 + 7 = 5.
        // - Cazoletas: en la cara de atrás (y = 18), a 20 + 5 + 17,5 = 42,5, hacia −Y.
        // - Base: en la cara de adentro del lateral (x = 18), a 37 del frente.
        let puerta = caja(2, [20.0, 0.0, 0.0], [400.0, 18.0, 700.0]);
        let r = calcular(&union(bisagras(5.0)), &lateral(), &puerta);
        assert_eq!(r.estado, Estado::Bien);
        assert_eq!(
            r.contacto.as_ref().map(|c| c.tipo),
            Some(TipoContacto::ConLuz)
        );
        let cazoletas = por_altura(agujeros_en_modelo(&r, &puerta));
        assert!(
            cerca(cazoletas[0].0, DVec3::new(42.5, 18.0, 100.0)),
            "{cazoletas:?}"
        );
        assert!(cerca(cazoletas[0].1, -DVec3::Y));
        let base = por_altura(agujeros_en_modelo(&r, &lateral()));
        assert!(cerca(base[0].0, DVec3::new(18.0, 37.0, 84.0)), "{base:?}");
        assert!(cerca(base[0].1, -DVec3::X));
    }

    #[test]
    fn corredera_de_un_cajon_resuelta_a_mano() {
        // Costado de 380 × 12 × 150 desde el frente (y = 0), con 12,7 de luz (x = 30,7) y
        // de z = 100 a 250. Corredera de 350, alta 45,7, 3,2 detrás del frente:
        // - va de y = 3,2 a 353,2, centrada en z = 175 (de 152,15 a 197,85);
        // - agujeros en el lateral (x = 18, hacia −X) a 37 del frente y cada 32 mientras
        //   caigan en la corredera: 37, 69, …, 325 (357 ya no): 10 agujeros a z = 175.
        let costado = caja(2, [30.7, 0.0, 100.0], [12.0, 380.0, 150.0]);
        let u = union(Parametros::Correderas {
            largo: 350.0,
            alto: 45.7,
            retroceso: 3.2,
            diametro: 5.0,
            profundidad: 8.0,
            retiro_primer: 37.0,
            paso: 32.0,
        });
        let r = calcular(&u, &lateral(), &costado);
        assert_eq!(r.estado, Estado::Bien);
        let agujeros = por_altura(agujeros_en_modelo(&r, &lateral()));
        assert_eq!(agujeros.len(), 10);
        for (k, h) in agujeros.iter().enumerate() {
            let y = 37.0 + 32.0 * k as f64;
            assert!(cerca(h.0, DVec3::new(18.0, y, 175.0)), "{h:?}");
            assert!(cerca(h.1, -DVec3::X) && (h.2, h.3) == (5.0, 8.0));
        }
        assert!(agujeros_en_modelo(&r, &costado).is_empty());
        let Herraje {
            inicio, eje, tipo, ..
        } = &r.herrajes[0];
        assert!(
            cerca(*inicio, DVec3::new(18.0, 3.2, 175.0 - 45.7 / 2.0)),
            "{inicio}"
        );
        assert!(cerca(*eje, DVec3::Y));
        assert!(
            matches!(tipo, TipoHerraje::Corredera { espesor, .. } if (espesor - 12.7).abs() < 1e-9)
        );
    }

    #[test]
    fn caja_y_espiga_ciega_resuelta_a_mano() {
        // Montante de 22 × 45 × 700; travesaño de 22 × 70 que entra 30 mm por el canto de
        // y = 0 (z de 300 a 370). Espiga de 7,5, centrada: mejillas de (22 − 7,5) / 2 =
        // 7,25.
        // - Caja en el montante: x de 7,25 a 14,75, y de 0 a 30 + 1,6 = 31,6.
        // - Mejillas del travesaño: x de 0 a 7,25 y de 14,75 a 22, y de 0 a 30.
        let montante = caja(1, [0.0, 0.0, 0.0], [22.0, 45.0, 700.0]);
        let travesano = caja(2, [0.0, -400.0, 300.0], [22.0, 430.0, 70.0]);
        let u = union(Parametros::CajaEspiga {
            pasante: false,
            espesor_espiga: 7.5,
            holgura_fondo: 1.6,
        });
        let r = calcular(&u, &montante, &travesano);
        assert_eq!(r.estado, Estado::Bien);
        let caja_m = cajas_en_modelo(&r, &montante);
        assert_eq!(caja_m.len(), 1);
        assert!(
            cerca(caja_m[0].0, DVec3::new(7.25, 0.0, 300.0)),
            "{caja_m:?}"
        );
        assert!(
            cerca(caja_m[0].1, DVec3::new(14.75, 31.6, 370.0)),
            "{caja_m:?}"
        );
        let mut mejillas = cajas_en_modelo(&r, &travesano);
        mejillas.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        assert_eq!(mejillas.len(), 2);
        assert!(cerca(mejillas[0].0, DVec3::new(0.0, 0.0, 300.0)));
        assert!(cerca(mejillas[0].1, DVec3::new(7.25, 30.0, 370.0)));
        assert!(cerca(mejillas[1].0, DVec3::new(14.75, 0.0, 300.0)));
        assert!(cerca(mejillas[1].1, DVec3::new(22.0, 30.0, 370.0)));
        // La pasante no admite una espiga que no atraviesa.
        let pasante = union(Parametros::CajaEspiga {
            pasante: true,
            espesor_espiga: 7.5,
            holgura_fondo: 0.0,
        });
        assert!(matches!(
            calcular(&pasante, &montante, &travesano).estado,
            Estado::NoCompatible(_)
        ));
    }

    #[test]
    fn media_madera_en_t_resuelta_a_mano() {
        // Listón de 600 × 45 × 22 en X y otro de 45 × 600 × 22 que termina en él (x de
        // 300 a 345). Cruce de 45 × 45 × 22, partido a la mitad: al que sigue (la base)
        // se le saca la mitad de arriba (z de 11 a 22) y al otro la de abajo (0 a 11).
        let a = caja(1, [0.0, 0.0, 0.0], [600.0, 45.0, 22.0]);
        let b = caja(2, [300.0, 0.0, 0.0], [45.0, 600.0, 22.0]);
        let mut u = union(Parametros::MediaMadera {
            forma: FormaMediaMadera::T,
            fraccion: 0.5,
            invertir: false,
        });
        let r = calcular(&u, &b, &a);
        assert_eq!(r.estado, Estado::Bien);
        assert!(caja_igual(
            &cajas_en_modelo(&r, &a),
            DVec3::new(300.0, 0.0, 11.0),
            DVec3::new(345.0, 45.0, 22.0)
        ));
        assert!(caja_igual(
            &cajas_en_modelo(&r, &b),
            DVec3::new(300.0, 0.0, 0.0),
            DVec3::new(345.0, 45.0, 11.0)
        ));
        // Invertida, al revés.
        u.parametros = Parametros::MediaMadera {
            forma: FormaMediaMadera::T,
            fraccion: 0.5,
            invertir: true,
        };
        let r = calcular(&u, &a, &b);
        assert!(caja_igual(
            &cajas_en_modelo(&r, &a),
            DVec3::new(300.0, 0.0, 0.0),
            DVec3::new(345.0, 45.0, 11.0)
        ));
        // La misma geometría, pedida como espiga pasante, también sirve.
        let pasante = union(Parametros::CajaEspiga {
            pasante: true,
            espesor_espiga: 7.5,
            holgura_fondo: 0.0,
        });
        assert_eq!(calcular(&pasante, &a, &b).estado, Estado::Bien);
    }

    #[test]
    fn minifix_de_un_estante_resuelto_a_mano() {
        // Dos minifix a 37 de cada punta del canto (y = 37 y 363), a media altura del
        // estante (z = 309):
        // - perno: agujero de Ø 5 × 12 en la cara del lateral, boca en x = 18 hacia -X;
        // - canto: Ø 8 × 24 desde x = 18 hacia +X;
        // - excéntrica: en la cara del estante que mira al centro del lateral (arriba,
        //   z = 318), a 24 del canto (x = 42), Ø 15 × 13,5 hacia -Z.
        let u = union(Parametros::Minifix {
            cantidad: 2,
            margen: 37.0,
            diametro_excentrica: 15.0,
            profundidad_excentrica: 13.5,
            centro_al_canto: 24.0,
            diametro_canto: 8.0,
            diametro_perno: 5.0,
            profundidad_perno: 12.0,
            otro_lado: false,
        });
        let (lat, est) = (lateral(), estante());
        let r = calcular(&u, &lat, &est);
        assert_eq!(r.estado, Estado::Bien);
        let en_lateral = agujeros_en_modelo(&r, &lat);
        let en_estante = agujeros_en_modelo(&r, &est);
        assert_eq!((en_lateral.len(), en_estante.len()), (2, 4));
        let (boca, eje, d, prof) = en_lateral[0];
        assert!(cerca(boca, DVec3::new(18.0, 37.0, 309.0)), "{boca}");
        assert!(cerca(eje, -DVec3::X) && d == 5.0 && prof == 12.0);
        let (boca, eje, d, prof) = en_estante[0];
        assert!(cerca(boca, DVec3::new(18.0, 37.0, 309.0)) && cerca(eje, DVec3::X));
        assert_eq!((d, prof), (8.0, 24.0));
        let (boca, eje, d, prof) = en_estante[1];
        assert!(cerca(boca, DVec3::new(42.0, 37.0, 318.0)), "{boca}");
        assert!(cerca(eje, -DVec3::Z) && d == 15.0 && prof == 13.5);
        // Del otro lado, la excéntrica va en la cara de abajo (z = 300) hacia +Z.
        let mut otro = u.clone();
        if let Parametros::Minifix { otro_lado, .. } = &mut otro.parametros {
            *otro_lado = true;
        }
        let r = calcular(&otro, &lat, &est);
        let (boca, eje, ..) = agujeros_en_modelo(&r, &est)[1];
        assert!(cerca(boca, DVec3::new(42.0, 37.0, 300.0)) && cerca(eje, DVec3::Z));
        // Herrajes: perno y excéntrica por cada uno.
        assert_eq!(calcular(&u, &lat, &est).herrajes.len(), 4);
    }

    #[test]
    fn tornillo_oculto_resuelto_a_mano() {
        // Tornillo de 32 a 15°, que sale por el medio del canto del estante
        // (x = 18, z = 309) y entra 12,7 en el lateral. La cajera va del lado de arriba.
        // Dirección de la cabeza a la punta: d = (-cos 15°, 0, -sen 15°).
        // - cabeza: salida - d · (32 - 12,7) = (18 + 19,3 · 0,965926, y, 309 + 19,3 · 0,258819)
        //   = (36,6424, y, 313,9952);
        // - punta: salida + d · 12,7 = (5,7327, y, 305,7130).
        // La cabeza queda a 4,9952 del medio: le faltan 9 - 4,9952 = 4,0048 mm hasta la cara
        // de arriba, que sobre el tornillo son 4,0048 / 0,258819 = 15,4734; más el radio de
        // la cajera sobre la tangente (4,75 · 0,965926 / 0,258819 = 17,7272): 33,2006.
        let angulo = 15f64.to_radians();
        let u = union(Parametros::TornilloOculto {
            cantidad: 1,
            margen: 51.0,
            diametro: 4.17,
            largo: 32.0,
            angulo,
            penetracion: 12.7,
            diametro_cajera: 9.5,
            otro_lado: false,
        });
        let (lat, est) = (lateral(), estante());
        let r = calcular(&u, &lat, &est);
        assert_eq!(r.estado, Estado::Bien);
        assert!(agujeros_en_modelo(&r, &lat).is_empty());
        let h = &r.herrajes[0];
        let d = DVec3::new(-angulo.cos(), 0.0, -angulo.sin());
        assert!(cerca(h.eje, d));
        assert!(
            (h.inicio - DVec3::new(36.6424, 200.0, 313.9952)).length() < 1e-3,
            "{}",
            h.inicio
        );
        let punta = h.inicio + h.eje * 32.0;
        assert!(
            (punta - DVec3::new(5.7327, 200.0, 305.7130)).length() < 1e-3,
            "{punta}"
        );
        let (boca, eje, diametro, prof) = agujeros_en_modelo(&r, &est)[0];
        assert!((prof - 33.2006).abs() < 1e-3, "{prof}");
        assert!(cerca(eje, d) && diametro == 9.5);
        assert!(cerca(boca + eje * prof, h.inicio));
    }

    #[test]
    fn soportes_del_sistema_32_resueltos_a_mano() {
        // Los soportes van debajo del estante (su cara de abajo está en z = 300), tangentes:
        // centro en z = 300 - 2,5 = 297,5, en la cara del lateral (x = 18), Ø 5 × 8.
        // Con una hilera de 1, otro agujero 32 más abajo (265,5) y otro más arriba (329,5).
        let u = union(Parametros::Sistema32 {
            cantidad: 2,
            margen: 37.0,
            diametro: 5.0,
            profundidad: 8.0,
            largo_soporte: 23.0,
            hilera: 1,
            paso: 32.0,
        });
        let (lat, est) = (lateral(), estante());
        let r = calcular(&u, &lat, &est);
        assert_eq!(r.estado, Estado::Bien);
        assert!(agujeros_en_modelo(&r, &est).is_empty());
        let en_lateral = agujeros_en_modelo(&r, &lat);
        assert_eq!(en_lateral.len(), 6);
        let alturas: Vec<f64> = en_lateral.iter().take(3).map(|a| a.0.z).collect();
        for (z, esperada) in alturas.iter().zip([297.5, 265.5, 329.5]) {
            assert!((z - esperada).abs() < 1e-9, "{alturas:?}");
        }
        assert!(
            en_lateral
                .iter()
                .all(|a| a.0.x == 18.0 && cerca(a.1, -DVec3::X))
        );
        assert!((en_lateral[0].0.y - 37.0).abs() < 1e-9);
        // El soporte arranca en el fondo del agujero y asoma 23 - 8 = 15 mm.
        let h = &r.herrajes[0];
        assert!(cerca(h.inicio, DVec3::new(10.0, 37.0, 297.5)) && cerca(h.eje, DVec3::X));
        // Para el techo en L no sirve: el sistema 32 es para estantes en T.
        let techo = caja(2, [0.0, 0.0, 700.0], [600.0, 400.0, 18.0]);
        assert_eq!(
            calcular(&u, &lat, &techo).estado,
            Estado::NoCompatible(TipoContacto::ATopeL)
        );
    }

    #[test]
    fn ranura_del_fondo_resuelta_a_mano() {
        // Fondo de 3 mm metido 8 mm en el lateral (de x = 10 a 18), a 10 mm del borde de
        // atrás. En coordenadas del lateral el largo (700) va en Z del modelo, el ancho
        // (400) en Y y el espesor (18) en X, medido desde x = 18 hacia x = 0. La canaleta:
        // todo el largo, y = 387 a 390 más 1 mm de holgura (medio a cada lado: 386,5 a
        // 390,5) y los primeros 8 mm del espesor.
        let fondo = caja(2, [10.0, 387.0, 0.0], [580.0, 3.0, 700.0]);
        let u = union(Parametros::Ranura { holgura: 1.0 });
        let r = calcular(&u, &lateral(), &fondo);
        assert_eq!(r.estado, Estado::Bien);
        assert_eq!(r.operaciones.len(), 1);
        let (id, op) = &r.operaciones[0];
        assert_eq!(*id, IdPieza(1));
        let Operacion::Caja { min, max } = op else {
            panic!("tiene que ser una caja: {op:?}")
        };
        assert!(
            (*min - DVec3::new(0.0, 386.5, 0.0)).length() < 1e-9,
            "{min}"
        );
        assert!(
            (*max - DVec3::new(700.0, 390.5, 8.0)).length() < 1e-9,
            "{max}"
        );
        assert!(r.herrajes.is_empty());
        // Un rebaje no sirve para esta posición; los tarugos tampoco.
        let rebaje = calcular(
            &union(Parametros::Rebaje { holgura: 0.0 }),
            &lateral(),
            &fondo,
        );
        assert_eq!(
            rebaje.estado,
            Estado::NoCompatible(TipoContacto::Encastrada)
        );
        assert_eq!(
            calcular(&union(tarugos()), &lateral(), &fondo).estado,
            Estado::NoCompatible(TipoContacto::Encastrada)
        );
    }

    #[test]
    fn rebaje_al_borde_no_corta_fuera_de_la_pieza() {
        // Al ras de atrás (y = 397 a 400) y 6 mm adentro: con 2 mm de holgura la caja
        // se recorta en el borde (ancho 400). Ejes del lateral como en la ranura.
        let fondo = caja(2, [12.0, 397.0, 0.0], [576.0, 3.0, 700.0]);
        let r = calcular(
            &union(Parametros::Rebaje { holgura: 2.0 }),
            &lateral(),
            &fondo,
        );
        assert_eq!(r.estado, Estado::Bien);
        let Some((_, Operacion::Caja { min, max })) = r.operaciones.first() else {
            panic!("tiene que haber una caja")
        };
        assert!(
            (*min - DVec3::new(0.0, 396.0, 0.0)).length() < 1e-9,
            "{min}"
        );
        assert!(
            (*max - DVec3::new(700.0, 400.0, 6.0)).length() < 1e-9,
            "{max}"
        );
    }

    #[test]
    fn posiciones_resueltas_a_mano() {
        // 400 mm, 3 elementos a 32 del borde: 32, 200 y 368.
        assert_eq!(posiciones(400.0, 3, 32.0), vec![32.0, 200.0, 368.0]);
        assert_eq!(posiciones(400.0, 1, 32.0), vec![200.0]);
        // Margen que no entra: se achica a la mitad del largo.
        assert_eq!(posiciones(50.0, 2, 40.0), vec![25.0, 25.0]);
    }

    #[test]
    fn tarugos_de_un_estante_contra_un_lateral() {
        // Estante de 564 × 400 × 18 a 300 mm del piso. Contacto: canto de 400 × 18, que va
        // de y = 0 a 400 en x = 18, z = 300 a 318. Tres tarugos de 8 × 35 a 32 mm de los
        // extremos: y = 32, 200 y 368, a media altura del estante (z = 309).
        let lat = lateral();
        let estante = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let r = calcular(&union(tarugos()), &lat, &estante);
        assert_eq!(r.estado, Estado::Bien);
        assert_eq!(r.herrajes.len(), 3);
        assert_eq!(r.operaciones.len(), 6);
        let mut ys = Vec::new();
        for (id, op) in &r.operaciones {
            let pieza = if *id == IdPieza(1) { &lat } else { &estante };
            let (boca, eje, prof) = boca_en_modelo(pieza, op);
            assert!((boca.x - 18.0).abs() < 1e-9 && (boca.z - 309.0).abs() < 1e-9);
            if *id == IdPieza(1) {
                // En el lateral: hacia -X, los 12 que entra el tarugo (sin holgura).
                assert!((eje + DVec3::X).length() < 1e-9);
                assert!((prof - 12.0).abs() < 1e-9);
                ys.push(boca.y);
            } else {
                // En el estante: hacia +X, 35 - 12 + 1 = 24.
                assert!((eje - DVec3::X).length() < 1e-9);
                assert!((prof - 24.0).abs() < 1e-9);
            }
        }
        ys.sort_by(f64::total_cmp);
        for (y, esperado) in ys.iter().zip([32.0, 200.0, 368.0]) {
            assert!((y - esperado).abs() < 1e-9, "{y}");
        }
        // El tarugo arranca 12 mm adentro del lateral (x = 6) y apunta hacia el estante.
        let h = &r.herrajes[0];
        assert!((h.inicio.x - 6.0).abs() < 1e-9 && (h.eje - DVec3::X).length() < 1e-9);
    }

    #[test]
    fn tornillos_de_un_techo_sobre_un_lateral() {
        // Techo de 18 sobre el lateral: el tornillo de 4 × 50 entra por arriba del techo
        // (z = 718), lo atraviesa (18 mm) y muerde 50 - 18 = 32 mm en el canto del lateral.
        let lat = lateral();
        let techo = caja(3, [0.0, 0.0, 700.0], [600.0, 400.0, 18.0]);
        let u = Union {
            id: IdUnion(1),
            piezas: [IdPieza(1), IdPieza(3)],
            parametros: Parametros::Tornillos {
                cantidad: 2,
                diametro: 4.0,
                largo: 50.0,
                margen: 50.0,
                agujero_paso: 4.5,
                agujero_guia: 2.5,
                avellanado: 8.0,
            },
            posiciones: None,
        };
        let r = calcular(&u, &lat, &techo);
        assert_eq!(r.estado, Estado::Bien);
        assert_eq!(r.herrajes.len(), 2);
        // Por tornillo: paso y avellanado en el techo, guía en el lateral.
        assert_eq!(r.operaciones.len(), 6);
        let h = &r.herrajes[0];
        assert!((h.inicio.z - 718.0).abs() < 1e-9 && (h.inicio.x - 9.0).abs() < 1e-9);
        assert!((h.eje + DVec3::Z).length() < 1e-9);
        let guia = r
            .operaciones
            .iter()
            .find(|(id, _)| *id == IdPieza(1))
            .unwrap_or_else(|| panic!("hay guía en el lateral"));
        let (boca, _, prof) = boca_en_modelo(&lat, &guia.1);
        assert!((boca.z - 700.0).abs() < 1e-9 && (prof - 32.0).abs() < 1e-9);
    }

    #[test]
    fn si_se_separan_la_union_queda_suelta() {
        let lejos = caja(2, [100.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let r = calcular(&union(tarugos()), &lateral(), &lejos);
        assert_eq!(r.estado, Estado::Suelta);
        assert!(r.operaciones.is_empty() && r.herrajes.is_empty());
        // Cara contra cara no admite tarugos a tope.
        let a = caja(1, [0.0, 0.0, 0.0], [600.0, 400.0, 18.0]);
        let b = caja(2, [0.0, 0.0, 18.0], [600.0, 400.0, 18.0]);
        let r = calcular(&union(tarugos()), &a, &b);
        assert_eq!(r.estado, Estado::NoCompatible(TipoContacto::CaraCara));
    }

    #[test]
    fn a_mano_usa_las_posiciones_y_cuenta_las_de_afuera() {
        // Estante de 400 de fondo: el contacto mide 400. 50 entra; 500 queda afuera.
        let lat = lateral();
        let estante = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let mut u = union(tarugos());
        u.posiciones = Some(vec![50.0, 500.0]);
        let r = calcular(&u, &lat, &estante);
        assert_eq!((r.herrajes.len(), r.fuera), (1, 1));
        // El que entra está a 50 mm del extremo inicial del contacto.
        let c = r.contacto.unwrap_or_else(|| panic!("hay contacto"));
        let esperado = c.punto(50.0, c.ancho / 2.0);
        let h = &r.herrajes[0];
        assert!((h.inicio + h.eje * 12.0 - esperado).length() < 1e-9);
    }
}
