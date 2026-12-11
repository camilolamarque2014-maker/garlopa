//! Archivo → Exportar: los DXF de las piezas (uno por fila del despiece) y el modelo en
//! STL u OBJ. Se piden los archivos en la interfaz y se escriben en un hilo aparte: con
//! cientos de piezas, cortar las mallas tarda unos segundos.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use exportar::mallas::{PiezaMalla, Suelto};
use geometria::caras::{Cara, con_la_principal_arriba};
use geometria::csg::pieza_con_cortes;
use geometria::herrajes::{self, Clase};
use geometria::mecanizados::mecanizados;
use nucleo::compras::{ItemHerraje, clase_herraje};
use nucleo::dibujo::Dibujo;
use nucleo::union::Herraje;
use nucleo::{IdPieza, Proyecto};

use crate::cadenas as t;
use crate::documento::Documento;
use crate::escena_modelo::color_herraje;

/// Cada cuánto se mira si terminó el hilo.
const ESPERA_HILO: Duration = Duration::from_millis(100);
/// Largo máximo del nombre de un archivo de pieza (sin la extensión).
const LARGO_NOMBRE: usize = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modelo {
    Stl,
    Obj,
}

/// Una exportación en curso: el hilo manda el aviso para el usuario o el error.
#[derive(Default)]
pub struct Exportaciones {
    trabajo: Option<Receiver<Result<String, String>>>,
}

impl Exportaciones {
    pub fn ocupado(&self) -> bool {
        self.trabajo.is_some()
    }

    /// Mira si terminó la exportación en curso y avisa.
    pub fn recibir(&mut self, ctx: &egui::Context, doc: &mut Documento) {
        let Some(rx) = &self.trabajo else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(aviso)) => {
                doc.avisar(aviso);
                self.trabajo = None;
            }
            Ok(Err(e)) => {
                doc.avisar_error(format!("{} {e}", t::ERROR_EXPORTAR));
                self.trabajo = None;
            }
            Err(TryRecvError::Disconnected) => self.trabajo = None,
            Err(TryRecvError::Empty) => ctx.request_repaint_after(ESPERA_HILO),
        }
    }

    fn lanzar(
        &mut self,
        doc: &mut Documento,
        nombre: &str,
        trabajo: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        let (tx, rx) = mpsc::channel();
        let hilo = std::thread::Builder::new()
            .name(nombre.to_owned())
            .spawn(move || {
                tx.send(trabajo()).ok();
            });
        match hilo {
            Ok(_) => {
                self.trabajo = Some(rx);
                doc.avisar(t::EXPORTAR_TRABAJANDO.to_owned());
            }
            Err(e) => doc.avisar_error(format!("{} {e}", t::ERROR_EXPORTAR)),
        }
    }

    /// Un DXF por cada pieza distinta (fila del despiece), en la carpeta que se elija.
    pub fn piezas_dxf(&mut self, doc: &mut Documento, frame: &eframe::Frame) {
        let fichas = crate::informe_despiece::fichas_planos(doc);
        if fichas.is_empty() {
            doc.avisar_error(t::EXPORTAR_SIN_PIEZAS.to_owned());
            return;
        }
        let mut d = rfd::FileDialog::new()
            .set_title(t::EXPORTAR_TITULO_CARPETA_DXF)
            .set_can_create_directories(true)
            .set_parent(frame);
        if let Some(dir) = doc.ruta().and_then(Path::parent) {
            d = d.set_directory(dir);
        }
        let Some(carpeta) = d.pick_folder() else {
            return;
        };
        let proyecto = doc.proyecto.clone();
        let piezas: Vec<(IdPieza, String)> =
            fichas.into_iter().map(|f| (f.pieza, f.titulo)).collect();
        self.lanzar(doc, "piezas_dxf", move || {
            escribir_piezas_dxf(&proyecto, &piezas, &carpeta)
        });
    }

    /// La escena para Blender (escena, script e instrucciones) en una carpeta nueva dentro
    /// de la que se elija, con la cámara del visor.
    pub fn blender(
        &mut self,
        doc: &mut Documento,
        frame: &eframe::Frame,
        camara: &render::Camara,
        opciones: exportar::blender::Opciones,
    ) {
        if doc.proyecto.piezas_visibles().next().is_none() {
            doc.avisar_error(t::EXPORTAR_SIN_PIEZAS.to_owned());
            return;
        }
        let mut d = rfd::FileDialog::new()
            .set_title(t::EXPORTAR_TITULO_CARPETA_BLENDER)
            .set_can_create_directories(true)
            .set_parent(frame);
        if let Some(dir) = doc.ruta().and_then(Path::parent) {
            d = d.set_directory(dir);
        }
        let Some(carpeta) = d.pick_folder() else {
            return;
        };
        let trabajo = crate::render_blender::exportar_escena(doc, camara, opciones);
        self.lanzar(doc, "blender", move || trabajo(carpeta));
    }

    /// El modelo (las piezas visibles, con sus cortes y los herrajes de sus uniones) en STL o
    /// en OBJ con su MTL.
    pub fn modelo(&mut self, doc: &mut Documento, frame: &eframe::Frame, formato: Modelo) {
        if doc.proyecto.piezas_visibles().next().is_none() {
            doc.avisar_error(t::EXPORTAR_SIN_PIEZAS.to_owned());
            return;
        }
        let (titulo, filtro, extension) = match formato {
            Modelo::Stl => (t::EXPORTAR_TITULO_STL, t::FILTRO_STL, "stl"),
            Modelo::Obj => (t::EXPORTAR_TITULO_OBJ, t::FILTRO_OBJ, "obj"),
        };
        let Some(ruta) = crate::paneles::despiece::dialogo_guardar(
            doc,
            frame,
            titulo,
            t::EXPORTAR_ARCHIVO_MODELO,
            filtro,
            extension,
        ) else {
            return;
        };
        // Nombre y color de cada pieza (con los datos del catálogo, que quedan acá).
        let aspecto: HashMap<IdPieza, (String, [u8; 3])> = doc
            .proyecto
            .piezas_visibles()
            .map(|p| {
                let nombre = doc
                    .material(&p.material)
                    .map_or_else(|| p.material.to_string(), |m| m.nombre().to_owned());
                (p.id, (nombre, doc.color_de_pieza(p)))
            })
            .collect();
        let proyecto = doc.proyecto.clone();
        self.lanzar(doc, "modelo", move || {
            escribir_modelo(&proyecto, &aspecto, &ruta, formato)
        });
    }
}

/// Un nombre de archivo sin los caracteres que no aceptan Windows o Linux.
pub(crate) fn nombre_de_archivo(s: &str) -> String {
    let limpio: String = s
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .take(LARGO_NOMBRE)
        .collect();
    limpio.trim().trim_end_matches('.').to_owned()
}

pub(crate) fn escribir_piezas_dxf(
    proyecto: &Proyecto,
    piezas: &[(IdPieza, String)],
    carpeta: &Path,
) -> Result<String, String> {
    let dibujo = Dibujo::incluido().map_err(|e| e.to_string())?;
    let operaciones = mecanizados(proyecto).operaciones;
    let nombre_cara = |c: Cara| {
        let i = Cara::TODAS.iter().position(|x| *x == c).unwrap_or(0);
        t::LAMINA_CARAS
            .get(i)
            .copied()
            .unwrap_or_default()
            .to_owned()
    };
    let mut n = 0;
    for (i, (id, titulo)) in piezas.iter().enumerate() {
        let Some(p) = proyecto.pieza(*id) else {
            continue;
        };
        let ops = operaciones.get(id).map_or(&[][..], Vec::as_slice);
        let (mec, _) = con_la_principal_arriba(&p.medidas, ops);
        let bytes = exportar::dxf::pieza_a_dxf(&p.medidas, &mec, &dibujo, nombre_cara)
            .map_err(|e| e.to_string())?;
        let archivo = carpeta.join(format!("{:02} {}.dxf", i + 1, nombre_de_archivo(titulo)));
        std::fs::write(&archivo, bytes).map_err(|e| format!("{} ({e})", archivo.display()))?;
        n += 1;
    }
    Ok(t::exportadas_piezas_dxf(n, &carpeta.display().to_string()))
}

pub(crate) fn escribir_modelo(
    proyecto: &Proyecto,
    aspecto: &HashMap<IdPieza, (String, [u8; 3])>,
    ruta: &Path,
    formato: Modelo,
) -> Result<String, String> {
    let m = mecanizados(proyecto);
    let operaciones = m.operaciones;
    let sueltos = sueltos_visibles(proyecto, &m.herrajes);
    let piezas: Vec<_> = proyecto
        .piezas_visibles()
        .map(|p| {
            let ops = operaciones.get(&p.id).map_or(&[][..], Vec::as_slice);
            (p, pieza_con_cortes(&p.medidas, ops))
        })
        .collect();
    let sin_nombre = (String::new(), [200, 200, 200]);
    let con_malla: Vec<PiezaMalla> = piezas
        .iter()
        .map(|(p, m)| {
            let (material, color) = aspecto.get(&p.id).unwrap_or(&sin_nombre);
            PiezaMalla {
                pieza: p,
                malla: m,
                material,
                color: *color,
            }
        })
        .collect();
    match formato {
        Modelo::Stl => {
            let bytes = exportar::mallas::a_stl(&con_malla, &sueltos);
            std::fs::write(ruta, bytes).map_err(|e| e.to_string())?;
        }
        Modelo::Obj => {
            let mtl: PathBuf = ruta.with_extension("mtl");
            let nombre_mtl = mtl
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "modelo.mtl".to_owned());
            let (obj, materiales) = exportar::mallas::a_obj(&con_malla, &sueltos, &nombre_mtl);
            std::fs::write(ruta, obj).map_err(|e| e.to_string())?;
            std::fs::write(&mtl, materiales).map_err(|e| e.to_string())?;
        }
    }
    Ok(t::exportado_en(&ruta.display().to_string()))
}

/// Los herrajes y tiradores a la vista, en coordenadas del modelo.
pub(crate) fn sueltos_visibles(proyecto: &Proyecto, herrajes: &[Herraje]) -> Vec<Suelto> {
    let mut sueltos = herrajes_visibles(proyecto, herrajes);
    for t in proyecto.tiradores.values() {
        let Some(p) = proyecto.pieza(t.pieza).filter(|p| proyecto.se_ve(p)) else {
            continue;
        };
        sueltos.push(Suelto {
            nombre: t::nombre_tirador(t.tipo, t.entre_agujeros),
            material: t::MATERIAL_HERRAJE_METAL.to_owned(),
            color: color_herraje(Clase::Metal),
            triangulos: herrajes::triangulos_tirador(t, p),
        });
    }
    sueltos
}

/// Los herrajes de las uniones con todas sus piezas a la vista (como en el visor), con el
/// nombre de la lista de compras y el color del visor.
fn herrajes_visibles(proyecto: &Proyecto, herrajes: &[Herraje]) -> Vec<Suelto> {
    herrajes
        .iter()
        .filter_map(|h| {
            let u = proyecto.uniones.get(&h.union)?;
            let visibles = u
                .piezas
                .iter()
                .all(|id| proyecto.pieza(*id).is_some_and(|p| proyecto.se_ve(p)));
            if !visibles {
                return None;
            }
            let item = ItemHerraje {
                union: u.tipo(),
                clase: clase_herraje(u, &h.tipo),
                cantidad: 1,
            };
            let (nombre, medida) = crate::informe_despiece::nombre_herraje(&item);
            let clase = herrajes::clase(&h.tipo);
            let material = match clase {
                Clase::Madera => t::MATERIAL_HERRAJE_MADERA,
                Clase::Metal => t::MATERIAL_HERRAJE_METAL,
                Clase::Excentrica => t::MATERIAL_HERRAJE_ZAMAK,
            };
            Some(Suelto {
                nombre: format!("{nombre} {medida}"),
                material: material.to_owned(),
                color: color_herraje(clase),
                triangulos: herrajes::triangulos(h),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_de_archivo_validos() {
        assert_eq!(
            nombre_de_archivo("Lateral izq./der.: \"A\""),
            "Lateral izq.-der.- -A-"
        );
        assert_eq!(nombre_de_archivo("Puerta."), "Puerta");
    }
}

impl Exportaciones {
    /// Los diagramas de corte (ESPECIFICACION 7.5) en un PDF: una hoja por placa y una por
    /// sección de tablas de macizo.
    /// El acomodo se calcula acá (es rápido); el PDF, en el hilo.
    pub fn cortes_pdf(&mut self, doc: &mut Documento, frame: &eframe::Frame) {
        let cortes = hojas_de_corte(doc);
        if cortes.placas.is_empty() && cortes.tablas.is_empty() {
            doc.avisar_error(t::EXPORTAR_SIN_CORTES.to_owned());
            return;
        }
        let Some(ruta) = crate::paneles::despiece::dialogo_guardar(
            doc,
            frame,
            t::EXPORTAR_TITULO_CORTES,
            t::EXPORTAR_ARCHIVO_CORTES,
            t::FILTRO_PDF,
            "pdf",
        ) else {
            return;
        };
        let titulo = doc.nombre_visible();
        self.lanzar(doc, "cortes_pdf", move || {
            let pdf = cortes_a_pdf(&cortes, &titulo)?;
            std::fs::write(&ruta, pdf).map_err(|e| format!("{} ({e})", ruta.display()))?;
            Ok(t::exportados_cortes(
                cortes.placas.len(),
                cortes.tablas.iter().map(|h| h.tablas.len()).sum(),
                cortes.no_entran,
                &ruta.display().to_string(),
            ))
        });
    }
}

/// Los diagramas de corte, listos para dibujar: placas, tablas de macizo y cuántas piezas
/// no salen de ninguna placa ni tabla comercial.
pub(crate) struct Cortes {
    pub placas: Vec<exportar::cortes::HojaCorte>,
    pub tablas: Vec<exportar::cortes::HojaTablas>,
    pub no_entran: usize,
}

/// El PDF: primero las placas, después las tablas.
pub(crate) fn cortes_a_pdf(cortes: &Cortes, titulo: &str) -> Result<Vec<u8>, String> {
    let medidor = exportar::planos::Medidor::nuevo().map_err(|e| e.to_string())?;
    let dibujo = Dibujo::incluido().map_err(|e| e.to_string())?;
    let mut laminas = exportar::cortes::laminas(&cortes.placas, &medidor);
    laminas.extend(exportar::cortes::laminas_tablas(&cortes.tablas, &medidor));
    exportar::planos::laminas_a_pdf(&laminas, &dibujo, titulo, &medidor).map_err(|e| e.to_string())
}

/// Las hojas de los diagramas de corte del proyecto, con sus textos.
pub(crate) fn hojas_de_corte(doc: &Documento) -> Cortes {
    use exportar::cortes::{HojaCorte, HojaTablas, RectanguloCorte, TablaDibujo};
    use nucleo::medida::formatear;
    let mm = |v: f64| formatear(v, 1);
    let nombre_pieza = |id: IdPieza, otro: &str| {
        doc.proyecto
            .pieza(id)
            .map_or_else(|| otro.to_owned(), |q| q.nombre.clone())
    };
    let nombre_material = |id: &nucleo::IdMaterial| {
        doc.material(id)
            .map_or_else(|| id.to_string(), |m| m.nombre().to_owned())
    };
    let (despiece, _) = crate::informe_despiece::calcular(doc);
    let material = |id: &nucleo::IdMaterial| doc.material(id);
    let mut no_entran = 0;

    let mut placas = Vec::new();
    for c in nucleo::optimizador::cortes_de_placas(&despiece, &material) {
        no_entran += c.acomodo.no_entran.len();
        let total = c.acomodo.placas.len();
        for (i, placa) in c.acomodo.placas.iter().enumerate() {
            let una = nucleo::optimizador::Acomodo {
                placas: vec![placa.clone()],
                no_entran: Vec::new(),
            };
            placas.push(HojaCorte {
                titulo: t::titulo_cortes(&nombre_material(&c.material), &mm(c.espesor)),
                subtitulo: t::subtitulo_cortes(
                    i + 1,
                    total,
                    [&mm(c.placa[0]), &mm(c.placa[1])],
                    &mm(c.hoja),
                    una.aprovechamiento(c.placa),
                ),
                placa: c.placa,
                piezas: placa
                    .piezas
                    .iter()
                    .map(|p| RectanguloCorte {
                        x: p.x,
                        y: p.y,
                        largo: p.largo,
                        ancho: p.ancho,
                        nombre: nombre_pieza(p.id, &p.nombre),
                        medidas: format!("{} × {}", mm(p.largo), mm(p.ancho)),
                    })
                    .collect(),
            });
        }
    }

    let (secciones, sin_tabla) =
        nucleo::optimizador::cortes_de_tablas(&despiece, &material, doc.catalogo.comerciales());
    no_entran += sin_tabla.len();
    let tablas = secciones
        .iter()
        .map(|c| {
            let seccion = if c.liston {
                c.ancho.clone()
            } else {
                format!("{} × {}", c.espesor, c.ancho)
            };
            let metros: f64 = c.tablas.iter().map(|x| x.largo).sum::<f64>() / 1000.0;
            HojaTablas {
                titulo: t::titulo_tablas(&nombre_material(&c.material), &seccion),
                subtitulo: t::subtitulo_tablas(c.tablas.len(), &formatear(metros, 2), &mm(c.hoja)),
                tablas: c
                    .tablas
                    .iter()
                    .enumerate()
                    .map(|(i, x)| TablaDibujo {
                        rotulo: t::rotulo_tabla(i + 1, &formatear(x.largo / 1000.0, 2)),
                        largo: x.largo,
                        piezas: x
                            .piezas
                            .iter()
                            .map(|p| RectanguloCorte {
                                x: p.x,
                                y: 0.0,
                                largo: p.largo,
                                ancho: p.ancho,
                                nombre: nombre_pieza(p.id, &p.nombre),
                                medidas: format!("{} × {}", mm(p.largo), mm(p.ancho)),
                            })
                            .collect(),
                    })
                    .collect(),
            }
        })
        .collect();
    Cortes {
        placas,
        tablas,
        no_entran,
    }
}

#[cfg(test)]
mod tests_cortes {
    use super::*;
    use nucleo::Catalogo;

    /// El bajo mesada de plantilla en melamina y una mesita de pino: las piezas de placa
    /// salen en hojas de placa y las de macizo en tablas; las de placa, en hojas de
    /// corte (el fondo de hardboard, en otra), todas las piezas quedan dibujadas, cada
    /// letra está en la fuente de los planos y el PDF se escribe.
    #[test]
    fn cortes_de_un_bajo_mesada() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.insumos = nucleo::insumos::Insumos::incluidos().unwrap_or_else(|e| panic!("{e}"));
        doc.herrajes =
            nucleo::herrajes::DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        let plantilla = nucleo::plantillas::incluidas()
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .find(|p| p.id == "bajo_mesada")
            .unwrap_or_else(|| panic!("falta el bajo mesada"));
        doc.insertar_plantilla(
            &plantilla,
            &plantilla.valores_por_defecto(),
            &nucleo::IdMaterial::from("melamina"),
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        // Una mesita de pino al lado: cuatro patas de 45 × 45 × 720 y dos travesaños de
        // 800 × 95 × 20, para que también salgan tablas de macizo.
        let mut piezas = Vec::new();
        for (i, (origen, tam)) in [
            (glam::DVec3::new(2000.0, 0.0, 0.0), [45.0, 45.0, 720.0]),
            (glam::DVec3::new(2800.0, 0.0, 0.0), [45.0, 45.0, 720.0]),
            (glam::DVec3::new(2000.0, 500.0, 0.0), [45.0, 45.0, 720.0]),
            (glam::DVec3::new(2800.0, 500.0, 0.0), [45.0, 45.0, 720.0]),
            (glam::DVec3::new(2000.0, 0.0, 600.0), [800.0, 20.0, 95.0]),
            (glam::DVec3::new(2000.0, 525.0, 600.0), [800.0, 20.0, 95.0]),
        ]
        .into_iter()
        .enumerate()
        {
            let mut p = nucleo::Pieza::desde_caja(
                doc.proyecto.reservar_id(),
                origen,
                [glam::DVec3::X, glam::DVec3::Y, glam::DVec3::Z],
                tam,
                nucleo::IdMaterial::from("pino_parana"),
            )
            .unwrap_or_else(|| panic!("medidas válidas"));
            p.nombre = if i < 4 { "Pata" } else { "Travesaño" }.to_owned();
            piezas.push(p);
        }
        assert!(doc.ejecutar(nucleo::Comando::CrearPiezas(piezas), "mesita"));

        let cortes = hojas_de_corte(&doc);
        assert_eq!(cortes.no_entran, 0);
        assert!(
            cortes.placas.len() >= 2,
            "melamina y hardboard: {}",
            cortes.placas.len()
        );
        assert!(!cortes.tablas.is_empty());
        let en_placas: usize = cortes.placas.iter().map(|h| h.piezas.len()).sum();
        let en_tablas: usize = cortes
            .tablas
            .iter()
            .flat_map(|h| &h.tablas)
            .map(|x| x.piezas.len())
            .sum();
        assert_eq!(en_placas + en_tablas, doc.proyecto.piezas.len());
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let rectangulos = cortes.placas.iter().flat_map(|h| &h.piezas).chain(
            cortes
                .tablas
                .iter()
                .flat_map(|h| &h.tablas)
                .flat_map(|x| &x.piezas),
        );
        for p in rectangulos {
            assert!(medidor.tiene_todo(&p.medidas) && medidor.tiene_todo(&p.nombre));
        }
        for (titulo, subtitulo) in cortes
            .placas
            .iter()
            .map(|h| (&h.titulo, &h.subtitulo))
            .chain(cortes.tablas.iter().map(|h| (&h.titulo, &h.subtitulo)))
        {
            assert!(medidor.tiene_todo(titulo), "{titulo}");
            assert!(medidor.tiene_todo(subtitulo), "{subtitulo}");
        }
        let pdf = cortes_a_pdf(&cortes, "Cortes").unwrap_or_else(|e| panic!("{e}"));
        assert!(pdf.starts_with(b"%PDF"));
        // Para mirarlo: GARLOPA_CORTES_PDF=ruta.pdf cargo test cortes_de_un_bajo_mesada
        if let Ok(ruta) = std::env::var("GARLOPA_CORTES_PDF") {
            std::fs::write(ruta, &pdf).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

impl Exportaciones {
    /// Las instrucciones de armado (ESPECIFICACION 7.6) en un PDF, una hoja por paso. La
    /// vista explosionada corta las piezas (CSG) y oculta líneas: va en el hilo.
    pub fn instrucciones_pdf(&mut self, doc: &mut Documento, frame: &eframe::Frame) {
        if doc.proyecto.instrucciones.is_empty() {
            doc.avisar_error(t::EXPORTAR_SIN_PASOS.to_owned());
            return;
        }
        let Some(ruta) = crate::paneles::despiece::dialogo_guardar(
            doc,
            frame,
            t::EXPORTAR_TITULO_ARMADO,
            t::EXPORTAR_ARCHIVO_ARMADO,
            t::FILTRO_PDF,
            "pdf",
        ) else {
            return;
        };
        let hojas = hojas_de_armado(doc);
        let proyecto = doc.proyecto.clone();
        let titulo = doc.nombre_visible();
        self.lanzar(doc, "armado_pdf", move || {
            let pdf = armado_a_pdf(&proyecto, &hojas, &titulo)?;
            std::fs::write(&ruta, pdf).map_err(|e| format!("{} ({e})", ruta.display()))?;
            Ok(t::exportadas_instrucciones(
                hojas.len(),
                &ruta.display().to_string(),
            ))
        });
    }
}

/// Los textos de cada paso: el texto del usuario, las piezas y las uniones del paso.
pub(crate) fn hojas_de_armado(doc: &Documento) -> Vec<exportar::instrucciones::HojaPaso> {
    use nucleo::instrucciones::{piezas_del_paso, uniones_del_paso};
    let pasos = &doc.proyecto.instrucciones;
    (0..pasos.len())
        .map(|i| {
            let piezas = piezas_del_paso(&doc.proyecto, pasos, i)
                .iter()
                .filter_map(|id| doc.proyecto.pieza(*id))
                .map(|p| p.nombre.clone())
                .collect();
            let uniones = uniones_del_paso(&doc.proyecto, pasos, i)
                .into_iter()
                .map(|u| crate::paneles::armado::texto_union(doc, u))
                .collect();
            exportar::instrucciones::HojaPaso {
                titulo: t::armado_titulo_paso(i + 1, pasos.len()),
                texto: pasos[i].texto.clone(),
                listas: vec![
                    (t::ARMADO_PIEZAS.to_owned(), piezas),
                    (t::ARMADO_UNIONES.to_owned(), uniones),
                ],
                pie: t::ARMADO_PIE.to_owned(),
            }
        })
        .collect()
}

pub(crate) fn armado_a_pdf(
    proyecto: &Proyecto,
    hojas: &[exportar::instrucciones::HojaPaso],
    titulo: &str,
) -> Result<Vec<u8>, String> {
    let medidor = exportar::planos::Medidor::nuevo().map_err(|e| e.to_string())?;
    let dibujo = Dibujo::incluido().map_err(|e| e.to_string())?;
    let laminas = exportar::instrucciones::laminas(proyecto, hojas, &medidor);
    exportar::planos::laminas_a_pdf(&laminas, &dibujo, titulo, &medidor).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests_armado {
    use super::*;
    use nucleo::Catalogo;
    use nucleo::Comando;
    use nucleo::instrucciones::Paso;

    /// El bajo mesada de plantilla armado en tres pasos (cuerpo, estante y frentes, y lo
    /// que queda): el PDF tiene una hoja por paso, cada letra está en la fuente y el
    /// primer paso lleva las uniones del cuerpo.
    #[test]
    fn instrucciones_de_un_bajo_mesada() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.herrajes =
            nucleo::herrajes::DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        let plantilla = nucleo::plantillas::incluidas()
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .find(|p| p.id == "bajo_mesada")
            .unwrap_or_else(|| panic!("falta el bajo mesada"));
        doc.insertar_plantilla(
            &plantilla,
            &plantilla.valores_por_defecto(),
            &nucleo::IdMaterial::from("melamina"),
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        let grupo: Vec<(IdPieza, String)> = doc
            .proyecto
            .piezas
            .values()
            .map(|p| (p.id, p.nombre.clone()))
            .collect();
        let con = |claves: &[&str]| -> Vec<IdPieza> {
            grupo
                .iter()
                .filter(|(_, n)| claves.iter().any(|c| n.starts_with(c)))
                .map(|(id, _)| *id)
                .collect()
        };
        let cuerpo = con(&["Lateral", "Piso", "Techo"]);
        let frentes = con(&["Estante", "Puerta"]);
        let resto: Vec<IdPieza> = grupo
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| !cuerpo.contains(id) && !frentes.contains(id))
            .collect();
        let pasos = vec![
            Paso {
                texto: "Uní los laterales con el piso y el techo.".into(),
                piezas: cuerpo,
            },
            Paso {
                texto: "Poné el estante y colgá las puertas.".into(),
                piezas: frentes,
            },
            Paso {
                texto: "Atornillá el fondo y poné el zócalo.".into(),
                piezas: resto,
            },
        ];
        assert!(doc.ejecutar(Comando::CambiarInstrucciones(pasos), "armado"));
        let hojas = hojas_de_armado(&doc);
        assert_eq!(hojas.len(), 3);
        assert!(!hojas[0].listas[1].1.is_empty(), "uniones del cuerpo");
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        for h in &hojas {
            assert!(medidor.tiene_todo(&h.titulo) && medidor.tiene_todo(&h.pie));
            for (titulo, items) in &h.listas {
                assert!(medidor.tiene_todo(titulo));
                for x in items {
                    assert!(medidor.tiene_todo(x), "{x}");
                }
            }
        }
        let pdf = armado_a_pdf(&doc.proyecto, &hojas, "Armado").unwrap_or_else(|e| panic!("{e}"));
        assert!(pdf.starts_with(b"%PDF"));
        // Para mirarlo: GARLOPA_ARMADO_PDF=ruta.pdf cargo test instrucciones_de_un_bajo_mesada
        if let Ok(ruta) = std::env::var("GARLOPA_ARMADO_PDF") {
            std::fs::write(ruta, &pdf).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

impl Exportaciones {
    /// La entrega: un ZIP con los documentos y el proyecto.
    pub fn paquete(
        &mut self,
        doc: &mut Documento,
        frame: &eframe::Frame,
        sim: &crate::simulador::Simulador,
    ) {
        let entrada = match crate::paquete::Entrada::de(doc, sim) {
            Ok(e) => e,
            Err(e) => {
                doc.avisar_error(e);
                return;
            }
        };
        let Some(ruta) = crate::paneles::despiece::dialogo_guardar(
            doc,
            frame,
            t::EXPORTAR_TITULO_PAQUETE,
            t::EXPORTAR_ARCHIVO_PAQUETE,
            t::FILTRO_ZIP,
            "zip",
        ) else {
            return;
        };
        self.lanzar(doc, "paquete", move || {
            let (bytes, nombres) = crate::paquete::armar(&entrada)?;
            std::fs::write(&ruta, bytes).map_err(|e| format!("{} ({e})", ruta.display()))?;
            Ok(t::exportado_paquete(&nombres, &ruta.display().to_string()))
        });
    }
}
