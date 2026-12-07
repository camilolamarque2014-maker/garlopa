//! Las formas de los herrajes (tarugos, tornillos, bisagras, correderas, tacos) como
//! triángulos en coordenadas del modelo. Las usan el visor 3D y la exportación a STL y OBJ,
//! así se ven igual en los dos lados.
//!
//! Son formas simples, para ubicar el herraje y ver que no choque: no son el modelo del
//! fabricante.

use std::f64::consts::TAU;

use glam::DVec3;
use nucleo::union::{Herraje, TipoHerraje};
use nucleo::{Pieza, TipoTirador, Tirador};

/// Lados de los cilindros de los herrajes (son chicos: con 12 alcanza).
pub const LADOS: u32 = 12;

// Proporciones del dibujo de bisagras y correderas. Son para que se reconozcan en el
// visor, no medidas de fabricante: lo que importa para el taller (la cazoleta, los
// agujeros, el largo y la luz de la corredera) sale de los datos.
/// Espesor de la chapa del ala de la cazoleta (mm).
const CHAPA: f64 = 1.5;
/// Ancho del brazo de la bisagra, respecto del diámetro de la cazoleta.
const ANCHO_BRAZO: f64 = 0.45;
/// Espesor del brazo, respecto del diámetro de los agujeros de la base.
const ESPESOR_BRAZO: f64 = 1.6;
/// Ala de la cazoleta, respecto del diámetro de la cazoleta (a lo largo y a lo ancho).
const ALA_CAZOLETA: [f64; 2] = [1.55, 1.0];
/// Base de la bisagra: largo (además de la separación), ancho y alto, respecto del
/// diámetro de sus agujeros.
const BASE_BISAGRA: [f64; 3] = [3.0, 3.0, 2.0];
/// Corredera telescópica, en fracciones de su espesor (del lateral al cajón) y de su alto:
/// riel fijo en C (alma y alas), riel del medio y riel del cajón.
const ALMA_FIJO: f64 = 0.2;
const ALAS_FIJO: [f64; 2] = [0.55, 0.15];
const RIEL_MEDIO: [f64; 3] = [0.25, 0.55, 0.6];
const RIEL_CAJON: [f64; 3] = [0.6, 1.0, 0.8];

/// A qué pieza va pegada cada parte de un herraje, para moverla con ella cuando se abre
/// una puerta o un cajón.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lado {
    /// En el cuerpo (el lateral), o el herraje entero si no se mueve.
    Fijo,
    /// El riel del medio de una corredera: sale la mitad que el cajón.
    Medio,
    /// En la puerta o el cajón.
    Movil,
    /// El brazo de una bisagra: va de la cazoleta (en la puerta) a la base (en el
    /// lateral). Con la puerta abierta se rearma con [`brazo_movido`].
    Brazo,
}

/// De qué es el herraje, para elegir el color con que se ve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Clase {
    /// Tarugos y tacos.
    Madera,
    /// Tornillos, pernos, bisagras y correderas.
    Metal,
    /// La excéntrica (minifix), de zamak.
    Excentrica,
}

pub fn clase(t: &TipoHerraje) -> Clase {
    match t {
        TipoHerraje::Tarugo { .. } | TipoHerraje::Taco { .. } => Clase::Madera,
        TipoHerraje::Excentrica { .. } => Clase::Excentrica,
        TipoHerraje::Tornillo { .. }
        | TipoHerraje::Perno { .. }
        | TipoHerraje::Cazoleta { .. }
        | TipoHerraje::Corredera { .. } => Clase::Metal,
    }
}

/// Los triángulos del herraje, mirando hacia afuera. Vacío si el eje no tiene largo.
pub fn triangulos(h: &Herraje) -> Vec<[DVec3; 3]> {
    partes(h).into_iter().flat_map(|(_, t)| t).collect()
}

/// Los triángulos del herraje por partes, según a qué pieza van pegadas.
pub fn partes(h: &Herraje) -> Vec<(Lado, Vec<[DVec3; 3]>)> {
    let mut t = Vec::new();
    let inicio = h.inicio;
    let eje = h.eje.normalize_or_zero();
    if eje == DVec3::ZERO {
        return Vec::new();
    }
    match h.tipo {
        TipoHerraje::Tarugo { diametro, largo } | TipoHerraje::Perno { diametro, largo } => {
            let r = diametro / 2.0;
            cilindro(&mut t, inicio, eje, r, r, largo);
        }
        TipoHerraje::Tornillo {
            diametro,
            largo,
            cabeza,
        } => {
            let r = diametro / 2.0;
            let rc = cabeza / 2.0;
            // Cabeza fresada de 90°: baja tanto como se achica el radio.
            let alto_cabeza = if rc > r { (rc - r).min(largo) } else { 0.0 };
            if alto_cabeza > 0.0 {
                cilindro(&mut t, inicio, eje, rc, r, alto_cabeza);
            }
            let resto = largo - alto_cabeza;
            if resto > 0.0 {
                cilindro(&mut t, inicio + eje * alto_cabeza, eje, r, r, resto);
            }
        }
        TipoHerraje::Excentrica { diametro, alto } => {
            let r = diametro / 2.0;
            cilindro(&mut t, inicio, eje, r, r, alto);
        }
        TipoHerraje::Cazoleta { .. } => return bisagra(h),
        TipoHerraje::Corredera {
            largo,
            alto,
            espesor,
            arriba,
            costado,
        } => return corredera(inicio, eje * largo, arriba * alto, costado * espesor),
        TipoHerraje::Taco { cara, hondo } => prisma(&mut t, cara, hondo),
    }
    vec![(Lado::Fijo, t)]
}

/// Los ejes y medidas de una bisagra de cazoleta, para armar sus partes.
struct Bisagra {
    cazoleta: DVec3,
    /// Entra en la puerta desde su cara de atrás.
    eje: DVec3,
    diametro: f64,
    alto: f64,
    brazo: DVec3,
    /// A lo largo del canto de la puerta.
    u: DVec3,
    /// Del lateral hacia adentro del mueble (hacia la cazoleta).
    w: DVec3,
    separacion: f64,
    /// Diámetro de los agujeros de la base (de él salen las proporciones de la base).
    db: f64,
}

impl Bisagra {
    fn de(h: &Herraje) -> Option<Self> {
        let TipoHerraje::Cazoleta {
            diametro,
            alto,
            brazo,
            vertical,
            separacion,
            diametro_base,
        } = h.tipo
        else {
            return None;
        };
        let eje = h.eje.normalize_or_zero();
        if eje == DVec3::ZERO {
            return None;
        }
        let mut u = (vertical - eje * vertical.dot(eje)).normalize_or_zero();
        if u == DVec3::ZERO {
            u = eje.any_orthonormal_vector();
        }
        let mut w = u.cross(eje);
        if w.dot(h.inicio - brazo) < 0.0 {
            w = -w;
        }
        Some(Self {
            cazoleta: h.inicio,
            eje,
            diametro,
            alto,
            brazo,
            u,
            w,
            separacion: separacion.max(0.0),
            db: diametro_base.max(1.0),
        })
    }

    /// Alto de la base sobre el lateral.
    fn alto_base(&self) -> f64 {
        BASE_BISAGRA[2] * self.db
    }

    fn grueso_brazo(&self) -> f64 {
        ESPESOR_BRAZO * self.db
    }

    /// Dónde arranca el brazo: sobre el ala de la cazoleta.
    fn desde(&self) -> DVec3 {
        self.cazoleta - self.eje * (CHAPA + self.grueso_brazo() / 2.0)
    }

    /// Dónde termina el brazo: sobre la base.
    fn hasta(&self) -> DVec3 {
        self.brazo + self.w * (self.alto_base() + self.grueso_brazo() / 2.0)
    }

    fn puerta(&self) -> Vec<[DVec3; 3]> {
        let mut t = Vec::new();
        let r = self.diametro / 2.0;
        cilindro(&mut t, self.cazoleta, self.eje, r, r, self.alto);
        let [ala_u, ala_w] = ALA_CAZOLETA.map(|k| k * self.diametro);
        let afuera = -self.eje;
        caja_centrada(
            &mut t,
            self.cazoleta + afuera * (CHAPA / 2.0),
            [self.u * ala_u, self.w * ala_w, afuera * CHAPA],
        );
        t
    }

    fn lateral(&self) -> Vec<[DVec3; 3]> {
        let mut t = Vec::new();
        let [bu, bw, _] = BASE_BISAGRA.map(|k| k * self.db);
        let ba = self.alto_base();
        caja_centrada(
            &mut t,
            self.brazo + self.w * (ba / 2.0),
            [self.u * (self.separacion + bu), -self.eje * bw, self.w * ba],
        );
        t
    }

    /// El brazo, de `desde` a `hasta`, con `u` a lo ancho.
    fn brazo_entre(&self, desde: DVec3, hasta: DVec3, u: DVec3) -> Vec<[DVec3; 3]> {
        let mut t = Vec::new();
        let largo = hasta - desde;
        let n = u.cross(largo).normalize_or_zero();
        if largo.length() > 1e-6 && n != DVec3::ZERO {
            caja_centrada(
                &mut t,
                (desde + hasta) / 2.0,
                [
                    largo,
                    u * (ANCHO_BRAZO * self.diametro),
                    n * self.grueso_brazo(),
                ],
            );
        }
        t
    }
}

/// Bisagra de cazoleta: en la puerta, la cazoleta con su ala; en el lateral, la base; y el
/// brazo entre las dos.
fn bisagra(h: &Herraje) -> Vec<(Lado, Vec<[DVec3; 3]>)> {
    let Some(b) = Bisagra::de(h) else {
        return Vec::new();
    };
    vec![
        (Lado::Movil, b.puerta()),
        (Lado::Fijo, b.lateral()),
        (Lado::Brazo, b.brazo_entre(b.desde(), b.hasta(), b.u)),
    ]
}

/// El brazo de una bisagra con la puerta movida por `mover`: de la cazoleta movida a la
/// base, que no se mueve. Vacío si el herraje no es una bisagra.
pub fn brazo_movido(h: &Herraje, mover: &dyn Fn(DVec3) -> DVec3) -> Vec<[DVec3; 3]> {
    let Some(b) = Bisagra::de(h) else {
        return Vec::new();
    };
    let desde = mover(b.desde());
    let u = (mover(b.desde() + b.u) - desde).normalize_or(b.u);
    b.brazo_entre(desde, b.hasta(), u)
}

/// Corredera telescópica de tres rieles, desde `inicio` (la esquina de adelante, abajo,
/// contra el lateral): `largo` hacia el fondo, `alto` hacia arriba y `espesor` del lateral
/// al cajón. El riel fijo es una C abierta hacia el cajón; el del medio y el del cajón,
/// barras más bajas.
fn corredera(
    inicio: DVec3,
    largo: DVec3,
    alto: DVec3,
    espesor: DVec3,
) -> Vec<(Lado, Vec<[DVec3; 3]>)> {
    // Una barra a lo largo, entre dos fracciones del espesor y con una fracción del alto,
    // centrada en el alto.
    let barra =
        |t: &mut Vec<[DVec3; 3]>, desde: f64, hasta: f64, fraccion_alto: f64, abajo: f64| {
            caja(
                t,
                inicio + espesor * desde + alto * abajo,
                [largo, alto * fraccion_alto, espesor * (hasta - desde)],
            );
        };
    let mut fijo = Vec::new();
    barra(&mut fijo, 0.0, ALMA_FIJO, 1.0, 0.0);
    let [hondo, ala] = ALAS_FIJO;
    barra(&mut fijo, ALMA_FIJO, hondo, ala, 0.0);
    barra(&mut fijo, ALMA_FIJO, hondo, ala, 1.0 - ala);
    let mut medio = Vec::new();
    let [desde, hasta, h] = RIEL_MEDIO;
    barra(&mut medio, desde, hasta, h, (1.0 - h) / 2.0);
    let mut cajon = Vec::new();
    let [desde, hasta, h] = RIEL_CAJON;
    barra(&mut cajon, desde, hasta, h, (1.0 - h) / 2.0);
    vec![
        (Lado::Fijo, fijo),
        (Lado::Medio, medio),
        (Lado::Movil, cajon),
    ]
}

/// Los triángulos de un tirador sobre su pieza (en el modelo), mirando hacia afuera. Forma
/// simple para ver dónde está y con qué choca:
/// - barra: dos patas desde la cara y la barra arriba, a `sobresale` de la cara;
/// - pomo: un tronco de cono que se ensancha hasta el diámetro;
/// - perfil: una caja de largo × diámetro × sobresale.
pub fn triangulos_tirador(tirador: &Tirador, pieza: &Pieza) -> Vec<[DVec3; 3]> {
    let mut t = Vec::new();
    let r = pieza.transformacion.rotacion;
    let n = (r * tirador.normal).normalize_or_zero();
    let d = (r * tirador.direccion).normalize_or_zero();
    if n == DVec3::ZERO || d == DVec3::ZERO {
        return t;
    }
    let c = pieza.transformacion.aplicar(tirador.centro);
    let radio = tirador.diametro / 2.0;
    let (largo, sobresale) = (tirador.largo, tirador.sobresale);
    match tirador.tipo {
        TipoTirador::Barra => {
            let pata = (sobresale - tirador.diametro).max(0.0);
            if pata > 0.0 {
                for s in [-0.5, 0.5] {
                    let base = c + d * (s * tirador.entre_agujeros);
                    cilindro(&mut t, base, n, radio, radio, pata);
                }
            }
            let inicio = c + n * (sobresale - radio) - d * (largo / 2.0);
            cilindro(&mut t, inicio, d, radio, radio, largo);
        }
        TipoTirador::Pomo => cilindro(&mut t, c, n, radio / 2.0, radio, sobresale),
        TipoTirador::Perfil => {
            let w = n.cross(d);
            caja(
                &mut t,
                c - d * (largo / 2.0) - w * radio,
                [d * largo, w * tirador.diametro, n * sobresale],
            );
        }
    }
    t
}

/// Un prisma (lengüeta, galleta, estaquilla): la cara de cuatro puntos (un triángulo
/// repite uno) y la misma corrida `hondo`, con los costados.
fn prisma(t: &mut Vec<[DVec3; 3]>, cara: [DVec3; 4], hondo: DVec3) {
    let otra = cara.map(|p| p + hondo);
    let centro = (cara.iter().sum::<DVec3>() + otra.iter().sum::<DVec3>()) / 8.0;
    let mut quads = vec![cara, otra];
    for i in 0..4 {
        let j = (i + 1) % 4;
        quads.push([cara[i], cara[j], otra[j], otra[i]]);
    }
    for q in quads {
        for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            // Los triángulos sin superficie (por el vértice repetido) no van.
            if n.length_squared() < 1e-8 {
                continue;
            }
            let medio = (tri[0] + tri[1] + tri[2]) / 3.0;
            if n.dot(medio - centro) < 0.0 {
                t.push([tri[0], tri[2], tri[1]]);
            } else {
                t.push(tri);
            }
        }
    }
}

/// Una caja: una esquina y sus tres aristas (en cualquier orden).
fn caja(t: &mut Vec<[DVec3; 3]>, o: DVec3, aristas: [DVec3; 3]) {
    let centro = o + (aristas[0] + aristas[1] + aristas[2]) / 2.0;
    for k in 0..3 {
        let (a, b) = (aristas[(k + 1) % 3], aristas[(k + 2) % 3]);
        for desde in [o, o + aristas[k]] {
            let mut q = [desde, desde + a, desde + a + b, desde + b];
            // Que la cara mire hacia afuera.
            let medio = desde + (a + b) / 2.0;
            if (q[1] - q[0]).cross(q[2] - q[0]).dot(medio - centro) < 0.0 {
                q.reverse();
            }
            t.push([q[0], q[1], q[2]]);
            t.push([q[0], q[2], q[3]]);
        }
    }
}

/// Una caja por su centro y sus tres aristas enteras.
fn caja_centrada(t: &mut Vec<[DVec3; 3]>, centro: DVec3, aristas: [DVec3; 3]) {
    let o = centro - (aristas[0] + aristas[1] + aristas[2]) / 2.0;
    caja(t, o, aristas);
}

/// Cilindro (o tronco de cono), con sus dos tapas.
fn cilindro(
    t: &mut Vec<[DVec3; 3]>,
    base: DVec3,
    eje: DVec3,
    radio_base: f64,
    radio_fin: f64,
    alto: f64,
) {
    // x, y, eje forman una base de mano derecha.
    let x = eje.any_orthonormal_vector();
    let y = eje.cross(x);
    let fin = base + eje * alto;
    let punto = |centro: DVec3, radio: f64, i: u32| {
        let a = TAU * f64::from(i) / f64::from(LADOS);
        centro + (x * a.cos() + y * a.sin()) * radio
    };
    for i in 0..LADOS {
        let (b0, b1) = (punto(base, radio_base, i), punto(base, radio_base, i + 1));
        let (f0, f1) = (punto(fin, radio_fin, i), punto(fin, radio_fin, i + 1));
        // Costado (x, y, eje es mano derecha: el giro va antihorario visto desde la punta).
        t.push([b0, b1, f1]);
        t.push([b0, f1, f0]);
        // Tapas: la de la base mira hacia -eje y la del fin hacia +eje.
        t.push([base, b1, b0]);
        t.push([fin, f0, f1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::IdUnion;

    /// Volumen encerrado por los triángulos (teorema de la divergencia): positivo si las
    /// caras miran hacia afuera.
    fn volumen(t: &[[DVec3; 3]]) -> f64 {
        t.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum()
    }

    fn herraje(tipo: TipoHerraje) -> Herraje {
        Herraje {
            union: IdUnion(1),
            tipo,
            inicio: DVec3::new(10.0, 20.0, 30.0),
            eje: DVec3::NEG_Z,
        }
    }

    #[test]
    fn el_tirador_de_barra_es_cerrado_y_sobresale_lo_que_dice() {
        use nucleo::{IdMaterial, IdPieza, IdTirador};
        // Una tabla acostada; el tirador va en la cara de arriba (normal +Z local).
        let p = Pieza::desde_caja(
            IdPieza(1),
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 200.0, 18.0],
            IdMaterial::from("x"),
        )
        .unwrap_or_else(|| panic!("pieza"));
        let t = Tirador {
            id: IdTirador(1),
            pieza: IdPieza(1),
            modelo: "barra".into(),
            tipo: TipoTirador::Barra,
            entre_agujeros: 128.0,
            largo: 148.0,
            sobresale: 35.0,
            diametro: 12.0,
            centro: DVec3::new(300.0, 100.0, 18.0),
            normal: DVec3::Z,
            direccion: DVec3::X,
        };
        let tri = triangulos_tirador(&t, &p);
        // Tres cilindros cerrados: el volumen es positivo (caras hacia afuera).
        assert!(volumen(&tri) > 0.0);
        let alto = tri.iter().flatten().map(|v| v.z).fold(f64::MIN, f64::max);
        assert!((alto - (18.0 + 35.0)).abs() < 1e-9, "{alto}");
        let ancho = tri.iter().flatten().map(|v| v.x).fold(f64::MIN, f64::max);
        assert!((ancho - (300.0 + 74.0)).abs() < 1e-9);
    }

    #[test]
    fn el_tarugo_es_un_prisma_de_12_lados_cerrado() {
        // Tarugo 8 × 35. Un prisma regular de 12 lados inscripto en r = 4 tiene un área
        // de base 3 r² = 48 mm² (12 triángulos de ½ r² sen 30°). Volumen: 48 × 35 = 1680.
        let t = triangulos(&herraje(TipoHerraje::Tarugo {
            diametro: 8.0,
            largo: 35.0,
        }));
        assert_eq!(t.len(), 4 * LADOS as usize);
        assert!((volumen(&t) - 1680.0).abs() < 1e-6, "{}", volumen(&t));
    }

    #[test]
    fn la_corredera_tiene_tres_rieles_cerrados() {
        // 450 × 35 × 13: cada riel es una caja de 450 de largo, con las caras hacia afuera.
        // Riel fijo: alma 0,2 × 13 por 35 de alto, y dos alas de (0,55 − 0,2) × 13 por
        // 0,15 × 35. Volumen: 450 × (2,6 × 35 + 2 × 4,55 × 5,25) = 450 × 138,775.
        // El eje de la corredera va hacia el fondo del cajón.
        let mut h = herraje(TipoHerraje::Corredera {
            largo: 450.0,
            alto: 35.0,
            espesor: 13.0,
            arriba: DVec3::Z,
            costado: DVec3::NEG_X,
        });
        h.eje = DVec3::Y;
        let p = partes(&h);
        assert_eq!(p.len(), 3);
        for (_, t) in &p {
            assert!(volumen(t) > 0.0);
        }
        let fijo = &p[0];
        assert_eq!(fijo.0, Lado::Fijo);
        assert!(
            (volumen(&fijo.1) - 450.0 * 138.775).abs() < 1e-6,
            "{}",
            volumen(&fijo.1)
        );
        // Nada sale de la caja de la corredera.
        for v in p.iter().flat_map(|(_, t)| t.iter().flatten()) {
            assert!(v.x <= 10.0 + 1e-9 && v.x >= 10.0 - 13.0 - 1e-9, "{v}");
            assert!(v.z >= 30.0 - 1e-9 && v.z <= 30.0 + 35.0 + 1e-9, "{v}");
        }
    }

    #[test]
    fn la_bisagra_tiene_la_cazoleta_en_la_puerta_y_la_base_en_el_lateral() {
        // Puerta en el plano XZ con su cara de atrás en y = 0 (la cazoleta entra hacia −Y);
        // el lateral tiene su cara de adentro en x = 18 y la base va 37 hacia el fondo.
        let mut h = herraje(TipoHerraje::Cazoleta {
            diametro: 35.0,
            alto: 12.0,
            brazo: DVec3::new(18.0, 37.0, 100.0),
            vertical: DVec3::Z,
            separacion: 32.0,
            diametro_base: 5.0,
        });
        h.inicio = DVec3::new(41.5, 0.0, 100.0);
        h.eje = DVec3::NEG_Y;
        let p = partes(&h);
        let puerta = p.iter().find(|(l, _)| *l == Lado::Movil).map(|(_, t)| t);
        let lateral = p.iter().find(|(l, _)| *l == Lado::Fijo).map(|(_, t)| t);
        let (Some(puerta), Some(lateral)) = (puerta, lateral) else {
            panic!("dos partes");
        };
        assert!(volumen(puerta) > 0.0 && volumen(lateral) > 0.0);
        // La cazoleta llega 12 mm adentro de la puerta.
        let hondo = puerta
            .iter()
            .flatten()
            .map(|v| v.y)
            .fold(f64::MAX, f64::min);
        assert!((hondo + 12.0).abs() < 1e-9, "{hondo}");
        // La base no entra en el lateral (x ≥ 18) y mide 32 + 3 × 5 = 47 de alto.
        let xs = lateral.iter().flatten().map(|v| v.x);
        assert!(xs.fold(f64::MAX, f64::min) >= 18.0 - 1e-9);
        let zs: Vec<f64> = lateral.iter().flatten().map(|v| v.z).collect();
        let alto = zs.iter().copied().fold(f64::MIN, f64::max)
            - zs.iter().copied().fold(f64::MAX, f64::min);
        assert!((alto - 47.0).abs() < 1e-9, "{alto}");
        // El brazo termina sobre la base: el centro de su punta está en x = 18 + 10 + 4
        // (la base de 2 × 5 de alto más medio brazo de 1,6 × 5), y sus esquinas a
        // √(7,875² + 4²) ≈ 8,83 de ese centro (medio ancho, 0,45 × 35 / 2, y medio grueso).
        // Con la puerta girada 90° alrededor de su canto, sigue llegando ahí.
        let punta = DVec3::new(32.0, 37.0, 100.0);
        let llega = |t: &[[DVec3; 3]]| {
            t.iter()
                .flatten()
                .map(|v| v.distance(punta))
                .fold(f64::MAX, f64::min)
                < 8.84
        };
        let brazo = p.iter().find(|(l, _)| *l == Lado::Brazo).map(|(_, t)| t);
        assert!(brazo.is_some_and(|t| llega(t)));
        let giro = glam::DQuat::from_rotation_z(-std::f64::consts::FRAC_PI_2);
        let pivote = DVec3::new(0.0, -18.0, 100.0);
        assert!(llega(&brazo_movido(&h, &|v| pivote + giro * (v - pivote))));
    }

    #[test]
    fn un_eje_nulo_no_da_forma() {
        let mut h = herraje(TipoHerraje::Perno {
            diametro: 6.0,
            largo: 30.0,
        });
        h.eje = DVec3::ZERO;
        assert!(triangulos(&h).is_empty());
    }
}
