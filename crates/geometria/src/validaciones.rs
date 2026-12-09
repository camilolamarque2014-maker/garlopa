//! Validaciones en vivo (especificación 4.4): lo que está mal o es riesgoso en cada unión,
//! con el porqué y, cuando se puede arreglar cambiando las medidas de la unión, las
//! medidas que lo arreglan.
//!
//! Cada regla sale de `data/ensambles.json` o `data/herrajes.json`, con su fuente. Si el
//! dato no está, la regla no se aplica (no se inventa un límite). La única excepción es
//! el ancho de la veta cruzada, que es un criterio del proyecto y lo dice.

use glam::DVec3;
use nucleo::herrajes::{DatosHerrajes, PiezasDeLaUnion, TipoMaterial};
use nucleo::material::{Categoria, Material};
use nucleo::pieza::Veta;
use nucleo::union::{Operacion, Parametros, TipoUnion};
use nucleo::{IdMaterial, IdPieza, IdUnion, Pieza, Proyecto, Union};

use crate::contacto::{Contacto, TipoContacto};
use crate::uniones::{
    Estado, ancho_de_la_puerta, calcular, calcular_en, espesor_segun, largo_util,
    piezas_de_la_union, posiciones_de, rango,
};

/// Ancho máximo de un encolado a veta cruzada en madera maciza (mm), medido sobre la
/// unión. Criterio del proyecto: no encontramos una fuente con un número; está anotado en
/// docs/PENDIENTES.md.
pub const VETA_CRUZADA_MAX_MM: f64 = 150.0;

/// Para comparar medidas sin que el redondeo dispare avisos (mm).
const TOLERANCIA_MM: f64 = 0.05;

#[derive(Clone, Debug, PartialEq)]
pub enum Problema {
    /// Las piezas ya no se tocan.
    UnionSuelta,
    /// Se tocan, pero de una forma que esta unión no admite.
    UnionNoCompatible(TipoContacto),
    /// El agujero del tarugo en la cara llega a la otra cara.
    TarugoAtraviesa {
        profundidad: f64,
        espesor: f64,
    },
    /// Más de lo que admite la regla (2/3 del espesor).
    TarugoMuyHondo {
        profundidad: f64,
        maximo: f64,
    },
    /// Más grueso que lo que admite el canto (0,6 del espesor).
    TarugoMuyGrueso {
        diametro: f64,
        maximo: f64,
    },
    /// Lo que entra en el canto no entra en la pieza.
    TarugoMuyLargo {
        largo: f64,
        maximo: f64,
    },
    /// El tornillo no pasa de la pieza que atraviesa.
    TornilloNoLlega {
        largo: f64,
        espesor: f64,
    },
    /// Entra en la otra pieza menos que lo recomendado (7 diámetros).
    TornilloPocaRosca {
        rosca: f64,
        recomendada: f64,
    },
    /// Muy cerca de la punta de la pieza que sujeta (riesgo de rajar).
    TornilloCercaDelExtremo {
        distancia: f64,
        minimo: f64,
    },
    /// Muy cerca del canto de la pieza que sujeta.
    TornilloCercaDelCanto {
        distancia: f64,
        minimo: f64,
    },
    /// En el canto de MDF o aglomerado sin pre-agujero.
    TornilloSinPreAgujero,
    /// Tornillo común (no confirmat) en el canto de melamina.
    TornilloEnMelamina,
    MinifixPlacaFina {
        espesor: f64,
        minimo: f64,
    },
    /// Más de 1/3 del espesor.
    EspigaGruesa {
        espesor: f64,
        maximo: f64,
    },
    /// La caja llega a la punta de la pieza que la recibe.
    CajaAlExtremo,
    /// Fuera de 1/3 a 2/3 del espesor.
    RebajeFuera {
        fraccion: f64,
        min: f64,
        max: f64,
    },
    /// La cazoleta se cruza con otra perforación de la puerta.
    CazoletaChoca,
    BisagraCotaC {
        c: f64,
        min: f64,
        max: f64,
    },
    /// Menos bisagras que las que pide la tabla para ese alto de puerta.
    PocasBisagras {
        cantidad: u32,
        recomendada: u32,
    },
    /// Las de las puntas, más juntas que el ancho de la puerta.
    BisagrasJuntas {
        separacion: f64,
        ancho: f64,
    },
    CorrederaLuz {
        luz: f64,
        min: f64,
        max: f64,
    },
    /// La corredera no entra en el costado.
    CorrederaLarga {
        largo: f64,
        costado: f64,
    },
    /// Maderas macizas encoladas con las vetas cruzadas, en un ancho grande.
    VetaCruzada {
        ancho: f64,
        maximo: f64,
    },
    /// La galleta pide más espesor que el de la pieza que apoya el canto.
    GalletaGrande {
        espesor: f64,
        minimo: f64,
    },
    /// Fuera de 1:8 a 1:6.
    ColaPendiente {
        pendiente: f64,
        min: f64,
        max: f64,
    },
    /// Con esa cantidad de colas y ese ancho de pines, las colas no entran en el alto.
    ColasNoEntran,
    /// La canaleta (del estante o de la cola deslizante) pasa de la mitad del espesor.
    CanaletaHonda {
        profundidad: f64,
        maximo: f64,
    },
    /// La ranura de la lengüeta suelta entra en la cara más que 2/3 del espesor.
    LenguetaHonda {
        profundidad: f64,
        maximo: f64,
    },
    /// Encolada a tope por la testa de una madera maciza.
    EncoladoTesta,
}

/// Un aviso de una unión.
#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub union: IdUnion,
    pub piezas: [IdPieza; 2],
    pub problema: Problema,
    /// Las medidas que lo arreglan, si se arregla cambiando la unión.
    pub arreglo: Option<Parametros>,
}

/// Los avisos de todas las uniones del proyecto. `material` busca el material de una
/// pieza (del catálogo o del proyecto).
pub fn validar<'m>(
    proyecto: &Proyecto,
    datos: &DatosHerrajes,
    material: &dyn Fn(&IdMaterial) -> Option<&'m Material>,
) -> Vec<Aviso> {
    proyecto
        .uniones
        .values()
        .flat_map(|u| validar_union(u, proyecto, datos, material))
        .collect()
}

/// Los avisos de una unión (puede ser una que todavía no está en el proyecto, como la
/// vista previa del panel).
pub fn validar_union<'m>(
    u: &Union,
    proyecto: &Proyecto,
    datos: &DatosHerrajes,
    material: &dyn Fn(&IdMaterial) -> Option<&'m Material>,
) -> Vec<Aviso> {
    let mut avisos = Vec::new();
    let mut avisar = |problema: Problema, arreglo: Option<Parametros>| {
        avisos.push(Aviso {
            union: u.id,
            piezas: u.piezas,
            problema,
            arreglo,
        });
    };
    let (Some(a), Some(b)) = (proyecto.pieza(u.piezas[0]), proyecto.pieza(u.piezas[1])) else {
        avisar(Problema::UnionSuelta, None);
        return avisos;
    };
    let r = calcular(u, a, b);
    let c = match (r.estado, r.contacto) {
        (Estado::Bien, Some(c)) => c,
        (Estado::NoCompatible(tipo), _) => {
            avisar(Problema::UnionNoCompatible(tipo), None);
            return avisos;
        }
        _ => {
            avisar(Problema::UnionSuelta, None);
            return avisos;
        }
    };
    let (base, entrante) = if c.base == a.id { (a, b) } else { (b, a) };
    let mat = |p: &Pieza| material(&p.material);
    let tipo = |p: &Pieza| TipoMaterial::de(mat(p).map(Material::categoria));
    let piezas = piezas_de_la_union(&c, base, tipo(base), tipo(entrante));
    let regla = |ensamble: &str, nombre: &str| datos.regla(ensamble, nombre);
    // La propuesta de los datos, con la cantidad y el margen que eligió el usuario.
    let propuesta = |tipo: TipoUnion, piezas: &PiezasDeLaUnion| {
        datos
            .propuesta(tipo, piezas)
            .map(|p| con_cantidad_y_margen(p, &u.parametros))
    };

    match u.parametros {
        Parametros::Tarugos {
            diametro,
            largo,
            profundidad_base,
            holgura,
            ..
        } => {
            let e = espesor_segun(base, c.normal);
            if let Some(f) =
                regla("tarugos", "profundidad_max_en_cara_fraccion_espesor").and_then(|d| d.valor)
            {
                let maximo = e * f;
                let arreglo = Some(cambiar(&u.parametros, |p| {
                    if let Parametros::Tarugos {
                        profundidad_base, ..
                    } = p
                    {
                        *profundidad_base = medio_mm_abajo(maximo);
                    }
                }));
                if profundidad_base >= e - TOLERANCIA_MM {
                    avisar(
                        Problema::TarugoAtraviesa {
                            profundidad: profundidad_base,
                            espesor: e,
                        },
                        arreglo,
                    );
                } else if profundidad_base > maximo + TOLERANCIA_MM {
                    avisar(
                        Problema::TarugoMuyHondo {
                            profundidad: profundidad_base,
                            maximo,
                        },
                        arreglo,
                    );
                }
            }
            if let Some(f) = regla("tarugos", "diametro_fraccion_espesor").and_then(|d| d.max) {
                let maximo = c.ancho * f;
                if diametro > maximo + TOLERANCIA_MM {
                    avisar(
                        Problema::TarugoMuyGrueso { diametro, maximo },
                        propuesta(TipoUnion::Tarugos, &piezas),
                    );
                }
            }
            // Lo que entra por el canto no puede pasar de lo que mide la otra pieza hacia
            // adentro.
            let fondo = rango(entrante, c.normal).1 - c.origen.dot(c.normal);
            if largo - profundidad_base + holgura > fondo + TOLERANCIA_MM {
                avisar(
                    Problema::TarugoMuyLargo {
                        largo,
                        maximo: fondo + profundidad_base - holgura,
                    },
                    None,
                );
            }
        }
        Parametros::Tornillos {
            diametro,
            largo,
            margen,
            agujero_guia,
            ..
        } => {
            let e = espesor_segun(base, c.normal);
            let confirmat = es_confirmat(datos, diametro, largo);
            let rosca = largo - e;
            if rosca <= TOLERANCIA_MM {
                avisar(
                    Problema::TornilloNoLlega { largo, espesor: e },
                    propuesta(TipoUnion::Tornillos, &piezas),
                );
            } else if !confirmat
                && let Some(k) =
                    regla("tornillos", "penetracion_recomendada_diametros").and_then(|d| d.valor)
                && rosca < k * diametro - TOLERANCIA_MM
            {
                avisar(
                    Problema::TornilloPocaRosca {
                        rosca,
                        recomendada: k * diametro,
                    },
                    propuesta(TipoUnion::Tornillos, &piezas),
                );
            }
            if let Some(f) = regla(
                "tornillos",
                "distancia_min_al_extremo_fraccion_espesor_pieza_sujeta",
            )
            .and_then(|d| d.valor)
            {
                let minimo = e * f;
                let (lugares, _) = posiciones_de(u, c.largo);
                let distancia = lugares
                    .iter()
                    .map(|t| t.min(c.largo - t))
                    .fold(f64::MAX, f64::min);
                if !lugares.is_empty() && distancia < minimo - TOLERANCIA_MM {
                    let arreglo = (u.posiciones.is_none() && margen < minimo).then(|| {
                        cambiar(&u.parametros, |p| {
                            if let Parametros::Tornillos { margen, .. } = p {
                                *margen = minimo;
                            }
                        })
                    });
                    avisar(
                        Problema::TornilloCercaDelExtremo { distancia, minimo },
                        arreglo,
                    );
                }
            }
            if c.tipo == TipoContacto::ATopeL
                && let Some(f) = regla(
                    "tornillos",
                    "distancia_min_al_canto_fraccion_espesor_pieza_sujeta",
                )
                .and_then(|d| d.valor)
            {
                // Los tornillos van por el medio del ancho del contacto.
                let minimo = e * f;
                let linea = c.origen.dot(c.v) + c.ancho / 2.0;
                let (bmin, bmax) = rango(base, c.v);
                let distancia = (linea - bmin).min(bmax - linea);
                if distancia < minimo - TOLERANCIA_MM {
                    avisar(Problema::TornilloCercaDelCanto { distancia, minimo }, None);
                }
            }
            // Una pieza más fina que el cuerpo del confirmat (un fondo de 3 mm) no lo puede
            // llevar: no hay mejor arreglo y no se avisa (decisión de Camilo, Fase 7).
            let fina = datos.cuerpo_confirmat_mm().is_some_and(|c| e < c);
            match tipo_de_tablero(mat(entrante)) {
                Some("melamina") if !confirmat && !fina => avisar(
                    Problema::TornilloEnMelamina,
                    propuesta(TipoUnion::Tornillos, &piezas),
                ),
                Some("mdf" | "aglomerado") if !confirmat && agujero_guia <= 0.0 => {
                    avisar(Problema::TornilloSinPreAgujero, None);
                }
                _ => {}
            }
        }
        Parametros::Minifix { .. } => {
            if let Some(minimo) = regla("minifix", "espesor_min_mm").and_then(|d| d.valor)
                && c.ancho < minimo - TOLERANCIA_MM
            {
                avisar(
                    Problema::MinifixPlacaFina {
                        espesor: c.ancho,
                        minimo,
                    },
                    None,
                );
            }
        }
        Parametros::CajaEspiga {
            pasante,
            espesor_espiga,
            ..
        } => {
            let id = if pasante {
                "caja_espiga_pasante"
            } else {
                "caja_espiga_ciega"
            };
            if let Some(f) = regla(id, "espiga_espesor_fraccion").and_then(|d| d.valor) {
                // Lo recomendado, redondeado al medio milímetro como en la propuesta.
                let maximo = (c.ancho * f * 2.0).round() / 2.0;
                if espesor_espiga > maximo + TOLERANCIA_MM {
                    let arreglo = cambiar(&u.parametros, |p| {
                        if let Parametros::CajaEspiga { espesor_espiga, .. } = p {
                            *espesor_espiga = maximo;
                        }
                    });
                    avisar(
                        Problema::EspigaGruesa {
                            espesor: espesor_espiga,
                            maximo,
                        },
                        Some(arreglo),
                    );
                }
            }
            if caja_al_extremo(&c, base) {
                avisar(Problema::CajaAlExtremo, None);
            }
        }
        Parametros::Rebaje { .. } => {
            if let Some(d) = regla("rebaje", "profundidad_fraccion_espesor")
                && let (Some(min), Some(max)) = (d.min, d.max)
            {
                let fraccion = c.profundidad / espesor_segun(base, c.normal);
                if fraccion < min - 0.01 || fraccion > max + 0.01 {
                    avisar(Problema::RebajeFuera { fraccion, min, max }, None);
                }
            }
        }
        Parametros::Bisagras {
            cantidad,
            distancia_c,
            diametro_cazoleta,
            ..
        } => {
            let rango_c = &datos.bisagra_cazoleta.distancia_c_canto_a_cazoleta_mm;
            if let (Some(min), Some(max)) = (rango_c.min, rango_c.max)
                && (distancia_c < min - TOLERANCIA_MM || distancia_c > max + TOLERANCIA_MM)
            {
                let arreglo = cambiar(&u.parametros, |p| {
                    if let Parametros::Bisagras { distancia_c, .. } = p {
                        *distancia_c = distancia_c.clamp(min, max);
                    }
                });
                avisar(
                    Problema::BisagraCotaC {
                        c: distancia_c,
                        min,
                        max,
                    },
                    Some(arreglo),
                );
            }
            if let Some(Parametros::Bisagras {
                cantidad: recomendada,
                ..
            }) = datos.propuesta(TipoUnion::Bisagras, &piezas)
                && cantidad < recomendada
            {
                let arreglo = u.posiciones.is_none().then(|| {
                    cambiar(&u.parametros, |p| {
                        if let Parametros::Bisagras { cantidad, .. } = p {
                            *cantidad = recomendada;
                        }
                    })
                });
                avisar(
                    Problema::PocasBisagras {
                        cantidad,
                        recomendada,
                    },
                    arreglo,
                );
            }
            if let Some(f) = regla(
                "bisagra_cazoleta",
                "distancia_entre_bisagras_extremas_min_fraccion_ancho_puerta",
            )
            .and_then(|d| d.valor)
            {
                let ancho = ancho_de_la_puerta(&c, base, entrante) * f;
                let (lugares, _) = posiciones_de(u, c.largo);
                let primera = lugares.iter().copied().fold(f64::MAX, f64::min);
                let ultima = lugares.iter().copied().fold(f64::MIN, f64::max);
                let separacion = ultima - primera;
                if lugares.len() >= 2 && separacion < ancho - TOLERANCIA_MM {
                    let arreglo = (u.posiciones.is_none() && c.largo > ancho).then(|| {
                        cambiar(&u.parametros, |p| {
                            if let Parametros::Bisagras { margen, .. } = p {
                                *margen = ((c.largo - ancho) / 2.0).floor();
                            }
                        })
                    });
                    avisar(Problema::BisagrasJuntas { separacion, ancho }, arreglo);
                }
            }
            let puerta = if c.tipo == TipoContacto::ConLuz {
                entrante
            } else {
                base
            };
            let cazoletas: Vec<Operacion> = r
                .operaciones
                .iter()
                .filter(|(id, op)| {
                    *id == puerta.id
                        && matches!(op, Operacion::Agujero { diametro, .. }
                            if (*diametro - diametro_cazoleta).abs() < 1e-9)
                })
                .map(|(_, op)| op.clone())
                .collect();
            let otras: Vec<Operacion> = proyecto
                .uniones_de(puerta.id)
                .filter(|o| o.id != u.id)
                .flat_map(|o| calcular_en(o, proyecto).operaciones)
                .filter(|(id, _)| *id == puerta.id)
                .map(|(_, op)| op)
                .collect();
            if cazoletas
                .iter()
                .any(|cz| otras.iter().any(|o| se_cruzan(cz, o)))
            {
                avisar(Problema::CazoletaChoca, None);
            }
        }
        Parametros::Correderas {
            largo, retroceso, ..
        } => {
            let luz = &datos.correderas.telescopicas.luz_por_lado_mm;
            if let (Some(min), Some(max)) = (luz.min, luz.max)
                && (c.luz < min - TOLERANCIA_MM || c.luz > max + TOLERANCIA_MM)
            {
                avisar(
                    Problema::CorrederaLuz {
                        luz: c.luz,
                        min,
                        max,
                    },
                    None,
                );
            }
            let costado = largo_util(&c);
            if largo + retroceso > costado + TOLERANCIA_MM {
                avisar(
                    Problema::CorrederaLarga { largo, costado },
                    propuesta(TipoUnion::Correderas, &piezas),
                );
            }
        }
        Parametros::Galletas { largo, .. } => {
            let tamanos = datos
                .ensamble("galletas")
                .and_then(|e| e.reglas.get("tamanos"))
                .and_then(|v| v.as_array());
            let minimo = tamanos.into_iter().flatten().find_map(|t| {
                let medidas = t.get("medidas_mm")?.as_str()?;
                let largo_t: f64 = medidas.split('×').next()?.trim().parse().ok()?;
                ((largo_t - largo).abs() < 1e-6)
                    .then(|| t.get("espesor_min_a_tope_mm")?.get("valor")?.as_f64())?
            });
            if let Some(minimo) = minimo
                && c.ancho < minimo - TOLERANCIA_MM
            {
                avisar(
                    Problema::GalletaGrande {
                        espesor: c.ancho,
                        minimo,
                    },
                    propuesta(TipoUnion::Galletas, &piezas),
                );
            }
        }
        Parametros::ColaMilano {
            ciega,
            pendiente,
            cantidad,
            ancho_pin,
            solape,
            invertir,
        } => {
            let id = if ciega {
                "cola_milano_ciega"
            } else {
                "cola_milano_pasante"
            };
            if let Some((min, max)) = regla(id, "pendiente").and_then(|d| Some((d.min?, d.max?)))
                && (pendiente < min - 1e-6 || pendiente > max + 1e-6)
            {
                let arreglo = cambiar(&u.parametros, |p| {
                    if let Parametros::ColaMilano { pendiente, .. } = p {
                        *pendiente = min;
                    }
                });
                avisar(
                    Problema::ColaPendiente {
                        pendiente,
                        min,
                        max,
                    },
                    Some(arreglo),
                );
            }
            // El largo de las colas: el espesor de la tabla de los pines, menos el solape.
            let largo_colas = if invertir { c.profundidad } else { c.ancho } - solape;
            let n = f64::from(cantidad.max(1));
            let w = (c.largo - (n + 1.0) * ancho_pin) / n;
            if largo_colas <= 0.0 || w - 2.0 * largo_colas * pendiente <= 0.0 {
                let arreglo = datos.propuesta(u.tipo(), &piezas).map(|p| {
                    cambiar(&p, |p| {
                        if let Parametros::ColaMilano { invertir: i, .. } = p {
                            *i = invertir;
                        }
                    })
                });
                avisar(Problema::ColasNoEntran, arreglo);
            }
        }
        Parametros::RanuraEstante { .. } | Parametros::ColaDeslizante { .. } => {
            let id = if matches!(u.parametros, Parametros::RanuraEstante { .. }) {
                "ranura_estante"
            } else {
                "cola_milano_deslizante"
            };
            if let Some(f) = regla(id, "profundidad_fraccion_espesor").and_then(|d| d.max) {
                let maximo = espesor_segun(base, c.normal) * f;
                if c.profundidad > maximo + TOLERANCIA_MM {
                    avisar(
                        Problema::CanaletaHonda {
                            profundidad: c.profundidad,
                            maximo,
                        },
                        None,
                    );
                }
            }
        }
        Parametros::LenguetaSuelta { ancho, .. } => {
            if let Some(f) =
                regla("tarugos", "profundidad_max_en_cara_fraccion_espesor").and_then(|d| d.valor)
            {
                let maximo = espesor_segun(base, c.normal) * f;
                if ancho / 2.0 > maximo + TOLERANCIA_MM {
                    avisar(
                        Problema::LenguetaHonda {
                            profundidad: ancho / 2.0,
                            maximo,
                        },
                        propuesta(TipoUnion::LenguetaSuelta, &piezas),
                    );
                }
            }
        }
        Parametros::Encolado => {
            // La cola casi no agarra en la testa (ensambles.json → a_tope_encolado).
            if let Some(veta) = veta_maciza(entrante, mat(entrante))
                && veta.dot(c.normal).abs() > 0.9
            {
                avisar(Problema::EncoladoTesta, None);
            }
        }
        _ => {}
    }

    // Veta cruzada en las uniones encoladas.
    let encolada = matches!(
        u.parametros,
        Parametros::Tarugos { .. }
            | Parametros::CajaEspiga { .. }
            | Parametros::MediaMadera { .. }
            | Parametros::RanuraLengueta { .. }
            | Parametros::Horquilla { .. }
            | Parametros::Dedos { .. }
            | Parametros::ColaMilano { .. }
    );
    if encolada
        && let (Some(va), Some(vb)) = (
            veta_maciza(base, mat(base)),
            veta_maciza(entrante, mat(entrante)),
        )
        && va.dot(vb).abs() < 0.5
    {
        // Lo que mide la unión a lo largo de la veta de cada una: lo que la otra no deja
        // moverse.
        let a_lo_largo = |d: DVec3| c.largo * c.u.dot(d).abs() + c.ancho * c.v.dot(d).abs();
        let ancho = a_lo_largo(va).max(a_lo_largo(vb));
        if ancho > VETA_CRUZADA_MAX_MM {
            avisar(
                Problema::VetaCruzada {
                    ancho,
                    maximo: VETA_CRUZADA_MAX_MM,
                },
                None,
            );
        }
    }
    avisos
}

/// Una copia de los parámetros con un cambio.
fn cambiar(p: &Parametros, f: impl FnOnce(&mut Parametros)) -> Parametros {
    let mut p = p.clone();
    f(&mut p);
    p
}

/// La propuesta de los datos con la cantidad y el margen de la unión actual.
fn con_cantidad_y_margen(mut p: Parametros, actual: &Parametros) -> Parametros {
    let (n, m) = (actual.cantidad(), actual.margen());
    if actual.tipo() != p.tipo() {
        return p;
    }
    match &mut p {
        Parametros::Tarugos {
            cantidad, margen, ..
        }
        | Parametros::Tornillos {
            cantidad, margen, ..
        }
        | Parametros::Minifix {
            cantidad, margen, ..
        }
        | Parametros::TornilloOculto {
            cantidad, margen, ..
        }
        | Parametros::Sistema32 {
            cantidad, margen, ..
        }
        | Parametros::Bisagras {
            cantidad, margen, ..
        }
        | Parametros::Galletas {
            cantidad, margen, ..
        }
        | Parametros::IngleteEstaquillas {
            cantidad, margen, ..
        } => {
            *cantidad = n;
            *margen = m;
        }
        _ => {}
    }
    p
}

/// Hacia abajo al medio milímetro.
fn medio_mm_abajo(v: f64) -> f64 {
    (v * 2.0).floor() / 2.0
}

fn es_confirmat(datos: &DatosHerrajes, diametro: f64, largo: f64) -> bool {
    datos.tornillos.iter().any(|t| {
        t.tipo == "confirmat"
            && t.diametro_mm.valor == Some(diametro)
            && t.largo_mm.valor == Some(largo)
    })
}

/// El tipo de tablero (`data/tableros.json`): "melamina", "mdf", "aglomerado"…
fn tipo_de_tablero(m: Option<&Material>) -> Option<&str> {
    match m? {
        Material::Tablero(t) => Some(t.tipo.as_str()),
        Material::Madera(_) => None,
    }
}

/// La dirección de la veta (en el modelo) de una pieza de madera maciza.
fn veta_maciza(p: &Pieza, m: Option<&Material>) -> Option<DVec3> {
    let m = m?;
    if m.categoria() == Categoria::Tablero || m.sin_veta() {
        return None;
    }
    let local = match p.veta {
        Veta::Largo => DVec3::X,
        Veta::Ancho => DVec3::Y,
        Veta::SinVeta => return None,
    };
    Some(p.transformacion.rotacion * local)
}

/// La caja llega a la punta de la base, a lo largo del contacto.
fn caja_al_extremo(c: &Contacto, base: &Pieza) -> bool {
    let (bmin, bmax) = rango(base, c.u);
    let o = c.origen.dot(c.u);
    o - bmin < 0.5 || bmax - (o + c.largo) < 0.5
}

/// Dos agujeros de la misma pieza (en sus coordenadas) que se tocan: cada uno como un
/// cilindro con las puntas redondeadas (una cápsula), que alcanza para avisar.
fn se_cruzan(a: &Operacion, b: &Operacion) -> bool {
    let cilindro = |op: &Operacion| match op {
        Operacion::Agujero {
            boca,
            eje,
            diametro,
            profundidad,
        } => Some((*boca, *boca + *eje * *profundidad, diametro / 2.0)),
        _ => None,
    };
    let (Some((p1, q1, r1)), Some((p2, q2, r2))) = (cilindro(a), cilindro(b)) else {
        return false;
    };
    distancia_entre_segmentos(p1, q1, p2, q2) < r1 + r2 - TOLERANCIA_MM
}

/// La distancia más corta entre los segmentos p1–q1 y p2–q2 (Ericson, «Real-Time
/// Collision Detection», 5.1.9).
fn distancia_entre_segmentos(p1: DVec3, q1: DVec3, p2: DVec3, q2: DVec3) -> f64 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    let eps = 1e-12;
    let (s, t) = if a <= eps && e <= eps {
        (0.0, 0.0)
    } else if a <= eps {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(r);
        if e <= eps {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let den = a * e - b * b;
            let mut s = if den > eps {
                ((b * f - c * e) / den).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    ((p1 + d1 * s) - (p2 + d2 * t)).length()
}

#[cfg(test)]
mod tests {
    use nucleo::Catalogo;
    use nucleo::union::FormaMediaMadera;

    use super::*;
    use crate::contacto::tests::{caja, lateral};

    fn datos() -> DatosHerrajes {
        DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"))
    }

    fn catalogo() -> Catalogo {
        Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"))
    }

    /// Un proyecto con dos piezas y las uniones dadas entre ellas (ids 1, 2…).
    fn proyecto(a: Pieza, b: Pieza, uniones: &[Parametros]) -> Proyecto {
        let mut p = Proyecto::default();
        let piezas = [a.id, b.id];
        p.piezas.insert(a.id, a);
        p.piezas.insert(b.id, b);
        for (i, parametros) in uniones.iter().enumerate() {
            let id = IdUnion(i as u64 + 1);
            p.uniones.insert(
                id,
                Union {
                    id,
                    piezas,
                    parametros: parametros.clone(),
                    posiciones: None,
                },
            );
        }
        p
    }

    fn avisos(p: &Proyecto) -> Vec<Aviso> {
        let c = catalogo();
        validar(p, &datos(), &|id| c.get(id))
    }

    fn problemas(p: &Proyecto) -> Vec<Problema> {
        avisos(p).into_iter().map(|a| a.problema).collect()
    }

    fn cerca(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    fn tarugos(diametro: f64, profundidad_base: f64) -> Parametros {
        Parametros::Tarugos {
            cantidad: 3,
            diametro,
            largo: 35.0,
            margen: 32.0,
            profundidad_base,
            holgura: 1.0,
        }
    }

    /// Estante de 564 × 400 × 18 a tope contra la cara del lateral (x = 18).
    fn estante() -> Pieza {
        caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0])
    }

    #[test]
    fn tarugo_muy_hondo_y_muy_grueso() {
        // Lateral de 18: el tarugo entra a lo sumo 18 × 0,667 = 12,006 en la cara; con 14
        // avisa, y el arreglo lo baja a 12 (al medio mm). En un canto de 18 el diámetro
        // máximo es 18 × 0,6 = 10,8: uno de 12 avisa.
        let p = proyecto(lateral(), estante(), &[tarugos(12.0, 14.0)]);
        let a = avisos(&p);
        assert_eq!(a.len(), 2, "{a:?}");
        assert!(matches!(
            a[0].problema,
            Problema::TarugoMuyHondo { profundidad, maximo } if profundidad == 14.0 && cerca(maximo, 12.006)
        ));
        assert!(matches!(
            a[0].arreglo,
            Some(Parametros::Tarugos { profundidad_base, .. }) if profundidad_base == 12.0
        ));
        assert!(matches!(
            a[1].problema,
            Problema::TarugoMuyGrueso { diametro, maximo } if diametro == 12.0 && cerca(maximo, 10.8)
        ));
        // El arreglo es la propuesta de los datos, con la misma cantidad.
        assert!(matches!(
            a[1].arreglo,
            Some(Parametros::Tarugos { diametro, cantidad: 3, .. }) if diametro <= 10.8
        ));
        // Si llega a la otra cara, atraviesa.
        let p = proyecto(lateral(), estante(), &[tarugos(8.0, 18.0)]);
        assert!(matches!(
            problemas(&p)[..],
            [Problema::TarugoAtraviesa { profundidad, espesor }] if profundidad == 18.0 && cerca(espesor, 18.0)
        ));
        // Bien puesto, nada.
        let p = proyecto(lateral(), estante(), &[tarugos(8.0, 12.0)]);
        assert!(problemas(&p).is_empty());
    }

    fn tornillos(diametro: f64, largo: f64, margen: f64) -> Parametros {
        Parametros::Tornillos {
            cantidad: 2,
            diametro,
            largo,
            margen,
            agujero_paso: diametro,
            agujero_guia: 0.0,
            avellanado: 7.0,
        }
    }

    #[test]
    fn tornillo_comun_en_el_canto_de_melamina() {
        // Techo de 18 sobre el canto del lateral (melamina). Un 3,5 × 30 atraviesa los 18
        // del techo y entra 12 en el lateral: menos que 7 diámetros (24,5). Además es un
        // tornillo común en el canto de melamina: el arreglo es el confirmat.
        let techo = caja(2, [0.0, 0.0, 700.0], [600.0, 400.0, 18.0]);
        let p = proyecto(lateral(), techo.clone(), &[tornillos(3.5, 30.0, 32.0)]);
        let a = avisos(&p);
        assert!(matches!(
            a[0].problema,
            Problema::TornilloPocaRosca { rosca, recomendada } if rosca == 12.0 && recomendada == 24.5
        ));
        assert_eq!(a[1].problema, Problema::TornilloEnMelamina);
        assert!(matches!(
            a[1].arreglo,
            Some(Parametros::Tornillos { diametro, largo, cantidad: 2, .. }) if diametro == 7.0 && largo == 50.0
        ));
        assert_eq!(a.len(), 2, "{a:?}");
        // Un fondo de 3 atornillado al canto de atrás del lateral: es más fino que el
        // cuerpo del confirmat (7), así que no hay mejor arreglo y no se avisa. 3,5 × 30
        // entra 27 en el canto (≥ 24,5), a 3 de las puntas (un espesor del fondo).
        let fondo = caja(2, [0.0, 400.0, 0.0], [600.0, 3.0, 700.0]);
        let p = proyecto(lateral(), fondo, &[tornillos(3.5, 30.0, 3.0)]);
        assert!(avisos(&p).is_empty(), "{:?}", avisos(&p));
        // Un 3,5 × 16 no pasa del techo.
        let p = proyecto(lateral(), techo.clone(), &[tornillos(3.5, 16.0, 32.0)]);
        assert!(matches!(problemas(&p)[0], Problema::TornilloNoLlega { .. }));
        // El confirmat a 10 mm de las puntas: tiene que estar a un espesor (18).
        let p = proyecto(lateral(), techo, &[tornillos(7.0, 50.0, 10.0)]);
        let a = avisos(&p);
        assert!(matches!(
            a[..],
            [Aviso { problema: Problema::TornilloCercaDelExtremo { distancia, minimo }, .. }]
                if distancia == 10.0 && minimo == 18.0
        ));
        assert!(
            matches!(a[0].arreglo, Some(Parametros::Tornillos { margen, .. }) if margen == 18.0)
        );
    }

    fn bisagras(cantidad: u32, margen: f64, distancia_c: f64) -> Parametros {
        Parametros::Bisagras {
            cantidad,
            margen,
            codo: 0,
            distancia_c,
            diametro_cazoleta: 35.0,
            profundidad_cazoleta: 13.0,
            diametro_base: 5.0,
            profundidad_base: 8.0,
            retiro_base: 37.0,
            separacion_base: 32.0,
            apertura: None,
        }
    }

    #[test]
    fn bisagras_mal_puestas() {
        // Puerta superpuesta de 299 de ancho y 516 de alto (z de 100 a 616).
        let puerta = || caja(2, [0.0, -18.0, 100.0], [299.0, 18.0, 516.0]);
        // C = 8 (Blum: de 3 a 7) y una sola bisagra (la tabla pide 2 hasta 1016 de alto).
        let p = proyecto(lateral(), puerta(), &[bisagras(1, 100.0, 8.0)]);
        let a = avisos(&p);
        assert_eq!(
            a.iter().map(|a| a.problema.clone()).collect::<Vec<_>>(),
            [
                Problema::BisagraCotaC {
                    c: 8.0,
                    min: 3.0,
                    max: 7.0
                },
                Problema::PocasBisagras {
                    cantidad: 1,
                    recomendada: 2
                }
            ]
        );
        assert!(
            matches!(a[0].arreglo, Some(Parametros::Bisagras { distancia_c, .. }) if distancia_c == 7.0)
        );
        assert!(matches!(
            a[1].arreglo,
            Some(Parametros::Bisagras { cantidad: 2, .. })
        ));
        // A 200 de las puntas quedan a 516 − 400 = 116 entre sí, menos que el ancho (299).
        // El arreglo: margen de (516 − 299) / 2 = 108,5 → 108.
        let p = proyecto(lateral(), puerta(), &[bisagras(2, 200.0, 7.0)]);
        let a = avisos(&p);
        assert!(matches!(
            a[..],
            [Aviso { problema: Problema::BisagrasJuntas { separacion, ancho }, .. }]
                if cerca(separacion, 116.0) && cerca(ancho, 299.0)
        ));
        assert!(
            matches!(a[0].arreglo, Some(Parametros::Bisagras { margen, .. }) if margen == 108.0)
        );
        // Dos uniones de bisagras iguales: las cazoletas se pisan.
        let p = proyecto(
            lateral(),
            puerta(),
            &[bisagras(2, 100.0, 7.0), bisagras(2, 100.0, 7.0)],
        );
        assert_eq!(
            problemas(&p),
            [Problema::CazoletaChoca, Problema::CazoletaChoca]
        );
        // Bien puestas, nada.
        let p = proyecto(lateral(), puerta(), &[bisagras(2, 100.0, 7.0)]);
        assert!(problemas(&p).is_empty());
    }

    #[test]
    fn espiga_gruesa_y_caja_en_la_punta() {
        // Travesaño de 22: lo recomendado es 22 × 0,333 = 7,3 → 7,5. Con 10 avisa.
        let montante = || caja(1, [0.0, 0.0, 0.0], [22.0, 45.0, 700.0]);
        let espiga = |espesor_espiga| Parametros::CajaEspiga {
            pasante: false,
            espesor_espiga,
            holgura_fondo: 1.6,
        };
        let travesano = caja(2, [0.0, -400.0, 300.0], [22.0, 430.0, 70.0]);
        let p = proyecto(montante(), travesano, &[espiga(10.0)]);
        let a = avisos(&p);
        assert!(matches!(
            a[..],
            [Aviso { problema: Problema::EspigaGruesa { espesor, maximo }, .. }]
                if espesor == 10.0 && maximo == 7.5
        ));
        assert!(
            matches!(a[0].arreglo, Some(Parametros::CajaEspiga { espesor_espiga, .. }) if espesor_espiga == 7.5)
        );
        // En la punta del montante (z de 630 a 700), la caja queda abierta.
        let arriba = caja(2, [0.0, -400.0, 630.0], [22.0, 430.0, 70.0]);
        let p = proyecto(montante(), arriba, &[espiga(7.5)]);
        assert_eq!(problemas(&p), [Problema::CajaAlExtremo]);
    }

    fn corredera(largo: f64) -> Parametros {
        Parametros::Correderas {
            largo,
            alto: 45.7,
            retroceso: 3.2,
            diametro: 5.0,
            profundidad: 8.0,
            retiro_primer: 37.0,
            paso: 32.0,
        }
    }

    #[test]
    fn corredera_con_mucha_luz_o_muy_larga() {
        // El costado a 15,7 del lateral: la corredera pide de 12,7 a 13,5.
        let lejos = caja(2, [33.7, 0.0, 100.0], [12.0, 380.0, 150.0]);
        let p = proyecto(lateral(), lejos, &[corredera(350.0)]);
        assert!(matches!(
            problemas(&p)[..],
            [Problema::CorrederaLuz { luz, min, max }] if cerca(luz, 15.7) && min == 12.7 && max == 13.5
        ));
        // Una de 400 en un costado de 380 no entra: el arreglo es la de 350.
        let costado = caja(2, [30.7, 0.0, 100.0], [12.0, 380.0, 150.0]);
        let p = proyecto(lateral(), costado, &[corredera(400.0)]);
        let a = avisos(&p);
        assert!(
            matches!(a[0].problema, Problema::CorrederaLarga { largo, costado } if largo == 400.0 && costado == 380.0)
        );
        assert!(
            matches!(a[0].arreglo, Some(Parametros::Correderas { largo, .. }) if largo == 350.0)
        );
    }

    #[test]
    fn veta_cruzada_en_un_faldon_ancho() {
        // Pata de 45 × 45 × 700 (veta en Z) y faldón de 500 × 22 × 200 (veta en X) que
        // apoya la punta contra la pata: la unión mide 200 a lo largo de la veta de la
        // pata, más que 150. Con un faldón de 120, no.
        let maciza = |mut p: Pieza| {
            p.material = IdMaterial::from("guatambu_blanco");
            p
        };
        let pata = || maciza(caja(1, [0.0, 0.0, 0.0], [45.0, 45.0, 700.0]));
        let faldon = maciza(caja(2, [45.0, 0.0, 400.0], [500.0, 22.0, 200.0]));
        let p = proyecto(pata(), faldon, &[tarugos(8.0, 12.0)]);
        assert!(matches!(
            problemas(&p)[..],
            [Problema::VetaCruzada { ancho, maximo }] if cerca(ancho, 200.0) && maximo == 150.0
        ));
        let angosto = maciza(caja(2, [45.0, 0.0, 400.0], [500.0, 22.0, 120.0]));
        let p = proyecto(pata(), angosto, &[tarugos(8.0, 12.0)]);
        assert!(problemas(&p).is_empty());
        // En melamina no hay veta que se mueva.
        let p = proyecto(
            caja(1, [0.0, 0.0, 0.0], [45.0, 45.0, 700.0]),
            caja(2, [45.0, 0.0, 400.0], [500.0, 22.0, 200.0]),
            &[tarugos(8.0, 12.0)],
        );
        assert!(problemas(&p).is_empty());
        // La media madera de dos tablas anchas cruzadas también avisa.
        let a = maciza(caja(1, [0.0, 0.0, 0.0], [900.0, 200.0, 22.0]));
        let b = maciza(caja(2, [300.0, -300.0, 0.0], [200.0, 900.0, 22.0]));
        let mm = Parametros::MediaMadera {
            forma: FormaMediaMadera::Cruz,
            fraccion: 0.5,
            invertir: false,
        };
        assert!(matches!(
            problemas(&proyecto(a, b, &[mm]))[..],
            [Problema::VetaCruzada { .. }]
        ));
    }

    #[test]
    fn ensambles_de_la_entrega_4_mal_puestos() {
        // Galleta 20 (pide 13 mm a tope) en un canto de 12: la 10 pide 11 y entra.
        let fino = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 12.0]);
        let galletas = Parametros::Galletas {
            cantidad: 2,
            margen: 51.0,
            largo: 56.0,
            ancho: 23.0,
            espesor: 4.0,
            profundidad: 12.3,
        };
        let lista = avisos(&proyecto(lateral(), fino, &[galletas]));
        assert!(matches!(
            lista[..],
            [Aviso { problema: Problema::GalletaGrande { espesor, minimo }, arreglo: Some(Parametros::Galletas { largo, .. }), .. }]
                if espesor == 12.0 && minimo == 13.0 && largo == 53.0
        ));
        // Lengüeta suelta de 30 de ancho: entra 15 en la cara de un lateral de 18, más
        // que 2/3 × 18 = 12.
        let estante = caja(2, [18.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let lengueta = Parametros::LenguetaSuelta {
            espesor: 6.0,
            ancho: 30.0,
        };
        assert!(matches!(
            problemas(&proyecto(lateral(), estante.clone(), &[lengueta]))[..],
            [Problema::LenguetaHonda { profundidad, maximo }] if profundidad == 15.0 && (maximo - 12.0).abs() < 0.01
        ));
        // Estante metido 10 en un lateral de 18: más que la mitad (9).
        let metido = caja(2, [8.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        assert!(matches!(
            problemas(&proyecto(lateral(), metido, &[Parametros::RanuraEstante { holgura: 0.0 }]))[..],
            [Problema::CanaletaHonda { profundidad, maximo }] if cerca(profundidad, 10.0) && cerca(maximo, 9.0)
        ));
        // Cola de milano de 1:4, y 4 colas con pines de 15 en 90: (90 − 75) / 4 = 3,75,
        // menos 2 × 18 × 0,125 = 4,5 en el hombro: no entran.
        let costado = caja(1, [0.0, 0.0, 0.0], [18.0, 300.0, 90.0]);
        let frente = caja(2, [0.0, 0.0, 0.0], [400.0, 18.0, 90.0]);
        let cola = |pendiente: f64, cantidad: u32, ancho_pin: f64| Parametros::ColaMilano {
            ciega: false,
            pendiente,
            cantidad,
            ancho_pin,
            solape: 0.0,
            invertir: false,
        };
        assert!(matches!(
            avisos(&proyecto(costado.clone(), frente.clone(), &[cola(0.25, 2, 9.0)]))[..],
            [Aviso { problema: Problema::ColaPendiente { .. }, arreglo: Some(Parametros::ColaMilano { pendiente, .. }), .. }]
                if pendiente == 0.125
        ));
        assert!(matches!(
            problemas(&proyecto(costado, frente, &[cola(0.125, 4, 15.0)]))[..],
            [Problema::ColasNoEntran]
        ));
        // Un listón de guatambú encolado a tope por la punta (su veta va a lo largo, en
        // Y; `caja` deja el largo en el X local) contra la cara de una tabla parada.
        let maciza = |mut p: Pieza| {
            p.material = IdMaterial::from("guatambu_blanco");
            p
        };
        let a = maciza(caja(1, [0.0, 0.0, 0.0], [600.0, 22.0, 200.0]));
        let b = maciza(caja(2, [300.0, 22.0, 0.0], [45.0, 400.0, 22.0]));
        assert!(matches!(
            problemas(&proyecto(a, b, &[Parametros::Encolado]))[..],
            [Problema::EncoladoTesta]
        ));
    }

    #[test]
    fn union_suelta() {
        let lejos = caja(2, [100.0, 0.0, 300.0], [564.0, 400.0, 18.0]);
        let p = proyecto(lateral(), lejos, &[tarugos(8.0, 12.0)]);
        assert_eq!(problemas(&p), [Problema::UnionSuelta]);
    }

    #[test]
    fn segmentos_que_se_cruzan() {
        // Dos segmentos en cruz a 3 de distancia, y dos paralelos a 5.
        let d = distancia_entre_segmentos(
            DVec3::new(-1.0, 0.0, 0.0),
            DVec3::new(1.0, 0.0, 0.0),
            DVec3::new(0.0, -1.0, 3.0),
            DVec3::new(0.0, 1.0, 3.0),
        );
        assert!(cerca(d, 3.0));
        let d = distancia_entre_segmentos(
            DVec3::ZERO,
            DVec3::X,
            DVec3::new(0.5, 5.0, 0.0),
            DVec3::new(3.0, 5.0, 0.0),
        );
        assert!(cerca(d, 5.0));
    }
}
