//! Paneles acoplables de la derecha: Propiedades, Árbol de piezas, Materiales, Herrajes y
//! ensambles, Simulación, Etiquetas y Despiece.

pub mod arbol;
pub mod armado;
pub mod despiece;
pub mod etiquetas;
pub mod materiales;
pub mod propiedades;
pub mod simulacion;
pub mod uniones;

use egui::RichText;
use nucleo::IdMaterial;
use nucleo::material::Categoria;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::{self, Paleta};

/// Lo que recuerdan los paneles entre cuadros (textos a medio escribir, filtros…).
#[derive(Default)]
pub struct EstadoPaneles {
    pub propiedades: propiedades::Estado,
    pub arbol: arbol::Estado,
    pub materiales: materiales::Estado,
    pub uniones: uniones::Estado,
    pub despiece: despiece::Estado,
    pub simulacion: simulacion::Estado,
    pub etiquetas: etiquetas::Estado,
    pub armado: armado::Estado,
}

/// Contenido de un panel con su margen.
pub fn con_margen<R>(ui: &mut egui::Ui, contenido: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(tema::MARGEN_PANEL)
        .show(ui, contenido)
        .inner
}

/// Texto tenue para un panel vacío.
pub fn texto_vacio(ui: &mut egui::Ui, paleta: &Paleta, texto: &str) {
    con_margen(ui, |ui| {
        ui.label(RichText::new(texto).color(paleta.texto_tenue));
    });
}

/// Lista de materiales agrupada por categoría (catálogo y propios), para un menú
/// desplegable. Devuelve el elegido, si se eligió uno.
pub fn lista_materiales(
    ui: &mut egui::Ui,
    doc: &Documento,
    actual: Option<&IdMaterial>,
    paleta: &Paleta,
) -> Option<IdMaterial> {
    let mut elegido = None;
    let mut titulo = None;
    for m in doc.materiales() {
        let propio = doc.es_material_propio(m.id());
        let este = if propio {
            t::MAT_PROPIOS
        } else {
            nombre_categoria(m.categoria())
        };
        if titulo != Some(este) {
            titulo = Some(este);
            ui.label(
                RichText::new(este)
                    .small()
                    .strong()
                    .color(paleta.texto_tenue),
            );
        }
        if ui
            .selectable_label(Some(m.id()) == actual, m.nombre())
            .clicked()
        {
            elegido = Some(m.id().clone());
        }
    }
    elegido
}

pub fn nombre_categoria(c: Categoria) -> &'static str {
    match c {
        Categoria::Dura => t::CATEGORIA_DURA,
        Categoria::Semidura => t::CATEGORIA_SEMIDURA,
        Categoria::Blanda => t::CATEGORIA_BLANDA,
        Categoria::Tablero => t::CATEGORIA_TABLERO,
    }
}
