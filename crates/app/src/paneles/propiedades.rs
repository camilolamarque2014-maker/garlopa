//! Panel Propiedades: medidas editables, material (con los espesores comerciales), veta,
//! tapacantos, nombre, etiqueta, color de identificación y notas de la pieza seleccionada. Cada cambio es un comando.
//!
//! Con varias piezas seleccionadas se puede cambiar el material, la etiqueta y el color de
//! todas juntas.

use egui::{Key, RichText, TextEdit};
use nucleo::comercial::{self, AvisoComercial};
use nucleo::medida::{self, Entrada};
use nucleo::pieza::{Tapacanto, TipoPieza, Veta};
use nucleo::{IdEtiqueta, IdMaterial, IdPieza, Material, Medidas, Pieza};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::herramientas::mm;
use crate::paneles::{con_margen, lista_materiales, texto_vacio};
use crate::tema::{COLORES_IDENTIFICACION, Paleta};

/// Los textos de los campos mientras se escriben. Se vuelven a cargar del modelo cuando
/// cambia la pieza o el historial.
#[derive(Default)]
pub struct Estado {
    cargado: Option<(IdPieza, u64)>,
    nombre: String,
    largo: String,
    ancho: String,
    espesor: String,
    notas: String,
}

impl Estado {
    fn cargar(&mut self, p: &Pieza, revision: u64) {
        if self.cargado == Some((p.id, revision)) {
            return;
        }
        self.cargado = Some((p.id, revision));
        self.nombre = p.nombre.clone();
        self.largo = mm(p.medidas.largo);
        self.ancho = mm(p.medidas.ancho);
        self.espesor = mm(p.medidas.espesor);
        self.notas = p.notas.clone();
    }

    /// Fuerza a recargar los textos en el próximo cuadro (después de Esc o de un error).
    fn recargar(&mut self) {
        self.cargado = None;
    }
}

pub fn ui(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, estado: &mut Estado) {
    let ids: Vec<IdPieza> = doc.seleccion().iter().copied().collect();
    match ids.as_slice() {
        [] => texto_vacio(ui, paleta, t::PROPIEDADES_VACIO),
        [id] => {
            let Some(p) = doc.proyecto.pieza(*id).cloned() else {
                return;
            };
            con_margen(ui, |ui| una_pieza(ui, doc, paleta, estado, p));
        }
        varias => {
            let piezas: Vec<Pieza> = varias
                .iter()
                .filter_map(|id| doc.proyecto.pieza(*id).cloned())
                .collect();
            con_margen(ui, |ui| varias_piezas(ui, doc, paleta, piezas));
        }
    }
}

fn una_pieza(
    ui: &mut egui::Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    estado: &mut Estado,
    p: Pieza,
) {
    estado.cargar(&p, doc.revision());
    let escape = ui.input(|i| i.key_pressed(Key::Escape));

    // Si está en un grupo o componente, decirlo.
    if let Some(g) = doc.proyecto.grupo_de(p.id) {
        let (rotulo, ayuda) = if g.componente.is_some() {
            (t::PROP_EN_COMPONENTE, Some(t::PROP_COMPONENTE_AYUDA))
        } else {
            (t::PROP_EN_GRUPO, None)
        };
        let r =
            ui.label(RichText::new(format!("{rotulo} «{}»", g.nombre)).color(paleta.texto_tenue));
        if let Some(a) = ayuda {
            r.on_hover_text(a);
        }
        ui.add_space(4.0);
    }

    egui::Grid::new("propiedades_pieza")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t::PROP_NOMBRE);
            let r = ui.add(TextEdit::singleline(&mut estado.nombre).desired_width(f32::INFINITY));
            if r.lost_focus() {
                if escape {
                    estado.recargar();
                } else if estado.nombre != p.nombre {
                    let editada = Pieza {
                        nombre: estado.nombre.clone(),
                        ..p.clone()
                    };
                    doc.editar_piezas(vec![editada], t::ACCION_RENOMBRAR);
                }
            }
            ui.end_row();

            ui.label(t::PROP_TIPO);
            let mut tipo = p.tipo;
            egui::ComboBox::from_id_salt("tipo_pieza")
                .selected_text(nombre_tipo(tipo))
                .show_ui(ui, |ui| {
                    for x in [
                        TipoPieza::Tabla,
                        TipoPieza::Liston,
                        TipoPieza::Placa,
                        TipoPieza::Tarugo,
                        TipoPieza::Torneada,
                    ] {
                        ui.selectable_value(&mut tipo, x, nombre_tipo(x));
                    }
                });
            if tipo != p.tipo {
                doc.editar_piezas(vec![Pieza { tipo, ..p.clone() }], t::ACCION_CAMBIAR_TIPO);
            }
            ui.end_row();

            filas_etiqueta_y_color(ui, doc, paleta, std::slice::from_ref(&p));
        });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(t::PROP_MEDIDAS).strong());
        if p.bloqueada {
            ui.label(
                RichText::new(format!("{} {}", t::ICONO_BLOQUEADA, t::PROP_BLOQUEADA))
                    .color(paleta.texto_tenue),
            )
            .on_hover_text(t::AYUDA_BLOQUEAR);
        }
    });
    let mut nuevas = p.medidas;
    let mut cambio = false;
    egui::Grid::new("propiedades_medidas")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            for (rotulo, texto, valor) in [
                (t::MEDIDA_LARGO, &mut estado.largo, &mut nuevas.largo),
                (t::MEDIDA_ANCHO, &mut estado.ancho, &mut nuevas.ancho),
                (t::MEDIDA_ESPESOR, &mut estado.espesor, &mut nuevas.espesor),
            ] {
                ui.label(rotulo);
                ui.horizontal(|ui| {
                    let r = ui
                        .add(TextEdit::singleline(texto).desired_width(90.0))
                        .on_hover_text(t::PROP_MEDIDA_AYUDA);
                    ui.label(RichText::new(t::UNIDAD_MM.trim()).color(paleta.texto_tenue));
                    if r.lost_focus() && !escape {
                        match medida::leer(texto) {
                            Ok(Entrada::Valores(v)) if v.len() == 1 => {
                                if (v[0] - *valor).abs() > 1e-9 {
                                    *valor = v[0];
                                    cambio = true;
                                }
                            }
                            _ => doc.avisar_error(format!("{} «{texto}»", t::ERROR_MEDIDA)),
                        }
                    }
                    if r.lost_focus() {
                        estado.cargado = None;
                    }
                });
                ui.end_row();
            }
        });
    if cambio {
        aplicar_medidas(doc, &p, nuevas);
    }

    let material = doc.material(&p.material).cloned();
    if let Some(m) = &material {
        espesores_sugeridos(ui, doc, paleta, &p, m);
        let avisos = comercial::avisos(&p.medidas, m, doc.catalogo.comerciales());
        if !avisos.is_empty() {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(paleta.aviso.gamma_multiply(0.15))
                .stroke(egui::Stroke::new(1.0, paleta.aviso))
                .corner_radius(4.0)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(t::AVISO_COMERCIAL)
                            .color(paleta.aviso)
                            .strong(),
                    );
                    for a in &avisos {
                        ui.label(
                            RichText::new(format!("• {}", texto_aviso(a, m))).color(paleta.aviso),
                        );
                    }
                })
                .response
                .on_hover_text(t::AVISO_FUENTE);
        }
    }

    ui.add_space(8.0);
    egui::Grid::new("propiedades_material")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t::PROPIEDAD_MATERIAL);
            if let Some(id) =
                selector_material(ui, doc, paleta, Some(&p.material), "material_pieza")
            {
                cambiar_material(doc, std::slice::from_ref(&p), id);
            }
            ui.end_row();

            ui.label(t::PROP_VETA);
            ui.horizontal(|ui| {
                let mut veta = p.veta;
                ui.selectable_value(&mut veta, Veta::Largo, t::VETA_LARGO);
                ui.selectable_value(&mut veta, Veta::Ancho, t::VETA_ANCHO);
                ui.selectable_value(&mut veta, Veta::SinVeta, t::VETA_SIN);
                if veta != p.veta {
                    doc.editar_piezas(vec![Pieza { veta, ..p.clone() }], t::ACCION_CAMBIAR_VETA);
                }
            });
            ui.end_row();
        });

    ui.add_space(8.0);
    ui.label(RichText::new(t::PROP_TAPACANTOS).strong());
    egui::Grid::new("propiedades_tapacantos")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            let mut cantos = p.tapacantos;
            for (i, (rotulo, canto)) in [
                (t::CANTO_LARGO_1, &mut cantos.largo_1),
                (t::CANTO_LARGO_2, &mut cantos.largo_2),
                (t::CANTO_ANCHO_1, &mut cantos.ancho_1),
                (t::CANTO_ANCHO_2, &mut cantos.ancho_2),
            ]
            .into_iter()
            .enumerate()
            {
                ui.label(rotulo);
                egui::ComboBox::from_id_salt(("tapacanto", i))
                    .selected_text(nombre_tapacanto(*canto))
                    .show_ui(ui, |ui| {
                        for x in [
                            Tapacanto::Ninguno,
                            Tapacanto::Pvc045,
                            Tapacanto::Pvc2,
                            Tapacanto::Chapa,
                        ] {
                            ui.selectable_value(canto, x, nombre_tapacanto(x));
                        }
                    });
                ui.end_row();
            }
            if cantos != p.tapacantos {
                doc.editar_piezas(
                    vec![Pieza {
                        tapacantos: cantos,
                        ..p.clone()
                    }],
                    t::ACCION_CAMBIAR_TAPACANTO,
                );
            }
        });

    ui.add_space(8.0);
    ui.label(RichText::new(t::PROP_NOTAS).strong());
    let r = ui.add(
        TextEdit::multiline(&mut estado.notas)
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    if r.lost_focus() {
        if escape {
            estado.recargar();
        } else if estado.notas != p.notas {
            let editada = Pieza {
                notas: estado.notas.clone(),
                ..p.clone()
            };
            doc.editar_piezas(vec![editada], t::ACCION_CAMBIAR_NOTAS);
        }
    }

    ui.add_space(8.0);
    volumen_y_peso(ui, doc, paleta, std::slice::from_ref(&p));
}

fn varias_piezas(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta, piezas: Vec<Pieza>) {
    ui.label(RichText::new(format!("{} {}", piezas.len(), t::PROP_VARIAS)).strong());
    ui.add_space(6.0);
    let primero = piezas.first().map(|p| p.material.clone());
    let iguales = piezas.iter().all(|p| Some(&p.material) == primero.as_ref());
    egui::Grid::new("propiedades_varias")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(t::PROPIEDAD_MATERIAL);
            let actual = if iguales { primero.as_ref() } else { None };
            if let Some(id) = selector_material(ui, doc, paleta, actual, "material_varias") {
                cambiar_material(doc, &piezas, id);
            }
            ui.end_row();

            filas_etiqueta_y_color(ui, doc, paleta, &piezas);
        });
    ui.add_space(8.0);
    volumen_y_peso(ui, doc, paleta, &piezas);
}

/// Las filas Etiqueta y Color (de identificación) de la grilla, para una o varias piezas.
fn filas_etiqueta_y_color(
    ui: &mut egui::Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    piezas: &[Pieza],
) {
    let ids: Vec<IdPieza> = piezas.iter().map(|p| p.id).collect();

    ui.label(t::PROP_ETIQUETA)
        .on_hover_text(t::PROP_ETIQUETA_AYUDA);
    let primera = piezas.first().and_then(|p| p.etiqueta);
    let iguales = piezas.iter().all(|p| p.etiqueta == primera);
    let texto = if !iguales {
        t::PROP_MATERIAL_VARIOS.to_owned()
    } else {
        piezas
            .first()
            .and_then(|p| doc.etiqueta_de(p))
            .map_or_else(|| t::PROP_SIN_ETIQUETA.to_owned(), |e| e.nombre.clone())
    };
    let mut elegida: Option<Option<IdEtiqueta>> = None;
    let mut nueva = false;
    egui::ComboBox::from_id_salt("etiqueta_pieza")
        .selected_text(texto)
        .width(200.0)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(iguales && primera.is_none(), t::PROP_SIN_ETIQUETA)
                .clicked()
            {
                elegida = Some(None);
            }
            for e in doc.proyecto.etiquetas.values() {
                if ui
                    .selectable_label(iguales && primera == Some(e.id), &e.nombre)
                    .clicked()
                {
                    elegida = Some(Some(e.id));
                }
            }
            ui.separator();
            if ui.button(t::PROP_ETIQUETA_NUEVA).clicked() {
                nueva = true;
            }
        });
    if nueva {
        elegida = doc.crear_etiqueta().map(Some);
    }
    if let Some(e) = elegida {
        doc.poner_etiqueta(&ids, e);
    }
    ui.end_row();

    ui.label(t::PROP_COLOR).on_hover_text(t::PROP_COLOR_AYUDA);
    let primero = piezas.first().and_then(|p| p.color);
    let actual = piezas.iter().all(|p| p.color == primero).then_some(primero);
    let mut elegido: Option<Option<[u8; 3]>> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui
            .add(egui::Button::selectable(actual == Some(None), t::PROP_COLOR_MATERIAL).small())
            .on_hover_text(t::PROP_COLOR_MATERIAL_AYUDA)
            .clicked()
        {
            elegido = Some(None);
        }
        for c in COLORES_IDENTIFICACION {
            if muestra_color(ui, paleta, c, actual == Some(Some(c))).clicked() {
                elegido = Some(Some(c));
            }
        }
    });
    if let Some(c) = elegido {
        doc.poner_color(&ids, c);
    }
    ui.end_row();
}

/// Un cuadradito de color para elegir; el elegido lleva un borde con el acento.
fn muestra_color(ui: &mut egui::Ui, paleta: &Paleta, c: [u8; 3], elegido: bool) -> egui::Response {
    let lado = ui.spacing().interact_size.y;
    let (rect, r) = ui.allocate_exact_size(egui::vec2(lado, lado), egui::Sense::click());
    let borde = if elegido {
        egui::Stroke::new(2.0, paleta.acento)
    } else if r.hovered() {
        egui::Stroke::new(1.0, paleta.texto)
    } else {
        egui::Stroke::new(1.0, paleta.borde)
    };
    ui.painter().rect(
        rect.shrink(2.0),
        egui::CornerRadius::same(3),
        egui::Color32::from_rgb(c[0], c[1], c[2]),
        borde,
        egui::StrokeKind::Outside,
    );
    r.on_hover_text(t::PROP_COLOR_ELEGIR)
}

/// Menú desplegable de materiales. `actual` en `None` muestra "(varios)".
fn selector_material(
    ui: &mut egui::Ui,
    doc: &Documento,
    paleta: &Paleta,
    actual: Option<&IdMaterial>,
    id_salt: &str,
) -> Option<IdMaterial> {
    let texto = match actual {
        Some(id) => doc
            .material(id)
            .map_or_else(|| id.to_string(), |m| m.nombre().to_owned()),
        None => t::PROP_MATERIAL_VARIOS.to_owned(),
    };
    let mut elegido = None;
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(texto)
        .width(200.0)
        .height(420.0)
        .show_ui(ui, |ui| {
            elegido = lista_materiales(ui, doc, actual, paleta);
        });
    elegido
}

/// Cambia el material; si el nuevo no tiene veta (MDF, melamina…), la veta pasa a "sin veta".
fn cambiar_material(doc: &mut Documento, piezas: &[Pieza], id: IdMaterial) {
    let sin_veta = doc.material(&id).is_some_and(Material::sin_veta);
    let editadas = piezas
        .iter()
        .filter(|p| p.material != id)
        .map(|p| Pieza {
            material: id.clone(),
            veta: if sin_veta { Veta::SinVeta } else { p.veta },
            ..p.clone()
        })
        .collect::<Vec<_>>();
    if !editadas.is_empty() {
        doc.editar_piezas(editadas, t::ACCION_CAMBIAR_MATERIAL);
    }
}

fn aplicar_medidas(doc: &mut Documento, p: &Pieza, medidas: Medidas) {
    if doc.avisar_si_bloqueadas(&[p.id]) {
        // El campo vuelve a mostrar la medida de la pieza.
        return;
    }
    match p.con_medidas(medidas) {
        Some(nueva) => {
            doc.editar_piezas(vec![nueva], t::ACCION_CAMBIAR_MEDIDAS);
        }
        None => doc.avisar_error(t::ERROR_MEDIDAS_INVALIDAS.to_owned()),
    }
}

/// Botones con los espesores comerciales del material: un clic pone ese espesor.
fn espesores_sugeridos(
    ui: &mut egui::Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    p: &Pieza,
    m: &Material,
) {
    let sugeridos = comercial::espesores_sugeridos(m, doc.catalogo.comerciales());
    if sugeridos.is_empty() {
        return;
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new(t::PROP_ESPESORES_COMERCIALES)
            .small()
            .color(paleta.texto_tenue),
    );
    let mut elegido = None;
    ui.horizontal_wrapped(|ui| {
        for s in &sugeridos {
            let actual = (s.mm - p.medidas.espesor).abs() < 0.5;
            let (texto, ayuda) = match &s.tabla {
                Some((nombre, min, max)) => (
                    format!("{nombre} → {}", mm(s.mm)),
                    Some(format!(
                        "{nombre} {} {}–{} mm",
                        t::PROP_ESPESOR_TABLA,
                        mm(*min),
                        mm(*max)
                    )),
                ),
                None => (mm(s.mm), None),
            };
            let mut r = ui.add(egui::Button::selectable(actual, texto).small());
            if let Some(a) = ayuda {
                r = r.on_hover_text(a);
            }
            if r.clicked() && !actual {
                elegido = Some(s.mm);
            }
        }
    });
    if let Some(e) = elegido {
        let mut medidas = p.medidas;
        medidas.espesor = e;
        aplicar_medidas(doc, p, medidas);
    }
}

fn volumen_y_peso(ui: &mut egui::Ui, doc: &Documento, paleta: &Paleta, piezas: &[Pieza]) {
    // Volumen en mm³ → dm³ (litros).
    let volumen: f64 = piezas.iter().map(Pieza::volumen).sum::<f64>() / 1e6;
    let peso: Option<f64> = piezas
        .iter()
        .map(|p| {
            doc.material(&p.material)
                .and_then(Material::densidad)
                .map(|d| d * p.volumen() / 1e9)
        })
        .sum();
    egui::Grid::new("propiedades_volumen")
        .num_columns(2)
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new(t::PROP_VOLUMEN).color(paleta.texto_tenue));
            ui.label(format!(
                "{}{}",
                medida::formatear(volumen, 2),
                t::UNIDAD_DM3
            ));
            ui.end_row();
            ui.label(RichText::new(t::PROP_PESO).color(paleta.texto_tenue))
                .on_hover_text(t::PROP_PESO_AYUDA);
            ui.label(peso.map_or_else(
                || t::MAT_SIN_DATO.to_owned(),
                |kg| format!("≈ {}{}", medida::formatear(kg, 2), t::UNIDAD_KG),
            ))
            .on_hover_text(t::PROP_PESO_AYUDA);
            ui.end_row();
        });
}

/// Texto del aviso de medida no comercial, como "más larga que una placa de 2,75 m".
pub fn texto_aviso(a: &AvisoComercial, m: &Material) -> String {
    let metros = |mm: f64| format!("{} m", medida::formatear(mm / 1000.0, 2));
    match a {
        AvisoComercial::MasLargaQuePlaca { maximo } => {
            format!("{} {}", t::AVISO_PLACA_LARGA, metros(*maximo))
        }
        AvisoComercial::MasAnchaQuePlaca { maximo } => {
            format!("{} {}", t::AVISO_PLACA_ANCHA, metros(*maximo))
        }
        AvisoComercial::EspesorDeTablero { espesor, hay } => {
            let lista: Vec<String> = hay.iter().map(|e| mm(*e)).collect();
            let lista = match lista.split_last() {
                Some((ultimo, resto)) if !resto.is_empty() => {
                    format!("{} {} {ultimo}", resto.join(", "), t::AVISO_Y)
                }
                _ => lista.join(""),
            };
            format!(
                "{} {} {} {} mm ({} {lista} mm)",
                t::AVISO_NO_HAY,
                m.nombre().to_lowercase(),
                t::AVISO_DE,
                mm(*espesor),
                t::AVISO_HAY
            )
        }
        AvisoComercial::MasLargaQueTabla { maximo } => {
            format!("{} ({})", t::AVISO_TABLA_LARGA, metros(*maximo))
        }
        AvisoComercial::MasAnchaQueTabla { nombre, .. } => {
            format!("{} {nombre}", t::AVISO_TABLA_ANCHA)
        }
        AvisoComercial::MasGruesaQueTabla { nombre, maximo } => format!(
            "{} {nombre} {} {} mm)",
            t::AVISO_TABLA_GRUESA,
            t::AVISO_CEPILLADA_HASTA,
            mm(*maximo)
        ),
    }
}

pub fn nombre_tipo(tipo: TipoPieza) -> &'static str {
    match tipo {
        TipoPieza::Tabla => t::TIPO_TABLA,
        TipoPieza::Liston => t::TIPO_LISTON,
        TipoPieza::Placa => t::TIPO_PLACA,
        TipoPieza::Tarugo => t::TIPO_TARUGO,
        TipoPieza::Torneada => t::TIPO_TORNEADA,
    }
}

fn nombre_tapacanto(c: Tapacanto) -> &'static str {
    match c {
        Tapacanto::Ninguno => t::TAPACANTO_NINGUNO,
        Tapacanto::Pvc045 => t::TAPACANTO_PVC045,
        Tapacanto::Pvc2 => t::TAPACANTO_PVC2,
        Tapacanto::Chapa => t::TAPACANTO_CHAPA,
    }
}

#[cfg(test)]
mod tests {
    use nucleo::Catalogo;

    use super::*;

    #[test]
    fn textos_de_los_avisos() {
        let c = Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let melamina = c
            .get(&IdMaterial::from("melamina"))
            .unwrap_or_else(|| panic!("hay melamina"));
        assert_eq!(
            texto_aviso(
                &AvisoComercial::MasLargaQuePlaca { maximo: 2750.0 },
                melamina
            ),
            "más larga que una placa de 2,75 m"
        );
        assert_eq!(
            texto_aviso(
                &AvisoComercial::EspesorDeTablero {
                    espesor: 20.0,
                    hay: vec![15.0, 18.0, 25.0]
                },
                melamina
            ),
            "no hay melamina de 20 mm (hay 15, 18 y 25 mm)"
        );
        assert_eq!(
            texto_aviso(
                &AvisoComercial::MasAnchaQueTabla {
                    nombre: "12\"".into(),
                    maximo: 304.8
                },
                melamina
            ),
            "más ancha que una tabla de 12\""
        );
    }
}
