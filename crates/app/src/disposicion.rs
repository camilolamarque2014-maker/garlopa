//! Las pestañas acoplables (egui_dock): cuáles hay, cómo arrancan, cómo se cierran y se
//! vuelven a abrir desde Ver → Paneles, y cómo se recuerda su disposición entre sesiones.

use egui_dock::{
    AccessibilityTranslations, DockState, LeafTranslations, NodeIndex, TabContextMenuTranslations,
    Translations,
};
use serde::{Deserialize, Serialize};

use crate::cadenas as t;

/// Las pestañas que se pueden acomodar con egui_dock.
///
/// Los nombres de las variantes se guardan en las preferencias (la disposición): no
/// renombrarlas sin migrar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Pestana {
    Visor,
    Propiedades,
    Arbol,
    Materiales,
    Uniones,
    Despiece,
    Simulacion,
    Etiquetas,
    Armado,
}

impl Pestana {
    pub const TODAS: [Pestana; 9] = [
        Pestana::Visor,
        Pestana::Propiedades,
        Pestana::Arbol,
        Pestana::Materiales,
        Pestana::Uniones,
        Pestana::Despiece,
        Pestana::Simulacion,
        Pestana::Etiquetas,
        Pestana::Armado,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Pestana::Visor => t::PESTANA_VISOR,
            Pestana::Propiedades => t::PESTANA_PROPIEDADES,
            Pestana::Arbol => t::PESTANA_ARBOL,
            Pestana::Materiales => t::PESTANA_MATERIALES,
            Pestana::Uniones => t::PESTANA_UNIONES,
            Pestana::Despiece => t::PESTANA_DESPIECE,
            Pestana::Simulacion => t::PESTANA_SIMULACION,
            Pestana::Etiquetas => t::PESTANA_ETIQUETAS,
            Pestana::Armado => t::PESTANA_ARMADO,
        }
    }

    /// El visor no se cierra nunca: sin él no queda nada que mirar.
    pub fn se_cierra(self) -> bool {
        self != Pestana::Visor
    }
}

/// Visor 3D al centro (con el despiece, que necesita el ancho) y, a la derecha, dos
/// grupos de paneles: arriba los de la pieza (Propiedades, Herrajes, Simulación) y abajo
/// los del proyecto (Árbol, Etiquetas, Materiales). Partida en dos, cada barra de pestañas
/// entra entera con sus cruces de cerrar.
pub fn inicial() -> DockState<Pestana> {
    let mut dock =
        DockState::new(vec![Pestana::Visor, Pestana::Despiece]).with_translations(traducciones());
    let [_, derecha] = dock.main_surface_mut().split_right(
        NodeIndex::root(),
        0.76,
        vec![Pestana::Propiedades, Pestana::Uniones, Pestana::Simulacion],
    );
    dock.main_surface_mut().split_below(
        derecha,
        0.6,
        vec![
            Pestana::Arbol,
            Pestana::Etiquetas,
            Pestana::Materiales,
            Pestana::Armado,
        ],
    );
    dock
}

/// La disposición en JSON, para las preferencias.
pub fn guardar(dock: &DockState<Pestana>) -> Result<String, String> {
    serde_json::to_string(dock).map_err(|e| e.to_string())
}

/// Lee una disposición guardada. Si está rota, o no tiene el visor en la ventana principal,
/// o repite una pestaña, devuelve `None` y se usa la inicial.
pub fn leer(json: &str) -> Option<DockState<Pestana>> {
    // Los rectángulos que todavía no se dibujaron son infinitos y JSON los escribe como
    // `null`; se leen como 0 (egui_dock los vuelve a calcular en el primer cuadro).
    let json = json
        .replace("\"x\":null", "\"x\":0.0")
        .replace("\"y\":null", "\"y\":0.0");
    let dock: DockState<Pestana> = serde_json::from_str(&json).ok()?;
    let mut vistas = Vec::new();
    for (_, tab) in dock.iter_all_tabs() {
        if vistas.contains(tab) {
            return None;
        }
        vistas.push(*tab);
    }
    // Las traducciones no se guardan con la disposición.
    dock.main_surface()
        .find_tab(&Pestana::Visor)
        .is_some()
        .then(|| dock.with_translations(traducciones()))
}

/// Los textos de egui_dock (menú del clic derecho en una pestaña, ventanas sueltas).
fn traducciones() -> Translations {
    Translations {
        tab_context_menu: TabContextMenuTranslations {
            close_button: t::DOCK_CERRAR.to_owned(),
            eject_button: t::DOCK_SOLTAR.to_owned(),
            hide_tab_bar_button: t::DOCK_OCULTAR_BARRA.to_owned(),
            show_tab_bar_button: t::DOCK_MOSTRAR_BARRA.to_owned(),
        },
        leaf: LeafTranslations {
            close_button_disabled_tooltip: t::DOCK_NO_SE_CIERRA.to_owned(),
            close_all_button: t::DOCK_CERRAR_VENTANA.to_owned(),
            close_all_button_menu_hint: t::DOCK_CERRAR_VENTANA_AYUDA.to_owned(),
            close_all_button_modifier_hint: t::DOCK_CERRAR_VENTANA_AYUDA.to_owned(),
            close_all_button_modifier_menu_hint: t::DOCK_CERRAR_VENTANA_AYUDA.to_owned(),
            close_all_button_disabled_tooltip: t::DOCK_NO_SE_CIERRA.to_owned(),
            minimize_button: t::DOCK_MINIMIZAR.to_owned(),
            minimize_button_menu_hint: t::DOCK_MINIMIZAR.to_owned(),
            minimize_button_modifier_hint: t::DOCK_MINIMIZAR.to_owned(),
            minimize_button_modifier_menu_hint: t::DOCK_MINIMIZAR.to_owned(),
        },
        accessibility: AccessibilityTranslations {
            close_button: t::DOCK_CERRAR.to_owned(),
            add_button: t::DOCK_AGREGAR.to_owned(),
            close_all_button: t::DOCK_CERRAR_VENTANA.to_owned(),
            collapse_button: t::DOCK_MINIMIZAR.to_owned(),
            expand_button: t::DOCK_EXPANDIR.to_owned(),
            expand_window_button: t::DOCK_EXPANDIR.to_owned(),
        },
    }
}

pub fn abierta(dock: &DockState<Pestana>, tab: Pestana) -> bool {
    dock.find_tab(&tab).is_some()
}

/// Trae una pestaña al frente. Si estaba cerrada, la abre junto a los otros paneles (o, si
/// no queda ninguno, en una columna nueva a la derecha del visor).
pub fn mostrar(dock: &mut DockState<Pestana>, tab: Pestana) {
    if !abierta(dock, tab) {
        // Al lado de un panel lateral; el despiece comparte lugar con el visor y no cuenta.
        let vecina = dock
            .find_tab_from(|p| !matches!(p, Pestana::Visor | Pestana::Despiece))
            .or_else(|| dock.find_tab_from(|p| *p != Pestana::Visor));
        let agregada = vecina.is_some_and(|lugar| match dock.leaf_mut(lugar.node_path()) {
            Ok(hoja) => {
                hoja.append_tab(tab);
                true
            }
            Err(_) => false,
        });
        if !agregada {
            dock.main_surface_mut()
                .split_right(NodeIndex::root(), 0.76, vec![tab]);
        }
    }
    if let Some(lugar) = dock.find_tab(&tab) {
        dock.set_active_tab(lugar).ok();
    }
}

/// Cierra una pestaña (salvo el visor).
pub fn cerrar(dock: &mut DockState<Pestana>, tab: Pestana) {
    if !tab.se_cierra() {
        return;
    }
    if let Some(lugar) = dock.find_tab(&tab) {
        dock.remove_tab(lugar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pestanas(dock: &DockState<Pestana>) -> Vec<Pestana> {
        dock.iter_all_tabs().map(|(_, tab)| *tab).collect()
    }

    #[test]
    fn la_disposicion_inicial_tiene_todas_las_pestanas() {
        let hay = pestanas(&inicial());
        for p in Pestana::TODAS {
            assert!(hay.contains(&p), "falta la pestaña {p:?}");
        }
        assert_eq!(hay.len(), Pestana::TODAS.len());
    }

    #[test]
    fn la_disposicion_va_y_vuelve_por_json() {
        let mut dock = inicial();
        cerrar(&mut dock, Pestana::Materiales);
        let json = guardar(&dock).unwrap_or_else(|e| panic!("{e}"));
        let leida = leer(&json).unwrap_or_else(|| panic!("no se leyó"));
        assert_eq!(pestanas(&leida), pestanas(&dock));
        assert!(!abierta(&leida, Pestana::Materiales));
    }

    #[test]
    fn una_disposicion_rota_o_sin_visor_no_se_usa() {
        assert!(leer("no es json").is_none());
        let sin_visor = DockState::new(vec![Pestana::Propiedades]);
        let json = guardar(&sin_visor).unwrap_or_else(|e| panic!("{e}"));
        assert!(leer(&json).is_none());
        let repetida = DockState::new(vec![Pestana::Visor, Pestana::Visor]);
        let json = guardar(&repetida).unwrap_or_else(|e| panic!("{e}"));
        assert!(leer(&json).is_none());
    }

    #[test]
    fn cerrar_y_volver_a_abrir() {
        let mut dock = inicial();
        cerrar(&mut dock, Pestana::Visor);
        assert!(abierta(&dock, Pestana::Visor), "el visor no se cierra");

        cerrar(&mut dock, Pestana::Arbol);
        assert!(!abierta(&dock, Pestana::Arbol));
        mostrar(&mut dock, Pestana::Arbol);
        // Vuelve junto a los otros paneles laterales, no junto al visor.
        let lugar = dock.find_tab(&Pestana::Arbol).unwrap_or_else(|| panic!());
        let visor = dock.find_tab(&Pestana::Visor).unwrap_or_else(|| panic!());
        assert_ne!(lugar.node_path(), visor.node_path());
        assert_eq!(pestanas(&dock).len(), Pestana::TODAS.len());
    }

    #[test]
    fn sin_paneles_laterales_se_abre_una_columna_nueva() {
        let mut dock = DockState::new(vec![Pestana::Visor]);
        mostrar(&mut dock, Pestana::Etiquetas);
        let visor = dock.find_tab(&Pestana::Visor).unwrap_or_else(|| panic!());
        let etiquetas = dock
            .find_tab(&Pestana::Etiquetas)
            .unwrap_or_else(|| panic!());
        assert_ne!(visor.node_path(), etiquetas.node_path());
    }
}
