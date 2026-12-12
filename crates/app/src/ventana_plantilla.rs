//! Asistente de plantillas: Archivo → Nuevo desde plantilla… e Insertar plantilla….
//!
//! Se elige la plantilla, se completan sus medidas (cada una dice de dónde sale al pasar
//! el mouse) y se ve una vista previa del mueble antes de crearlo. Las medidas sin valor
//! por defecto (sin fuente) quedan vacías: las tiene que escribir el usuario.

use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use glam::DVec3;
use nucleo::plantillas::{self, ErrorPlantilla, Plantilla, TipoPlantilla, Unidad, Valores};
use nucleo::{IdMaterial, Material, Proyecto};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::paneles::lista_materiales;
use crate::tema::Paleta;

/// Dónde va el mueble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destino {
    /// En un proyecto nuevo (pregunta antes si hay cambios sin guardar).
    Nuevo,
    /// En el proyecto abierto, al costado de lo que ya hay.
    Insertar,
}

/// Lo que eligió el usuario, ya validado.
#[derive(Clone, Debug, PartialEq)]
pub struct Eleccion {
    pub plantilla: Plantilla,
    pub valores: Valores,
    pub material: IdMaterial,
}

pub enum Resultado {
    Abierta,
    Cerrada,
    Crear(Destino, Eleccion),
}

/// La vista previa: cada pieza como sus 8 esquinas, y si es un frente.
type Previa = Vec<([DVec3; 8], bool)>;

pub struct VentanaPlantilla {
    destino: Destino,
    plantillas: Vec<Plantilla>,
    /// Si los archivos de plantillas están rotos, por qué.
    error_datos: Option<String>,
    elegida: usize,
    /// El texto de cada campo de la plantilla elegida, en el orden de sus parámetros.
    campos: Vec<String>,
    material: IdMaterial,
    /// `None` cuando hay que volver a armarla.
    previa: Option<Result<Previa, String>>,
}

impl VentanaPlantilla {
    pub fn nueva(destino: Destino, doc: &Documento) -> Self {
        let (plantillas, error_datos) = match plantillas::incluidas() {
            Ok(p) => (p, None),
            Err(e) => (Vec::new(), Some(e.to_string())),
        };
        let mut v = Self {
            destino,
            plantillas,
            error_datos,
            elegida: 0,
            campos: Vec::new(),
            material: doc.material_actual.clone(),
            previa: None,
        };
        v.elegir(0, doc);
        v
    }

    fn elegir(&mut self, i: usize, doc: &Documento) {
        self.elegida = i;
        if let Some(p) = self.plantillas.get(i) {
            self.material = material_para(p.tipo, &self.material, doc);
        }
        self.campos = self
            .plantillas
            .get(i)
            .map(|p| {
                p.parametros
                    .iter()
                    .map(|q| q.valor.map(numero).unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default();
        self.previa = None;
    }

    /// Los valores escritos. Un campo vacío falta; uno que no es número es un error.
    fn valores(&self, plantilla: &Plantilla) -> Result<Valores, String> {
        let mut valores = Valores::new();
        for (p, texto) in plantilla.parametros.iter().zip(&self.campos) {
            let texto = texto.trim();
            if texto.is_empty() {
                continue;
            }
            match texto.replace(',', ".").parse::<f64>() {
                Ok(v) if v.is_finite() => {
                    valores.insert(p.id.clone(), v);
                }
                _ => return Err(t::plantilla_no_es_numero(&p.nombre)),
            }
        }
        plantilla
            .validar(&valores)
            .map_err(|e| mensaje_error(plantilla, &e))?;
        Ok(valores)
    }

    /// Arma el mueble en un proyecto vacío, solo para dibujarlo.
    fn armar_previa(&self, doc: &Documento) -> Result<Previa, String> {
        let Some(plantilla) = self.plantillas.get(self.elegida) else {
            return Ok(Vec::new());
        };
        let valores = self.valores(plantilla)?;
        let mut proyecto = Proyecto::nuevo();
        let mueble = plantillas::armar(
            plantilla,
            &valores,
            &self.material,
            &doc.herrajes,
            &mut proyecto,
            DVec3::ZERO,
        )
        .map_err(|e| mensaje_error(plantilla, &e))?;
        Ok(mueble
            .piezas
            .iter()
            .map(|p| {
                let m = p.medidas.como_vector();
                let esquinas = std::array::from_fn(|k| {
                    let local = DVec3::new(
                        if k & 1 == 0 { 0.0 } else { m.x },
                        if k & 2 == 0 { 0.0 } else { m.y },
                        if k & 4 == 0 { 0.0 } else { m.z },
                    );
                    p.transformacion.aplicar(local)
                });
                (esquinas, mueble.frentes.contains(&p.id))
            })
            .collect())
    }

    pub fn mostrar(&mut self, ctx: &egui::Context, doc: &Documento, paleta: &Paleta) -> Resultado {
        if self.previa.is_none() {
            self.previa = Some(self.armar_previa(doc));
        }
        let titulo = match self.destino {
            Destino::Nuevo => t::PLANTILLA_TITULO_NUEVO,
            Destino::Insertar => t::PLANTILLA_TITULO_INSERTAR,
        };
        let mut abierta = true;
        let mut resultado = Resultado::Abierta;
        egui::Window::new(titulo)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(false)
            .default_width(760.0)
            .show(ctx, |ui| {
                if let Some(e) = &self.error_datos {
                    ui.label(RichText::new(t::plantilla_datos_rotos(e)).color(paleta.error));
                    return;
                }
                if self.plantillas.is_empty() {
                    ui.label(RichText::new(t::PLANTILLA_NINGUNA).color(paleta.texto_tenue));
                    return;
                }
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(380.0);
                        self.formulario(ui, doc, paleta);
                    });
                    ui.add_space(8.0);
                    ui.vertical(|ui| self.dibujar_previa(ui, paleta));
                });
                ui.add_space(6.0);
                if let Some(Err(e)) = &self.previa {
                    ui.label(RichText::new(e).color(paleta.error));
                }
                ui.horizontal(|ui| {
                    let lista = matches!(self.previa, Some(Ok(_)));
                    if ui
                        .add_enabled(lista, egui::Button::new(t::BOTON_CREAR))
                        .clicked()
                        && let Some(p) = self.plantillas.get(self.elegida)
                        && let Ok(valores) = self.valores(p)
                    {
                        resultado = Resultado::Crear(
                            self.destino,
                            Eleccion {
                                plantilla: p.clone(),
                                valores,
                                material: self.material.clone(),
                            },
                        );
                    }
                    if ui.button(t::BOTON_CANCELAR).clicked() {
                        resultado = Resultado::Cerrada;
                    }
                });
            });
        if !abierta {
            return Resultado::Cerrada;
        }
        resultado
    }

    fn formulario(&mut self, ui: &mut egui::Ui, doc: &Documento, paleta: &Paleta) {
        let nombre = self
            .plantillas
            .get(self.elegida)
            .map_or_else(String::new, |p| p.nombre.clone());
        let mut elegir = None;
        egui::ComboBox::from_id_salt("plantilla_elegida")
            .selected_text(nombre)
            .width(360.0)
            .show_ui(ui, |ui| {
                for (i, p) in self.plantillas.iter().enumerate() {
                    if ui.selectable_label(i == self.elegida, &p.nombre).clicked() {
                        elegir = Some(i);
                    }
                }
            });
        if let Some(i) = elegir
            && i != self.elegida
        {
            self.elegir(i, doc);
        }
        let Some(plantilla) = self.plantillas.get(self.elegida) else {
            return;
        };
        ui.label(RichText::new(&plantilla.descripcion).color(paleta.texto_tenue));
        ui.add_space(6.0);
        let mut cambio = false;
        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| {
                egui::Grid::new("campos_plantilla")
                    .num_columns(3)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        for (p, texto) in plantilla.parametros.iter().zip(&mut self.campos) {
                            let etiqueta = if p.opcional {
                                RichText::new(format!("{} {}", p.nombre, t::PLANTILLA_OPCIONAL))
                            } else if p.valor.is_none() {
                                RichText::new(format!("{} *", p.nombre)).color(paleta.aviso)
                            } else {
                                RichText::new(&p.nombre)
                            };
                            ui.label(etiqueta).on_hover_text(ayuda_parametro(p));
                            let r = ui
                                .add(egui::TextEdit::singleline(texto).desired_width(80.0))
                                .on_hover_text(ayuda_parametro(p));
                            cambio |= r.changed();
                            ui.label(match p.unidad {
                                Unidad::Mm => t::UNIDAD_MM,
                                Unidad::Cantidad => "",
                                Unidad::Grados => t::UNIDAD_GRADOS,
                            });
                            ui.end_row();
                        }
                    });
            });
        if plantilla
            .parametros
            .iter()
            .any(|p| p.valor.is_none() && !p.opcional)
        {
            ui.label(RichText::new(t::PLANTILLA_SIN_VALOR).color(paleta.aviso));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(t::PROPIEDAD_MATERIAL);
            let actual = doc
                .material(&self.material)
                .map_or_else(|| self.material.to_string(), |m| m.nombre().to_owned());
            egui::ComboBox::from_id_salt("material_plantilla")
                .selected_text(actual)
                .width(220.0)
                .height(380.0)
                .show_ui(ui, |ui| {
                    if let Some(id) = lista_materiales(ui, doc, Some(&self.material), paleta) {
                        self.material = id;
                        cambio = true;
                    }
                });
        });
        if ui.button(t::PLANTILLA_RESTABLECER).clicked() {
            self.elegir(self.elegida, doc);
        }
        if cambio {
            self.previa = None;
        }
    }

    /// Dibuja las aristas de las piezas en isométrica, vistas desde adelante a la
    /// izquierda. Los frentes van en el color de acento.
    fn dibujar_previa(&self, ui: &mut egui::Ui, paleta: &Paleta) {
        let (resp, pintor) = ui.allocate_painter(Vec2::new(320.0, 360.0), Sense::hover());
        let rect = resp.rect.shrink(12.0);
        pintor.rect_filled(resp.rect, 4.0, paleta.fondo_hundido);
        let Some(Ok(previa)) = &self.previa else {
            return;
        };
        // Isométrica: derecha (1,−1,0)/√2, arriba (1,1,2)/√6.
        let proyectar = |p: DVec3| {
            Vec2::new(
                ((p.x - p.y) / 2f64.sqrt()) as f32,
                (-(p.x + p.y + 2.0 * p.z) / 6f64.sqrt()) as f32,
            )
        };
        let puntos: Vec<Vec2> = previa
            .iter()
            .flat_map(|(e, _)| e.iter().map(|&p| proyectar(p)))
            .collect();
        let Some(caja) = caja_2d(&puntos) else {
            return;
        };
        let escala = (rect.width() / caja.width()).min(rect.height() / caja.height());
        if !escala.is_finite() {
            return;
        }
        let desplazar = rect.center() - caja.center() * escala;
        let a_pantalla =
            |v: Vec2| Pos2::new(v.x * escala + desplazar.x, v.y * escala + desplazar.y);
        // Las 12 aristas de una caja, por los bits de las esquinas.
        const ARISTAS: [(usize, usize); 12] = [
            (0, 1),
            (2, 3),
            (4, 5),
            (6, 7),
            (0, 2),
            (1, 3),
            (4, 6),
            (5, 7),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for (esquinas, frente) in previa {
            let color: Color32 = if *frente { paleta.acento } else { paleta.texto };
            for (a, b) in ARISTAS {
                pintor.line_segment(
                    [
                        a_pantalla(proyectar(esquinas[a])),
                        a_pantalla(proyectar(esquinas[b])),
                    ],
                    Stroke::new(1.0, color),
                );
            }
        }
    }
}

/// El material para una plantilla: el actual si sirve (tablero para un mueble de placa,
/// madera para uno de macizo); si no, la melamina o el primero que sirva del catálogo.
fn material_para(tipo: TipoPlantilla, actual: &IdMaterial, doc: &Documento) -> IdMaterial {
    let sirve = |m: &Material| match tipo {
        TipoPlantilla::Placa => matches!(m, Material::Tablero(_)),
        TipoPlantilla::Macizo => matches!(m, Material::Madera(_)),
    };
    if doc.material(actual).is_some_and(sirve) {
        return actual.clone();
    }
    let melamina = IdMaterial::from("melamina");
    if tipo == TipoPlantilla::Placa && doc.material(&melamina).is_some() {
        return melamina;
    }
    doc.materiales()
        .into_iter()
        .find(|m| sirve(m))
        .map_or_else(|| actual.clone(), |m| m.id().clone())
}

fn caja_2d(puntos: &[Vec2]) -> Option<Rect> {
    let primero = *puntos.first()?;
    let mut r = Rect::from_min_max(primero.to_pos2(), primero.to_pos2());
    for p in puntos {
        r.extend_with(p.to_pos2());
    }
    (r.width() > 0.0 && r.height() > 0.0).then_some(r)
}

/// Un número sin decimales de más.
fn numero(v: f64) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map_or(s.clone(), str::to_owned)
}

/// El texto al pasar el mouse: rango, fuente y nota.
fn ayuda_parametro(p: &plantillas::Parametro) -> String {
    let mut partes = Vec::new();
    match (p.min, p.max) {
        (Some(a), Some(b)) => partes.push(t::plantilla_rango(&numero(a), &numero(b))),
        (Some(a), None) => partes.push(t::plantilla_minimo(&numero(a))),
        (None, Some(b)) => partes.push(t::plantilla_maximo(&numero(b))),
        (None, None) => {}
    }
    match &p.fuente {
        Some(f) => partes.push(t::plantilla_fuente(f, p.tipo_fuente.as_deref())),
        None => partes.push(t::PLANTILLA_SIN_FUENTE.to_owned()),
    }
    if let Some(n) = &p.nota {
        partes.push(n.clone());
    }
    partes.join("\n")
}

/// El error en español, con el nombre de la medida (no su id).
pub fn mensaje_error(plantilla: &Plantilla, e: &ErrorPlantilla) -> String {
    let nombre = |id: &str| {
        plantilla
            .parametro(id)
            .map_or_else(|| id.to_owned(), |p| p.nombre.clone())
    };
    match e {
        ErrorPlantilla::Falta(id) => t::plantilla_falta(&nombre(id)),
        ErrorPlantilla::FueraDeRango { id, min, max } => t::plantilla_fuera_de_rango(
            &nombre(id),
            min.map(numero).as_deref(),
            max.map(numero).as_deref(),
        ),
        ErrorPlantilla::NoEntero(id) => t::plantilla_no_entero(&nombre(id)),
        ErrorPlantilla::NoEntra(n) => match n {
            plantillas::NoEntra::Ancho => t::PLANTILLA_NO_ENTRA_ANCHO,
            plantillas::NoEntra::Alto => t::PLANTILLA_NO_ENTRA_ALTO,
            plantillas::NoEntra::Profundidad => t::PLANTILLA_NO_ENTRA_PROFUNDIDAD,
            plantillas::NoEntra::Puertas => t::PLANTILLA_NO_ENTRA_PUERTAS,
            plantillas::NoEntra::DemasiadoAncho => t::PLANTILLA_NO_ENTRA_DEMASIADO_ANCHO,
            plantillas::NoEntra::Cajones => t::PLANTILLA_NO_ENTRA_CAJONES,
            plantillas::NoEntra::Barral => t::PLANTILLA_NO_ENTRA_BARRAL,
            plantillas::NoEntra::Cabecera => t::PLANTILLA_NO_ENTRA_CABECERA,
            plantillas::NoEntra::Espiga => t::PLANTILLA_NO_ENTRA_ESPIGA,
            plantillas::NoEntra::Estantes => t::PLANTILLA_NO_ENTRA_ESTANTES,
        }
        .to_owned(),
        ErrorPlantilla::SinHerraje(tipo) => {
            t::plantilla_sin_herraje(crate::paneles::uniones::nombre_union(*tipo))
        }
        ErrorPlantilla::SinArmar(id) => t::plantilla_sin_armar(id),
    }
}
