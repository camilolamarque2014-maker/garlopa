//! La lámina de una pieza: la cara A y los cantos (y la cara B, si tiene mecanizados)
//! desplegados en método E (ver `geometria::caras`), con los mecanizados de cada cara,
//! acotados por coordenadas desde la esquina de abajo a la izquierda de esa cara, una
//! tabla de mecanizados, las notas (cantidad, tapacantos, veta) y el rótulo.

use std::collections::{BTreeMap, HashMap};

use geometria::caras::{Cara, Forma, MecanizadoCara, con_la_principal_arriba};
use glam::DVec2;
use nucleo::dibujo::{Dibujo, Escala};
use nucleo::pieza::Veta;
use nucleo::union::Operacion;
use nucleo::{Medidas, Pieza};

use crate::dxf::caras_a_dibujar;
use crate::lamina::{Alineacion, Lamina, TipoLinea};
use crate::planos::{Acotar, FichaPieza, Medidor, TextosLamina, cota, mm, rotulo};

/// Altura de los textos chicos (nombres de las caras, coordenadas, tabla), en mm.
const ALTO_CHICO: f64 = 2.5;
/// Lugar para las coordenadas al costado de una cara: guía y cifra (mm de papel).
const BANDA_COORDENADAS: f64 = 13.0;
/// Lugar para el nombre de una cara, arriba de ella.
const BANDA_NOMBRE: f64 = 5.0;
/// Separación entre las caras desplegadas, en el papel.
const HUECO: f64 = BANDA_COORDENADAS + BANDA_NOMBRE + 2.0;
/// Alto de un renglón de la tabla y de las notas.
const RENGLON: f64 = 5.0;
/// Anchos de las columnas de la tabla de mecanizados.
const COLUMNAS: [f64; 3] = [22.0, 62.0, 16.0];
/// Distancia de la marca de tapacanto al borde de la cara A (adentro).
const MARCA_TAPACANTO: f64 = 1.0;
/// Dos coordenadas más cerca que esto (mm de la pieza) son la misma.
const MISMA_COORDENADA: f64 = 0.05;

/// La hoja: tamaño, marco y rótulo (lo mismo que la lámina del conjunto).
pub(crate) struct Hoja {
    pub ancho: f64,
    pub alto: f64,
    pub marco_min: DVec2,
    pub marco_max: DVec2,
    pub rotulo: (f64, f64),
}

pub(crate) struct EntradaPieza<'a> {
    pub pieza: &'a Pieza,
    pub operaciones: &'a [Operacion],
    pub ficha: &'a FichaPieza,
    pub textos: &'a TextosLamina,
    pub rotulo: HashMap<String, String>,
}

/// Columnas y filas del despliegue: qué cara va en cada una y su tamaño (mm de la pieza).
struct Despliegue {
    columnas: Vec<(Cara, f64)>,
    filas: Vec<(Cara, f64)>,
}

impl Despliegue {
    fn de(m: &Medidas, caras: &[Cara]) -> Self {
        let esta = |c: Cara| caras.contains(&c);
        let mut columnas = Vec::new();
        if esta(Cara::Ancho2) {
            columnas.push((Cara::Ancho2, m.espesor));
        }
        columnas.push((Cara::A, m.largo));
        columnas.push((Cara::Ancho1, m.espesor));
        if esta(Cara::B) {
            columnas.push((Cara::B, m.largo));
        }
        let mut filas = vec![(Cara::Largo1, m.espesor), (Cara::A, m.ancho)];
        if esta(Cara::Largo2) {
            filas.push((Cara::Largo2, m.espesor));
        }
        Self { columnas, filas }
    }

    /// Lo que ocupa en el papel a escala `s`, sin los márgenes.
    fn tamano(&self, s: f64) -> DVec2 {
        let suma = |v: &[(Cara, f64)]| {
            v.iter().map(|(_, t)| t * s).sum::<f64>() + HUECO * (v.len() as f64 - 1.0)
        };
        DVec2::new(suma(&self.columnas), suma(&self.filas))
    }

    /// La esquina de abajo a la izquierda de cada cara, con la del despliegue en `origen`.
    fn origenes(&self, s: f64, origen: DVec2) -> Vec<(Cara, DVec2)> {
        let mut x = origen.x;
        let mut x_de = Vec::new();
        for (c, t) in &self.columnas {
            x_de.push((*c, x));
            x += t * s + HUECO;
        }
        // Las filas, de arriba hacia abajo.
        let alto = self.tamano(s).y;
        let mut y = origen.y + alto;
        let mut y_de = Vec::new();
        for (c, t) in &self.filas {
            y -= t * s;
            y_de.push((*c, y));
            y -= HUECO;
        }
        let buscar = |v: &[(Cara, f64)], c: Cara| v.iter().find(|(x, _)| *x == c).map(|(_, p)| *p);
        let (Some(xa), Some(ya)) = (buscar(&x_de, Cara::A), buscar(&y_de, Cara::A)) else {
            return Vec::new();
        };
        let mut r = Vec::new();
        for (c, x) in &x_de {
            r.push((*c, DVec2::new(*x, ya)));
        }
        for (c, y) in &y_de {
            if *c != Cara::A {
                r.push((*c, DVec2::new(xa, *y)));
            }
        }
        r
    }
}

/// Arma la lámina de una pieza.
pub(crate) fn armar(e: &EntradaPieza, hoja: &Hoja, dibujo: &Dibujo, medidor: &Medidor) -> Lamina {
    let m = e.pieza.medidas;
    let acotar = Acotar::de(dibujo);
    let (mecanizados, volteada) = con_la_principal_arriba(&m, e.operaciones);
    // Dada vuelta, los cantos cortos se cambian.
    let mut tapacantos = e.ficha.tapacantos;
    if volteada {
        tapacantos.swap(2, 3);
    }
    let mut caras = caras_a_dibujar(&mecanizados);
    for c in [Cara::Largo1, Cara::Ancho1] {
        if !caras.contains(&c) {
            caras.push(c);
        }
    }
    let despliegue = Despliegue::de(&m, &caras);

    let mut l = Lamina {
        ancho: hoja.ancho,
        alto: hoja.alto,
        ..Lamina::default()
    };
    l.rectangulo(hoja.marco_min, hoja.marco_max, TipoLinea::Marco);

    // La tabla y las notas: a la izquierda del rótulo si hay lugar; si no, arriba.
    let filas_tabla = agrupar(&mecanizados, e.textos);
    let ancho_tabla: f64 = COLUMNAS.iter().sum();
    let alto_tabla = RENGLON * (e.ficha.notas.len() + 1 + filas_tabla.len()) as f64 + 1.5;
    let (rotulo_ancho, rotulo_alto) = hoja.rotulo;
    let al_costado = hoja.marco_max.x - hoja.marco_min.x - rotulo_ancho >= ancho_tabla + 10.0;
    let (tabla_en, piso) = if al_costado {
        (
            DVec2::new(hoja.marco_min.x + 5.0, hoja.marco_min.y + 5.0),
            hoja.marco_min.y + rotulo_alto.max(alto_tabla + 10.0),
        )
    } else {
        (
            DVec2::new(
                hoja.marco_max.x - ancho_tabla - 5.0,
                hoja.marco_min.y + rotulo_alto + 5.0,
            ),
            hoja.marco_min.y + rotulo_alto + alto_tabla + 10.0,
        )
    };
    tabla(&mut l, medidor, tabla_en, e.ficha, &filas_tabla, e.textos);

    // Lugar para el despliegue, con los márgenes: coordenadas a la izquierda y abajo,
    // cota del largo arriba, cota del ancho a la derecha.
    let lugar_min = DVec2::new(hoja.marco_min.x, piso);
    let lugar_max = hoja.marco_max;
    let margen_cota = acotar.primera + acotar.texto + acotar.separacion_texto + 3.0;
    let margen_min = DVec2::new(BANDA_COORDENADAS + 5.0, BANDA_COORDENADAS + 5.0);
    let margen_max = DVec2::new(margen_cota, margen_cota + BANDA_NOMBRE);
    let disponible = lugar_max - lugar_min - margen_min - margen_max;
    let fijo = despliegue.tamano(0.0);
    let por_mm = despliegue.tamano(1.0) - fijo;
    let escala = dibujo
        .escala_que_entra(
            por_mm.x,
            por_mm.y,
            (disponible.x - fijo.x, disponible.y - fijo.y),
        )
        .unwrap_or(Escala(0.1));
    let s = escala.0;
    let tam = despliegue.tamano(s);
    let libre = (disponible - tam).max(DVec2::ZERO);
    let origen = lugar_min + margen_min + libre * 0.5;
    let origenes = despliegue.origenes(s, origen);

    for (cara, o) in &origenes {
        let t = cara.tamano(&m) * s;
        l.rectangulo(*o, *o + t, TipoLinea::Visible);
        let nombre = e
            .textos
            .caras
            .get(Cara::TODAS.iter().position(|c| c == cara).unwrap_or(0))
            .cloned()
            .unwrap_or_default();
        l.texto(
            *o + DVec2::new(2.0, t.y + 1.5),
            ALTO_CHICO,
            &nombre,
            Alineacion::AbajoIzquierda,
        );
        let propios: Vec<&MecanizadoCara> =
            mecanizados.iter().filter(|x| x.cara == *cara).collect();
        for mec in &propios {
            dibujar_mecanizado(&mut l, &mec.forma, *o, s);
        }
        coordenadas(&mut l, medidor, *o, s, cara.tamano(&m), &propios);
        if *cara == Cara::A {
            marcas_tapacanto(&mut l, *o, t, tapacantos);
            veta(&mut l, &acotar, *o, t, e.ficha.veta, &e.textos.veta);
        }
    }

    // Cotas generales: el largo arriba del canto L1, el espesor a su derecha y el ancho a
    // la derecha de la última columna.
    let donde = |c: Cara| origenes.iter().find(|(x, _)| *x == c).map(|(_, o)| *o);
    if let (Some(o1), Some(oa)) = (donde(Cara::Largo1), donde(Cara::A)) {
        let (largo, espesor) = (m.largo * s, m.espesor * s);
        let arriba = o1.y + espesor;
        cota(
            &mut l,
            &acotar,
            medidor,
            (DVec2::new(o1.x, arriba), DVec2::new(o1.x + largo, arriba)),
            DVec2::new(0.0, acotar.primera + BANDA_NOMBRE),
            &mm(m.largo),
        );
        cota(
            &mut l,
            &acotar,
            medidor,
            (
                DVec2::new(o1.x + largo, o1.y),
                DVec2::new(o1.x + largo, arriba),
            ),
            DVec2::new(acotar.primera, 0.0),
            &mm(m.espesor),
        );
        if let Some((ultima, _)) = despliegue.columnas.last()
            && let Some(ou) = donde(*ultima)
        {
            let derecha = ou.x + ultima.tamano(&m).x * s;
            cota(
                &mut l,
                &acotar,
                medidor,
                (
                    DVec2::new(derecha, oa.y),
                    DVec2::new(derecha, oa.y + m.ancho * s),
                ),
                DVec2::new(acotar.primera, 0.0),
                &mm(m.ancho),
            );
        }
    }

    let mut valores = e.rotulo.clone();
    valores.insert("escala".into(), escala.texto());
    rotulo(
        &mut l,
        dibujo,
        medidor,
        DVec2::new(hoja.marco_max.x - rotulo_ancho, hoja.marco_min.y),
        hoja.rotulo,
        &valores,
    );
    l
}

fn dibujar_mecanizado(l: &mut Lamina, f: &Forma, o: DVec2, s: f64) {
    let p = |q: DVec2| o + q * s;
    match f {
        Forma::Agujero {
            centro, diametro, ..
        }
        | Forma::Avellanado { centro, diametro } => {
            let radio = diametro * 0.5 * s;
            l.circulo(p(*centro), radio, 24, TipoLinea::Visible);
            // Cruz de ejes, un poco más grande que el agujero.
            let r = radio + 1.5;
            l.trazo(
                p(*centro) - DVec2::X * r,
                p(*centro) + DVec2::X * r,
                TipoLinea::Eje,
            );
            l.trazo(
                p(*centro) - DVec2::Y * r,
                p(*centro) + DVec2::Y * r,
                TipoLinea::Eje,
            );
        }
        Forma::Rectangulo { min, max, .. } => {
            l.rectangulo(p(*min), p(*max), TipoLinea::Visible);
        }
        Forma::Poligono { puntos, .. } => {
            for i in 0..puntos.len() {
                let (a, b) = (puntos[i], puntos[(i + 1) % puntos.len()]);
                l.trazo(p(a), p(b), TipoLinea::Visible);
            }
        }
    }
}

/// Las coordenadas que hay que dar de un mecanizado, a lo ancho y a lo alto de la cara.
fn valores(f: &Forma) -> (Vec<f64>, Vec<f64>) {
    match f {
        Forma::Agujero { centro, .. } | Forma::Avellanado { centro, .. } => {
            (vec![centro.x], vec![centro.y])
        }
        Forma::Rectangulo { min, max, .. } => (vec![min.x, max.x], vec![min.y, max.y]),
        Forma::Poligono { puntos, .. } => (
            puntos.iter().map(|p| p.x).collect(),
            puntos.iter().map(|p| p.y).collect(),
        ),
    }
}

/// Distintos, ordenados, adentro de la cara y sin el borde de enfrente (esa medida ya está
/// en las cotas generales). El 0 va siempre: es la referencia.
fn distintos(mut v: Vec<f64>, tope: f64) -> Vec<f64> {
    v.push(0.0);
    v.retain(|x| *x >= -MISMA_COORDENADA && *x <= tope - MISMA_COORDENADA);
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < MISMA_COORDENADA);
    v
}

/// Acotación por coordenadas (IRAM 4513) desde la esquina de abajo a la izquierda de la
/// cara: las de `x` abajo, giradas, y las de `y` a la izquierda. Si dos cifras se pisan,
/// la de después se corre y la guía hace un quiebre.
fn coordenadas(
    l: &mut Lamina,
    medidor: &Medidor,
    o: DVec2,
    s: f64,
    tamano: DVec2,
    mecanizados: &[&MecanizadoCara],
) {
    if mecanizados.is_empty() {
        return;
    }
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for m in mecanizados {
        let (a, b) = valores(&m.forma);
        xs.extend(a);
        ys.extend(b);
    }
    let paso = ALTO_CHICO * 1.3;
    // Abajo.
    let mut anterior = f64::NEG_INFINITY;
    for v in distintos(xs, tamano.x) {
        let x = o.x + v * s;
        let xt = x.max(anterior + paso);
        anterior = xt;
        let texto = mm(v);
        let ancho = medidor.ancho(&texto, ALTO_CHICO);
        l.trazo(
            DVec2::new(x, o.y - 1.0),
            DVec2::new(x, o.y - 2.0),
            TipoLinea::Cota,
        );
        l.trazo(
            DVec2::new(x, o.y - 2.0),
            DVec2::new(xt, o.y - 3.5),
            TipoLinea::Cota,
        );
        // Girada 90°: se lee de abajo hacia arriba y termina contra la guía.
        l.texto_girado(
            DVec2::new(xt + ALTO_CHICO * 0.5, o.y - 4.5 - ancho),
            ALTO_CHICO,
            &texto,
            Alineacion::AbajoIzquierda,
            90.0,
        );
    }
    // A la izquierda.
    let mut anterior = f64::NEG_INFINITY;
    for v in distintos(ys, tamano.y) {
        let y = o.y + v * s;
        let yt = y.max(anterior + paso);
        anterior = yt;
        let texto = mm(v);
        let ancho = medidor.ancho(&texto, ALTO_CHICO);
        l.trazo(
            DVec2::new(o.x - 1.0, y),
            DVec2::new(o.x - 2.0, y),
            TipoLinea::Cota,
        );
        l.trazo(
            DVec2::new(o.x - 2.0, y),
            DVec2::new(o.x - 3.5, yt),
            TipoLinea::Cota,
        );
        l.texto(
            DVec2::new(o.x - 4.5 - ancho, yt - ALTO_CHICO * 0.5),
            ALTO_CHICO,
            &texto,
            Alineacion::AbajoIzquierda,
        );
    }
}

/// Una línea fina por dentro de cada canto con tapacanto (largo 1 abajo, largo 2 arriba,
/// ancho 1 a la izquierda y ancho 2 a la derecha de la cara A).
fn marcas_tapacanto(l: &mut Lamina, o: DVec2, t: DVec2, cantos: [bool; 4]) {
    let d = MARCA_TAPACANTO;
    let [l1, l2, a1, a2] = cantos;
    if l1 {
        l.trazo(
            o + DVec2::new(0.0, d),
            o + DVec2::new(t.x, d),
            TipoLinea::Visible,
        );
    }
    if l2 {
        l.trazo(
            o + DVec2::new(0.0, t.y - d),
            o + DVec2::new(t.x, t.y - d),
            TipoLinea::Visible,
        );
    }
    if a1 {
        l.trazo(
            o + DVec2::new(d, 0.0),
            o + DVec2::new(d, t.y),
            TipoLinea::Visible,
        );
    }
    if a2 {
        l.trazo(
            o + DVec2::new(t.x - d, 0.0),
            o + DVec2::new(t.x - d, t.y),
            TipoLinea::Visible,
        );
    }
}

/// La flecha doble de la veta, en el medio de la cara A, con su nombre arriba.
fn veta(l: &mut Lamina, a: &Acotar, o: DVec2, t: DVec2, veta: Veta, texto: &str) {
    let d = match veta {
        Veta::Largo => DVec2::X,
        Veta::Ancho => DVec2::Y,
        Veta::SinVeta => return,
    };
    let largo = (t.dot(d) * 0.35).min(50.0);
    if largo < 4.0 * a.flecha {
        return;
    }
    let centro = o + t * 0.5;
    let (p, q) = (centro - d * largo * 0.5, centro + d * largo * 0.5);
    l.trazo(p, q, TipoLinea::Cota);
    let n = d.perp();
    for (punta, hacia) in [(p, -d), (q, d)] {
        let base = punta - hacia * a.flecha;
        l.rellenos.push([
            punta,
            base + n * a.medio_ancho_flecha,
            base - n * a.medio_ancho_flecha,
        ]);
    }
    let angulo = if veta == Veta::Ancho { 90.0 } else { 0.0 };
    l.texto_girado(
        centro + n * 1.5,
        ALTO_CHICO,
        texto,
        Alineacion::AbajoCentro,
        angulo,
    );
}

/// Un renglón de la tabla: cara, descripción y cantidad.
struct FilaTabla {
    cara: Cara,
    descripcion: String,
    cantidad: usize,
}

/// Los mecanizados iguales de cada cara, juntos.
fn agrupar(mecanizados: &[MecanizadoCara], t: &TextosLamina) -> Vec<FilaTabla> {
    let mut grupos: BTreeMap<(Cara, String), usize> = BTreeMap::new();
    for m in mecanizados {
        *grupos.entry((m.cara, describir(&m.forma, t))).or_default() += 1;
    }
    grupos
        .into_iter()
        .map(|((cara, descripcion), cantidad)| FilaTabla {
            cara,
            descripcion,
            cantidad,
        })
        .collect()
}

/// «Ø8 × 12», «Ø5 pasante», «Avellanado Ø10», «Ranura 3 × 700 × 8», «Corte × 18».
fn describir(f: &Forma, t: &TextosLamina) -> String {
    match f {
        Forma::Agujero {
            diametro,
            profundidad,
            pasante,
            ..
        } => {
            if *pasante {
                format!("Ø{} {}", mm(*diametro), t.pasante)
            } else {
                format!("Ø{} × {}", mm(*diametro), mm(*profundidad))
            }
        }
        Forma::Avellanado { diametro, .. } => format!("{} Ø{}", t.avellanado, mm(*diametro)),
        Forma::Rectangulo {
            min,
            max,
            profundidad,
            pasante,
        } => {
            let d = *max - *min;
            let (a, b) = (d.x.min(d.y), d.x.max(d.y));
            if *pasante {
                format!("{} {} × {} {}", t.ranura, mm(a), mm(b), t.pasante)
            } else {
                format!("{} {} × {} × {}", t.ranura, mm(a), mm(b), mm(*profundidad))
            }
        }
        Forma::Poligono { profundidad, .. } => format!("{} × {}", t.corte, mm(*profundidad)),
    }
}

/// Las notas y, debajo, la tabla de mecanizados (con su retícula), con la esquina de abajo
/// a la izquierda en `en`.
fn tabla(
    l: &mut Lamina,
    medidor: &Medidor,
    en: DVec2,
    ficha: &FichaPieza,
    filas: &[FilaTabla],
    t: &TextosLamina,
) {
    let ancho: f64 = COLUMNAS.iter().sum();
    let n_tabla = filas.len() + 1;
    let alto_tabla = RENGLON * n_tabla as f64;
    // Notas arriba de la tabla, de arriba hacia abajo.
    let mut y = en.y + alto_tabla + 1.5 + RENGLON * ficha.notas.len() as f64;
    for nota in &ficha.notas {
        y -= RENGLON;
        let alto = achicar(medidor, nota, ALTO_CHICO + 0.5, ancho);
        l.texto(
            DVec2::new(en.x, y + (RENGLON - alto) * 0.5),
            alto,
            nota,
            Alineacion::AbajoIzquierda,
        );
    }
    if filas.is_empty() {
        return;
    }
    // Retícula.
    l.rectangulo(en, en + DVec2::new(ancho, alto_tabla), TipoLinea::Cota);
    for i in 1..n_tabla {
        let yy = en.y + RENGLON * i as f64;
        l.trazo(
            DVec2::new(en.x, yy),
            DVec2::new(en.x + ancho, yy),
            TipoLinea::Cota,
        );
    }
    let mut x = en.x;
    for w in &COLUMNAS[..COLUMNAS.len() - 1] {
        x += w;
        l.trazo(
            DVec2::new(x, en.y),
            DVec2::new(x, en.y + alto_tabla),
            TipoLinea::Cota,
        );
    }
    // Encabezado y renglones.
    let renglones = std::iter::once(t.columnas.clone()).chain(filas.iter().map(|f| {
        let nombre = t
            .caras
            .get(Cara::TODAS.iter().position(|c| *c == f.cara).unwrap_or(0))
            .cloned()
            .unwrap_or_default();
        [nombre, f.descripcion.clone(), f.cantidad.to_string()]
    }));
    for (i, celdas) in renglones.enumerate() {
        let y = en.y + alto_tabla - RENGLON * (i as f64 + 1.0);
        let mut x = en.x;
        for (celda, w) in celdas.iter().zip(COLUMNAS) {
            let alto = achicar(medidor, celda, ALTO_CHICO, w - 2.0);
            l.texto(
                DVec2::new(x + 1.0, y + (RENGLON - alto) * 0.5),
                alto,
                celda,
                Alineacion::AbajoIzquierda,
            );
            x += w;
        }
    }
}

/// La altura de letra (hasta `alto`) con la que un texto entra en `ancho`.
fn achicar(medidor: &Medidor, texto: &str, alto: f64, ancho: f64) -> f64 {
    let w = medidor.ancho(texto, alto);
    if w <= ancho || w <= 0.0 {
        alto
    } else {
        (alto * ancho / w).max(1.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordenadas_distintas_con_el_cero_y_sin_el_borde() {
        let v = distintos(vec![37.0, 37.02, 350.0, 700.0, 100.0], 700.0);
        assert_eq!(v, vec![0.0, 37.0, 100.0, 350.0]);
    }

    #[test]
    fn el_despliegue_pone_los_cantos_alrededor_de_la_cara_a() {
        // 700 × 400 × 18, con la cara B (tiene un mecanizado) y sin el canto A2 ni el L2.
        let m = Medidas {
            largo: 700.0,
            ancho: 400.0,
            espesor: 18.0,
        };
        let d = Despliegue::de(&m, &[Cara::A, Cara::B, Cara::Largo1, Cara::Ancho1]);
        assert_eq!(
            d.columnas.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
            vec![Cara::A, Cara::Ancho1, Cara::B]
        );
        // A 1:10: 70 + 1,8 + 70 de ancho y 1,8 + 40 de alto, más los huecos.
        let t = d.tamano(0.1);
        assert!((t.x - (141.8 + 2.0 * HUECO)).abs() < 1e-9);
        assert!((t.y - (41.8 + HUECO)).abs() < 1e-9);
        let o = d.origenes(0.1, DVec2::ZERO);
        let donde = |c: Cara| o.iter().find(|(x, _)| *x == c).map(|(_, p)| *p);
        assert_eq!(donde(Cara::A), Some(DVec2::new(0.0, 0.0)));
        assert_eq!(donde(Cara::Largo1), Some(DVec2::new(0.0, 40.0 + HUECO)));
        assert_eq!(donde(Cara::Ancho1), Some(DVec2::new(70.0 + HUECO, 0.0)));
    }
}
