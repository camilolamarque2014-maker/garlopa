//! Panel Herrajes y ensambles: con dos piezas seleccionadas muestra cómo se tocan, sus
//! uniones y las que se pueden agregar. Una unión nueva o editada se ve primero como vista
//! previa (en rayos X) y se aplica con un botón: cada cambio es un comando.

use egui::{DragValue, RichText};
use geometria::contacto::{Contacto, TipoContacto, contacto};
use geometria::uniones::{Estado as EstadoUnion, admite, calcular_en};
use nucleo::herrajes::{PiezasDeLaUnion, TipoMaterial};
use nucleo::material::Categoria;
use nucleo::union::{Parametros, TipoUnion};
use nucleo::{IdPieza, IdUnion, Pieza, Union};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::{con_margen, texto_vacio};
use crate::tema::Paleta;

/// Id de la vista previa de una unión nueva (los ids de verdad empiezan en 1).
const ID_PREVIA: IdUnion = IdUnion(0);

/// La unión que se está armando o editando.
#[derive(Clone, Debug)]
struct Propuesta {
    piezas: [IdPieza; 2],
    /// `None` si es nueva.
    editando: Option<IdUnion>,
    parametros: Parametros,
}

#[derive(Default)]
pub struct Estado {
    propuesta: Option<Propuesta>,
}

pub fn ui(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    let ids: Vec<IdPieza> = doc.seleccion().iter().copied().collect();
    let par = match ids.as_slice() {
        [a, b] => match (doc.proyecto.pieza(*a), doc.proyecto.pieza(*b)) {
            (Some(a), Some(b)) => Some((a.clone(), b.clone())),
            _ => None,
        },
        _ => None,
    };
    // La propuesta solo vale mientras estén seleccionadas sus dos piezas.
    if let Some(p) = &estado.propuesta {
        let mismas = par
            .as_ref()
            .is_some_and(|(a, b)| p.piezas.contains(&a.id) && p.piezas.contains(&b.id));
        let existe = p
            .editando
            .is_none_or(|id| doc.proyecto.uniones.contains_key(&id));
        if !mismas || !existe {
            estado.propuesta = None;
        }
    }

    match (&par, ids.len()) {
        (Some((a, b)), _) => con_margen(ui, |ui| dos_piezas(ui, doc, paleta, estado, a, b)),
        (None, 1) => con_margen(ui, |ui| una_pieza(ui, doc, paleta, ids[0])),
        _ => texto_vacio(ui, paleta, t::UNIONES_VACIO),
    }

    let previa = estado.propuesta.as_ref().map(|p| Union {
        id: p.editando.unwrap_or(ID_PREVIA),
        piezas: p.piezas,
        parametros: p.parametros.clone(),
    });
    doc.poner_previa_union(previa);
}

fn dos_piezas(
    ui: &mut egui::Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    estado: &mut Estado,
    a: &Pieza,
    b: &Pieza,
) {
    ui.label(RichText::new(format!("{}  +  {}", a.nombre, b.nombre)).strong());
    let c = contacto(a, b);
    let texto_contacto = c
        .as_ref()
        .map_or(t::CONTACTO_NINGUNO, |c| nombre_contacto(c.tipo));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t::UNIONES_CONTACTO).color(paleta.texto_tenue));
        ui.label(texto_contacto);
    });
    if c.is_none() {
        ui.label(RichText::new(t::CONTACTO_NINGUNO_AYUDA).color(paleta.texto_tenue));
    }
    ui.add_space(8.0);

    // Uniones que ya tienen.
    let existentes: Vec<Union> = doc.uniones_entre(a.id, b.id).cloned().collect();
    if !existentes.is_empty() {
        ui.label(RichText::new(t::UNIONES_EXISTENTES).strong());
        for u in &existentes {
            let editando = estado
                .propuesta
                .as_ref()
                .is_some_and(|p| p.editando == Some(u.id));
            ui.horizontal(|ui| {
                ui.label(descripcion_union(u));
                estado_union(ui, doc, paleta, u);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t::UNIONES_BORRAR).clicked() {
                        doc.borrar_union(u.id);
                        if editando {
                            estado.propuesta = None;
                        }
                    }
                    if ui
                        .add_enabled(!editando, egui::Button::new(t::UNIONES_EDITAR))
                        .clicked()
                    {
                        estado.propuesta = Some(Propuesta {
                            piezas: u.piezas,
                            editando: Some(u.id),
                            parametros: u.parametros.clone(),
                        });
                    }
                });
            });
        }
        ui.add_space(8.0);
    }

    // Uniones que se pueden agregar.
    if let Some(c) = &c
        && estado.propuesta.is_none()
    {
        ui.label(RichText::new(t::UNIONES_AGREGAR).strong());
        for tipo in TipoUnion::TODAS {
            let parametros = propuesta_inicial(doc, tipo, c);
            let sirve = parametros.as_ref().is_some_and(|p| admite(p, c.tipo));
            let r = ui.add_enabled(sirve, egui::Button::new(nombre_union(tipo)));
            let r = match (&parametros, sirve) {
                (_, true) => r.on_hover_text(ayuda_union(tipo)),
                (None, false) => r.on_disabled_hover_text(t::UNIONES_SIN_DATOS),
                (Some(_), false) => r.on_disabled_hover_text(t::UNIONES_NO_SIRVE_A_TOPE),
            };
            if r.clicked()
                && let Some(parametros) = parametros
            {
                estado.propuesta = Some(Propuesta {
                    piezas: [a.id, b.id],
                    editando: None,
                    parametros,
                });
            }
        }
    }

    if let Some(p) = &mut estado.propuesta {
        ui.add_space(4.0);
        ui.separator();
        let titulo = if p.editando.is_some() {
            t::UNIONES_EDITANDO
        } else {
            t::UNIONES_NUEVA
        };
        ui.label(
            RichText::new(format!("{titulo}: {}", nombre_union(p.parametros.tipo()))).strong(),
        );
        ui.label(RichText::new(t::UNIONES_VISTA_PREVIA).color(paleta.texto_tenue));
        ui.add_space(4.0);
        editar_parametros(ui, &mut p.parametros);
        if let Parametros::Tornillos {
            agujero_guia,
            avellanado,
            ..
        } = p.parametros
        {
            if agujero_guia == 0.0 {
                ui.colored_label(paleta.aviso, t::UNIONES_SIN_PRE_AGUJERO);
            }
            if avellanado == 0.0 {
                ui.colored_label(paleta.aviso, t::UNIONES_SIN_AVELLANADO);
            }
        }
        let validos = p.parametros.son_validos();
        if !validos {
            ui.colored_label(paleta.error, t::UNIONES_MEDIDAS_INVALIDAS);
        }
        let mut cerrar = false;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(validos, egui::Button::new(t::UNIONES_APLICAR))
                .clicked()
            {
                let hecho = match p.editando {
                    Some(id) => doc.editar_union(id, p.parametros.clone()),
                    None => doc.crear_union(p.piezas, p.parametros.clone()),
                };
                cerrar = hecho;
            }
            if ui.button(t::UNIONES_CANCELAR).clicked() {
                cerrar = true;
            }
        });
        if cerrar {
            estado.propuesta = None;
        }
    }
}

/// Con una sola pieza: la lista de sus uniones.
fn una_pieza(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, id: IdPieza) {
    let uniones: Vec<Union> = doc.proyecto.uniones_de(id).cloned().collect();
    if uniones.is_empty() {
        ui.label(RichText::new(t::UNIONES_PIEZA_SIN_UNIONES).color(paleta.texto_tenue));
        ui.label(RichText::new(t::UNIONES_VACIO).color(paleta.texto_tenue));
        return;
    }
    ui.label(RichText::new(t::UNIONES_DE_LA_PIEZA).strong());
    for u in &uniones {
        let otra = u
            .otra(id)
            .and_then(|o| doc.proyecto.pieza(o))
            .map_or_else(String::new, |p| p.nombre.clone());
        ui.horizontal(|ui| {
            ui.label(format!("{}  ·  {otra}", descripcion_union(u)));
            estado_union(ui, doc, paleta, u);
        });
    }
    ui.add_space(4.0);
    ui.label(RichText::new(t::UNIONES_PARA_EDITAR).color(paleta.texto_tenue));
}

/// Un rótulo chico con el estado de la unión, si no está bien.
fn estado_union(ui: &mut egui::Ui, doc: &Documento, paleta: &Paleta, u: &Union) {
    match calcular_en(u, &doc.proyecto).estado {
        EstadoUnion::Bien => {}
        EstadoUnion::Suelta => {
            ui.colored_label(paleta.aviso, t::UNION_SUELTA)
                .on_hover_text(t::UNION_SUELTA_AYUDA);
        }
        EstadoUnion::NoCompatible(tipo) => {
            ui.colored_label(paleta.aviso, t::UNION_NO_COMPATIBLE)
                .on_hover_text(format!(
                    "{} {}",
                    t::UNION_NO_COMPATIBLE_AYUDA,
                    nombre_contacto(tipo)
                ));
        }
    }
}

fn editar_parametros(ui: &mut egui::Ui, parametros: &mut Parametros) {
    egui::Grid::new("parametros_union")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| match parametros {
            Parametros::Tarugos {
                cantidad,
                diametro,
                largo,
                margen,
                profundidad_base,
                holgura,
            } => {
                campo_cantidad(ui, cantidad);
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(ui, t::PARAM_LARGO, largo, None);
                campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                campo_mm(
                    ui,
                    t::PARAM_PROFUNDIDAD_BASE,
                    profundidad_base,
                    Some(t::PARAM_PROFUNDIDAD_BASE_AYUDA),
                );
                campo_mm(ui, t::PARAM_HOLGURA, holgura, Some(t::PARAM_HOLGURA_AYUDA));
            }
            Parametros::Tornillos {
                cantidad,
                diametro,
                largo,
                margen,
                agujero_paso,
                agujero_guia,
                avellanado,
            } => {
                campo_cantidad(ui, cantidad);
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(ui, t::PARAM_LARGO, largo, None);
                campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                campo_mm(
                    ui,
                    t::PARAM_AGUJERO_PASO,
                    agujero_paso,
                    Some(t::PARAM_AGUJERO_PASO_AYUDA),
                );
                campo_mm(
                    ui,
                    t::PARAM_AGUJERO_GUIA,
                    agujero_guia,
                    Some(t::PARAM_AGUJERO_GUIA_AYUDA),
                );
                campo_mm(
                    ui,
                    t::PARAM_AVELLANADO,
                    avellanado,
                    Some(t::PARAM_AVELLANADO_AYUDA),
                );
            }
        });
}

fn campo_cantidad(ui: &mut egui::Ui, cantidad: &mut u32) {
    ui.label(t::PARAM_CANTIDAD);
    ui.add(DragValue::new(cantidad).range(1..=50).speed(0.05));
    ui.end_row();
}

fn campo_mm(ui: &mut egui::Ui, rotulo: &str, valor: &mut f64, ayuda: Option<&str>) {
    let r = ui.label(rotulo);
    if let Some(a) = ayuda {
        r.on_hover_text(a);
    }
    ui.add(
        DragValue::new(valor)
            .range(0.0..=2000.0)
            .speed(0.1)
            .max_decimals(1)
            .suffix(" mm"),
    );
    ui.end_row();
}

fn descripcion_union(u: &Union) -> String {
    let p = &u.parametros;
    match *p {
        Parametros::Tarugos {
            cantidad,
            diametro,
            largo,
            ..
        } => format!("{cantidad} {} {diametro} × {largo}", t::UNION_TARUGOS_CORTO),
        Parametros::Tornillos {
            cantidad,
            diametro,
            largo,
            ..
        } => format!(
            "{cantidad} {} {diametro} × {largo}",
            t::UNION_TORNILLOS_CORTO
        ),
    }
}

pub fn nombre_contacto(tipo: TipoContacto) -> &'static str {
    match tipo {
        TipoContacto::CaraCara => t::CONTACTO_CARA_CARA,
        TipoContacto::ATopeT => t::CONTACTO_A_TOPE_T,
        TipoContacto::ATopeL => t::CONTACTO_A_TOPE_L,
        TipoContacto::CantoCanto => t::CONTACTO_CANTO_CANTO,
    }
}

fn nombre_union(tipo: TipoUnion) -> &'static str {
    match tipo {
        TipoUnion::Tarugos => t::UNION_TARUGOS,
        TipoUnion::Tornillos => t::UNION_TORNILLOS,
    }
}

fn ayuda_union(tipo: TipoUnion) -> &'static str {
    match tipo {
        TipoUnion::Tarugos => t::UNION_TARUGOS_AYUDA,
        TipoUnion::Tornillos => t::UNION_TORNILLOS_AYUDA,
    }
}

/// Medidas con las que arranca una unión nueva, de los datos con fuentes, según el espesor
/// y el material de las dos piezas.
fn propuesta_inicial(doc: &Documento, tipo: TipoUnion, c: &Contacto) -> Option<Parametros> {
    let base = doc.proyecto.pieza(c.base)?;
    let entrante = doc.proyecto.pieza(c.entrante)?;
    let piezas = PiezasDeLaUnion {
        espesor_base: base.medidas.espesor,
        // El contacto a tope tiene de ancho el espesor de la pieza que apoya el canto.
        espesor_entrante: c.ancho,
        material_base: tipo_material(doc, base),
        material_entrante: tipo_material(doc, entrante),
    };
    doc.herrajes.propuesta(tipo, &piezas)
}

/// Las semiduras cuentan como duras: el pre-agujero va por densidad, y en el catálogo
/// las semiduras están más cerca de las duras que de las blandas.
fn tipo_material(doc: &Documento, p: &Pieza) -> TipoMaterial {
    match doc.material(&p.material).map(|m| m.categoria()) {
        Some(Categoria::Tablero) => TipoMaterial::Tablero,
        Some(Categoria::Blanda) => TipoMaterial::MaderaBlanda,
        Some(Categoria::Dura | Categoria::Semidura) | None => TipoMaterial::MaderaDura,
    }
}
