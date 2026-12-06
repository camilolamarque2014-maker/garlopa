//! Viga recta por elementos finitos (Euler-Bernoulli, elementos de Hermite de dos nodos con
//! flecha y giro en cada nodo).
//!
//! Un mismo método resuelve apoyos simples, empotramientos, voladizos, apoyos en el medio,
//! cargas repartidas por tramos y cargas puntuales. Con cargas repartidas parejas y
//! puntuales en los nodos, la flecha en los nodos es exacta (los elementos de Hermite
//! reproducen la solución de la teoría de vigas), así que los tests se comparan con las
//! fórmulas de manual.
//!
//! Unidades: mm, N y MPa (N/mm²). `x` va de 0 a `largo` a lo largo de la viga. Las cargas
//! son hacia abajo y la flecha se da positiva hacia abajo. El momento es positivo cuando
//! la viga se curva como una sonrisa (la cara de abajo tirante), como en un estante.

/// Cómo está sostenida la viga en un punto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoApoyo {
    /// No baja pero gira (un soporte de estante, un tarugo).
    Simple,
    /// No baja ni gira (empotramiento).
    Empotrado,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apoyo {
    pub x: f64,
    pub tipo: TipoApoyo,
}

/// Una carga repartida pareja de `desde` a `hasta`, en N/mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Repartida {
    pub desde: f64,
    pub hasta: f64,
    pub q: f64,
}

/// Una carga puntual en `x`, en N.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puntual {
    pub x: f64,
    pub p: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Viga {
    pub largo: f64,
    /// Rigidez a la flexión E·I, en N·mm².
    pub ei: f64,
    pub apoyos: Vec<Apoyo>,
    pub repartidas: Vec<Repartida>,
    pub puntuales: Vec<Puntual>,
}

/// La reacción de un apoyo: la fuerza hacia arriba (N) y, si está empotrado, el momento
/// (N·mm, antihorario positivo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaccion {
    pub x: f64,
    pub fuerza: f64,
    pub momento: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Solucion {
    /// Los nodos, de 0 a `largo`.
    pub xs: Vec<f64>,
    /// Flecha en cada nodo (mm, positiva hacia abajo).
    pub flecha: Vec<f64>,
    /// Momento flector en cada nodo (N·mm, positivo con la cara de abajo tirante).
    pub momento: Vec<f64>,
    pub reacciones: Vec<Reaccion>,
}

impl Solucion {
    /// La flecha más grande (en valor absoluto) y dónde está.
    pub fn flecha_maxima(&self) -> (f64, f64) {
        self.xs
            .iter()
            .zip(&self.flecha)
            .fold((0.0, 0.0), |(x0, f0), (&x, &f)| {
                if f.abs() > f0.abs() { (x, f) } else { (x0, f0) }
            })
    }

    /// El momento más grande en valor absoluto (N·mm).
    pub fn momento_maximo(&self) -> f64 {
        self.momento.iter().fold(0.0, |m, v| m.max(v.abs()))
    }

    /// La flecha en `x`, interpolada entre los nodos.
    pub fn flecha_en(&self, x: f64) -> f64 {
        interpolar(&self.xs, &self.flecha, x)
    }

    /// El momento en `x`, interpolado entre los nodos.
    pub fn momento_en(&self, x: f64) -> f64 {
        interpolar(&self.xs, &self.momento, x)
    }
}

fn interpolar(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    let i = xs.partition_point(|&v| v < x);
    match (i.checked_sub(1).and_then(|j| xs.get(j)), xs.get(i)) {
        (Some(&a), Some(&b)) if b > a => {
            let t = (x - a) / (b - a);
            ys[i - 1] * (1.0 - t) + ys[i] * t
        }
        (_, Some(_)) => ys[i],
        (Some(_), None) => ys[i - 1],
        (None, None) => 0.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ErrorViga {
    #[error("la viga no tiene largo o rigidez válidos")]
    Invalida,
    /// Le faltan apoyos: se movería o giraría entera.
    #[error("la viga no está bien sostenida")]
    Inestable,
}

/// Elementos parejos en que se parte la viga (además de los nodos en apoyos y cargas).
pub const ELEMENTOS: usize = 40;
/// Dos nodos más cerca que esto (mm) son el mismo.
const MISMO_NODO: f64 = 1e-6;

pub fn resolver(v: &Viga) -> Result<Solucion, ErrorViga> {
    let l = v.largo;
    if !(l.is_finite() && l > 0.0 && v.ei.is_finite() && v.ei > 0.0) {
        return Err(ErrorViga::Invalida);
    }
    let dentro = |x: f64| x.clamp(0.0, l);

    // Los nodos: la partición pareja más los apoyos, las puntuales y los bordes de las
    // repartidas (así cada elemento tiene una carga pareja o ninguna).
    let mut xs: Vec<f64> = (0..=ELEMENTOS)
        .map(|i| l * i as f64 / ELEMENTOS as f64)
        .chain(v.apoyos.iter().map(|a| dentro(a.x)))
        .chain(v.puntuales.iter().map(|p| dentro(p.x)))
        .chain(
            v.repartidas
                .iter()
                .flat_map(|r| [dentro(r.desde), dentro(r.hasta)]),
        )
        .filter(|x| x.is_finite())
        .collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < MISMO_NODO);
    let n = xs.len();
    let gl = 2 * n;
    let nodo = |x: f64| {
        xs.iter()
            .enumerate()
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
            .map_or(0, |(i, _)| i)
    };

    // Rigidez y cargas. Flecha w hacia arriba en el cálculo; las cargas van hacia abajo.
    let mut k = vec![0.0; gl * gl];
    let mut f = vec![0.0; gl];
    for e in 0..n - 1 {
        let h = xs[e + 1] - xs[e];
        let c = v.ei / (h * h * h);
        let ke = [
            [12.0, 6.0 * h, -12.0, 6.0 * h],
            [6.0 * h, 4.0 * h * h, -6.0 * h, 2.0 * h * h],
            [-12.0, -6.0 * h, 12.0, -6.0 * h],
            [6.0 * h, 2.0 * h * h, -6.0 * h, 4.0 * h * h],
        ];
        let g = [2 * e, 2 * e + 1, 2 * e + 2, 2 * e + 3];
        for (i, fila) in ke.iter().enumerate() {
            for (j, valor) in fila.iter().enumerate() {
                k[g[i] * gl + g[j]] += c * valor;
            }
        }
        // Carga repartida en el elemento: las fuerzas nodales equivalentes.
        let medio = (xs[e] + xs[e + 1]) * 0.5;
        let q: f64 = v
            .repartidas
            .iter()
            .filter(|r| r.desde.min(r.hasta) <= medio && medio <= r.desde.max(r.hasta))
            .map(|r| r.q)
            .sum();
        if q != 0.0 {
            let fe = [
                -q * h / 2.0,
                -q * h * h / 12.0,
                -q * h / 2.0,
                q * h * h / 12.0,
            ];
            for (i, valor) in fe.iter().enumerate() {
                f[g[i]] += valor;
            }
        }
    }
    for p in &v.puntuales {
        f[2 * nodo(dentro(p.x))] -= p.p;
    }

    // Los grados de libertad fijos.
    let mut fijo = vec![false; gl];
    for a in &v.apoyos {
        let i = nodo(dentro(a.x));
        fijo[2 * i] = true;
        if a.tipo == TipoApoyo::Empotrado {
            fijo[2 * i + 1] = true;
        }
    }
    let libres: Vec<usize> = (0..gl).filter(|&i| !fijo[i]).collect();
    let m = libres.len();
    let mut a = vec![0.0; m * m];
    let mut b = vec![0.0; m];
    for (fi, &i) in libres.iter().enumerate() {
        b[fi] = f[i];
        for (fj, &j) in libres.iter().enumerate() {
            a[fi * m + fj] = k[i * gl + j];
        }
    }
    let solucion_libre = resolver_sistema(&mut a, &mut b, m).ok_or(ErrorViga::Inestable)?;
    let mut u = vec![0.0; gl];
    for (fi, &i) in libres.iter().enumerate() {
        u[i] = solucion_libre[fi];
    }

    // Reacciones: lo que falta para el equilibrio en los grados fijos (R = K·u − F).
    let reaccion = |i: usize| -> f64 { (0..gl).map(|j| k[i * gl + j] * u[j]).sum::<f64>() - f[i] };
    let mut reacciones: Vec<Reaccion> = Vec::new();
    for i in 0..n {
        if fijo[2 * i] || fijo[2 * i + 1] {
            reacciones.push(Reaccion {
                x: xs[i],
                fuerza: if fijo[2 * i] { reaccion(2 * i) } else { 0.0 },
                momento: if fijo[2 * i + 1] {
                    reaccion(2 * i + 1)
                } else {
                    0.0
                },
            });
        }
    }

    // El momento en cada nodo, por equilibrio de lo que queda a la izquierda:
    // M(x) = Σ F·(x − xᵢ) − Σ Mᵢ, con las fuerzas hacia arriba positivas.
    let momento = xs
        .iter()
        .map(|&x| {
            let mut mx = 0.0;
            for r in reacciones.iter().filter(|r| r.x <= x + MISMO_NODO) {
                mx += r.fuerza * (x - r.x) - r.momento;
            }
            for p in v.puntuales.iter().filter(|p| dentro(p.x) <= x + MISMO_NODO) {
                mx -= p.p * (x - dentro(p.x));
            }
            for r in &v.repartidas {
                let (a, b) = (dentro(r.desde.min(r.hasta)), dentro(r.desde.max(r.hasta)));
                let hasta = b.min(x);
                if hasta > a {
                    // La resultante del tramo a la izquierda, en su centro.
                    let largo = hasta - a;
                    mx -= r.q * largo * (x - (a + hasta) * 0.5);
                }
            }
            mx
        })
        .collect();
    let flecha = (0..n).map(|i| -u[2 * i]).collect();
    Ok(Solucion {
        xs,
        flecha,
        momento,
        reacciones,
    })
}

/// Eliminación de Gauss con pivote parcial. `None` si el sistema es singular (la viga se
/// mueve sin deformarse: le faltan apoyos).
fn resolver_sistema(a: &mut [f64], b: &mut [f64], n: usize) -> Option<Vec<f64>> {
    let escala = a.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    if n == 0 {
        return Some(Vec::new());
    }
    if escala == 0.0 {
        return None;
    }
    for c in 0..n {
        let pivote = (c..n).max_by(|&i, &j| a[i * n + c].abs().total_cmp(&a[j * n + c].abs()))?;
        if a[pivote * n + c].abs() < escala * 1e-12 {
            return None;
        }
        if pivote != c {
            for j in 0..n {
                a.swap(c * n + j, pivote * n + j);
            }
            b.swap(c, pivote);
        }
        for i in c + 1..n {
            let factor = a[i * n + c] / a[c * n + c];
            if factor != 0.0 {
                for j in c..n {
                    a[i * n + j] -= factor * a[c * n + j];
                }
                b[i] -= factor * b[c];
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let suma: f64 = (i + 1..n).map(|j| a[i * n + j] * x[j]).sum();
        x[i] = (b[i] - suma) / a[i * n + i];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cerca(a: f64, b: f64, tolerancia_relativa: f64) -> bool {
        (a - b).abs() <= tolerancia_relativa * b.abs().max(1e-12)
    }

    fn simple(x: f64) -> Apoyo {
        Apoyo {
            x,
            tipo: TipoApoyo::Simple,
        }
    }

    fn empotrado(x: f64) -> Apoyo {
        Apoyo {
            x,
            tipo: TipoApoyo::Empotrado,
        }
    }

    /// El caso de la especificación (6.1): un estante de pino de 800 × 250 × 20 mm con
    /// 25 kg repartidos, apoyado en las puntas.
    /// - q = 25 kg × 9,81 m/s² / 800 mm = 0,30656 N/mm
    /// - I = b·h³/12 = 250 × 20³ / 12 = 166 667 mm⁴
    /// - Con E = 10 000 MPa (un valor redondo, para el test): E·I = 1,6667 × 10⁹ N·mm²
    /// - Flecha = 5·q·L⁴ / (384·E·I) = 5 × 0,30656 × 800⁴ / (384 × 1,6667 × 10⁹) = 0,981 mm
    /// - Momento máximo = q·L² / 8 = 0,30656 × 800² / 8 = 24 525 N·mm
    /// - Reacciones: q·L / 2 = 122,6 N en cada punta.
    #[test]
    fn estante_apoyado_con_carga_repartida() {
        let q = 25.0 * 9.81 / 800.0;
        let v = Viga {
            largo: 800.0,
            ei: 10_000.0 * 250.0 * 20.0_f64.powi(3) / 12.0,
            apoyos: vec![simple(0.0), simple(800.0)],
            repartidas: vec![Repartida {
                desde: 0.0,
                hasta: 800.0,
                q,
            }],
            puntuales: vec![],
        };
        let s = resolver(&v).unwrap_or_else(|e| panic!("{e}"));
        let (x, flecha) = s.flecha_maxima();
        assert!(cerca(flecha, 0.981, 1e-3), "{flecha}");
        assert!(cerca(x, 400.0, 1e-9));
        assert!(
            cerca(s.momento_maximo(), 24_525.0, 1e-3),
            "{}",
            s.momento_maximo()
        );
        assert_eq!(s.reacciones.len(), 2);
        assert!(s.reacciones.iter().all(|r| cerca(r.fuerza, 122.625, 1e-6)));
    }

    /// Carga puntual P = 100 N al medio de una viga de 1000 mm, E·I = 10⁹ N·mm²:
    /// flecha = P·L³ / (48·E·I) = 100 × 10⁹ / (48 × 10⁹) = 2,0833 mm;
    /// momento = P·L / 4 = 25 000 N·mm.
    #[test]
    fn carga_puntual_al_medio() {
        let v = Viga {
            largo: 1000.0,
            ei: 1e9,
            apoyos: vec![simple(0.0), simple(1000.0)],
            repartidas: vec![],
            puntuales: vec![Puntual { x: 500.0, p: 100.0 }],
        };
        let s = resolver(&v).unwrap_or_else(|e| panic!("{e}"));
        assert!(cerca(s.flecha_maxima().1, 2.083_333, 1e-6));
        assert!(cerca(s.momento_maximo(), 25_000.0, 1e-9));
    }

    /// Voladizo de 500 mm empotrado en x = 0, con P = 50 N en la punta y E·I = 10⁹:
    /// flecha = P·L³ / (3·E·I) = 50 × 1,25 × 10⁸ / (3 × 10⁹) = 2,0833 mm;
    /// momento en el empotramiento = −P·L = −25 000 N·mm (la cara de arriba tirante).
    #[test]
    fn voladizo_con_carga_en_la_punta() {
        let v = Viga {
            largo: 500.0,
            ei: 1e9,
            apoyos: vec![empotrado(0.0)],
            repartidas: vec![],
            puntuales: vec![Puntual { x: 500.0, p: 50.0 }],
        };
        let s = resolver(&v).unwrap_or_else(|e| panic!("{e}"));
        let (x, flecha) = s.flecha_maxima();
        assert!(cerca(x, 500.0, 1e-9));
        assert!(cerca(flecha, 2.083_333, 1e-6), "{flecha}");
        assert!(cerca(s.momento[0], -25_000.0, 1e-9), "{}", s.momento[0]);
        assert!(s.momento_en(500.0).abs() < 1e-6);
    }

    /// Dos tramos iguales de 600 mm (apoyos en 0, 600 y 1200) con q = 0,5 N/mm: la
    /// reacción del medio es 10/8 · q · L = 1,25 × 0,5 × 600 = 375 N, y las de las
    /// puntas 3/8 · q · L = 112,5 N. El momento sobre el apoyo del medio es
    /// −q·L²/8 = −22 500 N·mm. La flecha máxima, q·L⁴/(185·E·I) (aproximada en el
    /// manual), es mucho menor que la de un tramo solo de 1200 mm: 5·q·(2L)⁴/(384·E·I).
    #[test]
    fn dos_tramos_con_apoyo_al_medio() {
        let v = Viga {
            largo: 1200.0,
            ei: 1e9,
            apoyos: vec![simple(0.0), simple(600.0), simple(1200.0)],
            repartidas: vec![Repartida {
                desde: 0.0,
                hasta: 1200.0,
                q: 0.5,
            }],
            puntuales: vec![],
        };
        let s = resolver(&v).unwrap_or_else(|e| panic!("{e}"));
        let medio = s.reacciones.iter().find(|r| cerca(r.x, 600.0, 1e-9));
        assert!(medio.is_some_and(|r| cerca(r.fuerza, 375.0, 1e-6)));
        assert!(cerca(s.reacciones[0].fuerza, 112.5, 1e-6));
        assert!(cerca(s.momento_en(600.0), -22_500.0, 1e-6));
        let manual = 0.5 * 600.0_f64.powi(4) / (185.0 * 1e9);
        assert!(
            cerca(s.flecha_maxima().1, manual, 0.01),
            "{}",
            s.flecha_maxima().1
        );
        let un_tramo = 5.0 * 0.5 * 1200.0_f64.powi(4) / (384.0 * 1e9);
        assert!(s.flecha_maxima().1 < un_tramo / 10.0);
    }

    /// Empotrada en las dos puntas con q = 0,5 N/mm y L = 1000: flecha = q·L⁴/(384·E·I)
    /// = 1,302 mm (la quinta parte que apoyada) y momento en las puntas −q·L²/12.
    #[test]
    fn empotrada_en_las_dos_puntas() {
        let v = Viga {
            largo: 1000.0,
            ei: 1e9,
            apoyos: vec![empotrado(0.0), empotrado(1000.0)],
            repartidas: vec![Repartida {
                desde: 0.0,
                hasta: 1000.0,
                q: 0.5,
            }],
            puntuales: vec![],
        };
        let s = resolver(&v).unwrap_or_else(|e| panic!("{e}"));
        assert!(cerca(s.flecha_maxima().1, 0.5e12 / 384e9, 1e-6));
        assert!(cerca(s.momento[0], -0.5 * 1e6 / 12.0, 1e-6));
    }

    #[test]
    fn sin_apoyos_suficientes_es_inestable() {
        let v = Viga {
            largo: 800.0,
            ei: 1e9,
            apoyos: vec![simple(400.0)],
            repartidas: vec![],
            puntuales: vec![Puntual { x: 100.0, p: 10.0 }],
        };
        assert_eq!(resolver(&v), Err(ErrorViga::Inestable));
    }
}
