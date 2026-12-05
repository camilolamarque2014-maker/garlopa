//! Panel Herrajes y ensambles: con dos piezas seleccionadas muestra cómo se tocan, sus
//! uniones y las que se pueden agregar. Una unión nueva o editada se ve primero como vista
//! previa (en rayos X) y se aplica con un botón: cada cambio es un comando.

use egui::{DragValue, RichText};
use geometria::contacto::{Contacto, TipoContacto, contactos};
use geometria::uniones::{
    Estado as EstadoUnion, Resultado, admite, calcular_en, piezas_de_la_union, posiciones,
};
use geometria::validaciones::{Aviso, Problema};
use nucleo::herrajes::TipoMaterial;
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
        _ if !doc.avisos().is_empty() => con_margen(ui, |ui| {
            ui.label(RichText::new(t::UNIONES_VACIO).color(paleta.texto_tenue));
            ui.add_space(8.0);
            ui.label(RichText::new(t::AVISOS_DEL_PROYECTO).strong());
            let avisos = doc.avisos().to_vec();
            lista_de_avisos(ui, doc, paleta, &avisos, true);
        }),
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
    let lecturas = contactos(a, b);
    let c = lecturas.first().cloned();
    let texto_contacto = match &c {
        None => t::CONTACTO_NINGUNO.to_owned(),
        Some(c) if c.tipo == TipoContacto::ConLuz => format!(
            "{} ({} {} mm)",
            nombre_contacto(c.tipo),
            t::CONTACTO_LUZ,
            mm_corto(c.luz)
        ),
        Some(c) => nombre_contacto(c.tipo).to_owned(),
    };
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
                avisos_en_fila(ui, doc, paleta, u.id);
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
        let avisos: Vec<Aviso> = doc
            .avisos()
            .iter()
            .filter(|a| existentes.iter().any(|u| u.id == a.union))
            .cloned()
            .collect();
        lista_de_avisos(ui, doc, paleta, &avisos, false);
        ui.add_space(8.0);
    }

    // Uniones que se pueden agregar: primero las que sirven para cómo se tocan; las demás,
    // plegadas, con el porqué en el globo de ayuda.
    if let Some(c) = &c
        && estado.propuesta.is_none()
    {
        ui.label(RichText::new(t::UNIONES_AGREGAR).strong())
            .on_hover_text(t::TALLER_ORDEN_AYUDA);
        perfil_activo(ui, doc, paleta);
        let opciones: Vec<_> = uniones_recomendadas(doc)
            .into_iter()
            .map(|(tipo, disponible)| {
                let (parametros, sirve) = propuesta_para(doc, tipo, &lecturas, c);
                (tipo, disponible, parametros, sirve)
            })
            .collect();
        let mut elegida = None;
        let mut fila = |ui: &mut egui::Ui,
                        (tipo, disponible, parametros, sirve): &(
            TipoUnion,
            Option<Disponibilidad>,
            Option<Parametros>,
            bool,
        )| {
            ui.horizontal_wrapped(|ui| {
                let r = ui.add_enabled(*sirve, egui::Button::new(nombre_union(*tipo)));
                let r = match (parametros, sirve) {
                    (_, true) => r.on_hover_text(ayuda_union(*tipo)),
                    (None, false) => r.on_disabled_hover_text(t::UNIONES_SIN_DATOS),
                    (Some(_), false) => r.on_disabled_hover_text(no_sirve(*tipo)),
                };
                if r.clicked() {
                    elegida = parametros.clone();
                }
                rotulo_disponibilidad(ui, doc, paleta, disponible.as_ref());
            });
        };
        for o in opciones.iter().filter(|o| o.3) {
            fila(ui, o);
        }
        if opciones.iter().any(|o| !o.3) {
            egui::CollapsingHeader::new(RichText::new(t::UNIONES_OTRAS).color(paleta.texto_tenue))
                .id_salt("uniones_otras")
                .default_open(false)
                .show(ui, |ui| {
                    for o in opciones.iter().filter(|o| !o.3) {
                        fila(ui, o);
                    }
                });
        }
        if let Some(parametros) = elegida {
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
            medidas_sin_elementos(ui, paleta, c, &resultado, &p.union.parametros);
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
        if let Parametros::Correderas { .. } = p.union.parametros {
            ui.colored_label(paleta.aviso, t::UNIONES_CORREDERA_SIN_AGUJEROS_CAJON);
        }
        if let Parametros::Bisagras { .. } = p.union.parametros
            && resultado
                .contacto
                .as_ref()
                .is_some_and(|c| c.tipo == TipoContacto::ConLuz)
        {
            ui.colored_label(paleta.aviso, t::UNIONES_BISAGRA_INTERIOR_RETIRO);
        }
        // Las validaciones de la vista previa, en vivo mientras se cambian las medidas.
        for aviso in doc.validar_union(&p.union) {
            // Que la unión esté suelta ya se ve arriba, en su estado.
            if matches!(
                aviso.problema,
                Problema::UnionSuelta | Problema::UnionNoCompatible(_)
            ) {
                continue;
            }
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(paleta.aviso, format!("⚠ {}", texto_aviso(&aviso.problema)));
                if let Some(arreglo) = aviso.arreglo
                    && ui
                        .small_button(t::AVISOS_ARREGLAR)
                        .on_hover_text(t::AVISOS_ARREGLAR_AYUDA)
                        .clicked()
                {
                    p.union.parametros = arreglo;
                }
            });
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
    let avisos: Vec<Aviso> = doc
        .avisos()
        .iter()
        .filter(|a| a.piezas.contains(&id))
        .cloned()
        .collect();
    if !avisos.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new(t::AVISOS_TITULO).strong());
        lista_de_avisos(ui, doc, paleta, &avisos, true);
    }
    ui.add_space(4.0);
    ui.label(RichText::new(t::UNIONES_PARA_EDITAR).color(paleta.texto_tenue));
}

/// Un rótulo «⚠ n» en la fila de una unión que tiene avisos.
fn avisos_en_fila(ui: &mut egui::Ui, doc: &Documento, paleta: &Paleta, union: IdUnion) {
    let n = doc.avisos().iter().filter(|a| a.union == union).count();
    if n > 0 {
        ui.colored_label(paleta.aviso, format!("⚠ {n}"));
    }
}

/// Los avisos, cada uno con su explicación, «Arreglar» si se puede y, con `ver`, un botón
/// para seleccionar sus piezas.
fn lista_de_avisos(
    ui: &mut egui::Ui,
    doc: &mut Documento,
    paleta: &Paleta,
    avisos: &[Aviso],
    ver: bool,
) {
    for aviso in avisos {
        let mut texto = texto_aviso(&aviso.problema);
        if ver {
            let nombre = |id| {
                doc.proyecto
                    .pieza(id)
                    .map_or_else(String::new, |p| p.nombre.clone())
            };
            texto = format!(
                "{} + {}: {texto}",
                nombre(aviso.piezas[0]),
                nombre(aviso.piezas[1])
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(paleta.aviso, format!("⚠ {texto}"));
            if let Some(arreglo) = &aviso.arreglo
                && ui
                    .small_button(t::AVISOS_ARREGLAR)
                    .on_hover_text(t::AVISOS_ARREGLAR_AYUDA)
                    .clicked()
            {
                let posiciones = doc
                    .proyecto
                    .uniones
                    .get(&aviso.union)
                    .and_then(|u| u.posiciones.clone());
                doc.editar_union(aviso.union, arreglo.clone(), posiciones);
            }
            if ver
                && ui
                    .small_button(t::AVISOS_VER)
                    .on_hover_text(t::AVISOS_VER_AYUDA)
                    .clicked()
            {
                doc.seleccionar(aviso.piezas, false);
            }
        });
    }
}

/// Reemplaza cada `{}` de la plantilla, en orden, por un valor.
fn rellenar(plantilla: &str, valores: &[String]) -> String {
    let mut partes = plantilla.split("{}");
    let mut texto = partes.next().unwrap_or_default().to_owned();
    for (i, parte) in partes.enumerate() {
        texto.push_str(valores.get(i).map_or("", String::as_str));
        texto.push_str(parte);
    }
    texto
}

/// La explicación de una línea de un aviso.
pub fn texto_aviso(p: &Problema) -> String {
    let mm = |v: f64| mm_corto(v);
    let pc = |v: f64| format!("{:.0}", v * 100.0);
    match *p {
        Problema::UnionSuelta => t::AVISO_UNION_SUELTA.to_owned(),
        Problema::UnionNoCompatible(tipo) => {
            format!("{} {}", t::AVISO_UNION_NO_COMPATIBLE, nombre_contacto(tipo))
        }
        Problema::TarugoAtraviesa {
            profundidad,
            espesor,
        } => rellenar(t::AVISO_TARUGO_ATRAVIESA, &[mm(profundidad), mm(espesor)]),
        Problema::TarugoMuyHondo {
            profundidad,
            maximo,
        } => rellenar(t::AVISO_TARUGO_MUY_HONDO, &[mm(profundidad), mm(maximo)]),
        Problema::TarugoMuyGrueso { diametro, maximo } => {
            rellenar(t::AVISO_TARUGO_MUY_GRUESO, &[mm(diametro), mm(maximo)])
        }
        Problema::TarugoMuyLargo { largo, maximo } => {
            rellenar(t::AVISO_TARUGO_MUY_LARGO, &[mm(largo), mm(maximo)])
        }
        Problema::TornilloNoLlega { largo, espesor } => {
            rellenar(t::AVISO_TORNILLO_NO_LLEGA, &[mm(largo), mm(espesor)])
        }
        Problema::TornilloPocaRosca { rosca, recomendada } => {
            rellenar(t::AVISO_TORNILLO_POCA_ROSCA, &[mm(rosca), mm(recomendada)])
        }
        Problema::TornilloCercaDelExtremo { distancia, minimo } => rellenar(
            t::AVISO_TORNILLO_CERCA_DEL_EXTREMO,
            &[mm(distancia), mm(minimo)],
        ),
        Problema::TornilloCercaDelCanto { distancia, minimo } => rellenar(
            t::AVISO_TORNILLO_CERCA_DEL_CANTO,
            &[mm(distancia), mm(minimo)],
        ),
        Problema::TornilloSinPreAgujero => t::AVISO_TORNILLO_SIN_PRE_AGUJERO.to_owned(),
        Problema::TornilloEnMelamina => t::AVISO_TORNILLO_EN_MELAMINA.to_owned(),
        Problema::MinifixPlacaFina { espesor, minimo } => {
            rellenar(t::AVISO_MINIFIX_PLACA_FINA, &[mm(espesor), mm(minimo)])
        }
        Problema::EspigaGruesa { espesor, maximo } => {
            rellenar(t::AVISO_ESPIGA_GRUESA, &[mm(espesor), mm(maximo)])
        }
        Problema::CajaAlExtremo => t::AVISO_CAJA_AL_EXTREMO.to_owned(),
        Problema::RebajeFuera { fraccion, min, max } => {
            rellenar(t::AVISO_REBAJE_FUERA, &[pc(fraccion), pc(min), pc(max)])
        }
        Problema::CazoletaChoca => t::AVISO_CAZOLETA_CHOCA.to_owned(),
        Problema::BisagraCotaC { c, min, max } => {
            rellenar(t::AVISO_BISAGRA_COTA_C, &[mm(c), mm(min), mm(max)])
        }
        Problema::PocasBisagras {
            cantidad,
            recomendada,
        } => rellenar(
            t::AVISO_POCAS_BISAGRAS,
            &[recomendada.to_string(), cantidad.to_string()],
        ),
        Problema::BisagrasJuntas { separacion, ancho } => {
            rellenar(t::AVISO_BISAGRAS_JUNTAS, &[mm(separacion), mm(ancho)])
        }
        Problema::CorrederaLuz { luz, min, max } => {
            rellenar(t::AVISO_CORREDERA_LUZ, &[mm(luz), mm(min), mm(max)])
        }
        Problema::CorrederaLarga { largo, costado } => {
            rellenar(t::AVISO_CORREDERA_LARGA, &[mm(largo), mm(costado)])
        }
        Problema::VetaCruzada { ancho, maximo } => {
            rellenar(t::AVISO_VETA_CRUZADA, &[mm(ancho), mm(maximo)])
        }
    }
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
            Parametros::Bisagras {
                cantidad,
                margen,
                codo,
                distancia_c,
                diametro_cazoleta,
                profundidad_cazoleta,
                diametro_base,
                profundidad_base,
                retiro_base,
                separacion_base,
            } => {
                if !a_mano {
                    campo_cantidad(ui, cantidad);
                    campo_mm(
                        ui,
                        t::PARAM_MARGEN,
                        margen,
                        Some(t::PARAM_MARGEN_BISAGRAS_AYUDA),
                    );
                }
                ui.label(t::PARAM_CODO).on_hover_text(t::PARAM_CODO_AYUDA);
                egui::ComboBox::from_id_salt("codo_bisagra")
                    .selected_text(format!("{codo}"))
                    .show_ui(ui, |ui| {
                        for c in [0, 9, 18] {
                            ui.selectable_value(codo, c, format!("{c}"));
                        }
                    });
                ui.end_row();
                campo_mm(
                    ui,
                    t::PARAM_DISTANCIA_C,
                    distancia_c,
                    Some(t::PARAM_DISTANCIA_C_AYUDA),
                );
                campo_mm(ui, t::PARAM_DIAMETRO_CAZOLETA, diametro_cazoleta, None);
                campo_mm(
                    ui,
                    t::PARAM_PROFUNDIDAD_CAZOLETA,
                    profundidad_cazoleta,
                    None,
                );
                campo_mm(ui, t::PARAM_DIAMETRO_BASE, diametro_base, None);
                campo_mm(
                    ui,
                    t::PARAM_PROFUNDIDAD_BASE_BISAGRA,
                    profundidad_base,
                    Some(t::PARAM_PROFUNDIDAD_SISTEMA_32_AYUDA),
                );
                campo_mm(
                    ui,
                    t::PARAM_RETIRO_BASE,
                    retiro_base,
                    Some(t::PARAM_RETIRO_BASE_AYUDA),
                );
                campo_mm(ui, t::PARAM_SEPARACION_BASE, separacion_base, None);
            }
            Parametros::Correderas {
                largo,
                alto,
                retroceso,
                diametro,
                profundidad,
                retiro_primer,
                paso,
            } => {
                campo_mm(
                    ui,
                    t::PARAM_LARGO_CORREDERA,
                    largo,
                    Some(t::PARAM_LARGO_CORREDERA_AYUDA),
                );
                campo_mm(ui, t::PARAM_ALTO_CORREDERA, alto, None);
                campo_mm(
                    ui,
                    t::PARAM_RETROCESO,
                    retroceso,
                    Some(t::PARAM_RETROCESO_AYUDA),
                );
                campo_mm(ui, t::PARAM_DIAMETRO, diametro, None);
                campo_mm(
                    ui,
                    t::PARAM_PROFUNDIDAD,
                    profundidad,
                    Some(t::PARAM_PROFUNDIDAD_SISTEMA_32_AYUDA),
                );
                campo_mm(ui, t::PARAM_RETIRO_PRIMER, retiro_primer, None);
                campo_mm(ui, t::PARAM_PASO, paso, None);
            }
            Parametros::CajaEspiga {
                pasante,
                espesor_espiga,
                holgura_fondo,
            } => {
                campo_mm(
                    ui,
                    t::PARAM_ESPESOR_ESPIGA,
                    espesor_espiga,
                    Some(t::PARAM_ESPESOR_ESPIGA_AYUDA),
                );
                if !*pasante {
                    campo_mm(
                        ui,
                        t::PARAM_HOLGURA_FONDO,
                        holgura_fondo,
                        Some(t::PARAM_HOLGURA_FONDO_AYUDA),
                    );
                }
            }
            Parametros::MediaMadera {
                fraccion, invertir, ..
            } => {
                ui.label(t::PARAM_FRACCION)
                    .on_hover_text(t::PARAM_FRACCION_AYUDA);
                let mut porciento = *fraccion * 100.0;
                if ui
                    .add(
                        DragValue::new(&mut porciento)
                            .range(10.0..=90.0)
                            .speed(0.5)
                            .max_decimals(0)
                            .suffix(" %"),
                    )
                    .changed()
                {
                    *fraccion = porciento / 100.0;
                }
                ui.end_row();
                campo_lado(ui, invertir, t::PARAM_INVERTIR);
            }
        });
}

/// Las medidas de una unión sin elementos que se ubican, que salen de dónde están las
/// piezas: la canaleta, la espiga y la caja, el cruce, la corredera.
fn medidas_sin_elementos(
    ui: &mut egui::Ui,
    paleta: &Paleta,
    c: &Contacto,
    r: &Resultado,
    parametros: &Parametros,
) {
    match *parametros {
        Parametros::Ranura { .. } | Parametros::Rebaje { .. } => {
            medidas_canaleta(ui, paleta, c, parametros);
        }
        Parametros::Correderas { largo, .. } => {
            ui.label(format!(
                "{} {} mm, {} {}",
                t::MEDIDAS_CORREDERA,
                mm_corto(largo),
                r.operaciones.len(),
                t::MEDIDAS_AGUJEROS_LATERAL
            ));
        }
        Parametros::CajaEspiga {
            espesor_espiga,
            holgura_fondo,
            ..
        } => {
            ui.label(format!(
                "{} {} × {} × {} mm",
                t::MEDIDAS_ESPIGA,
                mm_corto(espesor_espiga),
                mm_corto(c.largo),
                mm_corto(c.profundidad)
            ));
            ui.label(format!(
                "{} {} × {} × {} mm",
                t::MEDIDAS_CAJA,
                mm_corto(espesor_espiga),
                mm_corto(c.largo),
                mm_corto(c.profundidad + holgura_fondo)
            ));
        }
        Parametros::MediaMadera { fraccion, .. } => {
            ui.label(format!(
                "{} {} × {} mm, {} {} mm {} {} mm {}",
                t::MEDIDAS_CRUCE,
                mm_corto(c.largo),
                mm_corto(c.ancho),
                t::MEDIDAS_SE_SACA,
                mm_corto(c.profundidad * fraccion),
                t::MEDIDAS_A_CADA_UNA,
                mm_corto(c.profundidad * (1.0 - fraccion)),
                t::MEDIDAS_A_LA_OTRA
            ));
        }
        _ => {}
    }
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
        | Parametros::Sistema32 { cantidad, .. }
        | Parametros::Bisagras { cantidad, .. } => {
            *cantidad = n.max(1);
        }
        Parametros::Ranura { .. }
        | Parametros::Rebaje { .. }
        | Parametros::Correderas { .. }
        | Parametros::CajaEspiga { .. }
        | Parametros::MediaMadera { .. } => {}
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
        Parametros::Bisagras {
            codo, distancia_c, ..
        } => format!(
            "{cantidad} {} {codo}, C {}{a_mano}",
            t::UNION_BISAGRAS_CORTO,
            mm_corto(distancia_c)
        ),
        Parametros::Correderas { largo, .. } => {
            format!("{} {} mm", t::UNION_CORREDERAS_CORTO, mm_corto(largo))
        }
        Parametros::CajaEspiga { .. } | Parametros::MediaMadera { .. } => {
            nombre_union(u.tipo()).to_owned()
        }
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
        TipoContacto::Pasante => t::CONTACTO_PASANTE,
        TipoContacto::ConLuz => t::CONTACTO_CON_LUZ,
        TipoContacto::CruzadaEsquina => t::CONTACTO_CRUZADA_ESQUINA,
        TipoContacto::CruzadaT => t::CONTACTO_CRUZADA_T,
        TipoContacto::CruzadaCruz => t::CONTACTO_CRUZADA_CRUZ,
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
        TipoUnion::Bisagras => t::UNION_BISAGRAS,
        TipoUnion::Correderas => t::UNION_CORREDERAS,
        TipoUnion::CajaEspigaCiega => t::UNION_CAJA_ESPIGA_CIEGA,
        TipoUnion::CajaEspigaPasante => t::UNION_CAJA_ESPIGA_PASANTE,
        TipoUnion::MediaMaderaEsquina => t::UNION_MEDIA_MADERA_ESQUINA,
        TipoUnion::MediaMaderaT => t::UNION_MEDIA_MADERA_T,
        TipoUnion::MediaMaderaCruz => t::UNION_MEDIA_MADERA_CRUZ,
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
        TipoUnion::Bisagras => t::UNION_BISAGRAS_AYUDA,
        TipoUnion::Correderas => t::UNION_CORREDERAS_AYUDA,
        TipoUnion::CajaEspigaCiega | TipoUnion::CajaEspigaPasante => t::UNION_CAJA_ESPIGA_AYUDA,
        TipoUnion::MediaMaderaEsquina | TipoUnion::MediaMaderaT | TipoUnion::MediaMaderaCruz => {
            t::UNION_MEDIA_MADERA_AYUDA
        }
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
        TipoUnion::Bisagras => t::UNIONES_NO_SIRVE_BISAGRAS,
        TipoUnion::Correderas => t::UNIONES_NO_SIRVE_CORREDERAS,
        TipoUnion::CajaEspigaCiega => t::UNIONES_NO_SIRVE_CAJA_ESPIGA,
        TipoUnion::CajaEspigaPasante => t::UNIONES_NO_SIRVE_CAJA_ESPIGA_PASANTE,
        TipoUnion::MediaMaderaEsquina | TipoUnion::MediaMaderaT | TipoUnion::MediaMaderaCruz => {
            t::UNIONES_NO_SIRVE_MEDIA_MADERA
        }
    }
}

/// Las medidas con las que arranca una unión y si sirve: con la primera lectura del
/// contacto que la unión admite; si ninguna, con la primera (para decir por qué no).
fn propuesta_para(
    doc: &Documento,
    tipo: TipoUnion,
    lecturas: &[Contacto],
    primera: &Contacto,
) -> (Option<Parametros>, bool) {
    for c in lecturas {
        if let Some(p) = propuesta_inicial(doc, tipo, c)
            && admite(&p, c.tipo)
        {
            return (Some(p), true);
        }
    }
    (propuesta_inicial(doc, tipo, primera), false)
}

/// Medidas con las que arranca una unión nueva, de los datos con fuentes, según el espesor
/// y el material de las dos piezas.
fn propuesta_inicial(doc: &Documento, tipo: TipoUnion, c: &Contacto) -> Option<Parametros> {
    let base = doc.proyecto.pieza(c.base)?;
    let entrante = doc.proyecto.pieza(c.entrante)?;
    let piezas = piezas_de_la_union(
        c,
        base,
        tipo_material(doc, base),
        tipo_material(doc, entrante),
    );
    doc.herrajes.propuesta(tipo, &piezas)
}

fn tipo_material(doc: &Documento, p: &Pieza) -> TipoMaterial {
    TipoMaterial::de(doc.material(&p.material).map(|m| m.categoria()))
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
    fn plantillas_de_avisos() {
        assert_eq!(
            rellenar("de {} a {} mm", &["3".into(), "7".into()]),
            "de 3 a 7 mm"
        );
        assert_eq!(
            texto_aviso(&Problema::BisagraCotaC {
                c: 8.0,
                min: 3.0,
                max: 7.0
            }),
            "Cota C de 8 mm: la bisagra admite de 3 a 7 mm."
        );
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
        // facilidad: caja y espiga (5; 2, la ciega y la pasante en el orden de la lista),
        // media madera (4; 4), tarugos (3; 4), minifix (3; 3), tornillos y tornillo oculto
        // (2; 5), rebaje (2; 4), ranura (2; 3) y al final los herrajes que no son una
        // unión que se cargue (sin resistencia), por facilidad: soportes y correderas (4,
        // en el orden de la lista) y bisagras (3).
        assert_eq!(
            orden(&doc),
            [
                TipoUnion::CajaEspigaCiega,
                TipoUnion::CajaEspigaPasante,
                TipoUnion::MediaMaderaEsquina,
                TipoUnion::MediaMaderaT,
                TipoUnion::MediaMaderaCruz,
                TipoUnion::Tarugos,
                TipoUnion::Minifix,
                TipoUnion::Tornillos,
                TipoUnion::TornilloOculto,
                TipoUnion::Rebaje,
                TipoUnion::Ranura,
                TipoUnion::Sistema32,
                TipoUnion::Correderas,
                TipoUnion::Bisagras,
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
        // Todas las que necesitan algo van después de las demás; las correderas (que
        // solo piden el taladro) van antes, y a los tarugos les falta la plantilla.
        let falta = |d: &Option<Disponibilidad>| matches!(d, Some(Disponibilidad::Necesitas(_)));
        let corte = lista
            .iter()
            .position(|(_, d)| falta(d))
            .unwrap_or(lista.len());
        assert!(lista[corte..].iter().all(|(_, d)| falta(d)));
        assert!(
            lista[..corte]
                .iter()
                .any(|(t, _)| *t == TipoUnion::Correderas)
        );
        let necesita = Some(Disponibilidad::Necesitas(vec!["plantilla_tarugos".into()]));
        assert!(
            lista[corte..]
                .iter()
                .any(|(t, d)| *t == TipoUnion::Tarugos && *d == necesita)
        );
    }
}
