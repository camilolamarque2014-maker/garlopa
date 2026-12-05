//! Deshacer y rehacer, sin límite durante la sesión.

use crate::comando::{Comando, ErrorModelo};
use crate::proyecto::Proyecto;

/// Un paso del historial: el comando que lo revierte y su descripción para la interfaz
/// (la arma la app con sus cadenas; `nucleo` no tiene textos de interfaz).
#[derive(Clone, Debug)]
struct Paso {
    descripcion: String,
    inverso: Comando,
}

#[derive(Clone, Debug, Default)]
pub struct Historial {
    deshacer: Vec<Paso>,
    rehacer: Vec<Paso>,
    /// Cuenta cada cambio (hacer, deshacer o rehacer). Sirve para saber si hay que
    /// redibujar y si hay cambios sin guardar.
    revision: u64,
    /// Revisión del último guardado.
    revision_guardada: u64,
}

impl Historial {
    /// Aplica un comando nuevo. Borra lo que se podía rehacer.
    pub fn ejecutar(
        &mut self,
        proyecto: &mut Proyecto,
        comando: Comando,
        descripcion: impl Into<String>,
    ) -> Result<(), ErrorModelo> {
        let inverso = comando.aplicar(proyecto)?;
        self.deshacer.push(Paso {
            descripcion: descripcion.into(),
            inverso,
        });
        self.rehacer.clear();
        self.revision += 1;
        Ok(())
    }

    /// Deshace el último paso. Devuelve su descripción, o `None` si no había nada.
    pub fn deshacer(&mut self, proyecto: &mut Proyecto) -> Result<Option<String>, ErrorModelo> {
        let d = mover(&mut self.deshacer, &mut self.rehacer, proyecto)?;
        if d.is_some() {
            self.revision += 1;
        }
        Ok(d)
    }

    /// Rehace el último paso deshecho.
    pub fn rehacer(&mut self, proyecto: &mut Proyecto) -> Result<Option<String>, ErrorModelo> {
        let d = mover(&mut self.rehacer, &mut self.deshacer, proyecto)?;
        if d.is_some() {
            self.revision += 1;
        }
        Ok(d)
    }

    pub fn descripcion_deshacer(&self) -> Option<&str> {
        self.deshacer.last().map(|p| p.descripcion.as_str())
    }

    pub fn descripcion_rehacer(&self) -> Option<&str> {
        self.rehacer.last().map(|p| p.descripcion.as_str())
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn marcar_guardado(&mut self) {
        self.revision_guardada = self.revision;
    }

    pub fn hay_cambios_sin_guardar(&self) -> bool {
        self.revision != self.revision_guardada
    }

    /// Hace que el proyecto figure con cambios sin guardar aunque no se haya tocado (por
    /// ejemplo, uno recuperado del guardado automático).
    pub fn olvidar_guardado(&mut self) {
        // `revision` cuenta de a uno desde 0: nunca llega a este valor.
        self.revision_guardada = u64::MAX;
    }

    /// Vacía el historial al cambiar de proyecto (Nuevo, Abrir). La revisión sigue
    /// avanzando, para que nada confunda el proyecto nuevo con el anterior.
    pub fn reiniciar(&mut self) {
        self.deshacer.clear();
        self.rehacer.clear();
        self.revision += 1;
        self.revision_guardada = self.revision;
    }
}

/// Saca el último paso de `desde`, lo aplica y deja su inverso en `hacia`.
fn mover(
    desde: &mut Vec<Paso>,
    hacia: &mut Vec<Paso>,
    proyecto: &mut Proyecto,
) -> Result<Option<String>, ErrorModelo> {
    let Some(paso) = desde.pop() else {
        return Ok(None);
    };
    match paso.inverso.clone().aplicar(proyecto) {
        Ok(contrario) => {
            hacia.push(Paso {
                descripcion: paso.descripcion.clone(),
                inverso: contrario,
            });
            Ok(Some(paso.descripcion))
        }
        Err(e) => {
            // No debería pasar: el proyecto solo cambia por comandos. Si pasa, el paso
            // queda donde estaba y se avisa.
            desde.push(paso);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::material::IdMaterial;
    use crate::pieza::Pieza;

    fn crear(p: &mut Proyecto) -> Comando {
        let id = p.reservar_id();
        let pieza = Pieza::desde_caja(
            id,
            DVec3::ZERO,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [600.0, 400.0, 18.0],
            IdMaterial::from("pino_elliottii_taeda"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"));
        Comando::CrearPiezas(vec![pieza])
    }

    fn ok<T>(r: Result<T, ErrorModelo>) -> T {
        r.unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn deshacer_y_rehacer_varios_pasos() {
        let mut p = Proyecto::nuevo();
        let mut h = Historial::default();
        for _ in 0..3 {
            let c = crear(&mut p);
            ok(h.ejecutar(&mut p, c, "Pieza nueva"));
        }
        assert_eq!(p.piezas.len(), 3);
        assert_eq!(h.descripcion_deshacer(), Some("Pieza nueva"));

        assert_eq!(ok(h.deshacer(&mut p)).as_deref(), Some("Pieza nueva"));
        assert_eq!(ok(h.deshacer(&mut p)).as_deref(), Some("Pieza nueva"));
        assert_eq!(p.piezas.len(), 1);
        assert_eq!(ok(h.rehacer(&mut p)).as_deref(), Some("Pieza nueva"));
        assert_eq!(p.piezas.len(), 2);
        ok(h.deshacer(&mut p));
        ok(h.deshacer(&mut p));
        assert_eq!(p.piezas.len(), 0);
        assert_eq!(ok(h.deshacer(&mut p)), None, "no queda nada para deshacer");
        for _ in 0..3 {
            ok(h.rehacer(&mut p));
        }
        assert_eq!(p.piezas.len(), 3);
        assert_eq!(ok(h.rehacer(&mut p)), None);
    }

    #[test]
    fn un_comando_nuevo_borra_lo_que_se_podia_rehacer() {
        let mut p = Proyecto::nuevo();
        let mut h = Historial::default();
        let c = crear(&mut p);
        ok(h.ejecutar(&mut p, c, "a"));
        ok(h.deshacer(&mut p));
        assert_eq!(h.descripcion_rehacer(), Some("a"));
        let c = crear(&mut p);
        ok(h.ejecutar(&mut p, c, "b"));
        assert_eq!(h.descripcion_rehacer(), None);
    }

    #[test]
    fn un_comando_que_falla_no_entra_al_historial() {
        let mut p = Proyecto::nuevo();
        let mut h = Historial::default();
        assert!(
            h.ejecutar(&mut p, Comando::BorrarPiezas(vec![]), "x")
                .is_err()
        );
        assert_eq!(h.descripcion_deshacer(), None);
        assert_eq!(h.revision(), 0);
    }

    #[test]
    fn cambios_sin_guardar() {
        let mut p = Proyecto::nuevo();
        let mut h = Historial::default();
        assert!(!h.hay_cambios_sin_guardar());
        let c = crear(&mut p);
        ok(h.ejecutar(&mut p, c, "a"));
        assert!(h.hay_cambios_sin_guardar());
        h.marcar_guardado();
        assert!(!h.hay_cambios_sin_guardar());
        ok(h.deshacer(&mut p));
        assert!(h.hay_cambios_sin_guardar());
    }

    #[test]
    fn reiniciar_vacia_y_queda_guardado() {
        let mut p = Proyecto::nuevo();
        let mut h = Historial::default();
        let c = crear(&mut p);
        ok(h.ejecutar(&mut p, c, "a"));
        let antes = h.revision();
        h.reiniciar();
        assert_eq!(h.descripcion_deshacer(), None);
        assert!(!h.hay_cambios_sin_guardar());
        assert!(h.revision() > antes);
        h.olvidar_guardado();
        assert!(h.hay_cambios_sin_guardar());
    }
}
