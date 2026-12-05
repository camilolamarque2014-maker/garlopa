//! Panel Materiales: lista con filtros (categoría, interior/exterior, "apta para…"), ficha
//! completa con la fuente de cada dato y comparación lado a lado de hasta 3 materiales.
//!
//! Materiales propios (versión básica): se duplica uno del catálogo y se le cambia el
//! nombre, el color, la densidad y las notas. Viajan dentro del proyecto.

use std::collections::BTreeSet;

use egui::{Color32, RichText, TextEdit};
use nucleo::IdMaterial;
use nucleo::material::{Categoria, Dato, Material, TipoFuente, color_desde_hex};
use nucleo::medida;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::mm;
use crate::paneles::{con_margen, nombre_categoria};
use crate::tema::Paleta;

/// Cuántos materiales se pueden comparar a la vez.
const MAXIMO_COMPARAR: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Uso {
    #[default]
    Todos,
    Interior,
    Exterior,
}

#[derive(Default)]
pub struct Estado {
    categoria: Option<Categoria>,
    uso: Uso,
    apta: Option<String>,
    elegido: Option<IdMaterial>,
    comparar: Vec<IdMaterial>,
    pub ver_comparacion: bool,
    edicion: Option<Edicion>,
}

/// Campos de un material propio mientras se editan.
struct Edicion {
    id: IdMaterial,
    nombre: String,
    color: [u8; 3],
    densidad: String,
    notas: String,
}

impl Edicion {
    fn desde(m: &Material) -> Self {
        let (nombre, color, densidad, notas) = match m {
            Material::Madera(x) => (
                &x.nombre,
                &x.color_base,
                x.densidad_kg_m3.valor,
                &x.al_trabajarla,
            ),
            Material::Tablero(x) => (
                &x.nombre,
                &x.color_base,
                x.densidad_kg_m3.valor,
                &x.al_trabajarla,
            ),
        };
        Self {
            id: m.id().clone(),
            nombre: nombre.clone(),
            color: color_desde_hex(color).unwrap_or([160, 160, 160]),
            densidad: densidad.map(mm).unwrap_or_default(),
            notas: notas.clone(),
        }
    }

    /// El material con los cambios aplicados.
    fn aplicar(&self, base: &Material) -> Material {
        let mut m = base.renombrado(self.id.clone(), self.nombre.trim().to_owned());
        let color = format!(
            "#{:02X}{:02X}{:02X}",
            self.color[0], self.color[1], self.color[2]
        );
        let densidad = match medida::leer(&self.densidad) {
            Ok(medida::Entrada::Valores(v)) if v.len() == 1 && v[0] > 0.0 => Dato {
                valor: Some(v[0]),
                fuente: Some(t::MAT_DATO_USUARIO.to_owned()),
                ..Dato::default()
            },
            _ => Dato::default(),
        };
        match &mut m {
            Material::Madera(x) => {
                x.color_base = color;
                x.densidad_kg_m3 = densidad;
                x.al_trabajarla = self.notas.clone();
            }
            Material::Tablero(x) => {
                x.color_base = color;
                x.densidad_kg_m3 = densidad;
                x.al_trabajarla = self.notas.clone();
            }
        }
        m
    }
}

pub fn ui(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    con_margen(ui, |ui| {
        filtros(ui, doc, estado);
        ui.add_space(6.0);
        lista(ui, doc, paleta, estado);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let n = estado.comparar.len();
            if ui
                .add_enabled(
                    n >= 2,
                    egui::Button::new(format!("{} ({n})", t::MAT_VER_COMPARACION)),
                )
                .on_hover_text(t::MAT_COMPARAR_AYUDA)
                .clicked()
            {
                estado.ver_comparacion = true;
            }
        });
        ui.separator();
        ficha(ui, doc, paleta, estado);
    });
}

fn filtros(ui: &mut egui::Ui, doc: &Documento, estado: &mut Estado) {
    egui::Grid::new("filtros_materiales")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(t::MAT_CATEGORIA);
            egui::ComboBox::from_id_salt("filtro_categoria")
                .selected_text(estado.categoria.map_or(t::MAT_TODAS, nombre_categoria))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut estado.categoria, None, t::MAT_TODAS);
                    for c in [
                        Categoria::Dura,
                        Categoria::Semidura,
                        Categoria::Blanda,
                        Categoria::Tablero,
                    ] {
                        ui.selectable_value(&mut estado.categoria, Some(c), nombre_categoria(c));
                    }
                });
            ui.end_row();

            ui.label(t::MAT_USO);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut estado.uso, Uso::Todos, t::MAT_TODAS);
                ui.selectable_value(&mut estado.uso, Uso::Interior, t::MAT_INTERIOR);
                ui.selectable_value(&mut estado.uso, Uso::Exterior, t::MAT_EXTERIOR);
            });
            ui.end_row();

            ui.label(t::MAT_APTA);
            let claves: BTreeSet<&str> = doc
                .materiales()
                .iter()
                .flat_map(|m| m.apta_para().iter().map(String::as_str))
                .collect();
            egui::ComboBox::from_id_salt("filtro_apta")
                .selected_text(estado.apta.as_deref().map_or(t::MAT_TODAS, t::apta_para))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut estado.apta, None, t::MAT_TODAS);
                    for c in claves {
                        ui.selectable_value(&mut estado.apta, Some(c.to_owned()), t::apta_para(c));
                    }
                });
            ui.end_row();
        });
}

fn pasa_filtros(m: &Material, estado: &Estado) -> bool {
    estado.categoria.is_none_or(|c| m.categoria() == c)
        && match estado.uso {
            Uso::Todos => true,
            Uso::Interior => !m.exterior(),
            Uso::Exterior => m.exterior(),
        }
        && estado
            .apta
            .as_ref()
            .is_none_or(|a| m.apta_para().iter().any(|x| x == a))
}

fn lista(ui: &mut egui::Ui, doc: &Documento, paleta: &Paleta, estado: &mut Estado) {
    let materiales: Vec<&Material> = doc
        .materiales()
        .into_iter()
        .filter(|m| pasa_filtros(m, estado))
        .collect();
    if materiales.is_empty() {
        ui.label(RichText::new(t::MAT_NINGUNO).color(paleta.texto_tenue));
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("lista_materiales")
        .max_height(220.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for m in materiales {
                ui.horizontal(|ui| {
                    let mut marcado = estado.comparar.contains(m.id());
                    let lleno = estado.comparar.len() >= MAXIMO_COMPARAR && !marcado;
                    if ui
                        .add_enabled(!lleno, egui::Checkbox::without_text(&mut marcado))
                        .on_hover_text(t::MAT_COMPARAR)
                        .changed()
                    {
                        if marcado {
                            estado.comparar.push(m.id().clone());
                        } else {
                            estado.comparar.retain(|id| id != m.id());
                        }
                    }
                    muestra_color(ui, m.color());
                    let mut texto = RichText::new(m.nombre());
                    if m.datos_incompletos() {
                        texto = texto.color(paleta.texto_tenue);
                    }
                    if ui
                        .selectable_label(estado.elegido.as_ref() == Some(m.id()), texto)
                        .clicked()
                    {
                        estado.elegido = Some(m.id().clone());
                        estado.edicion = None;
                    }
                });
            }
        });
}

fn muestra_color(ui: &mut egui::Ui, c: [u8; 3]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 2.0, Color32::from_rgb(c[0], c[1], c[2]));
    ui.painter().rect_stroke(
        rect,
        2.0,
        egui::Stroke::new(1.0, Color32::from_black_alpha(120)),
        egui::StrokeKind::Inside,
    );
}

fn ficha(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    let Some(m) = estado
        .elegido
        .as_ref()
        .and_then(|id| doc.material(id))
        .cloned()
    else {
        ui.label(RichText::new(t::MAT_ELEGI).color(paleta.texto_tenue));
        return;
    };
    let propio = doc.es_material_propio(m.id());
    ui.horizontal(|ui| {
        muestra_color(ui, m.color());
        ui.label(RichText::new(m.nombre()).strong().size(16.0));
    });
    if let Material::Madera(x) = &m
        && !x.nombres_cientificos.is_empty()
    {
        ui.label(
            RichText::new(x.nombres_cientificos.join(", "))
                .italics()
                .color(paleta.texto_tenue),
        );
    }
    ui.label(
        RichText::new(nombre_categoria(m.categoria()))
            .small()
            .color(paleta.texto_tenue),
    );
    if propio {
        ui.label(RichText::new(t::MAT_PROPIO).color(paleta.acento));
    }
    if m.datos_incompletos() {
        ui.label(RichText::new(t::MAT_DATOS_INCOMPLETOS).color(paleta.aviso));
    }

    // Acciones.
    ui.horizontal_wrapped(|ui| {
        if ui.button(t::MAT_USAR).clicked() {
            doc.material_actual = m.id().clone();
        }
        if ui
            .add_enabled(
                !doc.seleccion().is_empty(),
                egui::Button::new(t::MAT_APLICAR),
            )
            .clicked()
        {
            aplicar_a_seleccion(doc, m.id());
        }
        if ui.button(t::MAT_DUPLICAR).clicked()
            && let Some(nuevo) = doc.duplicar_material(m.id())
        {
            estado.elegido = Some(nuevo);
            estado.edicion = None;
        }
        if propio && ui.button(t::MAT_BORRAR).clicked() && doc.borrar_material(m.id()) {
            estado.elegido = None;
            estado.edicion = None;
        }
    });
    ui.add_space(6.0);

    if propio {
        editar_propio(ui, doc, estado, &m);
        ui.add_space(6.0);
    }

    datos(ui, paleta, &m);
    ui.add_space(6.0);
    textos(ui, paleta, &m);
    ui.add_space(6.0);
    ui.label(
        RichText::new(t::MAT_ORIENTATIVO)
            .small()
            .color(paleta.texto_tenue),
    );
}

fn aplicar_a_seleccion(doc: &mut Documento, id: &IdMaterial) {
    let sin_veta = doc.material(id).is_some_and(Material::sin_veta);
    let piezas: Vec<nucleo::Pieza> = doc
        .seleccion()
        .iter()
        .filter_map(|p| doc.proyecto.pieza(*p))
        .filter(|p| &p.material != id)
        .map(|p| nucleo::Pieza {
            material: id.clone(),
            veta: if sin_veta {
                nucleo::pieza::Veta::SinVeta
            } else {
                p.veta
            },
            ..p.clone()
        })
        .collect();
    if !piezas.is_empty() {
        doc.editar_piezas(piezas, t::ACCION_CAMBIAR_MATERIAL);
    }
}

fn editar_propio(ui: &mut egui::Ui, doc: &mut Documento, estado: &mut Estado, m: &Material) {
    if estado.edicion.as_ref().is_none_or(|e| &e.id != m.id()) {
        estado.edicion = Some(Edicion::desde(m));
    }
    let Some(e) = &mut estado.edicion else {
        return;
    };
    egui::Grid::new("editar_material")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(t::PROP_NOMBRE);
            ui.add(TextEdit::singleline(&mut e.nombre).desired_width(f32::INFINITY));
            ui.end_row();
            ui.label(t::MAT_COLOR);
            ui.color_edit_button_srgb(&mut e.color);
            ui.end_row();
            ui.label(t::MAT_DENSIDAD);
            ui.horizontal(|ui| {
                ui.add(TextEdit::singleline(&mut e.densidad).desired_width(80.0));
                ui.label(t::UNIDAD_KG_M3.trim());
            });
            ui.end_row();
            ui.label(t::MAT_AL_TRABAJARLA);
            ui.add(
                TextEdit::multiline(&mut e.notas)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            ui.end_row();
        });
    if ui.button(t::MAT_GUARDAR).clicked() {
        let nuevo = e.aplicar(m);
        if &nuevo != m {
            doc.editar_material(nuevo);
        }
        estado.edicion = None;
    }
}

/// Los datos numéricos, cada uno con su fuente en el tooltip.
fn datos(ui: &mut egui::Ui, paleta: &Paleta, m: &Material) {
    egui::Grid::new(("datos_material", m.id().0.as_str()))
        .num_columns(2)
        .spacing([10.0, 3.0])
        .show(ui, |ui| {
            for (rotulo, dato, unidad) in filas_de_datos(m) {
                ui.label(RichText::new(rotulo).color(paleta.texto_tenue));
                celda_dato(ui, paleta, dato, unidad);
                ui.end_row();
            }
            ui.label(RichText::new(t::MAT_USO).color(paleta.texto_tenue));
            ui.label(if m.exterior() {
                t::MAT_EXTERIOR_SI
            } else {
                t::MAT_EXTERIOR_NO
            });
            ui.end_row();
            match m {
                Material::Madera(x) => {
                    for (rotulo, valor) in [
                        (t::MAT_TRABAJABILIDAD, &x.trabajabilidad),
                        (t::MAT_ENCOLADO, &x.encolado),
                        (t::MAT_ORIGEN, &x.origen),
                    ] {
                        if let Some(v) = valor {
                            ui.label(RichText::new(rotulo).color(paleta.texto_tenue));
                            ui.label(t::valor_catalogo(v));
                            ui.end_row();
                        }
                    }
                }
                Material::Tablero(x) => {
                    ui.label(RichText::new(t::MAT_PLACAS).color(paleta.texto_tenue));
                    let placas: Vec<String> = x
                        .medidas_placa_mm
                        .iter()
                        .map(|[a, b]| format!("{} × {}", mm(*a), mm(*b)))
                        .collect();
                    ui.label(format!("{} mm", placas.join(" / ")));
                    ui.end_row();
                    ui.label(RichText::new(t::MAT_ESPESORES).color(paleta.texto_tenue));
                    let espesores: Vec<String> = x.espesores_mm.iter().map(|e| mm(*e)).collect();
                    ui.label(format!("{} mm", espesores.join(", ")));
                    ui.end_row();
                }
            }
        });
}

fn filas_de_datos(m: &Material) -> Vec<(&'static str, &Dato, &'static str)> {
    match m {
        Material::Madera(x) => vec![
            (t::MAT_DENSIDAD, &x.densidad_kg_m3, t::UNIDAD_KG_M3),
            (t::MAT_JANKA, &x.janka_n, t::UNIDAD_N),
            (t::MAT_MOE, &x.moe_mpa, t::UNIDAD_MPA),
            (t::MAT_MOR, &x.mor_mpa, t::UNIDAD_MPA),
            (
                t::MAT_CONTRACCION_T,
                &x.contraccion_tangencial_pct,
                t::UNIDAD_PCT,
            ),
            (
                t::MAT_CONTRACCION_R,
                &x.contraccion_radial_pct,
                t::UNIDAD_PCT,
            ),
        ],
        Material::Tablero(x) => vec![
            (t::MAT_DENSIDAD, &x.densidad_kg_m3, t::UNIDAD_KG_M3),
            (t::MAT_MOE, &x.moe_mpa, t::UNIDAD_MPA),
            (t::MAT_MOR, &x.mor_mpa, t::UNIDAD_MPA),
        ],
    }
}

/// Un dato con su valor y una marca P (primaria) o S (secundaria); el tooltip dice la
/// fuente, el rango y la nota.
fn celda_dato(ui: &mut egui::Ui, paleta: &Paleta, d: &Dato, unidad: &str) {
    let Some(v) = d.valor_o_centro() else {
        ui.label(
            RichText::new(t::MAT_SIN_DATO)
                .italics()
                .color(paleta.texto_tenue),
        );
        return;
    };
    let mut ayuda = Vec::new();
    if let Some(f) = &d.fuente {
        let tipo = match d.tipo_fuente {
            Some(TipoFuente::Primaria) => format!(" ({})", t::MAT_PRIMARIA),
            Some(TipoFuente::Secundaria) => format!(" ({})", t::MAT_SECUNDARIA),
            None => String::new(),
        };
        ayuda.push(format!("{} {f}{tipo}", t::MAT_FUENTE));
    }
    match (d.min, d.max) {
        (Some(a), Some(b)) => ayuda.push(format!(
            "{} {}–{}{unidad}",
            t::MAT_RANGO,
            decimal(a),
            decimal(b)
        )),
        (Some(a), None) => ayuda.push(format!("{} ≥ {}{unidad}", t::MAT_RANGO, decimal(a))),
        _ => {}
    }
    if let Some(n) = &d.nota {
        ayuda.push(format!("{} {n}", t::MAT_NOTA));
    }
    let r = ui
        .horizontal(|ui| {
            ui.label(format!("{}{unidad}", decimal(v)));
            let marca = match d.tipo_fuente {
                Some(TipoFuente::Primaria) => Some(("P", paleta.texto_tenue)),
                Some(TipoFuente::Secundaria) => Some(("S", paleta.aviso)),
                None => None,
            };
            if let Some((m, c)) = marca {
                ui.label(RichText::new(m).small().color(c));
            }
        })
        .response;
    if !ayuda.is_empty() {
        r.on_hover_text(ayuda.join("\n"));
    }
}

fn decimal(v: f64) -> String {
    medida::formatear(v, 1)
}

/// Usos y consejos.
fn textos(ui: &mut egui::Ui, paleta: &Paleta, m: &Material) {
    let (usos, apta, usala, evitala, al_trabajarla) = match m {
        Material::Madera(x) => (
            &x.usos,
            &x.apta_para,
            &x.usala_cuando,
            &x.evitala_cuando,
            &x.al_trabajarla,
        ),
        Material::Tablero(x) => (
            &x.usos,
            &x.apta_para,
            &x.usala_cuando,
            &x.evitala_cuando,
            &x.al_trabajarla,
        ),
    };
    let apta: Vec<&str> = apta.iter().map(|a| t::apta_para(a)).collect();
    for (rotulo, texto) in [
        (t::MAT_USOS, usos.join(", ")),
        (t::MAT_APTA, apta.join(", ")),
        (t::MAT_USALA, usala.clone()),
        (t::MAT_EVITALA, evitala.clone()),
        (t::MAT_AL_TRABAJARLA, al_trabajarla.clone()),
    ] {
        if texto.is_empty() {
            continue;
        }
        ui.label(RichText::new(rotulo).strong().color(paleta.texto_tenue));
        ui.label(texto);
        ui.add_space(3.0);
    }
}

/// Ventana con la comparación lado a lado (se dibuja aparte, más ancha que el panel).
pub fn ventana_comparacion(
    ctx: &egui::Context,
    doc: &Documento,
    paleta: &Paleta,
    estado: &mut Estado,
) {
    if !estado.ver_comparacion {
        return;
    }
    let materiales: Vec<Material> = estado
        .comparar
        .iter()
        .filter_map(|id| doc.material(id).cloned())
        .collect();
    if materiales.len() < 2 {
        estado.ver_comparacion = false;
        return;
    }
    let mut abierta = true;
    egui::Window::new(t::MAT_COMPARACION)
        .open(&mut abierta)
        .default_width(720.0)
        .collapsible(false)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("grilla_comparacion")
                    .num_columns(materiales.len() + 1)
                    .striped(true)
                    .spacing([16.0, 6.0])
                    .min_col_width(120.0)
                    .max_col_width(220.0)
                    .show(ui, |ui| {
                        ui.label("");
                        for m in &materiales {
                            ui.horizontal(|ui| {
                                muestra_color(ui, m.color());
                                ui.label(RichText::new(m.nombre()).strong());
                            });
                        }
                        ui.end_row();
                        ui.label(RichText::new(t::MAT_CATEGORIA).color(paleta.texto_tenue));
                        for m in &materiales {
                            ui.label(nombre_categoria(m.categoria()));
                        }
                        ui.end_row();
                        // Datos numéricos: los de madera tienen más filas que los de tablero.
                        let filas = [
                            (t::MAT_DENSIDAD, t::UNIDAD_KG_M3),
                            (t::MAT_JANKA, t::UNIDAD_N),
                            (t::MAT_MOE, t::UNIDAD_MPA),
                            (t::MAT_MOR, t::UNIDAD_MPA),
                            (t::MAT_CONTRACCION_T, t::UNIDAD_PCT),
                            (t::MAT_CONTRACCION_R, t::UNIDAD_PCT),
                        ];
                        for (rotulo, unidad) in filas {
                            ui.label(RichText::new(rotulo).color(paleta.texto_tenue));
                            for m in &materiales {
                                match filas_de_datos(m).into_iter().find(|(r, _, _)| *r == rotulo) {
                                    Some((_, d, _)) => celda_dato(ui, paleta, d, unidad),
                                    None => {
                                        ui.label(RichText::new("—").color(paleta.texto_tenue));
                                    }
                                }
                            }
                            ui.end_row();
                        }
                        ui.label(RichText::new(t::MAT_USO).color(paleta.texto_tenue));
                        for m in &materiales {
                            ui.label(if m.exterior() {
                                t::MAT_EXTERIOR_SI
                            } else {
                                t::MAT_EXTERIOR_NO
                            });
                        }
                        ui.end_row();
                        let texto_de = |m: &Material, cual: usize| -> String {
                            let (usala, evitala) = match m {
                                Material::Madera(x) => (&x.usala_cuando, &x.evitala_cuando),
                                Material::Tablero(x) => (&x.usala_cuando, &x.evitala_cuando),
                            };
                            if cual == 0 {
                                usala.clone()
                            } else {
                                evitala.clone()
                            }
                        };
                        for (cual, rotulo) in [(0, t::MAT_USALA), (1, t::MAT_EVITALA)] {
                            ui.label(RichText::new(rotulo).color(paleta.texto_tenue));
                            for m in &materiales {
                                ui.add(egui::Label::new(texto_de(m, cual)).wrap());
                            }
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(t::MAT_ORIENTATIVO)
                        .small()
                        .color(paleta.texto_tenue),
                );
            });
        });
    estado.ver_comparacion = abierta;
}
