//! Panel Herrajes y ensambles: con dos piezas seleccionadas muestra cómo se tocan, sus
//! uniones y las que se pueden agregar. Una unión nueva o editada se ve primero como vista
//! previa (en rayos X) y se aplica con un botón: cada cambio es un comando.

use egui::{DragValue, RichText};
use geometria::contacto::{Contacto, TipoContacto, contacto};
use geometria::uniones::{Estado as EstadoUnion, admite, calcular_en, posiciones};
use nucleo::herrajes::{PiezasDeLaUnion, TipoMaterial};
use nucleo::material::Categoria;
use nucleo::taller::{Disponibilidad, evaluar};
use nucleo::union::{Parametros, TipoUnion};
use nucleo::{IdPieza, IdUnion, Pieza, Union};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::{con_margen, texto_vacio};
use crate::tema::Paleta;

/// Id de la vista previa de una unión nueva (los ids de verdad empiezan en 1).
const ID_PREVIA: IdUnion = IdUnion(0);

/// La unión que se está armando o editando. Es también la vista previa del documento:
/// el visor puede cambiarle las posiciones (arrastrando) y el panel lo toma de ahí.
#[derive(Clone, Debug)]
struct Propuesta {
    /// `None` si es nueva.
    editando: Option<IdUnion>,
    union: Union,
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
        let piezas = p.union.piezas;
        let mismas = par
            .as_ref()
            .is_some_and(|(a, b)| piezas.contains(&a.id) && piezas.contains(&b.id));
        let existe = p
            .editando
            .is_none_or(|id| doc.proyecto.uniones.contains_key(&id));
        if !mismas || !existe {
            estado.propuesta = None;
        }
    }
    // Lo que cambió el visor (elementos arrastrados, agregados o sacados).
    if let Some(p) = &mut estado.propuesta
        && let Some(u) = doc.previa_union()
        && u.id == p.union.id
        && u.piezas == p.union.piezas
    {
        p.union = u.clone();
    }

    match (&par, ids.len()) {
        (Some((a, b)), _) => con_margen(ui, |ui| dos_piezas(ui, doc, paleta, estado, a, b)),
        (None, 1) => con_margen(ui, |ui| una_pieza(ui, doc, paleta, ids[0])),
        _ => texto_vacio(ui, paleta, t::UNIONES_VACIO),
    }

    let previa = estado.propuesta.as_ref().map(|p| p.union.clone());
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
                            editando: Some(u.id),
                            union: u.clone(),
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
        ui.label(RichText::new(t::UNIONES_AGREGAR).strong())
            .on_hover_text(t::TALLER_ORDEN_AYUDA);
        perfil_activo(ui, doc, paleta);
        for (tipo, disponible) in uniones_recomendadas(doc) {
            let parametros = propuesta_inicial(doc, tipo, c);
            let sirve = parametros.as_ref().is_some_and(|p| admite(p, c.tipo));
            let mut clic = false;
            ui.horizontal_wrapped(|ui| {
                let r = ui.add_enabled(sirve, egui::Button::new(nombre_union(tipo)));
                let r = match (&parametros, sirve) {
                    (_, true) => r.on_hover_text(ayuda_union(tipo)),
                    (None, false) => r.on_disabled_hover_text(t::UNIONES_SIN_DATOS),
                    (Some(_), false) => r.on_disabled_hover_text(no_sirve(tipo)),
                };
                clic = r.clicked();
                rotulo_disponibilidad(ui, doc, paleta, disponible.as_ref());
            });
            if clic && let Some(parametros) = parametros {
                estado.propuesta = Some(Propuesta {
                    editando: None,
                    union: Union {
                        id: ID_PREVIA,
                        piezas: [a.id, b.id],
                        parametros,
                        posiciones: None,
                    },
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
        ui.label(RichText::new(format!("{titulo}: {}", nombre_union(p.union.tipo()))).strong());
        ui.label(RichText::new(t::UNIONES_VISTA_PREVIA).color(paleta.texto_tenue));
        ui.add_space(4.0);
        let a_mano = p.union.posiciones.is_some();
        editar_parametros(ui, &mut p.union.parametros, a_mano);
        ui.add_space(4.0);
        let resultado = calcular_en(&p.union, &doc.proyecto);
        let largo = resultado.contacto.as_ref().map(|c| c.largo);
        if p.union.parametros.tiene_elementos() {
            ubicacion(ui, paleta, &mut p.union, largo);
        } else if let Some(c) = &resultado.contacto {
            medidas_canaleta(ui, paleta, c, &p.union.parametros);
        }
        if resultado.fuera > 0 {
            ui.colored_label(
                paleta.aviso,
                format!("{} {}", resultado.fuera, t::UNIONES_FUERA_DEL_CONTACTO),
            );
        }
        if let Parametros::Tornillos {
            agujero_guia,
            avellanado,
            ..
        } = p.union.parametros
        {
            if agujero_guia == 0.0 {
                ui.colored_label(paleta.aviso, t::UNIONES_SIN_PRE_AGUJERO);
            }
            if avellanado == 0.0 {
                ui.colored_label(paleta.aviso, t::UNIONES_SIN_AVELLANADO);
            }
        }
        if let Parametros::TornilloOculto { .. } = p.union.parametros {
            ui.colored_label(paleta.aviso, t::UNIONES_SIN_PILOTO_POCKET);
        }
        let validos = p.union.es_valida();
        if !validos {
            ui.colored_label(paleta.error, t::UNIONES_MEDIDAS_INVALIDAS);
        }
        let mut cerrar = false;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(validos, egui::Button::new(t::UNIONES_APLICAR))
                .clicked()
            {
                let u = &p.union;
                let hecho = match p.editando {
                    Some(id) => doc.editar_union(id, u.parametros.clone(), u.posiciones.clone()),
                    None => doc.crear_union(u.piezas, u.parametros.clone(), u.posiciones.clone()),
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

/// Elegir el perfil de taller activo sin salir del panel.
fn perfil_activo(ui: &mut egui::Ui, doc: &mut Documento, paleta: &Paleta) {
    let taller = &mut doc.taller;
    let Some(actual) = taller.activo().map(|p| p.nombre.clone()) else {
        ui.label(RichText::new(t::TALLER_SIN_PERFIL).color(paleta.texto_tenue));
        return;
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(t::TALLER_EN_PANEL).color(paleta.texto_tenue));
        if taller.perfiles.len() > 1 {
            egui::ComboBox::from_id_salt("perfil_taller_panel")
                .selected_text(actual)
                .show_ui(ui, |ui| {
                    for (i, p) in taller.perfiles.iter().enumerate() {
                        ui.selectable_value(&mut taller.activo, i, &p.nombre);
                    }
                });
        } else {
            ui.label(actual);
        }
    });
}

/// Las uniones en el orden en que se recomiendan (especificación, sección 1): primero las
/// que se pueden hacer con el taller activo; después por resistencia y por facilidad
/// (`data/ensambles.json`, escala de 1 a 5). Sin perfil, la disponibilidad es `None`.
fn uniones_recomendadas(doc: &Documento) -> Vec<(TipoUnion, Option<Disponibilidad>)> {
    let datos = &doc.herrajes;
    let mut lista: Vec<_> = TipoUnion::TODAS
        .into_iter()
        .map(|tipo| {
            let d = doc
                .taller
                .activo()
                .map(|p| evaluar(&datos.requisitos, tipo.clave(), p));
            (tipo, d)
        })
        .collect();
    let puntaje = |tipo: TipoUnion| {
        let e = datos.ensamble(tipo.clave());
        let valor = |d: Option<&nucleo::material::Dato>| d.and_then(|d| d.valor).unwrap_or(0.0);
        (
            valor(e.map(|e| &e.resistencia)),
            valor(e.map(|e| &e.facilidad)),
        )
    };
    lista.sort_by(|(ta, da), (tb, db)| {
        let falta = |d: &Option<Disponibilidad>| matches!(d, Some(Disponibilidad::Necesitas(_)));
        let (ra, fa) = puntaje(*ta);
        let (rb, fb) = puntaje(*tb);
        falta(da)
            .cmp(&falta(db))
            .then(rb.total_cmp(&ra))
            .then(fb.total_cmp(&fa))
    });
    lista
}

/// «Lo podés hacer» en verde o «Necesitás: …» en gris.
fn rotulo_disponibilidad(
    ui: &mut egui::Ui,
    doc: &Documento,
    paleta: &Paleta,
    disponible: Option<&Disponibilidad>,
) {
    match disponible {
        Some(Disponibilidad::LoPodesHacer) => {
            ui.colored_label(paleta.bien, t::TALLER_LO_PODES_HACER);
        }
        Some(Disponibilidad::Necesitas(faltan)) => {
            let nombres: Vec<&str> = faltan
                .iter()
                .map(|h| doc.herrajes.nombre_herramienta(h))
                .collect();
            ui.label(
                RichText::new(format!("{} {}", t::TALLER_NECESITAS, unir_con_y(&nombres)))
                    .color(paleta.texto_tenue),
            )
            .on_hover_text(t::TALLER_NECESITAS_AYUDA);
        }
        Some(Disponibilidad::SinDatos) | None => {}
    }
}

/// «a», «a y b», «a, b y c».
fn unir_con_y(nombres: &[&str]) -> String {
    match nombres {
        [] => String::new(),
        [uno] => (*uno).to_owned(),
        [resto @ .., ultimo] => format!("{}{}{ultimo}", resto.join(", "), t::TALLER_Y),
    }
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

/// Las medidas de la unión. Con los elementos ubicados a mano, la cantidad y el margen no
/// se usan y no se muestran.
fn editar_parametros(ui: &mut egui::Ui, parametros: &mut Parametros, a_mano: bool) {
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
                if !a_mano {
                    campo_cantidad(ui, cantidad);
                }
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(ui, t::PARAM_LARGO, largo, None);
                if !a_mano {
                    campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                }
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
                if !a_mano {
                    campo_cantidad(ui, cantidad);
                }
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(ui, t::PARAM_LARGO, largo, None);
                if !a_mano {
                    campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                }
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
            Parametros::Minifix {
                cantidad,
                margen,
                diametro_excentrica,
                profundidad_excentrica,
                centro_al_canto,
                diametro_canto,
                diametro_perno,
                profundidad_perno,
                otro_lado,
            } => {
                if !a_mano {
                    campo_cantidad(ui, cantidad);
                    campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                }
                campo_mm(ui, t::PARAM_DIAMETRO_EXCENTRICA, diametro_excentrica, None);
                campo_mm(
                    ui,
                    t::PARAM_PROFUNDIDAD_EXCENTRICA,
                    profundidad_excentrica,
                    None,
                );
                campo_mm(
                    ui,
                    t::PARAM_CENTRO_AL_CANTO,
                    centro_al_canto,
                    Some(t::PARAM_CENTRO_AL_CANTO_AYUDA),
                );
                campo_mm(
                    ui,
                    t::PARAM_DIAMETRO_CANTO,
                    diametro_canto,
                    Some(t::PARAM_DIAMETRO_CANTO_AYUDA),
                );
                campo_mm(ui, t::PARAM_DIAMETRO_PERNO, diametro_perno, None);
                campo_mm(ui, t::PARAM_PROFUNDIDAD_PERNO, profundidad_perno, None);
                campo_lado(ui, otro_lado, t::PARAM_OTRO_LADO_EXCENTRICA);
            }
            Parametros::TornilloOculto {
                cantidad,
                margen,
                diametro,
                largo,
                angulo,
                penetracion,
                diametro_cajera,
                otro_lado,
            } => {
                if !a_mano {
                    campo_cantidad(ui, cantidad);
                    campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                }
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(ui, t::PARAM_LARGO, largo, None);
                campo_grados(ui, t::PARAM_ANGULO, angulo, t::PARAM_ANGULO_AYUDA);
                campo_mm(
                    ui,
                    t::PARAM_PENETRACION,
                    penetracion,
                    Some(t::PARAM_PENETRACION_AYUDA),
                );
                campo_mm(ui, t::PARAM_DIAMETRO_CAJERA, diametro_cajera, None);
                campo_lado(ui, otro_lado, t::PARAM_OTRO_LADO_CAJERA);
            }
            Parametros::Sistema32 {
                cantidad,
                margen,
                diametro,
                profundidad,
                largo_soporte,
                hilera,
                paso,
            } => {
                if !a_mano {
                    campo_cantidad(ui, cantidad);
                    campo_mm(ui, t::PARAM_MARGEN, margen, Some(t::PARAM_MARGEN_AYUDA));
                }
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(
                    ui,
                    t::PARAM_PROFUNDIDAD,
                    profundidad,
                    Some(t::PARAM_PROFUNDIDAD_SISTEMA_32_AYUDA),
                );
                campo_mm(ui, t::PARAM_LARGO_SOPORTE, largo_soporte, None);
                ui.label(t::PARAM_HILERA)
                    .on_hover_text(t::PARAM_HILERA_AYUDA);
                ui.add(DragValue::new(hilera).range(0..=20).speed(0.05));
                ui.end_row();
                if *hilera > 0 {
                    campo_mm(ui, t::PARAM_PASO, paso, None);
                }
            }
            Parametros::Ranura { holgura } | Parametros::Rebaje { holgura } => {
                campo_mm(
                    ui,
                    t::PARAM_HOLGURA_CANALETA,
                    holgura,
                    Some(t::PARAM_HOLGURA_CANALETA_AYUDA),
                );
            }
        });
}

/// Las medidas de la ranura o del rebaje, que salen de dónde está la pieza.
fn medidas_canaleta(ui: &mut egui::Ui, paleta: &Paleta, c: &Contacto, parametros: &Parametros) {
    let holgura = match parametros {
        Parametros::Ranura { holgura } | Parametros::Rebaje { holgura } => *holgura,
        _ => 0.0,
    };
    ui.label(format!(
        "{} {} × {} mm, {} {} mm",
        t::CANALETA_MEDIDAS,
        mm_corto(c.largo),
        mm_corto(c.ancho + holgura),
        t::CANALETA_PROFUNDIDAD,
        mm_corto(c.profundidad),
    ));
    ui.label(RichText::new(t::CANALETA_AYUDA).color(paleta.texto_tenue));
}

/// Un número de mm con hasta un decimal, sin ceros de más.
fn mm_corto(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{r:.0}")
    } else {
        format!("{r:.1}")
    }
}

/// Repartir parejo o ubicar a mano, y la lista de posiciones.
fn ubicacion(ui: &mut egui::Ui, paleta: &Paleta, u: &mut Union, largo: Option<f64>) {
    ui.horizontal(|ui| {
        ui.label(t::UBICACION);
        let a_mano = u.posiciones.is_some();
        if ui.radio(!a_mano, t::UBICACION_PAREJO).clicked() && a_mano {
            // Vuelve a repartir parejo la misma cantidad.
            let n = u.cantidad();
            poner_cantidad(&mut u.parametros, n);
            u.posiciones = None;
        }
        let r = ui
            .add_enabled(
                largo.is_some(),
                egui::RadioButton::new(a_mano, t::UBICACION_A_MANO),
            )
            .on_hover_text(t::UBICACION_A_MANO_AYUDA)
            .on_disabled_hover_text(t::UBICACION_SIN_CONTACTO);
        if r.clicked()
            && !a_mano
            && let Some(largo) = largo
        {
            // Arranca desde donde estaban repartidos.
            u.posiciones = Some(posiciones(
                largo,
                u.parametros.cantidad(),
                u.parametros.margen(),
            ));
        }
    });
    let Some(lista) = &mut u.posiciones else {
        return;
    };
    let tope = largo.unwrap_or(f64::MAX);
    ui.label(RichText::new(t::UBICACION_DESDE).color(paleta.texto_tenue));
    let mut sacar = None;
    egui::Grid::new("posiciones_union")
        .num_columns(3)
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            for (i, x) in lista.iter_mut().enumerate() {
                ui.label(format!("{}", i + 1));
                ui.add(
                    DragValue::new(x)
                        .range(0.0..=tope)
                        .speed(0.5)
                        .max_decimals(1)
                        .suffix(" mm"),
                );
                if ui
                    .small_button("✕")
                    .on_hover_text(t::UBICACION_SACAR)
                    .clicked()
                {
                    sacar = Some(i);
                }
                ui.end_row();
            }
        });
    if let Some(i) = sacar
        && lista.len() > 1
    {
        lista.remove(i);
    }
    if ui.button(t::UBICACION_AGREGAR).clicked() {
        lista.push(lugar_libre(lista, largo.unwrap_or(0.0)));
    }
    let n = u32::try_from(lista.len()).unwrap_or(u32::MAX);
    poner_cantidad(&mut u.parametros, n);
}

/// Dónde agregar un elemento: en el medio del hueco más grande (contando los extremos).
fn lugar_libre(lista: &[f64], largo: f64) -> f64 {
    let mut puntos: Vec<f64> = lista.to_vec();
    puntos.extend([0.0, largo]);
    puntos.sort_by(f64::total_cmp);
    puntos
        .windows(2)
        .map(|w| (w[1] - w[0], (w[0] + w[1]) / 2.0))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(largo / 2.0, |(_, medio)| (medio * 2.0).round() / 2.0)
}

/// Mantiene la cantidad de los parámetros igual a la de elementos ubicados.
fn poner_cantidad(parametros: &mut Parametros, n: u32) {
    match parametros {
        Parametros::Tarugos { cantidad, .. }
        | Parametros::Tornillos { cantidad, .. }
        | Parametros::Minifix { cantidad, .. }
        | Parametros::TornilloOculto { cantidad, .. }
        | Parametros::Sistema32 { cantidad, .. } => {
            *cantidad = n.max(1);
        }
        Parametros::Ranura { .. } | Parametros::Rebaje { .. } => {}
    }
}

fn campo_cantidad(ui: &mut egui::Ui, cantidad: &mut u32) {
    ui.label(t::PARAM_CANTIDAD);
    ui.add(DragValue::new(cantidad).range(1..=50).speed(0.05));
    ui.end_row();
}

/// Un ángulo guardado en radianes y mostrado en grados.
fn campo_grados(ui: &mut egui::Ui, rotulo: &str, radianes: &mut f64, ayuda: &str) {
    ui.label(rotulo).on_hover_text(ayuda);
    let mut grados = radianes.to_degrees();
    if ui
        .add(
            DragValue::new(&mut grados)
                .range(1.0..=89.0)
                .speed(0.1)
                .max_decimals(1)
                .suffix("°"),
        )
        .changed()
    {
        *radianes = grados.to_radians();
    }
    ui.end_row();
}

fn campo_lado(ui: &mut egui::Ui, otro_lado: &mut bool, texto: &str) {
    ui.label("");
    ui.checkbox(otro_lado, texto);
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
    let cantidad = u.cantidad();
    let a_mano = if u.posiciones.is_some() {
        t::UNION_A_MANO_CORTO
    } else {
        ""
    };
    match u.parametros {
        Parametros::Tarugos {
            diametro, largo, ..
        } => format!(
            "{cantidad} {} {diametro} × {largo}{a_mano}",
            t::UNION_TARUGOS_CORTO
        ),
        Parametros::Tornillos {
            diametro, largo, ..
        } => format!(
            "{cantidad} {} {diametro} × {largo}{a_mano}",
            t::UNION_TORNILLOS_CORTO
        ),
        Parametros::TornilloOculto {
            diametro, largo, ..
        } => format!(
            "{cantidad} {} {} × {largo}{a_mano}",
            t::UNION_TORNILLO_OCULTO_CORTO,
            mm_corto(diametro)
        ),
        Parametros::Minifix {
            diametro_excentrica,
            ..
        } => format!(
            "{cantidad} {} {}{a_mano}",
            t::UNION_MINIFIX_CORTO,
            mm_corto(diametro_excentrica)
        ),
        Parametros::Sistema32 { .. } => {
            format!("{cantidad} {}{a_mano}", t::UNION_SISTEMA_32_CORTO)
        }
        Parametros::Ranura { .. } => t::UNION_RANURA.to_owned(),
        Parametros::Rebaje { .. } => t::UNION_REBAJE.to_owned(),
    }
}

pub fn nombre_contacto(tipo: TipoContacto) -> &'static str {
    match tipo {
        TipoContacto::CaraCara => t::CONTACTO_CARA_CARA,
        TipoContacto::ATopeT => t::CONTACTO_A_TOPE_T,
        TipoContacto::ATopeL => t::CONTACTO_A_TOPE_L,
        TipoContacto::CantoCanto => t::CONTACTO_CANTO_CANTO,
        TipoContacto::Encastrada => t::CONTACTO_ENCASTRADA,
        TipoContacto::EncastradaAlBorde => t::CONTACTO_ENCASTRADA_AL_BORDE,
    }
}

fn nombre_union(tipo: TipoUnion) -> &'static str {
    match tipo {
        TipoUnion::Tarugos => t::UNION_TARUGOS,
        TipoUnion::Tornillos => t::UNION_TORNILLOS,
        TipoUnion::Ranura => t::UNION_RANURA,
        TipoUnion::Rebaje => t::UNION_REBAJE,
        TipoUnion::Minifix => t::UNION_MINIFIX,
        TipoUnion::TornilloOculto => t::UNION_TORNILLO_OCULTO,
        TipoUnion::Sistema32 => t::UNION_SISTEMA_32,
    }
}

fn ayuda_union(tipo: TipoUnion) -> &'static str {
    match tipo {
        TipoUnion::Tarugos => t::UNION_TARUGOS_AYUDA,
        TipoUnion::Tornillos => t::UNION_TORNILLOS_AYUDA,
        TipoUnion::Ranura => t::UNION_RANURA_AYUDA,
        TipoUnion::Rebaje => t::UNION_REBAJE_AYUDA,
        TipoUnion::Minifix => t::UNION_MINIFIX_AYUDA,
        TipoUnion::TornilloOculto => t::UNION_TORNILLO_OCULTO_AYUDA,
        TipoUnion::Sistema32 => t::UNION_SISTEMA_32_AYUDA,
    }
}

/// Por qué una unión no sirve para cómo se tocan las piezas.
fn no_sirve(tipo: TipoUnion) -> &'static str {
    match tipo {
        TipoUnion::Tarugos
        | TipoUnion::Tornillos
        | TipoUnion::Minifix
        | TipoUnion::TornilloOculto => t::UNIONES_NO_SIRVE_A_TOPE,
        TipoUnion::Sistema32 => t::UNIONES_NO_SIRVE_SISTEMA_32,
        TipoUnion::Ranura => t::UNIONES_NO_SIRVE_RANURA,
        TipoUnion::Rebaje => t::UNIONES_NO_SIRVE_REBAJE,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_agrega_en_el_hueco_mas_grande() {
        // Contacto de 400 con elementos en 37 y 363: el hueco grande es el del medio.
        assert_eq!(lugar_libre(&[37.0, 363.0], 400.0), 200.0);
        // Con uno solo en 100, el hueco más grande va de 100 a 400.
        assert_eq!(lugar_libre(&[100.0], 400.0), 250.0);
        assert_eq!(lugar_libre(&[], 400.0), 200.0);
    }

    #[test]
    fn nombres_con_y() {
        assert_eq!(unir_con_y(&["router"]), "router");
        assert_eq!(unir_con_y(&["a", "b", "c"]), "a, b y c");
    }

    #[test]
    fn primero_las_que_se_pueden_hacer() {
        use nucleo::Catalogo;
        use nucleo::herrajes::DatosHerrajes;
        use nucleo::taller::PerfilTaller;
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.herrajes = DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        let orden = |doc: &Documento| -> Vec<TipoUnion> {
            uniones_recomendadas(doc)
                .into_iter()
                .map(|(t, _)| t)
                .collect()
        };
        // Sin perfil manda la resistencia (de 1 a 5) y, a igual resistencia, la
        // facilidad: tarugos (3; 4), minifix (3; 3), tornillos y tornillo oculto (2; 5, en
        // el orden de la lista), rebaje (2; 4), ranura (2; 3) y los soportes, que no
        // tienen resistencia porque no son una unión que se cargue.
        assert_eq!(
            orden(&doc),
            [
                TipoUnion::Tarugos,
                TipoUnion::Minifix,
                TipoUnion::Tornillos,
                TipoUnion::TornilloOculto,
                TipoUnion::Rebaje,
                TipoUnion::Ranura,
                TipoUnion::Sistema32
            ]
        );
        // Con solo un taladro atornillador, a los tarugos les falta la plantilla: los
        // tornillos pasan primero.
        doc.taller.agregar(PerfilTaller {
            nombre: "Casa".into(),
            herramientas: ["taladro_atornillador".to_owned()].into(),
        });
        let lista = uniones_recomendadas(&doc);
        assert_eq!(
            lista[0],
            (TipoUnion::Tornillos, Some(Disponibilidad::LoPodesHacer))
        );
        assert_eq!(
            lista[1],
            (
                TipoUnion::Tarugos,
                Some(Disponibilidad::Necesitas(vec!["plantilla_tarugos".into()]))
            )
        );
    }
}
