//! Plantillas de placa: bajo mesada, alacena, placard, cajonera, rack TV, escritorio y
//! cama de una plaza.
//!
//! Los cinco muebles de guardado comparten el mismo cuerpo ([`cuerpo`]): dos laterales
//! hasta abajo, piso y techo entre ellos, zócalo opcional al frente y fondo atornillado
//! atrás (o en ranura, si se escriben sus dos medidas). Sobre ese cuerpo van estantes,
//! puertas o cajones.
//!
//! Las medidas salen de los JSON. Lo que no es un dato sino una forma de repartir (estantes
//! parejos, cajones iguales, la caja del cajón llenando su franja) es un criterio del
//! proyecto, anotado en DECISIONES.md: las piezas quedan editables.

use glam::DVec3;

use super::{Armado, Caja, ErrorPlantilla, NoEntra, propuesta};
use crate::herrajes::{DatosHerrajes, PiezasDeLaUnion, TipoMaterial};
use crate::union::{Parametros, TipoUnion};

/// Las medidas, por id; `NaN` si faltan (solo las opcionales pueden faltar).
pub(super) type Medidas<'a> = &'a dyn Fn(&str) -> f64;

/// El fondo: atornillado atrás o en ranura.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fondo {
    Atornillado,
    Ranura { profundidad: f64, retiro: f64 },
}

/// Lee las dos medidas opcionales de la ranura del fondo: sin ninguna va atornillado, con
/// las dos en ranura, con una sola falta la otra.
fn fondo(v: Medidas) -> Result<Fondo, ErrorPlantilla> {
    let ranura = v("profundidad_ranura_fondo");
    let retiro = v("retiro_fondo");
    match (ranura.is_nan(), retiro.is_nan()) {
        (true, true) => Ok(Fondo::Atornillado),
        (false, false) => Ok(Fondo::Ranura {
            profundidad: ranura,
            retiro,
        }),
        (true, false) => Err(ErrorPlantilla::Falta("profundidad_ranura_fondo".to_owned())),
        (false, true) => Err(ErrorPlantilla::Falta("retiro_fondo".to_owned())),
    }
}

/// Dos placas de espesor `e`, para pedir las uniones a los datos de herrajes.
fn placas(e: f64) -> PiezasDeLaUnion {
    PiezasDeLaUnion {
        espesor_base: e,
        espesor_entrante: e,
        material_base: TipoMaterial::Tablero,
        material_entrante: TipoMaterial::Tablero,
        largo_contacto: 0.0,
        cubre: 0.0,
        profundidad: 0.0,
    }
}

/// Lo que pide el cuerpo.
struct Pedido {
    ancho: f64,
    alto: f64,
    /// Con el fondo atornillado, lo incluye.
    profundidad: f64,
    /// `None`: sin zócalo, el piso apoya abajo entre los laterales.
    zocalo: Option<f64>,
    /// Altura de la base del mueble sobre el piso (una alacena va colgada).
    elevacion: f64,
    e: f64,
    f: f64,
    fondo: Fondo,
}

/// Dónde quedó cada pieza del cuerpo y el lugar que deja adentro.
struct Cuerpo {
    lateral_izq: usize,
    lateral_der: usize,
    piso: usize,
    techo: usize,
    fondo: usize,
    /// Cómo se une el fondo a las tablas (tornillos o ranura).
    al_fondo: Parametros,
    /// Cara de arriba del piso y de abajo del techo (z, ya con la elevación).
    abajo: f64,
    arriba: f64,
    /// La cara de adelante del fondo: hasta dónde llegan estantes y cajones.
    hondo: f64,
    ancho: f64,
    alto: f64,
    e: f64,
    elevacion: f64,
    /// Dónde arranca el frente (la cara de abajo del piso).
    base: f64,
}

impl Cuerpo {
    fn interior(&self) -> f64 {
        self.ancho - 2.0 * self.e
    }
}

/// Laterales, piso, techo, zócalo y fondo, con sus uniones: piso y zócalo con tarugos,
/// techo con minifix (se arma y se desarma) y fondo con tornillos o en ranura.
fn cuerpo(a: &mut Armado, p: &Pedido, herrajes: &DatosHerrajes) -> Result<Cuerpo, ErrorPlantilla> {
    let (e, f) = (p.e, p.f);
    let interior = p.ancho - 2.0 * e;
    if interior <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    let z0 = p.elevacion;
    let zocalo = p.zocalo.unwrap_or(0.0);
    let abajo = zocalo + e;
    let arriba = p.alto - e;
    if p.zocalo.is_some_and(|z| z <= 0.0) || arriba - abajo <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    // La cara de adelante del fondo, y hasta dónde llegan las piezas del cuerpo.
    let (hondo, largo) = match p.fondo {
        Fondo::Ranura { retiro, .. } => (p.profundidad - retiro - f, p.profundidad),
        Fondo::Atornillado => (p.profundidad - f, p.profundidad - f),
    };
    if hondo <= e
        || matches!(p.fondo, Fondo::Ranura { profundidad, .. } if profundidad < 0.0 || profundidad >= e)
    {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Profundidad));
    }
    let lateral_izq = a.caja(
        "Lateral izquierdo",
        [0.0, 0.0, z0],
        [e, largo, p.alto],
        NoEntra::Alto,
    );
    let lateral_der = a.caja(
        "Lateral derecho",
        [p.ancho - e, 0.0, z0],
        [e, largo, p.alto],
        NoEntra::Alto,
    );
    let piso = a.caja(
        "Piso",
        [e, 0.0, z0 + zocalo],
        [interior, largo, e],
        NoEntra::Ancho,
    );
    let techo = a.caja(
        "Techo",
        [e, 0.0, z0 + arriba],
        [interior, largo, e],
        NoEntra::Ancho,
    );
    let fondo = match p.fondo {
        Fondo::Ranura { profundidad: r, .. } => a.caja(
            "Fondo",
            [e - r, hondo, z0 + abajo - r],
            [interior + 2.0 * r, f, arriba - abajo + 2.0 * r],
            NoEntra::Profundidad,
        ),
        Fondo::Atornillado => a.caja(
            "Fondo",
            [0.0, hondo, z0 + zocalo],
            [p.ancho, f, p.alto - zocalo],
            NoEntra::Profundidad,
        ),
    };
    a.fondos.push(fondo);

    let placa = placas(e);
    let tarugos = propuesta(herrajes, TipoUnion::Tarugos, &placa)?;
    let minifix = propuesta(herrajes, TipoUnion::Minifix, &placa)?;
    let al_fondo = match p.fondo {
        Fondo::Ranura { .. } => Parametros::Ranura { holgura: 0.0 },
        // Los tornillos atraviesan el fondo y muerden el canto de la placa.
        Fondo::Atornillado => propuesta(
            herrajes,
            TipoUnion::Tornillos,
            &PiezasDeLaUnion {
                espesor_base: f,
                ..placa
            },
        )?,
    };
    for lateral in [lateral_izq, lateral_der] {
        a.unir(piso, lateral, &tarugos);
        a.unir(techo, lateral, &minifix);
    }
    if let Some(z) = p.zocalo {
        let zocalo = a.caja("Zócalo", [e, 0.0, z0], [interior, e, z], NoEntra::Alto);
        a.unir(zocalo, lateral_izq, &tarugos);
        a.unir(zocalo, lateral_der, &tarugos);
    }
    for pieza in [lateral_izq, lateral_der, piso, techo] {
        a.unir(fondo, pieza, &al_fondo);
    }
    Ok(Cuerpo {
        lateral_izq,
        lateral_der,
        piso,
        techo,
        fondo,
        al_fondo,
        abajo: z0 + abajo,
        arriba: z0 + arriba,
        hondo,
        ancho: p.ancho,
        alto: p.alto,
        e,
        elevacion: z0,
        base: z0 + zocalo,
    })
}

/// Un hueco del cuerpo entre dos tablas (laterales o divisiones).
struct Hueco {
    /// Las tablas de los costados (índices de cajas).
    izq: usize,
    der: usize,
    /// Las caras de adentro.
    x0: f64,
    x1: f64,
    /// Si cada costado es un lateral (la puerta cubre su canto entero) o una división
    /// (la comparten dos puertas: cada una cubre la mitad).
    lateral_izq: bool,
    lateral_der: bool,
}

/// Divide el cuerpo en `m` huecos iguales con divisiones verticales entre el piso y el
/// techo, hasta el fondo: tarugos al piso y al techo, y el fondo atornillado o en ranura
/// como a las demás.
fn huecos(
    a: &mut Armado,
    c: &Cuerpo,
    m: usize,
    herrajes: &DatosHerrajes,
) -> Result<Vec<Hueco>, ErrorPlantilla> {
    let e = c.e;
    let m = m.max(1);
    let ancho = (c.interior() - (m as f64 - 1.0) * e) / m as f64;
    if ancho <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    let tarugos = propuesta(herrajes, TipoUnion::Tarugos, &placas(e))?;
    let mut tablas = vec![(c.lateral_izq, e)];
    for k in 1..m {
        let x = e + k as f64 * ancho + (k as f64 - 1.0) * e;
        let i = a.caja(
            &format!("División {k}"),
            [x, 0.0, c.abajo],
            [e, c.hondo, c.arriba - c.abajo],
            NoEntra::Ancho,
        );
        a.unir(i, c.piso, &tarugos);
        a.unir(i, c.techo, &tarugos);
        a.unir(c.fondo, i, &c.al_fondo);
        tablas.push((i, x + e));
    }
    tablas.push((c.lateral_der, c.ancho));
    Ok(tablas
        .windows(2)
        .enumerate()
        .map(|(k, par)| Hueco {
            izq: par[0].0,
            der: par[1].0,
            x0: par[0].1,
            x1: par[1].1 - e,
            lateral_izq: k == 0,
            lateral_der: k + 2 == tablas.len(),
        })
        .collect())
}

/// `n` estantes regulables (sistema 32) en cada hueco, repartidos parejo entre `desde` y
/// `hasta` (caras de los huecos), hasta la cara del fondo.
fn estantes(
    a: &mut Armado,
    c: &Cuerpo,
    huecos: &[Hueco],
    n: usize,
    desde: f64,
    hasta: f64,
    herrajes: &DatosHerrajes,
) -> Result<(), ErrorPlantilla> {
    if n == 0 {
        return Ok(());
    }
    let hueco = hasta - desde - n as f64 * c.e;
    if hueco <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    let sistema_32 = propuesta(herrajes, TipoUnion::Sistema32, &placas(c.e))?;
    let paso = hueco / (n as f64 + 1.0);
    for h in huecos {
        for k in 0..n {
            let z = desde + paso * (k as f64 + 1.0) + c.e * k as f64;
            let i = a.caja(
                "Estante",
                [h.x0, 0.0, z],
                [h.x1 - h.x0, c.hondo, c.e],
                NoEntra::Profundidad,
            );
            a.unir(i, h.izq, &sistema_32);
            a.unir(i, h.der, &sistema_32);
        }
    }
    Ok(())
}

/// Las puertas de un hueco: dónde empiezan y terminan (con la luz) y cuántas son.
struct Frente {
    desde: f64,
    hasta: f64,
    n: usize,
}

/// Lo que cubre el frente de un hueco: de borde de afuera a borde de afuera de los
/// laterales, o hasta el medio de una división, con media luz en cada punta.
fn frente_de(c: &Cuerpo, h: &Hueco, luz: f64) -> (f64, f64) {
    let izq = if h.lateral_izq { 0.0 } else { h.x0 - c.e / 2.0 };
    let der = if h.lateral_der {
        c.ancho
    } else {
        h.x1 + c.e / 2.0
    };
    (izq + luz / 2.0, der - luz / 2.0)
}

/// Cuántos huecos y cuántas puertas en cada uno, para que ninguna puerta pase del ancho
/// máximo: una o dos por hueco, con el menor número de huecos que alcance.
fn repartir(c: &Cuerpo, luz: f64, maximo: f64) -> Result<(usize, usize), ErrorPlantilla> {
    for m in 1..=MAX_HUECOS {
        let ancho = (c.ancho - (m as f64 - 1.0) * c.e) / m as f64 - luz;
        for n in 1..=2 {
            let cada = (ancho - luz * (n as f64 - 1.0)) / n as f64;
            if cada <= 0.0 {
                return Err(ErrorPlantilla::NoEntra(NoEntra::Puertas));
            }
            if cada <= maximo {
                return Ok((m, n));
            }
        }
    }
    Err(ErrorPlantilla::NoEntra(NoEntra::DemasiadoAncho))
}

/// Más huecos que esto ya no es un mueble sino varios.
const MAX_HUECOS: usize = 8;

/// Puertas superpuestas de `abajo` a `arriba`, una o dos por hueco, con la luz entre
/// ellas. Bisagras de cazoleta: cada puerta en la tabla de su lado de afuera del hueco
/// (la de la izquierda en la tabla izquierda). Una puerta no puede ser más ancha que el
/// máximo ni que su alto (las bisagras de las puntas tienen que quedar más separadas que
/// el ancho): si no, el cuerpo se divide en más huecos.
#[allow(clippy::too_many_arguments)]
fn cuerpo_con_puertas(
    a: &mut Armado,
    c: &Cuerpo,
    estantes_por_hueco: usize,
    estantes_desde: f64,
    luz: f64,
    maximo: f64,
    abajo: f64,
    arriba: f64,
    herrajes: &DatosHerrajes,
) -> Result<(), ErrorPlantilla> {
    let alto = arriba - abajo;
    if alto <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Puertas));
    }
    let bisagras = |cubre: f64| {
        propuesta(
            herrajes,
            TipoUnion::Bisagras,
            &PiezasDeLaUnion {
                largo_contacto: alto,
                cubre,
                ..placas(c.e)
            },
        )
    };
    let al_lateral = bisagras(c.e - luz / 2.0)?;
    // Las bisagras de las puntas tienen que quedar más separadas que el ancho de la
    // puerta (Blum): una puerta tan ancha como alta no puede.
    let (m, n) = repartir(c, luz, maximo.min(alto - 1.0))?;
    let huecos = huecos(a, c, m, herrajes)?;
    estantes(
        a,
        c,
        &huecos,
        estantes_por_hueco,
        estantes_desde,
        c.arriba,
        herrajes,
    )?;
    let a_division = if m > 1 {
        Some(bisagras(c.e / 2.0 - luz / 2.0)?)
    } else {
        None
    };
    let total = huecos.len() * n;
    for (j, h) in huecos.iter().enumerate() {
        let (desde, hasta) = frente_de(c, h, luz);
        let f = Frente { desde, hasta, n };
        let ancho = (f.hasta - f.desde - luz * (f.n as f64 - 1.0)) / f.n as f64;
        // Si con el margen de siempre quedan más juntas que el ancho, se acercan a las
        // puntas (como el arreglo del aviso).
        let separar = |p: &Parametros| match p {
            Parametros::Bisagras { margen, .. } if alto - 2.0 * margen < ancho => {
                let mut p = p.clone();
                if let Parametros::Bisagras { margen, .. } = &mut p {
                    *margen = ((alto - ancho) / 2.0).floor();
                }
                p
            }
            _ => p.clone(),
        };
        for k in 0..f.n {
            let num = j * n + k;
            let nombre = match (total, num) {
                (1, _) => "Puerta".to_owned(),
                (2, 0) => "Puerta izquierda".to_owned(),
                (2, _) => "Puerta derecha".to_owned(),
                _ => format!("Puerta {}", num + 1),
            };
            let i = a.caja(
                &nombre,
                [f.desde + k as f64 * (ancho + luz), -c.e, abajo],
                [ancho, c.e, alto],
                NoEntra::Puertas,
            );
            a.frentes.push(i);
            let (tabla, es_lateral) = if k == 0 {
                (h.izq, h.lateral_izq)
            } else {
                (h.der, h.lateral_der)
            };
            let p = match (&a_division, es_lateral) {
                (Some(d), false) => separar(d),
                _ => separar(&al_lateral),
            };
            a.unir(i, tabla, &p);
        }
    }
    Ok(())
}

/// Las medidas de los cajones.
struct PedidoCajones {
    n: usize,
    /// Luz entre frentes (y media luz en los bordes de afuera).
    luz: f64,
    /// Entre el costado del cajón y el lateral, de cada lado: lo que pide la corredera.
    luz_corredera: f64,
    /// `None`: la corredera más larga que entre.
    largo: Option<f64>,
    /// De dónde a dónde van los frentes.
    abajo: f64,
    arriba: f64,
}

/// Cajones iguales con frente superpuesto, de abajo hacia arriba. Cada caja (costados,
/// trasera y piso) llena la franja de su frente dentro del cuerpo, menos la luz de arriba
/// y de abajo; el piso es del espesor del fondo, atornillado abajo. Costados con
/// correderas telescópicas a los laterales, del largo que entre (o del pedido); el costado
/// mide la corredera más su retiro desde el frente.
fn cajones(
    a: &mut Armado,
    c: &Cuerpo,
    f: f64,
    p: &PedidoCajones,
    herrajes: &DatosHerrajes,
) -> Result<(), ErrorPlantilla> {
    let e = c.e;
    let n = p.n.max(1);
    let alto_frente = (p.arriba - p.abajo - p.luz * (n as f64 - 1.0)) / n as f64;
    let ancho_frente = c.ancho - p.luz;
    let ancho_caja = c.interior() - 2.0 * p.luz_corredera;
    if alto_frente <= 0.0 || ancho_frente <= 0.0 || ancho_caja <= 2.0 * e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Cajones));
    }
    // El largo de la corredera: la que entre hasta el fondo, o la pedida si entra.
    let retroceso = herrajes
        .correderas
        .telescopicas
        .retroceso_frente_interior_mm
        .valor
        .ok_or(ErrorPlantilla::SinHerraje(TipoUnion::Correderas))?;
    let contacto = match p.largo {
        Some(l) if l + retroceso > c.hondo => {
            return Err(ErrorPlantilla::NoEntra(NoEntra::Profundidad));
        }
        Some(l) => l + retroceso,
        None => c.hondo,
    };
    let correderas = propuesta(
        herrajes,
        TipoUnion::Correderas,
        &PiezasDeLaUnion {
            largo_contacto: contacto,
            ..placas(e)
        },
    )?;
    let Parametros::Correderas {
        largo,
        alto: alto_corredera,
        ..
    } = correderas
    else {
        return Err(ErrorPlantilla::SinHerraje(TipoUnion::Correderas));
    };
    // La corredera va retirada del frente: el costado la cubre entera más ese retiro.
    let largo = largo + retroceso;
    let placa = placas(e);
    let tarugos = propuesta(herrajes, TipoUnion::Tarugos, &placa)?;
    let tornillos = propuesta(herrajes, TipoUnion::Tornillos, &placa)?;
    let al_piso = propuesta(
        herrajes,
        TipoUnion::Tornillos,
        &PiezasDeLaUnion {
            espesor_base: f,
            ..placa
        },
    )?;
    let x0 = e + p.luz_corredera;
    for k in 0..n {
        let z = p.abajo + k as f64 * (alto_frente + p.luz);
        let num = k + 1;
        let frente = a.caja(
            &format!("Frente del cajón {num}"),
            [p.luz / 2.0, -e, z],
            [ancho_frente, e, alto_frente],
            NoEntra::Cajones,
        );
        a.frentes.push(frente);
        // La franja de la caja: la del frente, dentro del cuerpo, menos la luz.
        let abajo = z.max(c.abajo) + p.luz;
        let arriba = (z + alto_frente).min(c.arriba) - p.luz;
        let alto_costado = arriba - abajo - f;
        if alto_costado < alto_corredera {
            return Err(ErrorPlantilla::NoEntra(NoEntra::Cajones));
        }
        let izq = a.caja(
            &format!("Costado izquierdo {num}"),
            [x0, 0.0, abajo + f],
            [e, largo, alto_costado],
            NoEntra::Cajones,
        );
        let der = a.caja(
            &format!("Costado derecho {num}"),
            [x0 + ancho_caja - e, 0.0, abajo + f],
            [e, largo, alto_costado],
            NoEntra::Cajones,
        );
        let trasera = a.caja(
            &format!("Trasera {num}"),
            [x0 + e, largo - e, abajo + f],
            [ancho_caja - 2.0 * e, e, alto_costado],
            NoEntra::Cajones,
        );
        let piso = a.caja(
            &format!("Piso del cajón {num}"),
            [x0, 0.0, abajo],
            [ancho_caja, largo, f],
            NoEntra::Cajones,
        );
        a.fondos.push(piso);
        a.unir(frente, izq, &tarugos);
        a.unir(frente, der, &tarugos);
        a.unir(trasera, izq, &tornillos);
        a.unir(trasera, der, &tornillos);
        for pieza in [izq, der, trasera] {
            a.unir(piso, pieza, &al_piso);
        }
        a.unir(c.lateral_izq, izq, &correderas);
        a.unir(c.lateral_der, der, &correderas);
    }
    Ok(())
}

/// Módulo bajo mesada: cuerpo sobre zócalo, estantes parejos y puertas desde abajo del
/// piso hasta la luz bajo la mesada.
pub(super) fn bajo_mesada(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let c = cuerpo(
        &mut a,
        &Pedido {
            ancho: v("ancho"),
            alto: v("alto"),
            profundidad: v("profundidad"),
            zocalo: Some(v("alto_zocalo")),
            elevacion: 0.0,
            e: v("espesor_placa"),
            f: v("espesor_fondo"),
            fondo: fondo(v)?,
        },
        h,
    )?;
    let luz = v("luz_puertas");
    cuerpo_con_puertas(
        &mut a,
        &c,
        cantidad(v("estantes")),
        c.abajo,
        luz,
        v("ancho_maximo_puerta"),
        c.base,
        c.alto - luz,
        h,
    )?;
    Ok(a)
}

/// Alacena: colgada sobre la mesada (su base a la altura de la mesada más la
/// separación), sin zócalo, con estantes y puertas de arriba abajo con media luz. Lleva un
/// anclaje a la pared en el techo, atrás: una alacena no se apoya en el piso.
pub(super) fn alacena(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let c = cuerpo(
        &mut a,
        &Pedido {
            ancho: v("ancho"),
            alto: v("alto"),
            profundidad: v("profundidad"),
            zocalo: None,
            elevacion: v("alto_mesada_total") + v("separacion_mesada"),
            e: v("espesor_placa"),
            f: v("espesor_fondo"),
            fondo: fondo(v)?,
        },
        h,
    )?;
    let luz = v("luz_puertas");
    cuerpo_con_puertas(
        &mut a,
        &c,
        cantidad(v("estantes")),
        c.abajo,
        luz,
        v("ancho_maximo_puerta"),
        c.elevacion + luz / 2.0,
        c.elevacion + c.alto - luz / 2.0,
        h,
    )?;
    anclar_atras(&mut a, &c);
    Ok(a)
}

/// Un anclaje en el medio del fondo, arriba, a un espesor del techo (desde la esquina del
/// fondo, en los ejes del mundo: su ancho, su espesor y su alto).
fn anclar_atras(a: &mut Armado, c: &Cuerpo) {
    let Some(f) = a.cajas.get(c.fondo) else {
        return;
    };
    let [ancho, espesor, alto] = f.tam;
    a.anclajes
        .push((c.fondo, DVec3::new(ancho / 2.0, espesor / 2.0, alto - c.e)));
}

/// Placard: cuerpo sobre zócalo, el estante maletero repartido entre la altura del barral
/// y el techo, y puertas desde abajo del piso hasta arriba con media luz. El barral no se
/// dibuja (no hay un herraje de barral en los datos).
pub(super) fn placard(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let c = cuerpo(
        &mut a,
        &Pedido {
            ancho: v("ancho"),
            alto: v("alto"),
            profundidad: v("profundidad"),
            zocalo: Some(v("alto_zocalo")),
            elevacion: 0.0,
            e: v("espesor_placa"),
            f: v("espesor_fondo"),
            fondo: fondo(v)?,
        },
        h,
    )?;
    let barral = v("altura_barral");
    if barral <= c.abajo || barral >= c.arriba {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Barral));
    }
    let luz = v("luz_puertas");
    cuerpo_con_puertas(
        &mut a,
        &c,
        cantidad(v("estantes")),
        barral,
        luz,
        v("ancho_maximo_puerta"),
        c.base,
        c.alto - luz / 2.0,
        h,
    )?;
    Ok(a)
}

/// Rack TV: cuerpo sin zócalo, apoyado en el piso, con estantes y puertas de arriba abajo
/// con media luz.
pub(super) fn rack_tv(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let c = cuerpo(
        &mut a,
        &Pedido {
            ancho: v("ancho"),
            alto: v("alto"),
            profundidad: v("profundidad"),
            zocalo: None,
            elevacion: 0.0,
            e: v("espesor_placa"),
            f: v("espesor_fondo"),
            fondo: fondo(v)?,
        },
        h,
    )?;
    let luz = v("luz_puertas");
    cuerpo_con_puertas(
        &mut a,
        &c,
        cantidad(v("estantes")),
        c.abajo,
        luz,
        v("ancho_maximo_puerta"),
        luz / 2.0,
        c.alto - luz / 2.0,
        h,
    )?;
    Ok(a)
}

/// Cajonera: cuerpo sobre zócalo (como un bajo mesada) con cajones iguales desde abajo
/// del piso hasta la luz bajo la tapa.
pub(super) fn cajonera(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let f = v("espesor_fondo");
    let c = cuerpo(
        &mut a,
        &Pedido {
            ancho: v("ancho"),
            alto: v("alto"),
            profundidad: v("profundidad"),
            zocalo: Some(v("alto_zocalo")),
            elevacion: 0.0,
            e: v("espesor_placa"),
            f,
            fondo: fondo(v)?,
        },
        h,
    )?;
    let luz = v("luz_frentes");
    let largo = v("largo_corredera");
    cajones(
        &mut a,
        &c,
        f,
        &PedidoCajones {
            n: cantidad(v("cajones")),
            luz,
            luz_corredera: v("luz_corredera"),
            largo: (!largo.is_nan()).then_some(largo),
            abajo: c.base,
            arriba: c.alto - luz,
        },
        h,
    )?;
    Ok(a)
}

/// Escritorio: tapa sobre dos laterales y un faldón atrás, entre los laterales y bajo la
/// tapa, que lo traba. Todo con minifix (se arma y se desarma); el faldón también con
/// tarugos a la tapa.
pub(super) fn escritorio(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let (ancho, alto, prof, e) = (v("ancho"), v("alto"), v("profundidad"), v("espesor_placa"));
    let faldon = v("alto_faldon");
    let patas = alto - e;
    let interior = ancho - 2.0 * e;
    if interior <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Ancho));
    }
    if patas <= 0.0 || faldon >= patas {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    if prof <= e {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Profundidad));
    }
    let tapa = a.caja("Tapa", [0.0, 0.0, patas], [ancho, prof, e], NoEntra::Ancho);
    let izq = a.caja(
        "Lateral izquierdo",
        [0.0, 0.0, 0.0],
        [e, prof, patas],
        NoEntra::Alto,
    );
    let der = a.caja(
        "Lateral derecho",
        [ancho - e, 0.0, 0.0],
        [e, prof, patas],
        NoEntra::Alto,
    );
    let falda = a.caja(
        "Faldón",
        [e, prof - e, patas - faldon],
        [interior, e, faldon],
        NoEntra::Alto,
    );
    let placa = placas(e);
    let minifix = propuesta(h, TipoUnion::Minifix, &placa)?;
    let tarugos = propuesta(h, TipoUnion::Tarugos, &placa)?;
    a.unir(izq, tapa, &minifix);
    a.unir(der, tapa, &minifix);
    a.unir(falda, izq, &minifix);
    a.unir(falda, der, &minifix);
    a.unir(falda, tapa, &tarugos);
    Ok(a)
}

/// Cama de una plaza: cabecera (atrás) y piecera (adelante) de todo el ancho, laterales
/// entre ellas, y la base del colchón entre los laterales, sostenida además por un apoyo
/// central a lo largo. El colchón entra con su juego alrededor; la base queda a la altura
/// de la cama menos el colchón, y los laterales y la piecera suben un borde sobre la base.
pub(super) fn cama_una_plaza(v: Medidas, h: &DatosHerrajes) -> Result<Armado, ErrorPlantilla> {
    let mut a = Armado::default();
    let e = v("espesor_placa");
    let juego = v("luz_colchon");
    let ancho = v("ancho_colchon") + 2.0 * juego;
    let largo = v("largo_colchon") + 2.0 * juego;
    let base = v("altura_cama") - v("alto_colchon");
    let borde = base + v("borde_sobre_base");
    let cabecera = v("alto_cabecera");
    if base - e <= 0.0 {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Alto));
    }
    if cabecera < borde {
        return Err(ErrorPlantilla::NoEntra(NoEntra::Cabecera));
    }
    let total = ancho + 2.0 * e;
    let piecera = a.caja("Piecera", [0.0, 0.0, 0.0], [total, e, borde], NoEntra::Alto);
    let cab = a.caja(
        "Cabecera",
        [0.0, e + largo, 0.0],
        [total, e, cabecera],
        NoEntra::Alto,
    );
    let izq = a.caja(
        "Lateral izquierdo",
        [0.0, e, 0.0],
        [e, largo, borde],
        NoEntra::Alto,
    );
    let der = a.caja(
        "Lateral derecho",
        [e + ancho, e, 0.0],
        [e, largo, borde],
        NoEntra::Alto,
    );
    let plataforma = a.caja(
        "Base del colchón",
        [e, e, base - e],
        [ancho, largo, e],
        NoEntra::Ancho,
    );
    let apoyo = a.caja(
        "Apoyo central",
        [e + (ancho - e) / 2.0, e, 0.0],
        [e, largo, base - e],
        NoEntra::Alto,
    );
    let placa = placas(e);
    let minifix = propuesta(h, TipoUnion::Minifix, &placa)?;
    let tarugos = propuesta(h, TipoUnion::Tarugos, &placa)?;
    for lateral in [izq, der] {
        a.unir(lateral, piecera, &minifix);
        a.unir(lateral, cab, &minifix);
        a.unir(plataforma, lateral, &tarugos);
    }
    for punta in [piecera, cab] {
        a.unir(plataforma, punta, &tarugos);
        a.unir(apoyo, punta, &tarugos);
    }
    a.unir(apoyo, plataforma, &tarugos);
    Ok(a)
}

/// Una cantidad ya validada como entero no negativo.
pub(super) fn cantidad(x: f64) -> usize {
    if x.is_finite() && x > 0.0 {
        x as usize
    } else {
        0
    }
}

impl Armado {
    pub(super) fn caja(
        &mut self,
        nombre: &str,
        origen: [f64; 3],
        tam: [f64; 3],
        si_no_entra: NoEntra,
    ) -> usize {
        self.cajas.push(Caja {
            nombre: nombre.to_owned(),
            origen: DVec3::from(origen),
            tam,
            si_no_entra,
        });
        self.cajas.len() - 1
    }

    pub(super) fn unir(&mut self, a: usize, b: usize, p: &Parametros) {
        self.uniones.push((a, b, p.clone()));
    }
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
            &IdMaterial::from("melamina"),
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

    fn cuantas(m: &Mueble, empieza: &str) -> usize {
        m.piezas
            .iter()
            .filter(|p| p.nombre.starts_with(empieza))
            .count()
    }

    fn cerca(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} ≠ {b}");
    }

    /// Alacena de 800 × 700 (alto de prueba) colgada a 900 + 450 = 1350 del piso: el techo
    /// termina en 2050. Puertas con media luz arriba y abajo: de 1351 a 2049. Un anclaje.
    #[test]
    fn alacena_colgada_sobre_la_mesada() {
        let m = armar_datos("alacena", &[("alto", 700.0)]);
        cerca(caja(&m, "Piso").0.z, 1350.0);
        cerca(caja(&m, "Techo").1.z, 2050.0);
        let (min, max) = caja(&m, "Puerta izquierda");
        cerca(min.z, 1351.0);
        cerca(max.z, 2049.0);
        assert_eq!(m.anclajes.len(), 1);
        assert_eq!(m.frentes.len(), 2);
    }

    /// Placard de 1200 × 2400 (alto de prueba): el maletero va parejo entre el barral (1660)
    /// y el techo (abajo en 2382): 2382 − 1660 − 18 = 704 libres, dos huecos de 352, el
    /// estante de 2012 a 2030. Dos puertas de 150 (el zócalo) a 2399.
    #[test]
    fn placard_con_maletero_sobre_el_barral() {
        let m = armar_datos("placard", &[("alto", 2400.0)]);
        cerca(caja(&m, "Estante").0.z, 2012.0);
        let (min, max) = caja(&m, "Puerta derecha");
        cerca(min.z, 150.0);
        cerca(max.z, 2399.0);
        // El barral fuera del hueco no entra.
        let p = incluidas()
            .unwrap_or_else(|e| panic!("{e:?}"))
            .into_iter()
            .find(|p| p.id == "placard")
            .unwrap_or_else(|| panic!("placard"));
        let mut v = p.valores_por_defecto();
        v.insert("alto".into(), 1600.0);
        v.insert("altura_barral".into(), 1700.0);
        assert!(
            armar(
                &p,
                &v,
                &IdMaterial::from("melamina"),
                &DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e:?}")),
                &mut Proyecto::nuevo(),
                DVec3::ZERO,
            )
            .is_err()
        );
    }

    /// Rack de 1200 × 500 × 400 (de prueba): una puerta de 598 sería más ancha que alta
    /// (498), así que lleva una división al medio y dos puertas por hueco. Interior
    /// 1164, dos huecos de (1164 − 18) / 2 = 573: la división va de 591 a 609. Las
    /// puertas del medio cubren media división cada una: la segunda termina en 600 − 1.
    #[test]
    fn rack_ancho_se_divide_en_dos_huecos() {
        let m = armar_datos("rack_tv", &[("alto", 500.0), ("profundidad", 400.0)]);
        let (min, max) = caja(&m, "División 1");
        cerca(min.x, 591.0);
        cerca(max.x, 609.0);
        assert_eq!(m.frentes.len(), 4);
        cerca(caja(&m, "Puerta 2").1.x, 599.0);
        cerca(caja(&m, "Puerta 3").0.x, 601.0);
        // Un estante en cada hueco.
        assert_eq!(cuantas(&m, "Estante"), 2);
    }

    /// Cajonera de 500 con 3 cajones. Frentes de 150 a 868: (718 − 2·2) / 3 = 238 cada uno.
    /// El primero, de 150 a 388; su caja, de 168 + 2 = 170 (sobre el piso) a 388 − 2 = 386:
    /// piso del cajón de 170 a 173, costados de 213. Costados a 18 + 12,7 = 30,7 del borde.
    /// Corredera: la más larga con 3,2 de retiro hasta el fondo (547): 500; el costado mide
    /// 503,2.
    #[test]
    fn cajonera_de_tres_cajones() {
        let m = armar_datos("cajonera", &[]);
        assert_eq!(m.frentes.len(), 3);
        let (min, max) = caja(&m, "Frente del cajón 1");
        cerca(min.z, 150.0);
        cerca(max.z, 388.0);
        cerca(caja(&m, "Frente del cajón 3").1.z, 868.0);
        let (min, max) = caja(&m, "Costado izquierdo 1");
        cerca(min.x, 30.7);
        cerca(min.z, 173.0);
        cerca(max.z, 386.0);
        cerca(max.y - min.y, 503.2);
        cerca(caja(&m, "Piso del cajón 1").0.z, 170.0);
        let correderas: Vec<_> = m
            .uniones
            .iter()
            .filter(|u| u.tipo() == TipoUnion::Correderas)
            .collect();
        assert_eq!(correderas.len(), 6);
        assert!(matches!(
            correderas[0].parametros,
            Parametros::Correderas { largo, .. } if largo == 500.0
        ));
        // Los fondos: el del cuerpo y el piso de cada cajón.
        assert_eq!(m.fondos.len(), 4);
    }

    /// Escritorio de 1200 × 600 (de prueba) y 760 de alto: la tapa de 742 a 760 y el
    /// faldón de 300 bajo ella, atrás (de 442 a 742, en y de 582 a 600).
    #[test]
    fn escritorio_con_faldon_atras() {
        let m = armar_datos("escritorio", &[("ancho", 1200.0), ("profundidad", 600.0)]);
        cerca(caja(&m, "Tapa").0.z, 742.0);
        let (min, max) = caja(&m, "Faldón");
        cerca(min.z, 442.0);
        cerca(max.z, 742.0);
        cerca(min.y, 582.0);
        cerca(max.y, 600.0);
        assert_eq!(m.uniones.len(), 5);
    }

    /// Cama para un colchón de 800 × 1900 × 200 (alto de prueba) con 10 de juego: hueco de
    /// 820 × 1920. La base arriba en 635 − 200 = 435; laterales y piecera hasta 535 (el
    /// borde de 100); cabecera hasta 900. De afuera: 856 × 1956.
    #[test]
    fn cama_con_base_y_apoyo_central() {
        let m = armar_datos(
            "cama_una_plaza",
            &[("alto_colchon", 200.0), ("luz_colchon", 10.0)],
        );
        let (min, max) = caja(&m, "Base del colchón");
        cerca(max.z, 435.0);
        cerca(max.x - min.x, 820.0);
        cerca(max.y - min.y, 1920.0);
        cerca(caja(&m, "Lateral izquierdo").1.z, 535.0);
        cerca(caja(&m, "Cabecera").1.z, 900.0);
        cerca(caja(&m, "Cabecera").1.x, 856.0);
        cerca(caja(&m, "Cabecera").1.y, 1956.0);
        cerca(caja(&m, "Apoyo central").1.z, 417.0);
    }

    /// Un bajo mesada de 1500: dos puertas de 748 pasan del máximo (600), así que lleva una
    /// división al medio. Interior 1464, huecos de (1464 − 18) / 2 = 723: la división va
    /// de 741 a 759. El frente del primer hueco va de 1 al medio de la división menos media
    /// luz (749): dos puertas de (748 − 2) / 2 = 373.
    #[test]
    fn bajo_mesada_ancho_lleva_division() {
        let m = armar_datos("bajo_mesada", &[("ancho", 1500.0)]);
        assert_eq!(m.frentes.len(), 4);
        assert_eq!(cuantas(&m, "División"), 1);
        let (min, max) = caja(&m, "Puerta 1");
        cerca(min.x, 1.0);
        cerca(max.x - min.x, 373.0);
    }
}
