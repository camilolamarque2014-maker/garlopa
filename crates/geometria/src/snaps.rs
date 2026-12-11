//! Snaps e inferencias, como en SketchUp: a qué punto "se pega" el mouse.
//!
//! Orden de prioridad:
//! 1. puntos: punto final (esquina) > punto medio de arista y cruce de una guía con una
//!    arista o con otra guía > centro de la cara apuntada;
//! 2. inferencias desde el punto de partida: sobre un eje (rojo, verde, azul) o paralelo a
//!    una arista de referencia;
//! 3. en arista o en guía;
//! 4. en cara;
//! 5. en el piso (z = 0).
//!
//! Todo se compara en la pantalla (tolerancia en puntos de la interfaz), así el snap se
//! siente igual con cualquier zoom. Un punto tapado por una pieza no cuenta.

use glam::{DVec2, DVec3};
use nucleo::{IdPieza, Pieza};

use crate::picking::{MallasPiezas, Rayo, pieza_bajo_rayo};
use crate::pieza::{Cara, aristas, esquinas_de_cara};

/// Qué encontró el snap. El orden de las variantes no importa; la prioridad está en
/// [`buscar`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TipoSnap {
    PuntoFinal,
    PuntoMedio,
    CentroCara,
    /// Sobre el eje `0` = X (rojo), `1` = Y (verde), `2` = Z (azul), desde el punto de partida.
    EnEje(usize),
    /// Paralelo a la arista de referencia, desde el punto de partida.
    Paralelo,
    EnArista,
    /// Sobre una guía de la Cinta métrica.
    EnGuia,
    /// Donde una guía cruza una arista u otra guía.
    Cruce,
    EnCara,
    EnPiso,
}

impl TipoSnap {
    /// Los snaps a un punto fijo (que no se deslizan con el mouse).
    pub fn es_punto(self) -> bool {
        matches!(
            self,
            TipoSnap::PuntoFinal | TipoSnap::PuntoMedio | TipoSnap::CentroCara | TipoSnap::Cruce
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub punto: DVec3,
    pub tipo: TipoSnap,
    /// La pieza donde cayó el snap, si cayó sobre una.
    pub pieza: Option<IdPieza>,
    /// La cara apuntada (de `pieza`), si la hay.
    pub cara: Option<Cara>,
    /// Normal de la cara apuntada, o +Z sobre el piso.
    pub normal: Option<DVec3>,
    /// La arista donde cayó, si cayó sobre una (punto final, punto medio o en arista). En
    /// una guía, dos puntos de la guía.
    pub arista: Option<(DVec3, DVec3)>,
}

/// Lo que hace falta para buscar un snap.
pub struct Consulta<'a> {
    /// Rayo bajo el puntero.
    pub rayo: Rayo,
    /// Puntero en la pantalla.
    pub puntero: DVec2,
    /// Lleva un punto del modelo a la pantalla (`None` si está detrás de la cámara).
    pub proyectar: &'a dyn Fn(DVec3) -> Option<DVec2>,
    /// Distancia en la pantalla para que un punto o una línea "atrape" al puntero.
    pub tolerancia: f64,
    /// Punto de partida (punto base al mover, primera esquina…), para inferir ejes.
    pub desde: Option<DVec3>,
    /// Dirección de una arista que el usuario señaló antes, para inferir paralelas.
    pub referencia: Option<DVec3>,
    /// Guías: un punto y la dirección (de largo 1) de cada una.
    pub guias: &'a [(DVec3, DVec3)],
    /// Vértices de las referencias importadas (mallas para calcar): cuentan como puntos
    /// finales.
    pub vertices: &'a [DVec3],
}

/// Una candidata a snap: tipo, distancia en pantalla, punto y arista.
struct Candidata {
    rango: u8,
    pantalla: f64,
    punto: DVec3,
    tipo: TipoSnap,
    pieza: Option<IdPieza>,
    arista: Option<(DVec3, DVec3)>,
}

/// Busca el snap bajo el puntero entre las piezas dadas (normalmente, las visibles que no se
/// están moviendo). `None` si el puntero no toca ninguna pieza ni el piso y no hay
/// inferencia.
pub fn buscar<'a, I>(c: &Consulta, piezas: I) -> Option<Snap>
where
    I: IntoIterator<Item = &'a Pieza>,
    I::IntoIter: Clone,
{
    let piezas = piezas.into_iter();
    // Los snaps son de las cajas de las piezas (caras, aristas y vértices): se buscan con
    // las cajas, sin los cortes.
    let cajas = MallasPiezas::new();
    let impacto = pieza_bajo_rayo(&c.rayo, piezas.clone(), &cajas);
    // Un punto cuenta si ninguna pieza lo tapa: se tira un rayo paralelo al del puntero que
    // termina en el punto (a menos de 10 puntos de la pantalla, la diferencia con el rayo
    // desde el ojo no importa). Solo se hace con los puntos cerca del puntero.
    let visible = |p: DVec3| {
        let t = (p - c.rayo.origen).dot(c.rayo.direccion);
        if t < 0.0 {
            return false;
        }
        let rayo = Rayo::nuevo(p - c.rayo.direccion * t, c.rayo.direccion);
        pieza_bajo_rayo(&rayo, piezas.clone(), &cajas).is_none_or(|(_, i)| i.distancia >= t - 0.5)
    };
    let en_pantalla = |p: DVec3| {
        (c.proyectar)(p)
            .map(|q| q.distance(c.puntero))
            .filter(|d| *d <= c.tolerancia)
    };

    let mut mejor: Option<Candidata> = None;
    let mut proponer = |cand: Candidata| {
        let gana = match &mejor {
            None => true,
            Some(m) => (cand.rango, cand.pantalla) < (m.rango, m.pantalla),
        };
        if gana {
            mejor = Some(cand);
        }
    };

    // 1. Puntos.
    for p in piezas.clone() {
        for (a, b) in aristas(p) {
            for (punto, tipo, rango) in [
                (a, TipoSnap::PuntoFinal, 0),
                (b, TipoSnap::PuntoFinal, 0),
                ((a + b) * 0.5, TipoSnap::PuntoMedio, 1),
            ] {
                if let Some(d) = en_pantalla(punto).filter(|_| visible(punto)) {
                    proponer(Candidata {
                        rango,
                        pantalla: d,
                        punto,
                        tipo,
                        pieza: Some(p.id),
                        arista: Some((a, b)),
                    });
                }
            }
        }
    }
    for &punto in c.vertices {
        if let Some(d) = en_pantalla(punto).filter(|_| visible(punto)) {
            proponer(Candidata {
                rango: 0,
                pantalla: d,
                punto,
                tipo: TipoSnap::PuntoFinal,
                pieza: None,
                arista: None,
            });
        }
    }
    if let Some((id, imp)) = impacto
        && let Some(p) = piezas.clone().find(|p| p.id == id)
    {
        let e = esquinas_de_cara(p, imp.cara);
        let centro = (e[0] + e[1] + e[2] + e[3]) * 0.25;
        if let Some(d) = en_pantalla(centro) {
            proponer(Candidata {
                rango: 2,
                pantalla: d,
                punto: centro,
                tipo: TipoSnap::CentroCara,
                pieza: Some(id),
                arista: None,
            });
        }
    }

    // Cruces de las guías con las aristas y entre ellas.
    for (k, &(g, u)) in c.guias.iter().enumerate() {
        let aristas_piezas = piezas
            .clone()
            .flat_map(|p| aristas(p).map(move |a| (p.id, a)));
        for (id, (a, b)) in aristas_piezas {
            if let Some((_, t, punto)) = cruce(g, u, a, b - a)
                && (0.0..=1.0).contains(&t)
                && let Some(d) = en_pantalla(punto).filter(|_| visible(punto))
            {
                proponer(Candidata {
                    rango: 1,
                    pantalla: d,
                    punto,
                    tipo: TipoSnap::Cruce,
                    pieza: Some(id),
                    arista: Some((a, b)),
                });
            }
        }
        for &(h, v) in &c.guias[k + 1..] {
            if let Some((_, _, punto)) = cruce(g, u, h, v)
                && let Some(d) = en_pantalla(punto).filter(|_| visible(punto))
            {
                proponer(Candidata {
                    rango: 1,
                    pantalla: d,
                    punto,
                    tipo: TipoSnap::Cruce,
                    pieza: None,
                    arista: Some((g, g + u)),
                });
            }
        }
    }

    // 2. Inferencias desde el punto de partida.
    if let Some(desde) = c.desde {
        let mut direcciones: Vec<(DVec3, TipoSnap)> = (0..3)
            .map(|i| (DVec3::AXES[i], TipoSnap::EnEje(i)))
            .collect();
        if let Some(r) = c.referencia.and_then(|r| r.try_normalize())
            && DVec3::AXES.iter().all(|e| e.dot(r).abs() < 0.9999)
        {
            direcciones.push((r, TipoSnap::Paralelo));
        }
        for (eje, tipo) in direcciones {
            let Some(s) = c.rayo.parametro_mas_cercano_en_recta(desde, eje) else {
                continue;
            };
            let punto = desde + eje * s;
            if let Some(d) = en_pantalla(punto) {
                proponer(Candidata {
                    rango: 3,
                    pantalla: d,
                    punto,
                    tipo,
                    pieza: None,
                    arista: None,
                });
            }
        }
    }

    // 3. En arista.
    for p in piezas.clone() {
        for (a, b) in aristas(p) {
            let s = c
                .rayo
                .parametro_mas_cercano_en_recta(a, b - a)
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            let punto = a + (b - a) * s;
            if let Some(d) = en_pantalla(punto).filter(|_| visible(punto)) {
                proponer(Candidata {
                    rango: 4,
                    pantalla: d,
                    punto,
                    tipo: TipoSnap::EnArista,
                    pieza: Some(p.id),
                    arista: Some((a, b)),
                });
            }
        }
    }

    // En guía (con el mismo rango que en arista).
    for &(g, u) in c.guias {
        let Some(s) = c.rayo.parametro_mas_cercano_en_recta(g, u) else {
            continue;
        };
        let punto = g + u * s;
        if let Some(d) = en_pantalla(punto).filter(|_| visible(punto)) {
            proponer(Candidata {
                rango: 4,
                pantalla: d,
                punto,
                tipo: TipoSnap::EnGuia,
                pieza: None,
                arista: Some((g, g + u)),
            });
        }
    }

    let cara_de = |id: IdPieza| impacto.filter(|(i, _)| *i == id).map(|(_, imp)| imp);
    if let Some(m) = mejor {
        let imp = m.pieza.and_then(cara_de);
        return Some(Snap {
            punto: m.punto,
            tipo: m.tipo,
            pieza: m.pieza,
            cara: imp.map(|i| i.cara),
            normal: imp.map(|i| i.normal),
            arista: m.arista,
        });
    }

    // 4. En cara.
    if let Some((id, imp)) = impacto {
        return Some(Snap {
            punto: imp.punto,
            tipo: TipoSnap::EnCara,
            pieza: Some(id),
            cara: Some(imp.cara),
            normal: Some(imp.normal),
            arista: None,
        });
    }

    // 5. En el piso.
    c.rayo
        .cortar_plano(DVec3::ZERO, DVec3::Z)
        .map(|punto| Snap {
            punto,
            tipo: TipoSnap::EnPiso,
            pieza: None,
            cara: None,
            normal: Some(DVec3::Z),
            arista: None,
        })
}

/// Donde se cruzan las rectas `p + s·u` y `q + t·v`: `(s, t, punto)`. `None` si son
/// paralelas o se cruzan sin tocarse (a más de una centésima de milímetro).
fn cruce(p: DVec3, u: DVec3, q: DVec3, v: DVec3) -> Option<(f64, f64, DVec3)> {
    let w = p - q;
    let (a, b, c) = (u.dot(u), u.dot(v), v.dot(v));
    let (d, e) = (u.dot(w), v.dot(w));
    let den = a * c - b * b;
    if den <= 1e-12 * a * c {
        return None;
    }
    let s = (b * e - c * d) / den;
    let t = (a * e - b * d) / den;
    let (x, y) = (p + u * s, q + v * t);
    (x.distance(y) < 0.01).then_some((s, t, x))
}

#[cfg(test)]
mod tests {
    use nucleo::IdMaterial;

    use super::*;

    // Vista desde arriba, un punto de pantalla por milímetro: la pantalla (x, y) es el
    // modelo (x, y). El rayo baja desde z = 1000.
    fn proyectar(p: DVec3) -> Option<DVec2> {
        Some(DVec2::new(p.x, p.y))
    }

    fn consulta(x: f64, y: f64, desde: Option<DVec3>) -> Consulta<'static> {
        Consulta {
            rayo: Rayo::nuevo(DVec3::new(x, y, 1000.0), DVec3::NEG_Z),
            puntero: DVec2::new(x, y),
            proyectar: &proyectar,
            tolerancia: 10.0,
            desde,
            referencia: None,
            guias: &[],
            vertices: &[],
        }
    }

    /// Un vértice de una referencia a 2,8 mm del puntero (en pantalla) atrapa como punto
    /// final, aunque no haya piezas; a 20 mm, no (la tolerancia es 10).
    #[test]
    fn vertice_de_referencia() {
        let vertices = [DVec3::new(100.0, 100.0, 0.0)];
        let mut c = consulta(102.0, 98.0, None);
        c.vertices = &vertices;
        let s = buscar(&c, std::iter::empty::<&Pieza>()).unwrap_or_else(|| panic!("snap"));
        assert_eq!((s.tipo, s.punto), (TipoSnap::PuntoFinal, vertices[0]));
        let mut c = consulta(120.0, 100.0, None);
        c.vertices = &vertices;
        let s = buscar(&c, std::iter::empty::<&Pieza>());
        assert!(s.is_none_or(|s| s.tipo != TipoSnap::PuntoFinal));
    }

    fn tabla() -> Pieza {
        // 600 × 400 × 18, apoyada en el piso con una esquina en el origen.
        Pieza::desde_caja(
            IdPieza(1),
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    fn snap(c: &Consulta, piezas: &[Pieza]) -> Snap {
        buscar(c, piezas).unwrap_or_else(|| panic!("tiene que haber snap"))
    }

    #[test]
    fn cerca_de_una_esquina_se_pega_a_la_esquina_de_arriba() {
        let piezas = [tabla()];
        // A 4 mm de la esquina (600, 400): la de arriba (z = 18) es la visible.
        let s = snap(&consulta(597.0, 397.0, None), &piezas);
        assert_eq!(s.tipo, TipoSnap::PuntoFinal);
        assert_eq!(s.punto, DVec3::new(600.0, 400.0, 18.0));
    }

    #[test]
    fn la_esquina_de_abajo_esta_tapada() {
        // Vista desde abajo de la tabla no hay: desde arriba, la esquina (600, 400, 0) queda
        // detrás de la cara superior, así que gana la de z = 18 aunque estén en el mismo
        // punto de la pantalla.
        let piezas = [tabla()];
        let s = snap(&consulta(600.0, 400.0, None), &piezas);
        assert_eq!(s.punto.z, 18.0);
    }

    #[test]
    fn punto_medio_de_una_arista() {
        let piezas = [tabla()];
        let s = snap(&consulta(302.0, 3.0, None), &piezas);
        assert_eq!(s.tipo, TipoSnap::PuntoMedio);
        assert_eq!(s.punto, DVec3::new(300.0, 0.0, 18.0));
    }

    #[test]
    fn en_arista_lejos_de_los_puntos() {
        let piezas = [tabla()];
        let s = snap(&consulta(150.0, 396.0, None), &piezas);
        assert_eq!(s.tipo, TipoSnap::EnArista);
        assert_eq!(s.punto, DVec3::new(150.0, 400.0, 18.0));
    }

    #[test]
    fn centro_de_cara_y_en_cara() {
        let piezas = [tabla()];
        let s = snap(&consulta(305.0, 196.0, None), &piezas);
        assert_eq!(s.tipo, TipoSnap::CentroCara);
        assert_eq!(s.punto, DVec3::new(300.0, 200.0, 18.0));
        let s = snap(&consulta(100.0, 100.0, None), &piezas);
        assert_eq!(s.tipo, TipoSnap::EnCara);
        assert_eq!(s.punto, DVec3::new(100.0, 100.0, 18.0));
        assert_eq!(s.normal, Some(DVec3::Z));
        assert_eq!(s.pieza, Some(IdPieza(1)));
    }

    #[test]
    fn en_el_piso_si_no_hay_piezas() {
        let s = snap(&consulta(1000.0, 1000.0, None), &[]);
        assert_eq!(s.tipo, TipoSnap::EnPiso);
        assert_eq!(s.punto, DVec3::new(1000.0, 1000.0, 0.0));
    }

    #[test]
    fn sobre_el_eje_rojo_desde_el_punto_de_partida() {
        // Desde (1000, 1000, 0), el puntero está 5 mm al costado del eje X: se pega al eje.
        let desde = DVec3::new(1000.0, 1000.0, 0.0);
        let s = snap(&consulta(1400.0, 1005.0, Some(desde)), &[]);
        assert_eq!(s.tipo, TipoSnap::EnEje(0));
        assert!((s.punto - DVec3::new(1400.0, 1000.0, 0.0)).length() < 1e-9);
        // Lejos del eje: queda en el piso.
        let s = snap(&consulta(1400.0, 1300.0, Some(desde)), &[]);
        assert_eq!(s.tipo, TipoSnap::EnPiso);
    }

    #[test]
    fn un_punto_gana_sobre_el_eje() {
        let piezas = [tabla()];
        let desde = DVec3::new(-500.0, 400.0, 18.0);
        let s = snap(&consulta(598.0, 401.0, Some(desde)), &piezas);
        assert_eq!(s.tipo, TipoSnap::PuntoFinal);
    }

    #[test]
    fn paralelo_a_una_arista_de_referencia() {
        let desde = DVec3::new(0.0, 0.0, 0.0);
        let mut c = consulta(303.0, 297.0, Some(desde));
        c.referencia = Some(DVec3::new(1.0, 1.0, 0.0));
        let s = snap(&c, &[]);
        assert_eq!(s.tipo, TipoSnap::Paralelo);
        assert!((s.punto - DVec3::new(300.0, 300.0, 0.0)).length() < 1e-9);
    }

    #[test]
    fn cruce_de_una_guia_con_una_arista_y_en_guia() {
        // Guía a lo largo de Y que pasa por x = 250, a la altura de la cara de arriba de la
        // tabla: cruza la arista de adelante (y = 0, z = 18) en (250, 0, 18).
        let piezas = [tabla()];
        let guias = [(DVec3::new(250.0, -100.0, 18.0), DVec3::Y)];
        let mut c = consulta(253.0, 2.0, None);
        c.guias = &guias;
        let s = snap(&c, &piezas);
        assert_eq!(s.tipo, TipoSnap::Cruce);
        assert!((s.punto - DVec3::new(250.0, 0.0, 18.0)).length() < 1e-9);
        // Lejos de las aristas, sobre la guía.
        let mut c = consulta(254.0, 150.0, None);
        c.guias = &guias;
        let s = snap(&c, &piezas);
        assert_eq!(s.tipo, TipoSnap::EnGuia);
        assert!((s.punto - DVec3::new(250.0, 150.0, 18.0)).length() < 1e-9);
    }

    #[test]
    fn cruce_de_dos_guias() {
        // Dos guías en el piso que se cruzan en (1000, 2000, 0).
        let guias = [
            (DVec3::new(0.0, 2000.0, 0.0), DVec3::X),
            (DVec3::new(1000.0, 0.0, 0.0), DVec3::Y),
        ];
        let mut c = consulta(1004.0, 1997.0, None);
        c.guias = &guias;
        let s = snap(&c, &[]);
        assert_eq!(s.tipo, TipoSnap::Cruce);
        assert!((s.punto - DVec3::new(1000.0, 2000.0, 0.0)).length() < 1e-9);
        // Dos rectas que no se tocan no se cruzan.
        assert!(cruce(DVec3::ZERO, DVec3::X, DVec3::new(0.0, 0.0, 5.0), DVec3::Y).is_none());
    }
}
