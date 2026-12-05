//! Perfil de taller (especificación, sección 1): qué herramientas tiene el usuario, para
//! marcar cada ensamble como «Lo podés hacer» o «Necesitás: …».
//!
//! Se pueden guardar varios perfiles («Mi casa», «Taller de la escuela»). Van en las
//! preferencias de la app, no en el proyecto: el mismo proyecto se abre en talleres
//! distintos.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Una herramienta del catálogo (`data/herramientas.json`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Herramienta {
    pub id: String,
    pub nombre: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GrupoHerramientas {
    pub id: String,
    pub nombre: String,
    pub herramientas: Vec<Herramienta>,
}

/// Qué hace falta para un ensamble: cada alternativa alcanza sola, y dentro de una
/// alternativa hacen falta todas sus herramientas.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Requisito {
    pub ensamble: String,
    pub alternativas: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerfilTaller {
    pub nombre: String,
    /// Ids de las herramientas que tiene.
    pub herramientas: BTreeSet<String>,
}

/// Los perfiles guardados y cuál se usa.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taller {
    pub perfiles: Vec<PerfilTaller>,
    pub activo: usize,
}

impl Taller {
    pub fn activo(&self) -> Option<&PerfilTaller> {
        self.perfiles.get(self.activo)
    }

    pub fn activo_mut(&mut self) -> Option<&mut PerfilTaller> {
        self.perfiles.get_mut(self.activo)
    }

    /// Agrega un perfil y lo deja activo.
    pub fn agregar(&mut self, perfil: PerfilTaller) {
        self.perfiles.push(perfil);
        self.activo = self.perfiles.len() - 1;
    }

    /// Saca el perfil activo; queda activo el anterior.
    pub fn sacar_activo(&mut self) {
        if self.activo < self.perfiles.len() {
            self.perfiles.remove(self.activo);
        }
        self.activo = self.activo.saturating_sub(1);
    }
}

/// Lo que dice el perfil de un ensamble.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Disponibilidad {
    LoPodesHacer,
    /// Los ids de las herramientas que faltan en la alternativa más cercana (la que
    /// necesita menos herramientas nuevas).
    Necesitas(Vec<String>),
    /// `herramientas.json` no dice nada de este ensamble.
    SinDatos,
}

/// Evalúa un ensamble con un perfil.
pub fn evaluar(requisitos: &[Requisito], ensamble: &str, perfil: &PerfilTaller) -> Disponibilidad {
    let Some(r) = requisitos.iter().find(|r| r.ensamble == ensamble) else {
        return Disponibilidad::SinDatos;
    };
    let faltantes = |alt: &Vec<String>| -> Vec<String> {
        alt.iter()
            .filter(|h| !perfil.herramientas.contains(*h))
            .cloned()
            .collect()
    };
    match r.alternativas.iter().map(faltantes).min_by_key(Vec::len) {
        None => Disponibilidad::SinDatos,
        Some(f) if f.is_empty() => Disponibilidad::LoPodesHacer,
        Some(f) => Disponibilidad::Necesitas(f),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requisitos() -> Vec<Requisito> {
        vec![Requisito {
            ensamble: "cola_milano_pasante".into(),
            alternativas: vec![
                vec!["serrucho_costilla".into(), "formones".into()],
                vec!["router".into(), "plantilla_cola_milano".into()],
            ],
        }]
    }

    fn perfil(herramientas: &[&str]) -> PerfilTaller {
        PerfilTaller {
            nombre: "Prueba".into(),
            herramientas: herramientas.iter().map(|h| (*h).to_owned()).collect(),
        }
    }

    #[test]
    fn una_alternativa_completa_alcanza() {
        let p = perfil(&["router", "plantilla_cola_milano"]);
        assert_eq!(
            evaluar(&requisitos(), "cola_milano_pasante", &p),
            Disponibilidad::LoPodesHacer
        );
    }

    #[test]
    fn dice_lo_que_falta_de_la_alternativa_mas_cercana() {
        // Con formones le falta solo el serrucho de costilla; con la otra le faltarían dos.
        let p = perfil(&["formones"]);
        assert_eq!(
            evaluar(&requisitos(), "cola_milano_pasante", &p),
            Disponibilidad::Necesitas(vec!["serrucho_costilla".into()])
        );
        assert_eq!(
            evaluar(&requisitos(), "inglete_simple", &p),
            Disponibilidad::SinDatos
        );
    }

    #[test]
    fn agregar_y_sacar_perfiles() {
        let mut t = Taller::default();
        assert!(t.activo().is_none());
        t.agregar(perfil(&[]));
        t.agregar(PerfilTaller {
            nombre: "Escuela".into(),
            ..perfil(&["router"])
        });
        assert_eq!(t.activo().map(|p| p.nombre.as_str()), Some("Escuela"));
        t.sacar_activo();
        assert_eq!(t.activo().map(|p| p.nombre.as_str()), Some("Prueba"));
        let json = serde_json::to_string(&t).unwrap_or_else(|e| panic!("{e}"));
        let leido: Taller = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(leido, t);
    }
}
