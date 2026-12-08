//! La habitación (especificación 3.5): paredes, piso, zócalo, puerta y ventana simples.
//!
//! Sirve para ver cómo queda el mueble, para los choques de puertas y cajones contra la
//! pared y para saber si un anclaje antivuelco tiene una pared detrás.
//!
//! Es un rectángulo alineado con los ejes. Las medidas son las **interiores** (de pared a
//! pared), con el piso en z = 0:
//!
//! - x de `origen[0]` a `origen[0] + ancho`, y de `origen[1]` a `origen[1] + profundidad`;
//! - el **fondo** es la pared de y máximo (detrás del mueble: la vista frontal mira hacia
//!   +Y), el **frente** la de y mínimo, la **izquierda** la de x mínimo y la **derecha**
//!   la de x máximo.
//!
//! Cada abertura (puerta o ventana) se ubica en una pared con `desde`: la distancia desde
//! la esquina interior que queda a la izquierda, mirando esa pared desde adentro.

use glam::DVec3;
use serde::{Deserialize, Serialize};

/// Las cuatro paredes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Lado {
    Fondo,
    Izquierda,
    Derecha,
    Frente,
}

impl Lado {
    pub const TODOS: [Lado; 4] = [Lado::Fondo, Lado::Izquierda, Lado::Derecha, Lado::Frente];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoAbertura {
    Puerta,
    Ventana,
}

/// Un hueco en una pared. Las puertas arrancan del piso (`antepecho` = 0).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Abertura {
    pub tipo: TipoAbertura,
    pub lado: Lado,
    /// Distancia desde la esquina interior izquierda de la pared, mirándola desde adentro.
    pub desde: f64,
    pub ancho: f64,
    pub alto: f64,
    /// Altura del borde de abajo sobre el piso (0 en una puerta).
    pub antepecho: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Habitacion {
    /// Si se dibuja. Apagada sigue existiendo (y no choca).
    pub visible: bool,
    /// Esquina interior de x e y mínimos, sobre el piso.
    pub origen: [f64; 2],
    /// Medidas interiores, de pared a pared, en X y en Y.
    pub ancho: f64,
    pub profundidad: f64,
    pub alto: f64,
    /// Espesor de las paredes.
    pub espesor: f64,
    /// Qué paredes hay, en el orden de [`Lado::TODOS`].
    pub paredes: [bool; 4],
    pub piso: bool,
    /// Zócalo al pie de las paredes; alto 0 = sin zócalo.
    pub zocalo_alto: f64,
    pub zocalo_espesor: f64,
    pub aberturas: Vec<Abertura>,
}

/// Qué parte de la habitación es una caja.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Parte {
    Pared(Lado),
    Zocalo(Lado),
    Piso,
}

/// Una caja alineada con los ejes: (mínimo, máximo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CajaHabitacion {
    pub parte: Parte,
    pub min: DVec3,
    pub max: DVec3,
}

/// Espesor con el que se dibuja el piso (por debajo de z = 0).
pub const ESPESOR_PISO: f64 = 20.0;
/// El piso queda apenas debajo de z = 0 para no pelearse con la grilla al dibujarlo.
pub const BAJO_PISO: f64 = 2.0;
/// Lo mínimo que puede medir una pared, una abertura o el zócalo (mm).
const MINIMO: f64 = 1.0;

impl Habitacion {
    /// Una habitación de ejemplo alrededor de un mueble (caja mínimo-máximo), con el mueble
    /// contra la pared del fondo, a 300 mm de la esquina izquierda. Con el fondo y la pared
    /// derecha, que desde la vista isométrica quedan detrás del mueble y no lo tapan. Las
    /// medidas son un punto de partida para editar, no un dato técnico.
    pub fn alrededor(caja: Option<(DVec3, DVec3)>) -> Self {
        let (min, max) = caja.unwrap_or((DVec3::ZERO, DVec3::ZERO));
        let ancho = 3600.0_f64.max((max.x - min.x) + 1200.0).round();
        let profundidad = 3000.0_f64.max((max.y - min.y) + 1500.0).round();
        let x0 = min.x - 300.0;
        let zocalo_espesor = 10.0;
        // El mueble apoyado contra el zócalo.
        let y0 = max.y + zocalo_espesor - profundidad;
        let mut h = Self {
            visible: true,
            origen: [x0, y0],
            ancho,
            profundidad,
            alto: 2600.0_f64.max(max.z + 300.0).round(),
            espesor: 150.0,
            paredes: [true, false, true, false],
            piso: true,
            zocalo_alto: 70.0,
            zocalo_espesor,
            aberturas: vec![Abertura {
                tipo: TipoAbertura::Puerta,
                lado: Lado::Derecha,
                // Hacia el frente de la pared derecha (su izquierda, desde adentro, es el
                // fondo).
                desde: profundidad - 800.0 - 400.0,
                ancho: 800.0,
                alto: 2000.0,
                antepecho: 0.0,
            }],
        };
        // La ventana en el fondo, a la derecha del mueble, si entra.
        let desde = (max.x - x0) + 400.0;
        let ventana = Abertura {
            tipo: TipoAbertura::Ventana,
            lado: Lado::Fondo,
            desde,
            ancho: 1200.0,
            alto: 1100.0,
            antepecho: 900.0,
        };
        if desde + ventana.ancho <= ancho - 200.0 {
            h.aberturas.push(ventana);
        }
        h
    }

    /// Dónde entra una abertura de `ancho` en una pared sin pisar las que hay: el primer
    /// hueco libre, a `margen` de las esquinas y de las otras aberturas.
    pub fn lugar_libre(&self, lado: Lado, ancho: f64, margen: f64) -> Option<f64> {
        let mut desde = margen;
        for a in self.aberturas_de(lado) {
            if desde + ancho + margen <= a.desde {
                return Some(desde);
            }
            desde = desde.max(a.desde + a.ancho + margen);
        }
        (desde + ancho + margen <= self.largo(lado)).then_some(desde)
    }

    /// Mueve la habitación para que la parte de atrás de la caja (el mueble) quede contra
    /// la pared del fondo, o contra su zócalo si tiene, sin cambiar las medidas ni el lugar
    /// en X.
    pub fn contra_el_fondo(&mut self, caja: (DVec3, DVec3)) {
        let zocalo = if self.zocalo_alto > 0.0 {
            self.zocalo_espesor
        } else {
            0.0
        };
        self.origen[1] = caja.1.y + zocalo - self.profundidad;
    }

    pub fn tiene(&self, lado: Lado) -> bool {
        self.paredes[lado as usize]
    }

    /// El largo interior de una pared.
    pub fn largo(&self, lado: Lado) -> f64 {
        match lado {
            Lado::Fondo | Lado::Frente => self.ancho,
            Lado::Izquierda | Lado::Derecha => self.profundidad,
        }
    }

    /// Medidas positivas y aberturas que entran en su pared sin pisarse.
    pub fn es_valida(&self) -> bool {
        let positivo = |v: f64| v.is_finite() && v >= MINIMO;
        if !(self.origen.iter().all(|v| v.is_finite())
            && positivo(self.ancho)
            && positivo(self.profundidad)
            && positivo(self.alto)
            && positivo(self.espesor)
            && self.zocalo_alto.is_finite()
            && self.zocalo_alto >= 0.0
            && self.zocalo_alto < self.alto
            && (self.zocalo_alto == 0.0 || positivo(self.zocalo_espesor)))
        {
            return false;
        }
        for (i, a) in self.aberturas.iter().enumerate() {
            let ok = a.desde.is_finite()
                && a.desde >= 0.0
                && positivo(a.ancho)
                && positivo(a.alto)
                && a.antepecho.is_finite()
                && a.antepecho >= 0.0
                && a.desde + a.ancho <= self.largo(a.lado) + 1e-9
                && a.antepecho + a.alto <= self.alto + 1e-9;
            if !ok {
                return false;
            }
            let pisa = self.aberturas[..i].iter().any(|b| {
                b.lado == a.lado && a.desde < b.desde + b.ancho && b.desde < a.desde + a.ancho
            });
            if pisa {
                return false;
            }
        }
        true
    }

    /// Una caja en las coordenadas de una pared: `s` a lo largo (desde su esquina interior
    /// izquierda), `z` hacia arriba y `n` hacia afuera desde la cara interior.
    fn caja_en(
        &self,
        parte: Parte,
        lado: Lado,
        s: [f64; 2],
        z: [f64; 2],
        n: [f64; 2],
    ) -> CajaHabitacion {
        let a = self.punto(lado, s[0], z[0], n[0]);
        let b = self.punto(lado, s[1], z[1], n[1]);
        CajaHabitacion {
            parte,
            min: a.min(b),
            max: a.max(b),
        }
    }

    /// Un punto en las coordenadas de una pared (ver [`Self::caja_en`]).
    fn punto(&self, lado: Lado, s: f64, z: f64, n: f64) -> DVec3 {
        let [x0, y0] = self.origen;
        let (x1, y1) = (x0 + self.ancho, y0 + self.profundidad);
        let (x, y) = match lado {
            Lado::Fondo => (x0 + s, y1 + n),
            Lado::Frente => (x1 - s, y0 - n),
            Lado::Izquierda => (x0 - n, y0 + s),
            Lado::Derecha => (x1 + n, y1 - s),
        };
        DVec3::new(x, y, z)
    }

    /// Las aristas para dibujar las paredes: el contorno de cada pared y de cada hueco
    /// (sin las uniones entre las cajas en que se parte la pared).
    pub fn aristas(&self) -> Vec<(DVec3, DVec3)> {
        let mut v = Vec::new();
        let e = self.espesor;
        // Un rectángulo en las dos caras de la pared, unido por el espesor.
        let mut rectangulo = |lado: Lado, s: [f64; 2], z: [f64; 2]| {
            let esquinas = [(s[0], z[0]), (s[1], z[0]), (s[1], z[1]), (s[0], z[1])];
            for n in [0.0, e] {
                for k in 0..4 {
                    let (a, b) = (esquinas[k], esquinas[(k + 1) % 4]);
                    v.push((self.punto(lado, a.0, a.1, n), self.punto(lado, b.0, b.1, n)));
                }
            }
            for (si, zi) in esquinas {
                v.push((self.punto(lado, si, zi, 0.0), self.punto(lado, si, zi, e)));
            }
        };
        for lado in Lado::TODOS.into_iter().filter(|l| self.tiene(*l)) {
            let largo = self.largo(lado);
            let s = match lado {
                Lado::Fondo | Lado::Frente => [-e, largo + e],
                _ => [0.0, largo],
            };
            rectangulo(lado, s, [0.0, self.alto]);
            for a in self.aberturas_de(lado) {
                rectangulo(
                    lado,
                    [a.desde, a.desde + a.ancho],
                    [a.antepecho, a.antepecho + a.alto],
                );
            }
        }
        v
    }

    /// Las aberturas de una pared, ordenadas a lo largo.
    fn aberturas_de(&self, lado: Lado) -> Vec<Abertura> {
        let mut v: Vec<Abertura> = self
            .aberturas
            .iter()
            .filter(|a| a.lado == lado)
            .copied()
            .collect();
        v.sort_by(|a, b| a.desde.total_cmp(&b.desde));
        v
    }

    /// Todas las cajas de la habitación: paredes (partidas alrededor de los huecos),
    /// zócalo (cortado en las puertas) y piso.
    pub fn cajas(&self) -> Vec<CajaHabitacion> {
        let mut v = Vec::new();
        let e = self.espesor;
        for lado in Lado::TODOS.into_iter().filter(|l| self.tiene(*l)) {
            let largo = self.largo(lado);
            // El fondo y el frente cubren las esquinas.
            let (ini, fin) = match lado {
                Lado::Fondo | Lado::Frente => (-e, largo + e),
                _ => (0.0, largo),
            };
            let pared = Parte::Pared(lado);
            let mut s = ini;
            for a in self.aberturas_de(lado) {
                if a.desde > s {
                    v.push(self.caja_en(pared, lado, [s, a.desde], [0.0, self.alto], [0.0, e]));
                }
                let (b, c) = (a.desde, a.desde + a.ancho);
                if a.antepecho > 0.0 {
                    v.push(self.caja_en(pared, lado, [b, c], [0.0, a.antepecho], [0.0, e]));
                }
                let dintel = a.antepecho + a.alto;
                if dintel < self.alto {
                    v.push(self.caja_en(pared, lado, [b, c], [dintel, self.alto], [0.0, e]));
                }
                s = c;
            }
            if fin > s {
                v.push(self.caja_en(pared, lado, [s, fin], [0.0, self.alto], [0.0, e]));
            }

            if self.zocalo_alto > 0.0 {
                let zocalo = Parte::Zocalo(lado);
                let z = [0.0, self.zocalo_alto];
                let n = [-self.zocalo_espesor, 0.0];
                let mut s = 0.0;
                for a in self
                    .aberturas_de(lado)
                    .iter()
                    .filter(|a| a.antepecho == 0.0)
                {
                    if a.desde > s {
                        v.push(self.caja_en(zocalo, lado, [s, a.desde], z, n));
                    }
                    s = a.desde + a.ancho;
                }
                if largo > s {
                    v.push(self.caja_en(zocalo, lado, [s, largo], z, n));
                }
            }
        }
        if self.piso {
            let [x0, y0] = self.origen;
            v.push(CajaHabitacion {
                parte: Parte::Piso,
                min: DVec3::new(x0 - e, y0 - e, -ESPESOR_PISO - BAJO_PISO),
                max: DVec3::new(x0 + self.ancho + e, y0 + self.profundidad + e, -BAJO_PISO),
            });
        }
        v
    }

    /// La pared más cercana a un punto de adentro de la habitación, con la distancia a su
    /// cara interior. `None` si el punto está afuera o no hay paredes.
    pub fn pared_mas_cercana(&self, p: DVec3) -> Option<(Lado, f64)> {
        let [x0, y0] = self.origen;
        let (x1, y1) = (x0 + self.ancho, y0 + self.profundidad);
        let adentro = (x0..=x1).contains(&p.x)
            && (y0..=y1).contains(&p.y)
            && (0.0..=self.alto).contains(&p.z);
        if !adentro {
            return None;
        }
        Lado::TODOS
            .into_iter()
            .filter(|l| self.tiene(*l))
            .map(|l| {
                let d = match l {
                    Lado::Fondo => y1 - p.y,
                    Lado::Frente => p.y - y0,
                    Lado::Izquierda => p.x - x0,
                    Lado::Derecha => x1 - p.x,
                };
                (l, d)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Habitación de 3000 × 2000 × 2500 desde el origen, paredes de 100, sin zócalo ni
    /// aberturas, solo con el fondo.
    fn simple() -> Habitacion {
        Habitacion {
            visible: true,
            origen: [0.0, 0.0],
            ancho: 3000.0,
            profundidad: 2000.0,
            alto: 2500.0,
            espesor: 100.0,
            paredes: [true, false, false, false],
            piso: false,
            zocalo_alto: 0.0,
            zocalo_espesor: 10.0,
            aberturas: Vec::new(),
        }
    }

    #[test]
    fn la_pared_del_fondo_cubre_las_esquinas() {
        // El fondo va de x = −100 a 3100 (cubre las dos esquinas) y de y = 2000 a 2100.
        let h = simple();
        let c = h.cajas();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].min, DVec3::new(-100.0, 2000.0, 0.0));
        assert_eq!(c[0].max, DVec3::new(3100.0, 2100.0, 2500.0));
    }

    #[test]
    fn una_ventana_parte_la_pared_en_cuatro() {
        // Ventana de 1000 × 1000 a 500 de la esquina y 900 del piso: queda la pared de
        // −100 a 500, el antepecho (z 0–900), el dintel (z 1900–2500) y el resto, de 1500
        // a 3100.
        let mut h = simple();
        h.aberturas.push(Abertura {
            tipo: TipoAbertura::Ventana,
            lado: Lado::Fondo,
            desde: 500.0,
            ancho: 1000.0,
            alto: 1000.0,
            antepecho: 900.0,
        });
        assert!(h.es_valida());
        let c = h.cajas();
        assert_eq!(c.len(), 4);
        assert_eq!((c[0].min.x, c[0].max.x), (-100.0, 500.0));
        assert_eq!((c[1].min.z, c[1].max.z), (0.0, 900.0));
        assert_eq!((c[2].min.z, c[2].max.z), (1900.0, 2500.0));
        assert_eq!((c[3].min.x, c[3].max.x), (1500.0, 3100.0));
    }

    #[test]
    fn en_la_pared_derecha_se_mide_desde_el_fondo() {
        // Mirando la pared derecha desde adentro, a la izquierda queda el fondo (y = 2000).
        // Una puerta de 800 a 200 de esa esquina va de y = 1800 a 1000.
        let mut h = simple();
        h.paredes = [false, false, true, false];
        h.aberturas.push(Abertura {
            tipo: TipoAbertura::Puerta,
            lado: Lado::Derecha,
            desde: 200.0,
            ancho: 800.0,
            alto: 2000.0,
            antepecho: 0.0,
        });
        let c = h.cajas();
        // Pared de y 2000–1800, dintel sobre la puerta y pared de 1000 a 0.
        assert_eq!(c.len(), 3);
        assert_eq!((c[0].min.y, c[0].max.y), (1800.0, 2000.0));
        assert_eq!(
            (c[1].min.y, c[1].max.y, c[1].min.z),
            (1000.0, 1800.0, 2000.0)
        );
        assert_eq!((c[2].min.y, c[2].max.y), (0.0, 1000.0));
        assert_eq!((c[0].min.x, c[0].max.x), (3000.0, 3100.0));
    }

    #[test]
    fn el_zocalo_se_corta_en_la_puerta() {
        let mut h = simple();
        h.zocalo_alto = 70.0;
        h.aberturas.push(Abertura {
            tipo: TipoAbertura::Puerta,
            lado: Lado::Fondo,
            desde: 1000.0,
            ancho: 800.0,
            alto: 2000.0,
            antepecho: 0.0,
        });
        let zocalos: Vec<_> = h
            .cajas()
            .into_iter()
            .filter(|c| c.parte == Parte::Zocalo(Lado::Fondo))
            .collect();
        assert_eq!(zocalos.len(), 2);
        // Va por dentro de la pared: y de 1990 a 2000.
        assert_eq!((zocalos[0].min.y, zocalos[0].max.y), (1990.0, 2000.0));
        assert_eq!((zocalos[0].max.x, zocalos[1].min.x), (1000.0, 1800.0));
    }

    #[test]
    fn aberturas_que_no_entran_o_se_pisan_no_valen() {
        let mut h = simple();
        let a = Abertura {
            tipo: TipoAbertura::Ventana,
            lado: Lado::Fondo,
            desde: 2500.0,
            ancho: 1000.0,
            alto: 1000.0,
            antepecho: 900.0,
        };
        h.aberturas.push(a);
        assert!(!h.es_valida(), "se pasa del largo");
        h.aberturas[0].desde = 100.0;
        assert!(h.es_valida());
        h.aberturas.push(Abertura { desde: 900.0, ..a });
        assert!(!h.es_valida(), "se pisan");
        h.aberturas[1].lado = Lado::Frente;
        assert!(h.es_valida(), "en otra pared no se pisan");
        h.aberturas[1].alto = 2000.0;
        assert!(!h.es_valida(), "se pasa del alto");
    }

    #[test]
    fn la_pared_mas_cercana() {
        let mut h = simple();
        h.paredes = [true, true, false, false];
        // A 30 del fondo y 500 de la izquierda.
        let (lado, d) = h
            .pared_mas_cercana(DVec3::new(500.0, 1970.0, 1000.0))
            .unwrap_or_else(|| panic!());
        assert_eq!(lado, Lado::Fondo);
        assert!((d - 30.0).abs() < 1e-9);
        // Afuera de la habitación no hay pared enfrente.
        assert!(
            h.pared_mas_cercana(DVec3::new(500.0, 2500.0, 1000.0))
                .is_none()
        );
    }

    #[test]
    fn la_de_ejemplo_es_valida_y_deja_el_mueble_contra_el_fondo() {
        let mueble = (DVec3::new(0.0, 0.0, 0.0), DVec3::new(800.0, 400.0, 900.0));
        let h = Habitacion::alrededor(Some(mueble));
        assert!(h.es_valida());
        // Contra el zócalo de 10 mm.
        assert_eq!(h.origen[1] + h.profundidad, 410.0);
        assert!(h.aberturas.iter().any(|a| a.tipo == TipoAbertura::Ventana));
    }

    #[test]
    fn el_lugar_libre_salta_las_aberturas() {
        // Fondo de 3000 con una ventana de 500 a 1500: una puerta de 800 con 100 de margen
        // no entra antes (100 + 800 + 100 > 500), va a 1600; una de 2000 ya no entra.
        let mut h = simple();
        h.aberturas.push(Abertura {
            tipo: TipoAbertura::Ventana,
            lado: Lado::Fondo,
            desde: 500.0,
            ancho: 1000.0,
            alto: 1000.0,
            antepecho: 900.0,
        });
        assert_eq!(h.lugar_libre(Lado::Fondo, 800.0, 100.0), Some(1600.0));
        assert_eq!(h.lugar_libre(Lado::Fondo, 300.0, 100.0), Some(100.0));
        assert_eq!(h.lugar_libre(Lado::Fondo, 2000.0, 100.0), None);
    }
}
