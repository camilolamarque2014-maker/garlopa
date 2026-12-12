//! Plantillas de macizo: mesa, banco, taburete, silla simple, mesa de luz, biblioteca,
//! escalera de tres peldaños y caja con tapa.
//!
//! Las patas van con caja y espiga a la tabla de arriba (tapa o asiento) y a los faldones
//! y travesaños. Las medidas de las uniones salen de `data/ensambles.json`:
//! - el espesor de la espiga, un tercio de la pieza que la lleva (Fairham), lo propone
//!   [`DatosHerrajes::propuesta`];
//! - el largo: la caja llega a 7/8 del ancho de la pieza que la recibe (Fairham), contando
//!   la holgura del fondo (Caspar). En una pata con faldones en dos caras a la misma altura,
//!   la espiga se acorta para que las dos cajas no se crucen (criterio del proyecto);
//! - la caja de un faldón no llega a la punta de la pata: Garlopa no dibuja el diente
//!   (haunch), así que el faldón baja 12,7 mm (½", lo que Caspar pide entre la punta y el
//!   diente) y la tabla de arriba apoya en las patas (decidido con Camilo, 2026-12-11).
//!
//! Lo que no es un dato sino una forma de armar (dónde va cada travesaño, cuántos
//! travesaños lleva el respaldo) es un criterio del proyecto, anotado en DECISIONES.md: las
//! piezas quedan editables.

use glam::DVec3;

use super::placa::{Medidas, cantidad};
use super::{Armado, ErrorPlantilla, NoEntra, propuesta};
use crate::herrajes::{DatosHerrajes, PiezasDeLaUnion, TipoMaterial};
use crate::union::{Parametros, TipoUnion};

/// Cuánto queda la caja de un faldón por debajo de la punta de la pata: ½" (12,7 mm), lo
/// que Caspar («Haunched Mortise & Tenon», Popular Woodworking) pide como mínimo entre la
/// punta y el diente. Ver `data/ensambles.json` → caja_espiga_ciega →
/// distancia_min_caja_al_extremo_mm.
const DIENTE_MM: f64 = 12.7;

/// Dos piezas de madera maciza de estos espesores, para pedir las uniones a los datos.
/// Sin el material todavía, cuentan como duras (como [`TipoMaterial::de`] sin material).
fn madera(base: f64, entrante: f64) -> PiezasDeLaUnion {
    PiezasDeLaUnion {
        espesor_base: base,
        espesor_entrante: entrante,
        material_base: TipoMaterial::MaderaDura,
        material_entrante: TipoMaterial::MaderaDura,
        largo_contacto: 0.0,
        cubre: 0.0,
        profundidad: 0.0,
    }
}

/// Redondea hacia abajo al medio milímetro.
fn al_medio(x: f64) -> f64 {
    (x * 2.0).floor() / 2.0
}

/// Redondea hacia arriba al medio milímetro (para no quedar debajo de un mínimo).
fn al_medio_arriba(x: f64) -> f64 {
    (x * 2.0).ceil() / 2.0
}

/// El valor de una regla de `data/ensambles.json`.
fn regla(h: &DatosHerrajes, tipo: TipoUnion, regla: &str) -> Result<f64, ErrorPlantilla> {
    h.regla(tipo.clave(), regla)
        .and_then(|d| d.valor)
        .ok_or(ErrorPlantilla::SinHerraje(tipo))
}

/// Caja y espiga ciega para una pieza de espesor `entrante`, y la holgura del fondo.
fn espiga(h: &DatosHerrajes, entrante: f64) -> Result<(Parametros, f64), ErrorPlantilla> {
    let p = propuesta(h, TipoUnion::CajaEspigaCiega, &madera(0.0, entrante))?;
    let holgura = match p {
        Parametros::CajaEspiga { holgura_fondo, .. } => holgura_fondo,
        _ => 0.0,
    };
    Ok((p, holgura))
}

/// Cuánto entra una espiga en una pieza de ancho `ancho` (una tabla por su espesor, una pata
/// por su lado): la caja, con la holgura del fondo, llega a 7/8 del ancho (Fairham).
/// `cruce` es el retiro más el espesor de un faldón que entra por la otra cara a la misma
/// altura: la espiga se acorta para que las dos cajas no se crucen.
fn largo_espiga(
    h: &DatosHerrajes,
    ancho: f64,
    holgura: f64,
    cruce: Option<f64>,
) -> Result<f64, ErrorPlantilla> {
    let fraccion = regla(
        h,
        TipoUnion::CajaEspigaCiega,
        "profundidad_caja_fraccion_ancho_montante",
    )?;
    let mut largo = al_medio(ancho * fraccion - holgura);
    if let Some(cruce) = cruce {
        largo = largo.min(al_medio(ancho - cruce - holgura));
    }
    if largo > 0.0 {
        Ok(largo)
    } else {
        Err(ErrorPlantilla::NoEntra(NoEntra::Espiga))
    }
}

/// Una unión a tope entre maderas: tarugos si hay uno para ese espesor; si no, encolada.
fn a_tope(h: &DatosHerrajes, base: f64, entrante: f64) -> Parametros {
    h.propuesta(TipoUnion::Tarugos, &madera(base, entrante))
        .unwrap_or(Parametros::Encolado)
}

/// Cuatro patas de lado `s`, con las caras de afuera en el rectángulo [x0, x1] × [y0, y1],
/// del piso hasta `alto`: delantera izquierda, delantera derecha, trasera izquierda y
/// trasera derecha.
fn patas(
    a: &mut Armado,
    [x0, x1, y0, y1]: [f64; 4],
    s: f64,
    alto: f64,
) -> Result<[usize; 4], ErrorPlantilla> {
    if x1 - x0 <= 2.0 * s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    if y1 - y0 <= 2.0 * s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Profundidad));
    }
    let mut pata = |nombre: &str, x: f64, y: f64| {
        a.caja(
            &format!("Pata {nombre}"),
            [x, y, 0.0],
            [s, s, alto],
            NoEntra::Alto,
        )
    };
    Ok([
        pata("delantera izquierda", x0, y0),
        pata("delantera derecha", x1 - s, y0),
        pata("trasera izquierda", x0, y1 - s),
        pata("trasera derecha", x1 - s, y1 - s),
    ])
}

/// Un faldón o travesaño, a lo largo de x entre las patas de lado `s` con las caras de
/// afuera en `x0` y `x1`, metido `l` en cada una. Su cara de adelante en `y`, de espesor
/// `t`, de `z` a `z + alto`.
#[allow(clippy::too_many_arguments)]
fn travesano_x(
    a: &mut Armado,
    nombre: &str,
    [x0, x1]: [f64; 2],
    s: f64,
    l: f64,
    y: f64,
    t: f64,
    z: f64,
    alto: f64,
) -> usize {
    a.caja(
        nombre,
        [x0 + s - l, y, z],
        [x1 - x0 - 2.0 * s + 2.0 * l, t, alto],
        NoEntra::Ancho,
    )
}

/// Como [`travesano_x`], a lo largo de y: su cara de la izquierda en `x`.
#[allow(clippy::too_many_arguments)]
fn travesano_y(
    a: &mut Armado,
    nombre: &str,
    [y0, y1]: [f64; 2],
    s: f64,
    l: f64,
    x: f64,
    t: f64,
    z: f64,
    alto: f64,
) -> usize {
    a.caja(
        nombre,
        [x, y0 + s - l, z],
        [t, y1 - y0 - 2.0 * s + 2.0 * l, alto],
        NoEntra::Profundidad,
    )
}

/// Patas, tabla de arriba y faldones de una mesa (o una mesa de luz).
struct PedidoMesa {
    largo: f64,
    ancho: f64,
    alto: f64,
    /// Lado de las patas.
    s: f64,
    /// Espesor de la tapa.
    tapa: f64,
    alto_faldon: f64,
    /// Espesor del faldón.
    t: f64,
    /// Retiro del faldón desde la cara de afuera de la pata.
    retiro: f64,
    /// Vuelo de la tapa sobre las patas.
    vuelo: f64,
    /// Con faldón adelante (sin él, el frente queda para los cajones).
    delante: bool,
}

struct Mesa {
    patas: [usize; 4],
    faldon_izq: usize,
    faldon_der: usize,
    /// El rectángulo de afuera de las patas: x0, x1, y0, y1.
    rect: [f64; 4],
    /// La cara de abajo de la tapa.
    arriba: f64,
    /// El faldón: de `z0` a `z1`.
    z0: f64,
    z1: f64,
}

/// Cuatro patas metidas con caja y espiga en la tapa, y faldones con caja y espiga entre
/// ellas, 12,7 mm por debajo de la punta de las patas ([`DIENTE_MM`]).
fn mesa_con_faldones(
    a: &mut Armado,
    m: &PedidoMesa,
    h: &DatosHerrajes,
) -> Result<Mesa, ErrorPlantilla> {
    let s = m.s;
    let rect = [m.vuelo, m.largo - m.vuelo, m.vuelo, m.ancho - m.vuelo];
    let [x0, x1, y0, y1] = rect;
    let arriba = m.alto - m.tapa;
    if arriba <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let (a_tapa, holgura) = espiga(h, s)?;
    let en_tapa = largo_espiga(h, m.tapa, holgura, None)?;
    let patas = patas(a, rect, s, arriba + en_tapa)?;
    let tapa = a.caja(
        "Tapa",
        [0.0, 0.0, arriba],
        [m.largo, m.ancho, m.tapa],
        NoEntra::Alto,
    );
    for p in patas {
        a.unir(p, tapa, &a_tapa);
    }
    let [di, dd, ti, td] = patas;

    let t = m.t;
    if m.retiro < 0.0 || m.retiro + t > s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Espiga));
    }
    let (a_pata, holgura) = espiga(h, t)?;
    let l = largo_espiga(h, s, holgura, Some(m.retiro + t))?;
    let z1 = arriba - DIENTE_MM;
    let z0 = z1 - m.alto_faldon;
    if z0 <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let r = m.retiro;
    let hf = m.alto_faldon;
    if m.delante {
        let f = travesano_x(a, "Faldón delantero", [x0, x1], s, l, y0 + r, t, z0, hf);
        a.unir(f, di, &a_pata);
        a.unir(f, dd, &a_pata);
    }
    let f = travesano_x(a, "Faldón trasero", [x0, x1], s, l, y1 - r - t, t, z0, hf);
    a.unir(f, ti, &a_pata);
    a.unir(f, td, &a_pata);
    let faldon_izq = travesano_y(a, "Faldón izquierdo", [y0, y1], s, l, x0 + r, t, z0, hf);
    a.unir(faldon_izq, di, &a_pata);
    a.unir(faldon_izq, ti, &a_pata);
    let faldon_der = travesano_y(a, "Faldón derecho", [y0, y1], s, l, x1 - r - t, t, z0, hf);
    a.unir(faldon_der, dd, &a_pata);
    a.unir(faldon_der, td, &a_pata);
    Ok(Mesa {
        patas,
        faldon_izq,
        faldon_der,
        rect,
        arriba,
        z0,
        z1,
    })
}

/// Mesa de patas y faldones: tapa con vuelo sobre las patas, faldones en las cuatro caras.
pub(super) fn mesa(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    mesa_con_faldones(
        &mut a,
        &PedidoMesa {
            largo: v("largo"),
            ancho: v("ancho"),
            alto: v("alto"),
            s: v("seccion_pata"),
            tapa: v("espesor_tapa"),
            alto_faldon: v("alto_faldon"),
            t: v("espesor_faldon"),
            retiro: v("retiro_faldon"),
            vuelo: v("vuelo_tapa"),
            delante: true,
        },
        h,
    )?;
    Ok(a)
}

/// Patas metidas con caja y espiga en el asiento (con vuelo alrededor), del piso a la cara
/// de abajo del asiento. Devuelve las patas y el asiento.
fn patas_y_asiento(
    a: &mut Armado,
    [largo, ancho, alto]: [f64; 3],
    s: f64,
    espesor: f64,
    vuelo: f64,
    h: &DatosHerrajes,
) -> Result<([usize; 4], f64), ErrorPlantilla> {
    let arriba = alto - espesor;
    if arriba <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let (al_asiento, holgura) = espiga(h, s)?;
    let en_asiento = largo_espiga(h, espesor, holgura, None)?;
    let rect = [vuelo, largo - vuelo, vuelo, ancho - vuelo];
    let patas = patas(a, rect, s, arriba + en_asiento)?;
    let asiento = a.caja(
        "Asiento",
        [0.0, 0.0, arriba],
        [largo, ancho, espesor],
        NoEntra::Alto,
    );
    for p in patas {
        a.unir(p, asiento, &al_asiento);
    }
    Ok((patas, arriba))
}

/// Banco: asiento sobre cuatro patas, con un travesaño en cada punta (entre la pata de
/// adelante y la de atrás) y uno largo al medio que los une.
pub(super) fn banco(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (largo, ancho, s, vuelo) = (
        v("largo"),
        v("ancho"),
        v("seccion_pata"),
        v("vuelo_asiento"),
    );
    let (patas, arriba) = patas_y_asiento(
        &mut a,
        [largo, ancho, v("alto")],
        s,
        v("espesor_asiento"),
        vuelo,
        h,
    )?;
    let [di, dd, ti, td] = patas;
    let (t, alto_t, z) = (
        v("espesor_travesano"),
        v("alto_travesano"),
        v("altura_travesanos"),
    );
    if t > s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Espiga));
    }
    if z < 0.0 || z + alto_t >= arriba {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let (a_pata, holgura) = espiga(h, t)?;
    let l = largo_espiga(h, s, holgura, None)?;
    let (y0, y1) = (vuelo, ancho - vuelo);
    let centro = (s - t) / 2.0;
    let x_izq = vuelo + centro;
    let x_der = largo - vuelo - s + centro;
    let izq = travesano_y(
        &mut a,
        "Travesaño izquierdo",
        [y0, y1],
        s,
        l,
        x_izq,
        t,
        z,
        alto_t,
    );
    a.unir(izq, di, &a_pata);
    a.unir(izq, ti, &a_pata);
    let der = travesano_y(
        &mut a,
        "Travesaño derecho",
        [y0, y1],
        s,
        l,
        x_der,
        t,
        z,
        alto_t,
    );
    a.unir(der, dd, &a_pata);
    a.unir(der, td, &a_pata);
    // El del medio, a tope contra los de las puntas: con caja y espiga, la caja ocuparía
    // todo el alto del travesaño (quedaría abierta arriba y abajo).
    let medio = a.caja(
        "Travesaño central",
        [x_izq + t, (ancho - t) / 2.0, z],
        [x_der - x_izq - t, t, alto_t],
        NoEntra::Ancho,
    );
    let al_medio = a_tope(h, t, t);
    a.unir(medio, izq, &al_medio);
    a.unir(medio, der, &al_medio);
    Ok(a)
}

/// Taburete: asiento cuadrado sobre cuatro patas. El travesaño de adelante es el
/// apoyapiés, a la distancia del asiento que pide Lang; el de atrás va a la misma altura y
/// los de los costados, un alto de travesaño más arriba, para que las cajas no se crucen.
pub(super) fn taburete(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (lado, alto, s, vuelo) = (
        v("lado_asiento"),
        v("alto"),
        v("seccion_pata"),
        v("vuelo_asiento"),
    );
    let (patas, arriba) = patas_y_asiento(
        &mut a,
        [lado, lado, alto],
        s,
        v("espesor_asiento"),
        vuelo,
        h,
    )?;
    let [di, dd, ti, td] = patas;
    let (t, alto_t) = (v("espesor_travesano"), v("alto_travesano"));
    if t > s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Espiga));
    }
    // La cara de arriba del apoyapiés.
    let pies = alto - v("distancia_apoyapies");
    let z_pies = pies - alto_t;
    let z_lados = pies + alto_t;
    if z_pies <= 0.0 || z_lados + alto_t >= arriba {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let (a_pata, holgura) = espiga(h, t)?;
    let l = largo_espiga(h, s, holgura, None)?;
    let (c0, c1) = (vuelo, lado - vuelo);
    let centro = (s - t) / 2.0;
    let f = travesano_x(
        &mut a,
        "Apoyapiés",
        [c0, c1],
        s,
        l,
        c0 + centro,
        t,
        z_pies,
        alto_t,
    );
    a.unir(f, di, &a_pata);
    a.unir(f, dd, &a_pata);
    let y = c1 - s + centro;
    let f = travesano_x(
        &mut a,
        "Travesaño trasero",
        [c0, c1],
        s,
        l,
        y,
        t,
        z_pies,
        alto_t,
    );
    a.unir(f, ti, &a_pata);
    a.unir(f, td, &a_pata);
    let x = c0 + centro;
    let f = travesano_y(
        &mut a,
        "Travesaño izquierdo",
        [c0, c1],
        s,
        l,
        x,
        t,
        z_lados,
        alto_t,
    );
    a.unir(f, di, &a_pata);
    a.unir(f, ti, &a_pata);
    let x = c1 - s + centro;
    let f = travesano_y(
        &mut a,
        "Travesaño derecho",
        [c0, c1],
        s,
        l,
        x,
        t,
        z_lados,
        alto_t,
    );
    a.unir(f, dd, &a_pata);
    a.unir(f, td, &a_pata);
    Ok(a)
}

/// Silla simple (versión simplificada, decidida con Camilo): el asiento horizontal apoya en
/// las patas de adelante (caja y espiga) y topa contra las de atrás, que siguen hasta el
/// respaldo. Faldones entre las cuatro patas bajo el asiento y dos travesaños en el
/// respaldo (uno si no hay lugar). La inclinación del asiento todavía no se arma.
pub(super) fn silla(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (ancho, fondo, alto) = (
        v("ancho_asiento"),
        v("profundidad_asiento"),
        v("alto_asiento"),
    );
    let (s, espesor, vuelo) = (v("seccion_pata"), v("espesor_asiento"), v("vuelo_asiento"));
    let respaldo = v("alto_respaldo");
    let arriba = alto - espesor;
    if arriba <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let (x0, x1) = (vuelo, ancho - vuelo);
    if x1 - x0 <= 2.0 * s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    if fondo - vuelo <= s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Profundidad));
    }
    let (al_asiento, holgura) = espiga(h, s)?;
    let en_asiento = largo_espiga(h, espesor, holgura, None)?;
    let mut pata = |nombre: &str, x: f64, y: f64, alto: f64| {
        a.caja(
            &format!("Pata {nombre}"),
            [x, y, 0.0],
            [s, s, alto],
            NoEntra::Alto,
        )
    };
    let di = pata("delantera izquierda", x0, vuelo, arriba + en_asiento);
    let dd = pata("delantera derecha", x1 - s, vuelo, arriba + en_asiento);
    let ti = pata("trasera izquierda", x0, fondo, alto + respaldo);
    let td = pata("trasera derecha", x1 - s, fondo, alto + respaldo);
    let asiento = a.caja(
        "Asiento",
        [0.0, 0.0, arriba],
        [ancho, fondo, espesor],
        NoEntra::Alto,
    );
    a.unir(di, asiento, &al_asiento);
    a.unir(dd, asiento, &al_asiento);
    let contra_respaldo = a_tope(h, s, espesor);
    a.unir(asiento, ti, &contra_respaldo);
    a.unir(asiento, td, &contra_respaldo);

    // Faldones bajo el asiento, como los de una mesa.
    let (t, r, alto_f) = (v("espesor_travesano"), v("retiro_faldon"), v("alto_faldon"));
    if r < 0.0 || r + t > s {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Espiga));
    }
    let (a_pata, holgura) = espiga(h, t)?;
    let l = largo_espiga(h, s, holgura, Some(r + t))?;
    let z1 = arriba - DIENTE_MM;
    let z0 = z1 - alto_f;
    if z0 <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let (y0, y1) = (vuelo, fondo + s);
    let f = travesano_x(
        &mut a,
        "Faldón delantero",
        [x0, x1],
        s,
        l,
        y0 + r,
        t,
        z0,
        alto_f,
    );
    a.unir(f, di, &a_pata);
    a.unir(f, dd, &a_pata);
    let f = travesano_x(
        &mut a,
        "Faldón trasero",
        [x0, x1],
        s,
        l,
        y1 - r - t,
        t,
        z0,
        alto_f,
    );
    a.unir(f, ti, &a_pata);
    a.unir(f, td, &a_pata);
    let f = travesano_y(
        &mut a,
        "Faldón izquierdo",
        [y0, y1],
        s,
        l,
        x0 + r,
        t,
        z0,
        alto_f,
    );
    a.unir(f, di, &a_pata);
    a.unir(f, ti, &a_pata);
    let x = x1 - r - t;
    let f = travesano_y(&mut a, "Faldón derecho", [y0, y1], s, l, x, t, z0, alto_f);
    a.unir(f, dd, &a_pata);
    a.unir(f, td, &a_pata);

    // El respaldo: el de arriba bajo la punta de las patas, y el otro un alto más abajo.
    let alto_r = v("alto_travesano_respaldo");
    let l = largo_espiga(h, s, holgura, None)?;
    let y = fondo + (s - t) / 2.0;
    let mut tope = alto + respaldo - DIENTE_MM;
    for k in 1..=2 {
        let z = tope - alto_r;
        if z <= alto {
            if k == 1 {
                return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
            }
            break;
        }
        let nombre = format!("Travesaño del respaldo {k}");
        let f = travesano_x(&mut a, &nombre, [x0, x1], s, l, y, t, z, alto_r);
        a.unir(f, ti, &a_pata);
        a.unir(f, td, &a_pata);
        tope = z - alto_r;
    }
    Ok(a)
}

/// Mesa de luz: patas y faldones como una mesa, con los cajones adelante (sin faldón
/// delantero: un travesaño abajo de los cajones) y un estante abajo, apoyado en dos
/// travesaños entre las patas de cada costado.
///
/// Los cajones van embutidos entre las patas, con la luz alrededor, y corren sobre
/// correderas telescópicas. Si el faldón no llega hasta la cara de adentro de la pata, un
/// taco pegado al faldón la alcanza, para que la corredera pase entre las patas. Cada
/// cajón: frente, costados y trasera de la tabla, a tope con tarugos (o encolados), y el
/// piso atornillado abajo.
pub(super) fn mesa_de_luz(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let n = cantidad(v("cajones"));
    let (s, t, r) = (v("seccion_pata"), v("espesor_tabla"), v("retiro_faldon"));
    let m = mesa_con_faldones(
        &mut a,
        &PedidoMesa {
            largo: v("ancho"),
            ancho: v("profundidad"),
            alto: v("alto"),
            s,
            tapa: v("espesor_tapa"),
            alto_faldon: v("alto_faldon"),
            t,
            retiro: r,
            vuelo: v("vuelo_tapa"),
            delante: n == 0,
        },
        h,
    )?;
    let [x0, x1, y0, y1] = m.rect;
    let [di, dd, ti, td] = m.patas;
    let (a_pata, holgura) = espiga(h, t)?;
    // Travesaños sin otro a la misma altura en la otra cara: la espiga no se acorta.
    let l = largo_espiga(h, s, holgura, None)?;
    let centro = (s - t) / 2.0;

    // El estante, sobre dos travesaños.
    let z_estante = v("altura_estante");
    if z_estante - t <= 0.0 || z_estante + t >= m.z0 - t {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let z = z_estante - t;
    let izq = travesano_y(
        &mut a,
        "Travesaño izquierdo",
        [y0, y1],
        s,
        l,
        x0 + centro,
        t,
        z,
        t,
    );
    a.unir(izq, di, &a_pata);
    a.unir(izq, ti, &a_pata);
    let x = x1 - s + centro;
    let der = travesano_y(&mut a, "Travesaño derecho", [y0, y1], s, l, x, t, z, t);
    a.unir(der, dd, &a_pata);
    a.unir(der, td, &a_pata);
    let estante = a.caja(
        "Estante",
        [x0 + centro, y0 + s, z_estante],
        [x1 - x0 - 2.0 * centro, y1 - y0 - 2.0 * s, t],
        NoEntra::Ancho,
    );
    a.unir(estante, izq, &Parametros::Encolado);
    a.unir(estante, der, &Parametros::Encolado);
    if n == 0 {
        return Ok(a);
    }

    // Abajo de los cajones, un travesaño entre las patas de adelante.
    let f = travesano_x(
        &mut a,
        "Travesaño delantero",
        [x0, x1],
        s,
        l,
        y0 + r,
        t,
        m.z0 - t,
        t,
    );
    a.unir(f, di, &a_pata);
    a.unir(f, dd, &a_pata);

    // Las guías de las correderas: la cara de adentro de la pata, con un taco si el faldón
    // no llega.
    let (largo_hueco, luz_corredera) = (y1 - y0 - 2.0 * s, v("luz_corredera"));
    let guia = |a: &mut Armado, faldon: usize, x_faldon: f64, nombre: &str| {
        let falta = s - r - t;
        if falta < 0.5 {
            return faldon;
        }
        let taco = a.caja(
            nombre,
            [x_faldon, y0 + s, m.z0],
            [falta, largo_hueco, m.z1 - m.z0],
            NoEntra::Cajones,
        );
        a.unir(taco, faldon, &Parametros::Encolado);
        taco
    };
    let guia_izq = guia(
        &mut a,
        m.faldon_izq,
        x0 + r + t,
        "Taco de la corredera izquierda",
    );
    let guia_der = guia(&mut a, m.faldon_der, x1 - s, "Taco de la corredera derecha");
    let cara_izq = x0 + s.max(r + t);
    let cara_der = x1 - s.max(r + t);

    // Los frentes, embutidos entre las patas, de la cara de arriba del travesaño a la de
    // abajo de la tapa, con la luz alrededor.
    let luz = v("luz_frentes");
    let alto_hueco = m.arriba - m.z0;
    let alto_frente = (alto_hueco - luz * (n as f64 + 1.0)) / n as f64;
    let ancho_frente = x1 - x0 - 2.0 * s - 2.0 * luz;
    let ancho_caja = cara_der - cara_izq - 2.0 * luz_corredera;
    if alto_frente <= 0.0 || ancho_frente <= 0.0 || ancho_caja <= 2.0 * t {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Cajones));
    }

    // La corredera: la más larga que entre (con su retiro del frente) entre las patas, que
    // es donde está la guía. El costado la cubre entera desde la pata de adelante, y no
    // más: así la guía es la cara más grande (la del mueble) y el que se mueve es el cajón.
    let atras = y0 + r + t;
    let correderas = propuesta(
        h,
        TipoUnion::Correderas,
        &PiezasDeLaUnion {
            largo_contacto: largo_hueco,
            ..madera(t, t)
        },
    )?;
    let Parametros::Correderas {
        largo,
        alto: alto_corredera,
        retroceso,
        ..
    } = correderas
    else {
        return Err(ErrorPlantilla::SinHerraje(TipoUnion::Correderas));
    };
    let largo = (y0 + s).max(atras) - atras + largo + retroceso;
    let f = v("espesor_fondo");
    let al_piso = h
        .propuesta(TipoUnion::Tornillos, &madera(f, t))
        .unwrap_or(Parametros::Encolado);
    let a_tope_t = a_tope(h, t, t);
    let x_caja = cara_izq + luz_corredera;
    for k in 0..n {
        let num = k + 1;
        let z = m.z0 + luz + k as f64 * (alto_frente + luz);
        let frente = a.caja(
            &format!("Frente del cajón {num}"),
            [x0 + s + luz, y0 + r, z],
            [ancho_frente, t, alto_frente],
            NoEntra::Cajones,
        );
        a.frentes.push(frente);
        let alto_costado = alto_frente - f;
        if alto_costado < alto_corredera {
            return Err(ErrorPlantilla::NoEntra(NoEntra::Cajones));
        }
        let izq = a.caja(
            &format!("Costado izquierdo {num}"),
            [x_caja, atras, z + f],
            [t, largo, alto_costado],
            NoEntra::Cajones,
        );
        let der = a.caja(
            &format!("Costado derecho {num}"),
            [x_caja + ancho_caja - t, atras, z + f],
            [t, largo, alto_costado],
            NoEntra::Cajones,
        );
        let trasera = a.caja(
            &format!("Trasera {num}"),
            [x_caja + t, atras + largo - t, z + f],
            [ancho_caja - 2.0 * t, t, alto_costado],
            NoEntra::Cajones,
        );
        let piso = a.caja(
            &format!("Piso del cajón {num}"),
            [x_caja, atras, z],
            [ancho_caja, largo, f],
            NoEntra::Cajones,
        );
        a.fondos.push(piso);
        a.unir(izq, frente, &a_tope_t);
        a.unir(der, frente, &a_tope_t);
        a.unir(trasera, izq, &a_tope_t);
        a.unir(trasera, der, &a_tope_t);
        for pieza in [izq, der, trasera] {
            a.unir(piso, pieza, &al_piso);
        }
        a.unir(guia_izq, izq, &correderas);
        a.unir(guia_der, der, &correderas);
    }
    Ok(a)
}

/// Biblioteca: dos laterales de todo el alto, base y techo en un rebaje en sus puntas,
/// estantes en ranura (dado) y el fondo atornillado atrás. La ranura y el rebaje entran un
/// tercio del espesor (Rodriguez, en `data/ensambles.json`). Los estantes se reparten
/// parejos entre la base y el techo, o a la separación pedida desde la base. Lleva un
/// anclaje a la pared arriba, en el fondo.
pub(super) fn biblioteca(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (ancho, alto, fondo, e) = (v("ancho"), v("alto"), v("profundidad"), v("espesor_tabla"));
    let n = cantidad(v("estantes"));
    if ancho <= 2.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    if alto <= 2.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let ranura =
        al_medio_arriba(e * regla(h, TipoUnion::RanuraEstante, "profundidad_fraccion_espesor")?);
    let rebaje = al_medio_arriba(e * regla(h, TipoUnion::Rebaje, "profundidad_fraccion_espesor")?);
    let izq = a.caja(
        "Lateral izquierdo",
        [0.0, 0.0, 0.0],
        [e, fondo, alto],
        NoEntra::Alto,
    );
    let der = a.caja(
        "Lateral derecho",
        [ancho - e, 0.0, 0.0],
        [e, fondo, alto],
        NoEntra::Alto,
    );
    let entre = |metido: f64| [e - metido, ancho - 2.0 * e + 2.0 * metido];
    let [x, largo] = entre(rebaje);
    let base = a.caja("Base", [x, 0.0, 0.0], [largo, fondo, e], NoEntra::Ancho);
    let techo = a.caja(
        "Techo",
        [x, 0.0, alto - e],
        [largo, fondo, e],
        NoEntra::Ancho,
    );
    let al_rebaje = propuesta(h, TipoUnion::Rebaje, &madera(e, e))?;
    for tabla in [base, techo] {
        a.unir(tabla, izq, &al_rebaje);
        a.unir(tabla, der, &al_rebaje);
    }

    // Los estantes: el hueco entre la base y el techo, parejo o a la separación pedida.
    let libre = alto - 2.0 * e;
    let separacion = v("separacion_estantes");
    let hueco = if separacion.is_nan() {
        (libre - n as f64 * e) / (n as f64 + 1.0)
    } else {
        separacion
    };
    if hueco <= 0.0 || n as f64 * (hueco + e) >= libre {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Estantes));
    }
    let al_dado = propuesta(h, TipoUnion::RanuraEstante, &madera(e, e))?;
    let [x, largo] = entre(ranura);
    let mut tablas = vec![izq, der, base, techo];
    for k in 1..=n {
        let z = e + k as f64 * hueco + (k - 1) as f64 * e;
        let nombre = if n == 1 {
            "Estante".to_owned()
        } else {
            format!("Estante {k}")
        };
        let estante = a.caja(&nombre, [x, 0.0, z], [largo, fondo, e], NoEntra::Estantes);
        a.unir(estante, izq, &al_dado);
        a.unir(estante, der, &al_dado);
        tablas.push(estante);
    }

    // El fondo, atornillado atrás a todas las tablas.
    let f = v("espesor_fondo");
    let caja_fondo = a.caja(
        "Fondo",
        [0.0, fondo, 0.0],
        [ancho, f, alto],
        NoEntra::Profundidad,
    );
    a.fondos.push(caja_fondo);
    let al_fondo = propuesta(h, TipoUnion::Tornillos, &madera(f, e))?;
    for tabla in tablas {
        a.unir(caja_fondo, tabla, &al_fondo);
    }
    a.anclajes
        .push((caja_fondo, DVec3::new(ancho / 2.0, f / 2.0, alto - e)));
    Ok(a)
}

/// Escalera de tres peldaños (versión simplificada, decidida con Camilo): cada zanca son
/// tres tablas paradas, una por escalón, del piso a la cara de abajo de su peldaño, que
/// juntas forman el escalonado. Un larguero pegado por dentro de cada zanca, abajo, une
/// las tres tablas. Los peldaños van atornillados desde arriba a las tablas: pegados, la
/// veta del peldaño cruzaría la de la tabla en todo el ancho de la pedada.
pub(super) fn escalera(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (alzada, pedada, ancho, e) = (v("alzada"), v("pedada"), v("ancho"), v("espesor_tabla"));
    let n = cantidad(v("peldanos")).max(1);
    if ancho <= 4.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    if alzada <= 2.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let al_peldano = h
        .propuesta(TipoUnion::Tornillos, &madera(e, e))
        .unwrap_or_else(|| a_tope(h, e, e));
    let mut zancas = [Vec::new(), Vec::new()];
    for k in 1..=n {
        let y = (k - 1) as f64 * pedada;
        let arriba = k as f64 * alzada - e;
        let izq = a.caja(
            &format!("Zanca izquierda {k}"),
            [0.0, y, 0.0],
            [e, pedada, arriba],
            NoEntra::Alto,
        );
        let der = a.caja(
            &format!("Zanca derecha {k}"),
            [ancho - e, y, 0.0],
            [e, pedada, arriba],
            NoEntra::Alto,
        );
        let peldano = a.caja(
            &format!("Peldaño {k}"),
            [0.0, y, arriba],
            [ancho, pedada, e],
            NoEntra::Ancho,
        );
        a.unir(izq, peldano, &al_peldano);
        a.unir(der, peldano, &al_peldano);
        zancas[0].push(izq);
        zancas[1].push(der);
    }
    let largo = n as f64 * pedada;
    let alto = alzada - e;
    for (lado, x, tablas) in [
        ("izquierdo", e, &zancas[0]),
        ("derecho", ancho - 2.0 * e, &zancas[1]),
    ] {
        let larguero = a.caja(
            &format!("Larguero {lado}"),
            [x, 0.0, 0.0],
            [e, largo, alto],
            NoEntra::Alto,
        );
        for tabla in tablas {
            a.unir(larguero, *tabla, &Parametros::Encolado);
        }
    }
    Ok(a)
}

/// Caja con tapa: cuatro lados con uniones de dedos en las esquinas, el fondo en un rebaje
/// abajo (un tercio del espesor, Rodriguez) y la tapa apoyada arriba, del espesor de los
/// lados. La tapa no lleva bisagras: no hay datos de bisagras de libro (pomelas) en
/// `data/herrajes.json`, y las de cazoleta no son para una tapa así.
pub(super) fn caja_con_tapa(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (largo, ancho, alto, e, f) = (
        v("largo"),
        v("ancho"),
        v("alto"),
        v("espesor_tabla"),
        v("espesor_fondo"),
    );
    if largo <= 2.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    if ancho <= 2.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Profundidad));
    }
    let lados = alto - e;
    if lados <= f {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let delantero = a.caja("Frente", [0.0, 0.0, 0.0], [largo, e, lados], NoEntra::Ancho);
    let trasero = a.caja(
        "Trasera",
        [0.0, ancho - e, 0.0],
        [largo, e, lados],
        NoEntra::Ancho,
    );
    let izq = a.caja(
        "Lado izquierdo",
        [0.0, 0.0, 0.0],
        [e, ancho, lados],
        NoEntra::Profundidad,
    );
    let der = a.caja(
        "Lado derecho",
        [largo - e, 0.0, 0.0],
        [e, ancho, lados],
        NoEntra::Profundidad,
    );
    let dedos = propuesta(h, TipoUnion::UnionDedos, &madera(e, e))?;
    for (frente, lado) in [
        (delantero, izq),
        (delantero, der),
        (trasero, izq),
        (trasero, der),
    ] {
        a.unir(frente, lado, &dedos);
    }
    let rebaje = al_medio_arriba(e * regla(h, TipoUnion::Rebaje, "profundidad_fraccion_espesor")?);
    let fondo = a.caja(
        "Fondo",
        [e - rebaje, e - rebaje, 0.0],
        [
            largo - 2.0 * e + 2.0 * rebaje,
            ancho - 2.0 * e + 2.0 * rebaje,
            f,
        ],
        NoEntra::Ancho,
    );
    a.fondos.push(fondo);
    let al_rebaje = propuesta(h, TipoUnion::Rebaje, &madera(e, f))?;
    for lado in [delantero, trasero, izq, der] {
        a.unir(fondo, lado, &al_rebaje);
    }
    a.caja("Tapa", [0.0, 0.0, lados], [largo, ancho, e], NoEntra::Alto);
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::super::{Mueble, Valores, armar, incluidas};
    use crate::herrajes::DatosHerrajes;
    use crate::material::IdMaterial;
    use crate::pieza::Pieza;
    use crate::proyecto::Proyecto;
    use crate::union::{Parametros, TipoUnion};
    use glam::DVec3;

    /// Arma la plantilla de los datos con sus valores por defecto más `extra` (las
    /// medidas sin valor, con valores de prueba que no son datos).
    fn armar_datos(id: &str, extra: &[(&str, f64)]) -> Mueble {
        let p = incluidas()
            .unwrap_or_else(|e| panic!("{e:?}"))
            .into_iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("falta {id}"));
        let mut v: Valores = p.valores_por_defecto();
        for (k, x) in extra {
            v.insert((*k).to_owned(), *x);
        }
        armar(
            &p,
            &v,
            &IdMaterial::from("pino_elliottii_taeda"),
            &DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e:?}")),
            &mut Proyecto::nuevo(),
            DVec3::ZERO,
        )
        .unwrap_or_else(|e| panic!("{id}: {e:?}"))
    }

    fn caja(m: &Mueble, nombre: &str) -> (DVec3, DVec3) {
        m.piezas
            .iter()
            .find(|p| p.nombre == nombre)
            .map(Pieza::caja_envolvente)
            .unwrap_or_else(|| panic!("falta {nombre}"))
    }

    fn cuantas(m: &Mueble, tipo: TipoUnion) -> usize {
        m.uniones.iter().filter(|u| u.tipo() == tipo).count()
    }

    fn cerca(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} ≠ {b}");
    }

    /// Medidas de prueba de la mesa (no son datos): faldón de 22, retiro 6, vuelo 50.
    pub(super) const MESA: &[(&str, f64)] = &[
        ("espesor_faldon", 22.0),
        ("retiro_faldon", 6.0),
        ("vuelo_tapa", 50.0),
    ];

    /// Mesa de 1524 × 914 × 760 con patas de 51, tapa de 25 y faldón de 76 (Blackburn).
    /// - Espiga de la pata: 51 / 3 = 17 de espesor; entra en la tapa 7/8 · 25 − 1,6 de
    ///   holgura = 20,275 → 20. La pata va de 0 a 760 − 25 + 20 = 755.
    /// - Espiga del faldón (de 22): 7/8 · 51 − 1,6 = 43,0; pero con el faldón de la otra cara
    ///   a 6 + 22 = 28 de la cara de afuera, a lo sumo 51 − 28 − 1,6 = 21,4 → 21.
    /// - El faldón baja 12,7 de la punta de la pata (735): de 646,3 a 722,3. El delantero va
    ///   de 50 + 51 − 21 = 80 a 1524 − 50 − 51 + 21 = 1444, con la cara de afuera en 56.
    #[test]
    fn mesa_de_patas_y_faldones() {
        let m = armar_datos("mesa", MESA);
        assert_eq!(m.piezas.len(), 9);
        let (min, max) = caja(&m, "Pata delantera izquierda");
        cerca(min.x, 50.0);
        cerca(max.x, 101.0);
        cerca(max.z, 755.0);
        cerca(caja(&m, "Tapa").0.z, 735.0);
        let (min, max) = caja(&m, "Faldón delantero");
        cerca(min.x, 80.0);
        cerca(max.x, 1444.0);
        cerca(min.y, 56.0);
        cerca(max.y, 78.0);
        cerca(min.z, 646.3);
        cerca(max.z, 722.3);
        let (min, max) = caja(&m, "Faldón derecho");
        cerca(min.x, 1524.0 - 50.0 - 28.0);
        cerca(max.x, 1524.0 - 56.0);
        cerca(min.y, 80.0);
        cerca(max.y, 914.0 - 80.0);
        assert_eq!(cuantas(&m, TipoUnion::CajaEspigaCiega), 12);
        let espesores: Vec<f64> = m
            .uniones
            .iter()
            .filter_map(|u| match u.parametros {
                Parametros::CajaEspiga { espesor_espiga, .. } => Some(espesor_espiga),
                _ => None,
            })
            .collect();
        // Las 4 patas (17) y los 8 extremos de faldón (22 / 3 = 7,3 → 7,5).
        assert_eq!(espesores.iter().filter(|e| **e == 17.0).count(), 4);
        assert_eq!(espesores.iter().filter(|e| **e == 7.5).count(), 8);
    }

    #[test]
    fn mesa_sin_lugar_para_la_espiga_avisa() {
        let p = incluidas()
            .unwrap_or_else(|e| panic!("{e:?}"))
            .into_iter()
            .find(|p| p.id == "mesa")
            .unwrap_or_else(|| panic!("mesa"));
        let mut v = p.valores_por_defecto();
        for (k, x) in MESA {
            v.insert((*k).to_owned(), *x);
        }
        // Retiro 30 + faldón 22 = 52: más que la pata de 51.
        v.insert("retiro_faldon".into(), 30.0);
        let r = armar(
            &p,
            &v,
            &IdMaterial::from("pino_elliottii_taeda"),
            &DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e:?}")),
            &mut Proyecto::nuevo(),
            DVec3::ZERO,
        );
        assert_eq!(
            r.err(),
            Some(super::ErrorPlantilla::NoEntra(super::NoEntra::Espiga))
        );
    }

    /// Medidas de prueba del banco (no son datos).
    pub(super) const BANCO: &[(&str, f64)] = &[
        ("ancho", 300.0),
        ("espesor_asiento", 30.0),
        ("seccion_pata", 45.0),
        ("vuelo_asiento", 40.0),
        ("espesor_travesano", 22.0),
    ];

    /// Banco de 1200 × 300 × 457, asiento de 30, patas de 45 con 40 de vuelo.
    /// - La pata entra en el asiento 7/8 · 30 − 1,6 = 24,65 → 24,5: va de 0 a 427 + 24,5.
    /// - Travesaños de 22 × 50 a 100 del piso, centrados en la pata (11,5 de cada lado):
    ///   el izquierdo en x de 51,5 a 73,5; entra en la pata 7/8 · 45 − 1,6 = 37,775 → 37,5.
    /// - El del medio, a tope entre los de las puntas: de 73,5 a 1200 − 73,5 = 1126,5,
    ///   centrado en y (139 a 161).
    #[test]
    fn banco_con_travesanos() {
        let m = armar_datos("banco", BANCO);
        assert_eq!(m.piezas.len(), 8);
        cerca(caja(&m, "Pata trasera derecha").1.z, 451.5);
        let (min, max) = caja(&m, "Travesaño izquierdo");
        cerca(min.x, 51.5);
        cerca(max.x, 73.5);
        cerca(min.y, 40.0 + 45.0 - 37.5);
        cerca(min.z, 100.0);
        cerca(max.z, 150.0);
        let (min, max) = caja(&m, "Travesaño central");
        cerca(min.x, 73.5);
        cerca(max.x, 1126.5);
        cerca(min.y, 139.0);
        cerca(max.y, 161.0);
        assert_eq!(cuantas(&m, TipoUnion::CajaEspigaCiega), 8);
        assert_eq!(cuantas(&m, TipoUnion::Tarugos), 2);
    }

    /// Medidas de prueba del taburete (no son datos).
    pub(super) const TABURETE: &[(&str, f64)] = &[
        ("lado_asiento", 350.0),
        ("seccion_pata", 40.0),
        ("espesor_asiento", 30.0),
        ("vuelo_asiento", 20.0),
        ("espesor_travesano", 20.0),
    ];

    /// Taburete de 610 con el apoyapiés 457 más abajo (Lang): la cara de arriba del
    /// apoyapiés en 153, de 103 a 153; los travesaños de los costados un alto (50) más
    /// arriba, de 203 a 253, así las cajas no se cruzan.
    #[test]
    fn taburete_con_apoyapies() {
        let m = armar_datos("taburete", TABURETE);
        assert_eq!(m.piezas.len(), 9);
        let (min, max) = caja(&m, "Apoyapiés");
        cerca(min.z, 103.0);
        cerca(max.z, 153.0);
        let (min, max) = caja(&m, "Travesaño izquierdo");
        cerca(min.z, 203.0);
        cerca(max.z, 253.0);
        assert_eq!(cuantas(&m, TipoUnion::CajaEspigaCiega), 12);
    }

    /// Medidas de prueba de la silla (no son datos).
    pub(super) const SILLA: &[(&str, f64)] = &[
        ("ancho_asiento", 420.0),
        ("alto_respaldo", 400.0),
        ("seccion_pata", 40.0),
        ("espesor_asiento", 22.0),
        ("espesor_travesano", 20.0),
        ("retiro_faldon", 5.0),
        ("vuelo_asiento", 15.0),
    ];

    /// Silla de asiento a 460 y 400 de fondo, con respaldo de 400: las patas de atrás van
    /// de y = 400 a 440 y hasta 860; las de adelante, hasta 438 + 7/8 · 22 − 1,6 = 17,65 →
    /// 17,5 en el asiento. Respaldo: el de arriba de 860 − 12,7 − 60 = 787,3 a 847,3, el
    /// otro de 667,3 a 727,3.
    #[test]
    fn silla_simple_con_respaldo() {
        let m = armar_datos("silla_simple", SILLA);
        let (min, max) = caja(&m, "Pata trasera izquierda");
        cerca(min.y, 400.0);
        cerca(max.y, 440.0);
        cerca(max.z, 860.0);
        cerca(caja(&m, "Pata delantera derecha").1.z, 455.5);
        let (min, max) = caja(&m, "Travesaño del respaldo 1");
        cerca(min.z, 787.3);
        cerca(max.z, 847.3);
        cerca(caja(&m, "Travesaño del respaldo 2").0.z, 667.3);
        // 4 patas, asiento, 4 faldones y 2 travesaños del respaldo.
        assert_eq!(m.piezas.len(), 11);
    }

    /// Medidas de prueba de la mesa de luz (no son datos).
    pub(super) const MESA_DE_LUZ: &[(&str, f64)] = &[
        ("seccion_pata", 40.0),
        ("espesor_tapa", 20.0),
        ("espesor_tabla", 18.0),
        ("retiro_faldon", 4.0),
        ("vuelo_tapa", 15.0),
        ("espesor_fondo", 3.0),
    ];

    /// Mesa de luz de 450 × 400 × 610 con un cajón. La tapa abajo en 590; el faldón de
    /// 590 − 12,7 − 150 = 427,3 a 577,3. El hueco del cajón, entre las patas (de 55 a 395) y
    /// del travesaño (427,3) a la tapa (590), con 2 de luz: frente de 336 × 158,7. El taco
    /// alcanza la cara de adentro de la pata: 40 − 4 − 18 = 18 de espesor. El estante,
    /// sobre los travesaños, con la cara de abajo en 150.
    #[test]
    fn mesa_de_luz_con_cajon_y_estante() {
        let m = armar_datos("mesa_de_luz", MESA_DE_LUZ);
        assert_eq!(m.frentes.len(), 1);
        let (min, max) = caja(&m, "Frente del cajón 1");
        cerca(min.x, 57.0);
        cerca(max.x - min.x, 336.0);
        cerca(min.z, 429.3);
        cerca(max.z - min.z, 158.7);
        let (min, max) = caja(&m, "Taco de la corredera izquierda");
        cerca(min.x, 15.0 + 4.0 + 18.0);
        cerca(max.x, 55.0);
        cerca(caja(&m, "Estante").0.z, 150.0);
        assert_eq!(cuantas(&m, TipoUnion::Correderas), 2);
        assert!(caja(&m, "Faldón trasero").0.z > 427.0);
        // Sin cajones lleva faldón adelante.
        let mut sin: Vec<(&str, f64)> = MESA_DE_LUZ.to_vec();
        sin.push(("cajones", 0.0));
        let m = armar_datos("mesa_de_luz", &sin);
        assert!(m.frentes.is_empty());
        caja(&m, "Faldón delantero");
    }

    /// Medidas de prueba de la biblioteca (no son datos).
    pub(super) const BIBLIOTECA: &[(&str, f64)] =
        &[("espesor_tabla", 20.0), ("espesor_fondo", 3.0)];

    /// Biblioteca de 800 × 1800 con tablas de 20: base y techo en un rebaje de 1/3 · 20 =
    /// 6,67 → 7; estantes en ranura de 7. Entre la base (20) y el techo (1780) quedan 1760;
    /// menos 4 estantes de 20, 1680 en 5 huecos de 336: el primero de 356 a 376.
    #[test]
    fn biblioteca_con_estantes_parejos() {
        let m = armar_datos("biblioteca", BIBLIOTECA);
        let (min, max) = caja(&m, "Base");
        cerca(min.x, 13.0);
        cerca(max.x, 787.0);
        let (min, max) = caja(&m, "Estante 1");
        cerca(min.z, 356.0);
        cerca(max.z, 376.0);
        cerca(min.x, 13.0);
        cerca(caja(&m, "Estante 4").1.z, 1780.0 - 336.0);
        assert_eq!(cuantas(&m, TipoUnion::RanuraEstante), 8);
        assert_eq!(cuantas(&m, TipoUnion::Rebaje), 4);
        assert_eq!(m.anclajes.len(), 1);
        // Con separación: 4 de 250 desde la base; el último de 20 + 4·250 + 3·20 = 1080 a
        // 1100. Con 300 ya no entran 6.
        let mut con: Vec<(&str, f64)> = BIBLIOTECA.to_vec();
        con.push(("separacion_estantes", 250.0));
        let m = armar_datos("biblioteca", &con);
        cerca(caja(&m, "Estante 4").0.z, 1080.0);
    }

    /// El anclaje queda en el fondo, arriba al medio, a un espesor del techo: en el mundo,
    /// en (400, 267 + 1,5, 1780), aunque los ejes del fondo vayan en otro orden.
    #[test]
    fn el_anclaje_de_la_biblioteca_va_arriba_en_el_fondo() {
        let m = armar_datos("biblioteca", BIBLIOTECA);
        let ancla = m.anclajes[0];
        let fondo = m
            .piezas
            .iter()
            .find(|p| p.id == ancla.pieza)
            .unwrap_or_else(|| panic!("el anclaje va en una pieza"));
        assert_eq!(fondo.nombre, "Fondo");
        let mundo = fondo.transformacion.aplicar(ancla.local);
        assert!(
            (mundo - DVec3::new(400.0, 268.5, 1780.0)).length() < 1e-6,
            "{mundo}"
        );
    }

    /// Medidas de prueba de la escalera (no son datos).
    pub(super) const ESCALERA: &[(&str, f64)] = &[("ancho", 400.0), ("espesor_tabla", 20.0)];

    /// Escalera de alzada 180 y pedada 270: el peldaño k arriba en 180 · k, de y = 270·(k−1)
    /// a 270·k; la zanca de ese escalón, hasta la cara de abajo del peldaño (180·k − 20).
    #[test]
    fn escalera_de_tres_peldanos() {
        let m = armar_datos("escalera_3_peldanos", ESCALERA);
        // 3 peldaños, 6 tablas de zanca y 2 largueros.
        assert_eq!(m.piezas.len(), 11);
        let (min, max) = caja(&m, "Peldaño 3");
        cerca(max.z, 540.0);
        cerca(min.y, 540.0);
        cerca(max.y, 810.0);
        cerca(caja(&m, "Zanca derecha 2").1.z, 340.0);
        let (min, max) = caja(&m, "Larguero izquierdo");
        cerca(min.x, 20.0);
        cerca(max.y, 810.0);
        cerca(max.z, 160.0);
        assert_eq!(cuantas(&m, TipoUnion::Tornillos), 6);
        assert_eq!(cuantas(&m, TipoUnion::ATopeEncolado), 6);
    }

    /// Medidas de prueba de la caja (no son datos).
    pub(super) const CAJA: &[(&str, f64)] = &[("espesor_tabla", 12.0), ("espesor_fondo", 4.0)];

    /// Caja de 300 × 200 × 150 con tablas de 12: lados de 150 − 12 = 138, el fondo en un
    /// rebaje de 1/3 · 12 = 4, de 8 a 292 × 8 a 192, y la tapa de 138 a 150. Dedos de
    /// 12 / 2 = 6.
    #[test]
    fn caja_con_dedos_y_fondo_en_rebaje() {
        let m = armar_datos("caja_con_tapa", CAJA);
        assert_eq!(m.piezas.len(), 6);
        let (min, max) = caja(&m, "Fondo");
        cerca(min.x, 8.0);
        cerca(max.x, 292.0);
        cerca(min.y, 8.0);
        cerca(max.y, 192.0);
        cerca(max.z, 4.0);
        cerca(caja(&m, "Tapa").0.z, 138.0);
        assert_eq!(cuantas(&m, TipoUnion::UnionDedos), 4);
        assert!(m.uniones.iter().any(|u| matches!(
            u.parametros,
            Parametros::Dedos { ancho_dedo, .. } if ancho_dedo == 6.0
        )));
        assert_eq!(cuantas(&m, TipoUnion::Rebaje), 4);
    }
}
