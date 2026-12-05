//! Caché de mallas cortadas, una por pieza, calculadas en un hilo aparte.
//!
//! La malla se calcula en las coordenadas de la pieza, así que mover o rotar una pieza no
//! recalcula nada: solo cambiar sus medidas o sus uniones. Mientras el hilo trabaja, el
//! visor sigue mostrando lo que había (o la caja lisa), y la interfaz nunca se traba.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use glam::DVec3;
use nucleo::union::Operacion;
use nucleo::{IdPieza, Medidas};

use crate::aristas::aristas_visibles;
use crate::csg::pieza_con_cortes;
use crate::malla::Malla;

/// Una pieza con sus cortes, en sus coordenadas, lista para dibujar.
#[derive(Debug)]
pub struct MallaPieza {
    pub medidas: Medidas,
    pub malla: Malla,
    pub aristas: Vec<(DVec3, DVec3)>,
    /// Cuánto tardó el cálculo (para el panel de rendimiento).
    pub duracion: Duration,
}

/// Lo que define la malla: medidas y operaciones, como bits (exacto y comparable).
type Clave = Vec<u64>;

fn clave(medidas: &Medidas, operaciones: &[Operacion]) -> Clave {
    let mut v = vec![
        medidas.largo.to_bits(),
        medidas.ancho.to_bits(),
        medidas.espesor.to_bits(),
    ];
    for op in operaciones {
        v.extend(op.numeros().into_iter().map(f64::to_bits));
    }
    v
}

struct Pedido {
    pieza: IdPieza,
    clave: Clave,
    medidas: Medidas,
    operaciones: Vec<Operacion>,
}

struct Respuesta {
    pieza: IdPieza,
    clave: Clave,
    malla: Arc<MallaPieza>,
}

pub struct CacheMallas {
    hechas: HashMap<IdPieza, (Clave, Arc<MallaPieza>)>,
    pedidas: HashMap<IdPieza, Clave>,
    enviar: Option<Sender<Pedido>>,
    recibir: Receiver<Respuesta>,
    /// Tiempo del último cálculo, para el panel F12.
    ultima_duracion: Duration,
}

impl Default for CacheMallas {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheMallas {
    pub fn new() -> Self {
        let (enviar, pedidos) = mpsc::channel::<Pedido>();
        let (responder, recibir) = mpsc::channel::<Respuesta>();
        let hilo = thread::Builder::new()
            .name("garlopa-csg".into())
            .spawn(move || trabajar(&pedidos, &responder));
        let enviar = match hilo {
            Ok(_) => Some(enviar),
            Err(e) => {
                // Sin hilo, se calcula en el momento (más lento, pero anda).
                log::warn!("No se pudo crear el hilo de CSG: {e}");
                None
            }
        };
        Self {
            hechas: HashMap::new(),
            pedidas: HashMap::new(),
            enviar,
            recibir,
            ultima_duracion: Duration::ZERO,
        }
    }

    /// La malla para dibujar una pieza con estas operaciones. Sin operaciones devuelve
    /// `None` (alcanza con la caja lisa). Si la malla nueva todavía no está, devuelve la
    /// anterior si tiene las mismas medidas, o `None`.
    pub fn malla(
        &mut self,
        pieza: IdPieza,
        medidas: &Medidas,
        operaciones: &[Operacion],
    ) -> Option<Arc<MallaPieza>> {
        if operaciones.is_empty() {
            self.hechas.remove(&pieza);
            self.pedidas.remove(&pieza);
            return None;
        }
        let k = clave(medidas, operaciones);
        if let Some((kh, m)) = self.hechas.get(&pieza)
            && *kh == k
        {
            return Some(Arc::clone(m));
        }
        if self.pedidas.get(&pieza) != Some(&k) {
            match &self.enviar {
                Some(enviar) => {
                    let pedido = Pedido {
                        pieza,
                        clave: k.clone(),
                        medidas: *medidas,
                        operaciones: operaciones.to_vec(),
                    };
                    if enviar.send(pedido).is_ok() {
                        self.pedidas.insert(pieza, k);
                    }
                }
                None => {
                    let m = Arc::new(calcular(medidas, operaciones));
                    self.hechas.insert(pieza, (k, Arc::clone(&m)));
                    return Some(m);
                }
            }
        }
        self.hechas
            .get(&pieza)
            .filter(|(_, m)| m.medidas == *medidas)
            .map(|(_, m)| Arc::clone(m))
    }

    /// Junta lo que terminó el hilo. Devuelve `true` si llegó algo (hay que redibujar).
    pub fn recibir(&mut self) -> bool {
        let mut llego = false;
        while let Ok(r) = self.recibir.try_recv() {
            self.ultima_duracion = r.malla.duracion;
            // Solo sirve si sigue siendo lo último que se pidió.
            if self.pedidas.get(&r.pieza) == Some(&r.clave) {
                self.pedidas.remove(&r.pieza);
                self.hechas.insert(r.pieza, (r.clave, r.malla));
                llego = true;
            }
        }
        llego
    }

    /// Hay cálculos en curso (conviene volver a mirar en el próximo cuadro).
    pub fn trabajando(&self) -> bool {
        !self.pedidas.is_empty()
    }

    pub fn ultima_duracion(&self) -> Duration {
        self.ultima_duracion
    }

    /// Olvida las piezas que ya no existen.
    pub fn retener(&mut self, vivas: &HashSet<IdPieza>) {
        self.hechas.retain(|id, _| vivas.contains(id));
        self.pedidas.retain(|id, _| vivas.contains(id));
    }
}

fn calcular(medidas: &Medidas, operaciones: &[Operacion]) -> MallaPieza {
    let inicio = Instant::now();
    let malla = pieza_con_cortes(medidas, operaciones);
    let aristas = aristas_visibles(&malla);
    MallaPieza {
        medidas: *medidas,
        malla,
        aristas,
        duracion: inicio.elapsed(),
    }
}

fn trabajar(pedidos: &Receiver<Pedido>, responder: &Sender<Respuesta>) {
    while let Ok(primero) = pedidos.recv() {
        // Si se juntaron varios pedidos (por ejemplo, mientras se escribe una medida), de
        // cada pieza se calcula solo el último.
        let mut ultimos: Vec<Pedido> = vec![primero];
        while let Ok(p) = pedidos.try_recv() {
            ultimos.retain(|q| q.pieza != p.pieza);
            ultimos.push(p);
        }
        for p in ultimos {
            let malla = Arc::new(calcular(&p.medidas, &p.operaciones));
            let respuesta = Respuesta {
                pieza: p.pieza,
                clave: p.clave,
                malla,
            };
            if responder.send(respuesta).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn medidas() -> Medidas {
        Medidas {
            largo: 400.0,
            ancho: 300.0,
            espesor: 18.0,
        }
    }

    fn agujero() -> Operacion {
        Operacion::Agujero {
            boca: DVec3::new(100.0, 100.0, 18.0),
            eje: -DVec3::Z,
            diametro: 8.0,
            profundidad: 13.0,
        }
    }

    fn esperar(cache: &mut CacheMallas) {
        let inicio = Instant::now();
        while cache.trabajando() && inicio.elapsed() < Duration::from_secs(10) {
            cache.recibir();
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn calcula_en_otro_hilo_y_despues_responde_al_instante() {
        let mut cache = CacheMallas::new();
        let id = IdPieza(1);
        // Primera vez: todavía no hay malla.
        assert!(cache.malla(id, &medidas(), &[agujero()]).is_none());
        assert!(cache.trabajando());
        esperar(&mut cache);
        let m = cache
            .malla(id, &medidas(), &[agujero()])
            .unwrap_or_else(|| panic!("ya está calculada"));
        assert!(m.malla.esta_cerrada());
        // Pedirla otra vez no manda nada nuevo al hilo.
        let _ = cache.malla(id, &medidas(), &[agujero()]);
        assert!(!cache.trabajando());
        // Sin operaciones no hace falta malla.
        assert!(cache.malla(id, &medidas(), &[]).is_none());
    }

    #[test]
    fn con_otras_medidas_no_devuelve_la_malla_vieja() {
        let mut cache = CacheMallas::new();
        let id = IdPieza(1);
        let _ = cache.malla(id, &medidas(), &[agujero()]);
        esperar(&mut cache);
        let otras = Medidas {
            largo: 500.0,
            ..medidas()
        };
        // Mientras se calcula la nueva, no se muestra la vieja (tendría otro tamaño).
        assert!(cache.malla(id, &otras, &[agujero()]).is_none());
        esperar(&mut cache);
        let m = cache
            .malla(id, &otras, &[agujero()])
            .unwrap_or_else(|| panic!("calculada"));
        assert_eq!(m.medidas, otras);
    }
}
