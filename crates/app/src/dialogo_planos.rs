//! Diálogo «Exportar planos…»: formato, escala, isométrica y rótulo, con la vista previa
//! de la lámina dibujada con egui (los mismos trazos que van al PDF). Las vistas se
//! calculan en un hilo aparte y el PDF se escribe en otro, así la interfaz no se traba con
//! muchas piezas.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use egui::emath::Rot2;
use egui::{Color32, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, vec2};
use exportar::lamina::{Alineacion, Lamina, TipoLinea, estilo};
use exportar::planos::{EntradaPlanos, Medidor, PlanosArmados, PorPieza, armar, laminas_a_pdf};
use glam::DVec2;
use nucleo::Comando;
use nucleo::dibujo::{Dibujo, FORMATOS, Planos};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::tema::Paleta;

/// Cada cuánto se mira si terminó un hilo.
const ESPERA_HILO: Duration = Duration::from_millis(60);
/// Ancho de la columna de opciones, en puntos.
const ANCHO_OPCIONES: f32 = 290.0;
/// Altura de las mayúsculas sobre el tamaño de la letra de egui (aproximada: después se
/// corrige con el ancho que tiene el texto en el PDF).
const PROPORCION_MAYUSCULAS: f32 = 0.7;
/// La familia de letra de la vista previa: la misma de los planos (OpenGost Type A).
const FAMILIA_PLANOS: &str = "planos";

/// Datos del rótulo que se recuerdan de un proyecto al otro (en las preferencias).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recordado {
    pub escuela: String,
    pub profesor: String,
    /// El autor de los proyectos (Archivo → Datos del proyecto).
    pub autor: String,
}

/// Con qué se armó una lámina: la revisión del modelo y las opciones.
type Clave = (u64, Planos);
type Resultado = Result<PlanosArmados, String>;

pub struct DialogoPlanos {
    dibujo: Arc<Dibujo>,
    /// Mide los textos con la letra de los planos, para que en la vista previa ocupen lo
    /// mismo que en el PDF.
    medidor: Option<Medidor<'static>>,
    /// Copia de trabajo; se pasa al proyecto (con un Comando) al exportar o al cerrar.
    planos: Planos,
    armado: Option<(Clave, Resultado)>,
    /// Cuántas veces cambió `armado` (para la caché de la vista previa).
    generacion: u64,
    calculo: Option<(Clave, Receiver<Resultado>)>,
    exportacion: Option<Receiver<Result<PathBuf, String>>>,
    /// La lámina que se ve en la vista previa.
    pagina: usize,
    previa: Option<(Rect, u64, usize, Vec<Shape>)>,
}

/// Qué se exporta desde el diálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Formato {
    Pdf,
    Dxf,
}

impl DialogoPlanos {
    pub fn nuevo(doc: &Documento, recordado: &Recordado) -> Result<Self, String> {
        let dibujo = Dibujo::incluido().map_err(|e| format!("{} {e}", t::ERROR_DATOS_DIBUJO))?;
        let mut planos = doc.proyecto.planos.clone();
        if planos.rotulo.escuela.trim().is_empty() {
            planos.rotulo.escuela = recordado.escuela.clone();
        }
        if planos.rotulo.profesor.trim().is_empty() {
            planos.rotulo.profesor = recordado.profesor.clone();
        }
        Ok(Self {
            dibujo: Arc::new(dibujo),
            medidor: Medidor::nuevo().ok(),
            planos,
            armado: None,
            generacion: 0,
            calculo: None,
            exportacion: None,
            pagina: 0,
            previa: None,
        })
    }

    /// Solo para desarrollo (`GARLOPA_PLANOS=pieza`): con las láminas de pieza y la
    /// segunda a la vista.
    pub fn con_laminas_de_pieza(&mut self) {
        self.planos.por_pieza = true;
        self.pagina = 1;
    }

    /// Muestra el diálogo. Devuelve `false` cuando se cierra.
    pub fn mostrar(
        &mut self,
        ctx: &egui::Context,
        doc: &mut Documento,
        frame: &eframe::Frame,
        paleta: &Paleta,
        recordado: &mut Recordado,
    ) -> bool {
        // La letra de los planos para la vista previa (si ya está, no hace nada).
        ctx.add_font(egui::epaint::text::FontInsert::new(
            FAMILIA_PLANOS,
            egui::FontData::from_static(exportar::planos::FUENTE_PLANOS),
            vec![egui::epaint::text::InsertFontFamily {
                family: egui::FontFamily::Name(FAMILIA_PLANOS.into()),
                priority: egui::epaint::text::FontPriority::Highest,
            }],
        ));
        self.recibir(ctx, doc);
        let clave = (doc.revision(), self.planos.clone());
        let al_dia = self.armado.as_ref().is_some_and(|(c, _)| *c == clave);
        if !al_dia && self.calculo.is_none() {
            self.lanzar(doc, clave.clone());
        }

        let mut abierta = true;
        let mut cerrar = false;
        let mut exportar = None;
        egui::Window::new(t::PLANOS_TITULO)
            .open(&mut abierta)
            .collapsible(false)
            .resizable(true)
            .default_size([980.0, 640.0])
            .min_size([700.0, 460.0])
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ANCHO_OPCIONES);
                        self.opciones(ui);
                        ui.add_space(8.0);
                        self.estado(ui, paleta, al_dia);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let listo = al_dia
                                && self.exportacion.is_none()
                                && matches!(self.armado, Some((_, Ok(_))));
                            if ui
                                .add_enabled(listo, egui::Button::new(t::PLANOS_EXPORTAR_PDF))
                                .clicked()
                            {
                                exportar = Some(Formato::Pdf);
                            }
                            if ui
                                .add_enabled(listo, egui::Button::new(t::PLANOS_EXPORTAR_DXF))
                                .on_hover_text(t::PLANOS_DXF_AYUDA)
                                .clicked()
                            {
                                exportar = Some(Formato::Dxf);
                            }
                            if ui.button(t::PLANOS_CERRAR).clicked() {
                                cerrar = true;
                            }
                        });
                    });
                    ui.separator();
                    ui.vertical(|ui| self.vista_previa(ui, paleta));
                });
            });
        if let Some(f) = exportar {
            self.exportar(doc, frame, recordado, f);
        }
        if cerrar || !abierta {
            self.aplicar(doc, recordado);
            return false;
        }
        true
    }

    /// Lo que llegó de los hilos.
    fn recibir(&mut self, ctx: &egui::Context, doc: &mut Documento) {
        if let Some((clave, rx)) = &self.calculo {
            match rx.try_recv() {
                Ok(r) => {
                    self.armado = Some((clave.clone(), r));
                    self.generacion += 1;
                    self.calculo = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.armado = Some((clave.clone(), Err(t::ERROR_PLANOS.to_owned())));
                    self.generacion += 1;
                    self.calculo = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(ESPERA_HILO),
            }
        }
        if let Some(rx) = &self.exportacion {
            match rx.try_recv() {
                Ok(Ok(ruta)) => {
                    doc.avisar(t::exportado_en(&ruta.display().to_string()));
                    self.exportacion = None;
                }
                Ok(Err(e)) => {
                    doc.avisar_error(format!("{} {e}", t::ERROR_EXPORTAR));
                    self.exportacion = None;
                }
                Err(TryRecvError::Disconnected) => self.exportacion = None,
                Err(TryRecvError::Empty) => ctx.request_repaint_after(ESPERA_HILO),
            }
        }
    }

    /// Arma la lámina en un hilo aparte.
    fn lanzar(&mut self, doc: &Documento, clave: Clave) {
        let proyecto = doc.proyecto.clone();
        let dibujo = Arc::clone(&self.dibujo);
        let planos = clave.1.clone();
        let rotulo = valores_rotulo(doc, &planos);
        let por_pieza = planos.por_pieza.then(|| PorPieza {
            fichas: crate::informe_despiece::fichas_planos(doc),
            textos: crate::informe_despiece::textos_lamina(),
        });
        let (tx, rx) = mpsc::channel();
        let hilo = std::thread::Builder::new()
            .name("planos".into())
            .spawn(move || {
                let inicio = std::time::Instant::now();
                let r = Medidor::nuevo()
                    .and_then(|m| {
                        armar(
                            &EntradaPlanos {
                                proyecto: &proyecto,
                                dibujo: &dibujo,
                                planos: &planos,
                                rotulo,
                                por_pieza,
                            },
                            &m,
                        )
                    })
                    .map_err(|e| e.to_string());
                log::info!(
                    "planos de {} piezas armados en {:?}",
                    proyecto.piezas.len(),
                    inicio.elapsed()
                );
                // Si el diálogo se cerró, nadie escucha: no pasa nada.
                tx.send(r).ok();
            });
        match hilo {
            Ok(_) => self.calculo = Some((clave, rx)),
            Err(e) => {
                self.armado = Some((clave, Err(e.to_string())));
                self.generacion += 1;
            }
        }
    }

    fn opciones(&mut self, ui: &mut Ui) {
        let p = &mut self.planos;
        egui::Grid::new("opciones_planos")
            .num_columns(2)
            .spacing([10.0, 6.0])
            .show(ui, |ui| {
                ui.label(t::PLANOS_FORMATO);
                egui::ComboBox::from_id_salt("formato_planos")
                    .selected_text(p.formato.clone())
                    .show_ui(ui, |ui| {
                        for f in FORMATOS {
                            ui.selectable_value(&mut p.formato, f.to_owned(), f);
                        }
                    });
                ui.end_row();
                ui.label(t::PLANOS_ESCALA);
                let actual = p
                    .escala
                    .map_or(t::PLANOS_ESCALA_AUTOMATICA.to_owned(), |e| e.texto());
                egui::ComboBox::from_id_salt("escala_planos")
                    .selected_text(actual)
                    .height(320.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut p.escala, None, t::PLANOS_ESCALA_AUTOMATICA);
                        for e in self.dibujo.escalas() {
                            ui.selectable_value(&mut p.escala, Some(e), e.texto());
                        }
                    });
                ui.end_row();
            });
        ui.checkbox(&mut p.isometrica, t::PLANOS_ISOMETRICA);
        ui.checkbox(&mut p.por_pieza, t::PLANOS_POR_PIEZA)
            .on_hover_text(t::PLANOS_POR_PIEZA_AYUDA);
        ui.add_space(6.0);
        ui.label(RichText::new(t::PLANOS_ROTULO).strong());
        let r = &mut p.rotulo;
        egui::Grid::new("rotulo_planos")
            .num_columns(2)
            .spacing([10.0, 4.0])
            .show(ui, |ui| {
                for (etiqueta, valor, pista) in [
                    (
                        t::PLANOS_CAMPO_TITULO,
                        &mut r.titulo,
                        t::PLANOS_PISTA_TITULO,
                    ),
                    (t::PLANOS_CAMPO_ESCUELA, &mut r.escuela, ""),
                    (t::PLANOS_CAMPO_CURSO, &mut r.curso, ""),
                    (t::PLANOS_CAMPO_ALUMNO, &mut r.alumno, ""),
                    (t::PLANOS_CAMPO_PROFESOR, &mut r.profesor, ""),
                    (t::PLANOS_CAMPO_FECHA, &mut r.fecha, t::PLANOS_PISTA_FECHA),
                    (
                        t::PLANOS_CAMPO_TOLERANCIA,
                        &mut r.tolerancia,
                        t::PLANOS_PISTA_TOLERANCIA,
                    ),
                ] {
                    ui.label(etiqueta);
                    ui.add(
                        egui::TextEdit::singleline(valor)
                            .hint_text(pista)
                            .desired_width(190.0),
                    );
                    ui.end_row();
                }
            });
    }

    fn estado(&self, ui: &mut Ui, paleta: &Paleta, al_dia: bool) {
        if self.exportacion.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t::PLANOS_EXPORTANDO);
            });
        } else if !al_dia || self.calculo.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t::PLANOS_CALCULANDO);
            });
        }
        match &self.armado {
            Some((_, Ok(a))) => {
                ui.label(t::planos_escala_usada(&a.escala.texto()));
                if a.no_entra {
                    ui.label(RichText::new(t::PLANOS_NO_ENTRA).color(paleta.aviso));
                }
            }
            Some((_, Err(e))) => {
                ui.label(RichText::new(format!("{} {e}", t::ERROR_PLANOS)).color(paleta.error));
            }
            None => {}
        }
        ui.add_space(4.0);
        ui.label(RichText::new(t::PLANOS_AYUDA).color(paleta.texto_tenue));
    }

    /// Pasa los cambios al proyecto (un solo paso de deshacer) y recuerda la escuela y el
    /// profesor para el próximo proyecto.
    fn aplicar(&mut self, doc: &mut Documento, recordado: &mut Recordado) {
        if self.planos != doc.proyecto.planos {
            doc.ejecutar(
                Comando::CambiarPlanos(Box::new(self.planos.clone())),
                t::ACCION_CAMBIAR_PLANOS,
            );
        }
        let r = &self.planos.rotulo;
        if !r.escuela.trim().is_empty() {
            recordado.escuela = r.escuela.trim().to_owned();
        }
        if !r.profesor.trim().is_empty() {
            recordado.profesor = r.profesor.trim().to_owned();
        }
    }

    /// Pide dónde guardar y escribe el PDF (todas las láminas) o el DXF (las vistas de la
    /// primera) en un hilo aparte.
    fn exportar(
        &mut self,
        doc: &mut Documento,
        frame: &eframe::Frame,
        recordado: &mut Recordado,
        formato: Formato,
    ) {
        let Some((_, Ok(armado))) = &self.armado else {
            return;
        };
        let laminas = armado.laminas.clone();
        let escala = armado.escala.0;
        let titulo = valores_rotulo(doc, &self.planos)
            .remove("titulo")
            .unwrap_or_default();
        self.aplicar(doc, recordado);
        let (titulo_dialogo, nombre, filtro, extension) = match formato {
            Formato::Pdf => (
                t::PLANOS_TITULO_EXPORTAR,
                t::PLANOS_ARCHIVO,
                t::FILTRO_PDF,
                "pdf",
            ),
            Formato::Dxf => (
                t::PLANOS_TITULO_DXF,
                t::PLANOS_ARCHIVO_DXF,
                t::FILTRO_DXF,
                "dxf",
            ),
        };
        let Some(ruta) = crate::paneles::despiece::dialogo_guardar(
            doc,
            frame,
            titulo_dialogo,
            nombre,
            filtro,
            extension,
        ) else {
            return;
        };
        let dibujo = Arc::clone(&self.dibujo);
        let (tx, rx) = mpsc::channel();
        let hilo = std::thread::Builder::new()
            .name("planos_exportar".into())
            .spawn(move || {
                let bytes = match formato {
                    Formato::Pdf => Medidor::nuevo()
                        .and_then(|m| laminas_a_pdf(&laminas, &dibujo, &titulo, &m))
                        .map_err(|e| e.to_string()),
                    Formato::Dxf => match laminas.first() {
                        Some(l) => exportar::dxf::lamina_a_dxf(l, &dibujo, escala)
                            .map_err(|e| e.to_string()),
                        None => Err(t::ERROR_PLANOS.to_owned()),
                    },
                };
                let r = bytes
                    .and_then(|b| std::fs::write(&ruta, b).map_err(|e| e.to_string()))
                    .map(|()| ruta);
                tx.send(r).ok();
            });
        match hilo {
            Ok(_) => self.exportacion = Some(rx),
            Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_EXPORTAR)),
        }
    }

    fn vista_previa(&mut self, ui: &mut Ui, paleta: &Paleta) {
        let total = match &self.armado {
            Some((_, Ok(a))) => a.laminas.len(),
            _ => 0,
        };
        // Mientras se arma no hay láminas: la página elegida se mantiene.
        if total > 0 {
            self.pagina = self.pagina.min(total - 1);
        }
        if total > 1 {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.pagina > 0,
                        egui::Button::new(t::PLANOS_LAMINA_ANTERIOR),
                    )
                    .clicked()
                {
                    self.pagina -= 1;
                }
                ui.label(format!("{}/{total}", self.pagina + 1));
                if ui
                    .add_enabled(
                        self.pagina + 1 < total,
                        egui::Button::new(t::PLANOS_LAMINA_SIGUIENTE),
                    )
                    .clicked()
                {
                    self.pagina += 1;
                }
            });
        }
        let tam = ui.available_size().max(vec2(380.0, 280.0));
        let (respuesta, painter) = ui.allocate_painter(tam, Sense::hover());
        let rect = respuesta.rect;
        painter.rect_filled(rect, 4.0, paleta.fondo_hundido);
        let Some((_, Ok(armado))) = &self.armado else {
            return;
        };
        let Some(lamina) = armado.laminas.get(self.pagina) else {
            return;
        };
        let vigente = self
            .previa
            .as_ref()
            .is_some_and(|(r, g, p, _)| *r == rect && *g == self.generacion && *p == self.pagina);
        if !vigente {
            let formas = formas_lamina(
                &painter,
                &self.dibujo,
                self.medidor.as_ref(),
                lamina,
                rect.shrink(10.0),
            );
            self.previa = Some((rect, self.generacion, self.pagina, formas));
        }
        if let Some((_, _, _, formas)) = &self.previa {
            painter.extend(formas.iter().cloned());
        }
    }
}

/// Lo que va en cada casilla editable del rótulo, por su id en `dibujo.json`.
pub fn valores_rotulo(doc: &Documento, planos: &Planos) -> HashMap<String, String> {
    let r = &planos.rotulo;
    let o_si_no = |s: &str, otro: String| {
        if s.trim().is_empty() {
            otro
        } else {
            s.trim().to_owned()
        }
    };
    let materiales: BTreeSet<String> = doc
        .proyecto
        .piezas_visibles()
        .map(|p| {
            doc.material(&p.material)
                .map_or_else(|| p.material.to_string(), |m| m.nombre().to_owned())
        })
        .collect();
    let mut m = HashMap::new();
    m.insert("titulo".into(), o_si_no(&r.titulo, doc.nombre_visible()));
    m.insert(
        "fecha".into(),
        // Corta (dd/mm/aa): la casilla de la fecha del rótulo mide 10 mm.
        o_si_no(
            &r.fecha,
            jiff::ZonedDateTime::now().strftime("%d/%m/%y").to_string(),
        ),
    );
    for (id, valor) in [
        ("escuela", &r.escuela),
        ("curso", &r.curso),
        ("alumno", &r.alumno),
        ("profesor", &r.profesor),
        ("tolerancia", &r.tolerancia),
    ] {
        m.insert(id.into(), valor.trim().to_owned());
    }
    m.insert("lamina".into(), t::PLANOS_LAMINA_UNICA.to_owned());
    m.insert(
        "material".into(),
        materiales.into_iter().collect::<Vec<_>>().join(", "),
    );
    m
}

/// Las formas de egui de una lámina, metida en `lugar` (hoja blanca, trazos negros).
fn formas_lamina(
    painter: &egui::Painter,
    dibujo: &Dibujo,
    medidor: Option<&Medidor>,
    l: &Lamina,
    lugar: Rect,
) -> Vec<Shape> {
    let mut formas = Vec::new();
    if l.ancho <= 0.0 || l.alto <= 0.0 {
        return formas;
    }
    let esc = (lugar.width() / l.ancho as f32).min(lugar.height() / l.alto as f32);
    let hoja = Rect::from_center_size(
        lugar.center(),
        vec2(l.ancho as f32 * esc, l.alto as f32 * esc),
    );
    formas.push(Shape::rect_filled(hoja, 0.0, Color32::WHITE));
    let a_pantalla =
        |p: DVec2| Pos2::new(hoja.min.x + p.x as f32 * esc, hoja.max.y - p.y as f32 * esc);
    let tinta = Color32::BLACK;

    // Estilo de cada tipo de línea, ya en puntos de la pantalla.
    let estilos: HashMap<TipoLinea, (Stroke, Vec<f32>, Vec<f32>)> = TipoLinea::TODOS
        .iter()
        .map(|&tipo| {
            let e = estilo(dibujo, tipo);
            let trazo = Stroke::new((e.espesor as f32 * esc).max(0.6), tinta);
            let largo = |v: f64| (v as f32 * esc).max(1.0);
            let trazos = e.patron.iter().step_by(2).map(|&v| largo(v)).collect();
            let huecos = e
                .patron
                .iter()
                .skip(1)
                .step_by(2)
                .map(|&v| largo(v))
                .collect();
            (tipo, (trazo, trazos, huecos))
        })
        .collect();
    for tr in &l.trazos {
        let Some((trazo, trazos, huecos)) = estilos.get(&tr.tipo) else {
            continue;
        };
        let puntos = [a_pantalla(tr.a), a_pantalla(tr.b)];
        if trazos.is_empty() || huecos.is_empty() {
            formas.push(Shape::line_segment(puntos, *trazo));
        } else {
            Shape::dashed_line_many_with_offset(&puntos, *trazo, trazos, huecos, 0.0, &mut formas);
        }
    }
    for tri in &l.rellenos {
        formas.push(Shape::convex_polygon(
            tri.iter().map(|&p| a_pantalla(p)).collect(),
            tinta,
            Stroke::NONE,
        ));
    }
    for tx in &l.textos {
        let mayusculas = tx.alto as f32 * esc;
        // Redondeado a medio punto, para no llenar el atlas de letras con tamaños sueltos.
        let tamano = ((mayusculas / PROPORCION_MAYUSCULAS) * 2.0)
            .round()
            .max(2.0)
            / 2.0;
        let familia = egui::FontFamily::Name(FAMILIA_PLANOS.into());
        let mut galley = painter.layout_no_wrap(
            tx.texto.clone(),
            FontId::new(tamano, familia.clone()),
            tinta,
        );
        // Que ocupe a lo ancho lo mismo que en el PDF (egui y krilla no miden igual el
        // tamaño de la letra).
        if let Some(m) = medidor {
            let deseado = m.ancho(&tx.texto, tx.alto) as f32 * esc;
            let actual = galley.size().x;
            if actual > 0.0 && deseado > 0.0 && (actual - deseado).abs() > 0.5 {
                let corregido = ((tamano * deseado / actual) * 4.0).round().max(4.0) / 4.0;
                galley = painter.layout_no_wrap(
                    tx.texto.clone(),
                    FontId::new(corregido, familia),
                    tinta,
                );
            }
        }
        let (w, h) = (galley.size().x, galley.size().y);
        let ancla = match tx.alineacion {
            Alineacion::AbajoIzquierda => vec2(0.0, (h + mayusculas) * 0.5),
            Alineacion::AbajoCentro => vec2(w * 0.5, (h + mayusculas) * 0.5),
            Alineacion::Centro => vec2(w * 0.5, h * 0.5),
            Alineacion::ArribaIzquierda => vec2(0.0, (h - mayusculas) * 0.5),
        };
        // En el papel el giro es contra las agujas del reloj con y hacia arriba; en la
        // pantalla y va hacia abajo y egui gira a favor de las agujas.
        let angulo = -(tx.angulo as f32).to_radians();
        let pos = a_pantalla(tx.punto) - Rot2::from_angle(angulo) * ancla;
        formas.push(Shape::Text(
            egui::epaint::TextShape::new(pos, galley, tinta).with_angle(angulo),
        ));
    }
    formas
}
