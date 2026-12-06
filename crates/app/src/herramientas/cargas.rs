//! Cargas (K, de kilos): pone peso sobre una pieza para la simulación (especificación 6.1).
//!
//! - Clic en una pieza: una carga repartida en toda la pieza.
//! - Ctrl + clic: una carga puntual en el punto del clic.
//!
//! Con un preset elegido en el panel Simulación («Libros», «Persona sentada»), la carga se
//! crea con su peso. Si no, después del clic se escriben los kg en la caja de medidas y
//! Enter. Las cargas escritas a mano quedan como sostenidas (del lado seguro: suman la
//! fluencia); en el panel se puede cambiar.

use geometria::picking;
use glam::DVec3;
use nucleo::carga::{Carga, TipoCarga};
use nucleo::datos_simulacion::TipoPreset;
use nucleo::medida::Entrada;
use nucleo::{Comando, IdPieza};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::{AjustesEscena, EntradaVisor, valores};

/// Una pieza elegida que espera los kg.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pendiente {
    pieza: IdPieza,
    /// En los ejes de la pieza; `None` para una carga repartida.
    local: Option<DVec3>,
}

#[derive(Default)]
pub struct Cargas {
    bajo_mouse: Option<IdPieza>,
    pendiente: Option<Pendiente>,
    version: u64,
}

impl Cargas {
    pub fn instruccion(&self) -> &'static str {
        if self.pendiente.is_some() {
            t::INSTRUCCION_CARGAS_PESO
        } else {
            t::INSTRUCCION_CARGAS
        }
    }

    pub fn medidas(&self) -> (&'static str, String) {
        (t::MEDIDAS_PESO, String::new())
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn manejar(&mut self, e: &EntradaVisor, doc: &mut Documento) {
        let impacto = e
            .rayo
            .and_then(|r| picking::pieza_bajo_rayo(&r, doc.piezas_elegibles(), &e.mallas));
        let bajo = impacto.map(|(id, _)| id);
        if bajo != self.bajo_mouse {
            self.bajo_mouse = bajo;
            self.version += 1;
        }
        if !e.clic {
            return;
        }
        let Some((id, i)) = impacto else {
            return;
        };
        let Some(p) = doc.proyecto.pieza(id) else {
            return;
        };
        let local = e.ctrl.then(|| p.transformacion.invertir(i.punto));
        let (largo, ancho) = (p.medidas.largo, p.medidas.ancho);
        // Con un preset con dato, la carga sale directo.
        let preset = doc.preset_carga.as_ref().and_then(|elegido| {
            doc.datos_simulacion
                .presets_carga
                .iter()
                .find(|x| &x.id == elegido)
        });
        if let Some(preset) = preset.cloned() {
            let Some(kg) = preset.kg_para(largo, ancho) else {
                doc.avisar_error(t::ERROR_PRESET_SIN_DATO.to_owned());
                return;
            };
            let tipo = match preset.tipo {
                TipoPreset::Puntual => TipoCarga::Puntual {
                    kg,
                    local: local.unwrap_or_else(|| p.transformacion.invertir(i.punto)),
                },
                _ => TipoCarga::Distribuida { kg },
            };
            crear(doc, id, tipo, preset.nombre, preset.sostenida);
            return;
        }
        self.pendiente = Some(Pendiente { pieza: id, local });
        self.version += 1;
    }

    /// Los kg escritos en la caja de medidas.
    pub fn aplicar_medida(&mut self, entrada: &Entrada, doc: &mut Documento) {
        let Some(v) = valores(entrada, doc) else {
            return;
        };
        let Some(&kg) = v.first() else {
            return;
        };
        let Some(pendiente) = self.pendiente else {
            doc.avisar(t::MENSAJE_CARGAS_PRIMERO_PIEZA.to_owned());
            return;
        };
        if !(kg.is_finite() && kg > 0.0) {
            doc.avisar_error(t::ERROR_CARGA_KG.to_owned());
            return;
        }
        let tipo = match pendiente.local {
            Some(local) => TipoCarga::Puntual { kg, local },
            None => TipoCarga::Distribuida { kg },
        };
        if crear(doc, pendiente.pieza, tipo, String::new(), true) {
            self.pendiente = None;
            self.version += 1;
        }
    }

    pub fn cancelar(&mut self) -> bool {
        let habia = self.pendiente.take().is_some();
        if habia {
            self.version += 1;
        }
        habia
    }

    pub fn ajustes_escena(&self) -> AjustesEscena {
        let mut a = AjustesEscena::default();
        a.resaltadas.extend(self.bajo_mouse);
        a.resaltadas.extend(self.pendiente.map(|p| p.pieza));
        a
    }
}

fn crear(
    doc: &mut Documento,
    pieza: IdPieza,
    tipo: TipoCarga,
    nombre: String,
    sostenida: bool,
) -> bool {
    let carga = Carga {
        id: doc.proyecto.reservar_id_carga(),
        pieza,
        tipo,
        sostenida,
        nombre,
    };
    doc.ejecutar(Comando::CrearCargas(vec![carga]), t::ACCION_CARGAR)
}
