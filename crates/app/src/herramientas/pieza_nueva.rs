//! Pieza nueva (P), como el rectángulo + empujar de SketchUp, pero en un solo paso:
//!
//! 1. Clic en una esquina, sobre el piso o sobre la cara de otra pieza.
//! 2. Clic en la esquina opuesta, o escribir `largo;ancho` y Enter.
//! 3. Mover el mouse para darle espesor y hacer clic, o escribir el espesor y Enter.
//!
//! También se puede escribir `largo;ancho;espesor` en el paso 2.

use std::collections::BTreeSet;

use egui::{Painter, Pos2};
use geometria::picking::Rayo;
use geometria::pieza::ejes_de_cara;
use geometria::snaps::Snap;
use glam::DVec3;
use nucleo::Pieza;
use nucleo::medida::Entrada;
use render::Escena;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::escena_modelo::{agregar_pieza, color, srgb};
use crate::herramientas::apuntar::{self, DibujoSnap};
use crate::herramientas::{EntradaVisor, Proyector, mm, valores};
use crate::tema::Paleta;

/// Con el mouse, las medidas se redondean a 1 mm (escribiendo se puede ser más preciso).
const PASO_MOUSE: f64 = 1.0;

/// Plano sobre el que se dibuja: ejes `[u, v, n]`, con `n` hacia donde crece el espesor.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plano {
    ejes: [DVec3; 3],
}

impl Plano {
    const PISO: Plano = Plano {
        ejes: [DVec3::X, DVec3::Y, DVec3::Z],
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Paso {
    /// Esperando la primera esquina. Guarda dónde caería, para marcarla.
    PrimeraEsquina { bajo_cursor: Option<(DVec3, Plano)> },
    /// Ya hay una esquina; el rectángulo sigue al mouse.
    Rectangulo {
        plano: Plano,
        esquina: DVec3,
        du: f64,
        dv: f64,
    },
    /// Rectángulo listo; el espesor sigue al mouse.
    Espesor {
        plano: Plano,
        esquina: DVec3,
        du: f64,
        dv: f64,
        espesor: f64,
    },
}

pub struct PiezaNueva {
    paso: Paso,
    version: u64,
    /// El snap bajo el mouse, para dibujar la marca y el rótulo.
    snap: Option<Snap>,
    referencia: Option<DVec3>,
}

impl Default for PiezaNueva {
    fn default() -> Self {
        Self {
            paso: Paso::PrimeraEsquina { bajo_cursor: None },
            version: 0,
            snap: None,
            referencia: None,
        }
    }
}

impl PiezaNueva {
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn instruccion(&self) -> &'static str {
        match self.paso {
            Paso::PrimeraEsquina { .. } => t::INSTRUCCION_PIEZA_ESQUINA,
            Paso::Rectangulo { .. } => t::INSTRUCCION_PIEZA_OPUESTA,
            Paso::Espesor { .. } => t::INSTRUCCION_PIEZA_ESPESOR,
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        match self.paso {
            Paso::PrimeraEsquina { .. } => (t::MEDIDAS_LARGO_ANCHO, String::new()),
            Paso::Rectangulo { du, dv, .. } => (
                t::MEDIDAS_LARGO_ANCHO,
                format!("{}; {}", mm(du.abs()), mm(dv.abs())),
            ),
            Paso::Espesor { espesor, .. } => (t::MEDIDAS_ESPESOR, mm(espesor.abs())),
        }
    }

    fn cambiar(&mut self, paso: Paso) {
        if paso != self.paso {
            self.paso = paso;
            self.version += 1;
        }
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        // Arrastrar también sirve: al empezar es el primer clic y al soltar, el segundo.
        // Primero se actualiza lo que sigue al mouse.
        if let Some(rayo) = e.rayo {
            let nuevo = self.seguir_mouse(e, &rayo, e.puntero, doc);
            self.cambiar(nuevo);
        }
        if let Some((rayo, puntero)) = apuntar::pulso(e) {
            let seguido = self.seguir_mouse(e, &rayo, puntero, doc);
            self.cambiar(seguido);
            self.avanzar(doc);
        }
    }

    /// El paso actual con los valores que da el mouse (sin avanzar).
    fn seguir_mouse(
        &mut self,
        e: &EntradaVisor,
        rayo: &Rayo,
        puntero: Option<Pos2>,
        doc: &Documento,
    ) -> Paso {
        let desde = match self.paso {
            Paso::PrimeraEsquina { .. } => None,
            Paso::Rectangulo { esquina, .. } | Paso::Espesor { esquina, .. } => Some(esquina),
        };
        let snap = apuntar::buscar(
            e,
            rayo,
            puntero,
            doc,
            &BTreeSet::new(),
            desde,
            self.referencia,
        );
        if let Some(r) = apuntar::referencia_de(snap.as_ref()) {
            self.referencia = Some(r);
        }
        self.snap = snap;
        // Un snap a un punto (esquina, punto medio…) se usa exacto, sin redondear.
        let exacto = snap.filter(|s| s.tipo.es_punto() || desde.is_some() && s.arista.is_some());
        match self.paso {
            Paso::PrimeraEsquina { .. } => Paso::PrimeraEsquina {
                bajo_cursor: snap.map(|s| lugar_del_snap(&s, doc)),
            },
            Paso::Rectangulo {
                plano,
                esquina,
                du,
                dv,
            } => {
                let [u, v, n] = plano.ejes;
                if let Some(s) = exacto {
                    let d = s.punto - esquina;
                    return Paso::Rectangulo {
                        plano,
                        esquina,
                        du: d.dot(u),
                        dv: d.dot(v),
                    };
                }
                match rayo.cortar_plano(esquina, n) {
                    Some(p) => {
                        let d = p - esquina;
                        Paso::Rectangulo {
                            plano,
                            esquina,
                            du: redondear(d.dot(u)),
                            dv: redondear(d.dot(v)),
                        }
                    }
                    None => Paso::Rectangulo {
                        plano,
                        esquina,
                        du,
                        dv,
                    },
                }
            }
            Paso::Espesor {
                plano,
                esquina,
                du,
                dv,
                espesor,
            } => {
                let [u, v, n] = plano.ejes;
                let centro = esquina + u * du * 0.5 + v * dv * 0.5;
                // Un punto apuntado da el espesor exacto (la altura de otra pieza, por
                // ejemplo); si no, lo más cercano al rayo sobre la normal.
                let espesor = match exacto {
                    Some(s) => (s.punto - esquina).dot(n),
                    None => rayo
                        .parametro_mas_cercano_en_recta(centro, n)
                        .map_or(espesor, redondear),
                };
                Paso::Espesor {
                    plano,
                    esquina,
                    du,
                    dv,
                    espesor,
                }
            }
        }
    }

    /// Un clic: pasa al paso siguiente o crea la pieza.
    fn avanzar(&mut self, doc: &mut Documento) {
        match self.paso {
            Paso::PrimeraEsquina {
                bajo_cursor: Some((esquina, plano)),
            } => self.cambiar(Paso::Rectangulo {
                plano,
                esquina,
                du: 0.0,
                dv: 0.0,
            }),
            Paso::PrimeraEsquina { bajo_cursor: None } => {}
            Paso::Rectangulo {
                plano,
                esquina,
                du,
                dv,
            } => {
                if du.abs() < PASO_MOUSE || dv.abs() < PASO_MOUSE {
                    doc.avisar(t::MENSAJE_RECTANGULO_VACIO.to_owned());
                    return;
                }
                self.cambiar(Paso::Espesor {
                    plano,
                    esquina,
                    du,
                    dv,
                    espesor: 0.0,
                });
            }
            Paso::Espesor {
                plano,
                esquina,
                du,
                dv,
                espesor,
            } => {
                if espesor.abs() < PASO_MOUSE {
                    doc.avisar(t::MENSAJE_ESPESOR_VACIO.to_owned());
                    return;
                }
                self.crear(doc, plano, esquina, [du, dv, espesor]);
            }
        }
    }

    pub fn aplicar_medida(&mut self, entrada: &Entrada, doc: &mut Documento) {
        let Some(v) = valores(entrada, doc) else {
            return;
        };
        match self.paso {
            Paso::PrimeraEsquina { .. } => doc.avisar(t::MENSAJE_PRIMERO_ESQUINA.to_owned()),
            Paso::Rectangulo {
                plano,
                esquina,
                du,
                dv,
            } => match *v {
                [largo, ancho] => self.cambiar(Paso::Espesor {
                    plano,
                    esquina,
                    du: con_signo(largo, du),
                    dv: con_signo(ancho, dv),
                    espesor: 0.0,
                }),
                [largo, ancho, espesor] => self.crear(
                    doc,
                    plano,
                    esquina,
                    [con_signo(largo, du), con_signo(ancho, dv), espesor],
                ),
                _ => doc.avisar_error(t::ERROR_MEDIDA_LARGO_ANCHO.to_owned()),
            },
            Paso::Espesor {
                plano,
                esquina,
                du,
                dv,
                espesor,
            } => match *v {
                [e] => self.crear(doc, plano, esquina, [du, dv, con_signo(e, espesor)]),
                _ => doc.avisar_error(t::ERROR_MEDIDA_ESPESOR.to_owned()),
            },
        }
    }

    fn crear(&mut self, doc: &mut Documento, plano: Plano, esquina: DVec3, tamanos: [f64; 3]) {
        let id = doc.proyecto.reservar_id();
        let Some(mut pieza) = Pieza::desde_caja(
            id,
            esquina,
            plano.ejes,
            tamanos,
            doc.material_actual.clone(),
        ) else {
            doc.avisar_error(t::ERROR_MEDIDAS_INVALIDAS.to_owned());
            return;
        };
        pieza.nombre = format!("{} {}", t::NOMBRE_PIEZA, id.0);
        if doc
            .material(&pieza.material)
            .is_some_and(nucleo::Material::sin_veta)
        {
            pieza.veta = nucleo::pieza::Veta::SinVeta;
        }
        let texto = format!(
            "{} {} × {} × {}",
            t::MENSAJE_PIEZA_CREADA,
            mm(pieza.medidas.largo),
            mm(pieza.medidas.ancho),
            mm(pieza.medidas.espesor)
        );
        if doc.crear_piezas(vec![pieza], t::ACCION_PIEZA_NUEVA) {
            doc.avisar(texto);
        }
        self.cambiar(Paso::PrimeraEsquina { bajo_cursor: None });
    }

    pub fn cancelar(&mut self) -> bool {
        let habia = !matches!(self.paso, Paso::PrimeraEsquina { .. });
        self.cambiar(Paso::PrimeraEsquina { bajo_cursor: None });
        habia
    }

    pub fn vista_previa(&self, doc: &Documento, paleta: &Paleta) -> Escena {
        let mut e = Escena::default();
        let acento = color(paleta.acento);
        let cara = srgb(
            doc.material(&doc.material_actual)
                .map_or([160, 160, 160], nucleo::Material::color),
        );
        match self.paso {
            Paso::PrimeraEsquina { .. } => {}
            Paso::Rectangulo {
                plano,
                esquina,
                du,
                dv,
            } => {
                let [u, v, n] = plano.ejes;
                let q = [
                    esquina,
                    esquina + u * du,
                    esquina + u * du + v * dv,
                    esquina + v * dv,
                ];
                if du.abs() > 0.0 && dv.abs() > 0.0 {
                    // Antihorario visto desde la normal que mira a la cámara: se dibujan las
                    // dos caras para que se vea de los dos lados.
                    let qa = q.map(|p| p.as_vec3());
                    let normal = (if du * dv > 0.0 { n } else { -n }).as_vec3();
                    e.agregar_cuadrilatero(qa, normal, cara);
                    e.agregar_cuadrilatero([qa[0], qa[3], qa[2], qa[1]], -normal, cara);
                }
                for i in 0..4 {
                    e.agregar_linea(q[i].as_vec3(), q[(i + 1) % 4].as_vec3(), acento);
                }
            }
            Paso::Espesor {
                plano,
                esquina,
                du,
                dv,
                espesor,
            } => {
                let pieza = Pieza::desde_caja(
                    nucleo::IdPieza(0),
                    esquina,
                    plano.ejes,
                    [du, dv, espesor],
                    doc.material_actual.clone(),
                );
                match pieza {
                    Some(p) => agregar_pieza(&mut e, &p, cara, acento),
                    None => {
                        let [u, v, _] = plano.ejes;
                        let q = [
                            esquina,
                            esquina + u * du,
                            esquina + u * du + v * dv,
                            esquina + v * dv,
                        ];
                        for i in 0..4 {
                            e.agregar_linea(q[i].as_vec3(), q[(i + 1) % 4].as_vec3(), acento);
                        }
                    }
                }
            }
        }
        e
    }

    pub fn dibujar_encima(&self, painter: &Painter, paleta: &Paleta, proyector: &Proyector) {
        let (punto, desde) = match self.paso {
            Paso::PrimeraEsquina { bajo_cursor } => (bajo_cursor.map(|(p, _)| p), None),
            Paso::Rectangulo {
                plano,
                esquina,
                du,
                dv,
            } => {
                let [u, v, _] = plano.ejes;
                (Some(esquina + u * du + v * dv), Some(esquina))
            }
            Paso::Espesor { .. } => (None, None),
        };
        DibujoSnap {
            snap: self.snap.as_ref(),
            punto,
            desde,
            bloqueo: None,
            encastre: false,
        }
        .dibujar(painter, paleta, proyector);
    }
}

/// Dónde caería una esquina: sobre la cara apuntada (en su plano) o sobre el piso. Un snap
/// a un punto se usa exacto; si no, se redondea a 1 mm.
fn lugar_del_snap(snap: &Snap, doc: &Documento) -> (DVec3, Plano) {
    let plano = match (snap.pieza.and_then(|id| doc.proyecto.pieza(id)), snap.cara) {
        (Some(pieza), Some(cara)) => Plano {
            ejes: ejes_de_cara(pieza, cara),
        },
        _ => Plano::PISO,
    };
    if snap.tipo.es_punto() || snap.arista.is_some() {
        (snap.punto, plano)
    } else {
        (redondear_punto(snap.punto, &plano), plano)
    }
}

fn redondear(v: f64) -> f64 {
    (v / PASO_MOUSE).round() * PASO_MOUSE
}

/// Redondea a 1 mm sobre el plano (no en la normal: el punto queda sobre la cara).
fn redondear_punto(p: DVec3, plano: &Plano) -> DVec3 {
    let [u, v, n] = plano.ejes;
    u * redondear(p.dot(u)) + v * redondear(p.dot(v)) + n * p.dot(n)
}

/// Un valor escrito toma el sentido hacia donde está el mouse (como SketchUp). Si el mouse
/// no marcó sentido, positivo.
fn con_signo(escrito: f64, del_mouse: f64) -> f64 {
    if del_mouse < 0.0 { -escrito } else { escrito }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect};
    use glam::Mat4;
    use nucleo::Catalogo;

    use super::*;
    use crate::herramientas::Proyector;

    fn documento() -> Documento {
        Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")))
    }

    /// Entrada con el puntero apuntando con un rayo dado; `clic` si hace clic.
    fn entrada(rayo: Rayo, clic: bool) -> EntradaVisor {
        EntradaVisor {
            rayo: Some(rayo),
            // Sin puntero no hay snaps de puntos: los rayos de estas pruebas caen en caras.
            puntero: None,
            clic,
            inicio_arrastre: None,
            rayo_inicio_arrastre: None,
            arrastrando: false,
            fin_arrastre: false,
            ctrl: false,
            shift: false,
            doble_clic: false,
            tecla_eje: None,
            proyector: Proyector::new(
                Mat4::IDENTITY,
                Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 100.0)),
            ),
            mallas: Default::default(),
        }
    }

    /// Rayo vertical desde arriba hacia el punto (x, y).
    fn desde_arriba(x: f64, y: f64) -> Rayo {
        Rayo::nuevo(DVec3::new(x, y, 5000.0), DVec3::NEG_Z)
    }

    #[test]
    fn dibujar_una_tabla_con_el_mouse() {
        let mut doc = documento();
        let mut h = PiezaNueva::default();
        // 1. Clic en (100, 50) del piso. 2. Clic en (700, 450).
        h.manejar(&entrada(desde_arriba(100.2, 49.7), true), &mut doc);
        h.manejar(&entrada(desde_arriba(700.0, 450.0), false), &mut doc);
        assert_eq!(h.medidas().1, "600; 400");
        h.manejar(&entrada(desde_arriba(700.0, 450.0), true), &mut doc);
        // 3. Un rayo horizontal a 18 mm de altura que pasa por la vertical del centro
        // (400, 250) da un espesor de 18.
        let horizontal = Rayo::nuevo(
            DVec3::new(-2000.0, 250.0, 18.0),
            DVec3::new(1.0, 0.0001, 0.0),
        );
        h.manejar(&entrada(horizontal, false), &mut doc);
        assert_eq!(h.medidas().1, "18");
        h.manejar(&entrada(horizontal, true), &mut doc);

        assert_eq!(doc.proyecto.piezas.len(), 1);
        let p = doc
            .proyecto
            .piezas
            .values()
            .next()
            .unwrap_or_else(|| panic!("hay una"));
        assert_eq!(
            (p.medidas.largo, p.medidas.ancho, p.medidas.espesor),
            (600.0, 400.0, 18.0)
        );
        let (min, max) = p.caja_envolvente();
        assert!((min - DVec3::new(100.0, 50.0, 0.0)).length() < 1e-9);
        assert!((max - DVec3::new(700.0, 450.0, 18.0)).length() < 1e-9);
        // Vuelve a esperar la primera esquina, lista para otra pieza.
        assert!(matches!(h.paso, Paso::PrimeraEsquina { .. }));
    }

    #[test]
    fn escribir_las_medidas_y_deshacer() {
        let mut doc = documento();
        let mut h = PiezaNueva::default();
        h.manejar(&entrada(desde_arriba(0.0, 0.0), true), &mut doc);
        // El mouse apunta hacia -X: el largo escrito va hacia ese lado.
        h.manejar(&entrada(desde_arriba(-10.0, 10.0), false), &mut doc);
        h.aplicar_medida(&Entrada::Valores(vec![600.0, 400.0]), &mut doc);
        h.aplicar_medida(&Entrada::Valores(vec![18.0]), &mut doc);
        let p = doc
            .proyecto
            .piezas
            .values()
            .next()
            .cloned()
            .unwrap_or_else(|| panic!("hay una"));
        let (min, max) = p.caja_envolvente();
        assert!((min - DVec3::new(-600.0, 0.0, 0.0)).length() < 1e-9);
        assert!((max - DVec3::new(0.0, 400.0, 18.0)).length() < 1e-9);
        doc.deshacer();
        assert!(doc.proyecto.piezas.is_empty());
    }

    #[test]
    fn las_tres_medidas_de_una_vez_y_sobre_otra_pieza() {
        let mut doc = documento();
        let mut h = PiezaNueva::default();
        h.manejar(&entrada(desde_arriba(0.0, 0.0), true), &mut doc);
        h.manejar(&entrada(desde_arriba(1.0, 1.0), false), &mut doc);
        h.aplicar_medida(&Entrada::Valores(vec![600.0, 400.0, 18.0]), &mut doc);
        assert_eq!(doc.proyecto.piezas.len(), 1);
        // Una segunda pieza empezada sobre la cara de arriba de la primera queda apoyada
        // en ella (z = 18).
        h.manejar(&entrada(desde_arriba(100.0, 100.0), true), &mut doc);
        h.manejar(&entrada(desde_arriba(101.0, 101.0), false), &mut doc);
        h.aplicar_medida(&Entrada::Valores(vec![200.0, 100.0, 50.0]), &mut doc);
        let segunda = doc
            .proyecto
            .piezas
            .values()
            .nth(1)
            .cloned()
            .unwrap_or_else(|| panic!("hay dos"));
        let (min, max) = segunda.caja_envolvente();
        assert!((min.z - 18.0).abs() < 1e-9, "{min:?}");
        assert!((max.z - 68.0).abs() < 1e-9, "{max:?}");
    }

    #[test]
    fn esc_vuelve_a_empezar_sin_crear_nada() {
        let mut doc = documento();
        let mut h = PiezaNueva::default();
        h.manejar(&entrada(desde_arriba(0.0, 0.0), true), &mut doc);
        assert!(h.cancelar());
        assert!(!h.cancelar(), "ya no había nada que cancelar");
        assert!(doc.proyecto.piezas.is_empty());
    }

    #[test]
    fn el_valor_escrito_sigue_el_sentido_del_mouse() {
        assert_eq!(con_signo(600.0, 35.0), 600.0);
        assert_eq!(con_signo(600.0, -35.0), -600.0);
        assert_eq!(con_signo(600.0, 0.0), 600.0);
        // Un valor negativo escrito invierte el sentido.
        assert_eq!(con_signo(-18.0, 5.0), -18.0);
    }

    #[test]
    fn redondear_un_punto_lo_deja_sobre_la_cara() {
        let plano = Plano {
            ejes: [DVec3::X, DVec3::Z, -DVec3::Y],
        };
        let p = redondear_punto(DVec3::new(10.4, -18.0, 3.6), &plano);
        assert_eq!(p, DVec3::new(10.0, -18.0, 4.0));
    }
}
