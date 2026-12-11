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
fn nombre_de_archivo(s: &str) -> String {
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
    let mut sueltos = herrajes_visibles(proyecto, &m.herrajes);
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
    /// Los diagramas de corte de las placas (ESPECIFICACION 7.5) en un PDF, una hoja por
    /// placa. El acomodo se calcula acá (es rápido); el PDF, en el hilo.
    pub fn cortes_pdf(&mut self, doc: &mut Documento, frame: &eframe::Frame) {
        let hojas = hojas_de_corte(doc);
        if hojas.0.is_empty() {
            doc.avisar_error(t::EXPORTAR_SIN_PLACAS.to_owned());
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
            let (hojas, no_entran) = hojas;
            let medidor = exportar::planos::Medidor::nuevo().map_err(|e| e.to_string())?;
            let dibujo = Dibujo::incluido().map_err(|e| e.to_string())?;
            let laminas = exportar::cortes::laminas(&hojas, &medidor);
            let pdf = exportar::planos::laminas_a_pdf(&laminas, &dibujo, &titulo, &medidor)
                .map_err(|e| e.to_string())?;
            std::fs::write(&ruta, pdf).map_err(|e| format!("{} ({e})", ruta.display()))?;
            Ok(t::exportados_cortes(
                hojas.len(),
                no_entran,
                &ruta.display().to_string(),
            ))
        });
    }
}

/// Las hojas de los diagramas de corte, con sus textos, y cuántas piezas no entran.
pub(crate) fn hojas_de_corte(doc: &Documento) -> (Vec<exportar::cortes::HojaCorte>, usize) {
    use exportar::cortes::{HojaCorte, RectanguloCorte};
    use nucleo::medida::formatear;
    let mm = |v: f64| formatear(v, 1);
    let (despiece, _) = crate::informe_despiece::calcular(doc);
    let cortes = nucleo::optimizador::cortes_de_placas(&despiece, &|id| doc.material(id));
    let mut hojas = Vec::new();
    let mut no_entran = 0;
    for c in &cortes {
        no_entran += c.acomodo.no_entran.len();
        let material = doc
            .material(&c.material)
            .map_or_else(|| c.material.to_string(), |m| m.nombre().to_owned());
        let total = c.acomodo.placas.len();
        for (i, placa) in c.acomodo.placas.iter().enumerate() {
            let una = nucleo::optimizador::Acomodo {
                placas: vec![placa.clone()],
                no_entran: Vec::new(),
            };
            hojas.push(HojaCorte {
                titulo: t::titulo_cortes(&material, &mm(c.espesor)),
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
                        nombre: doc
                            .proyecto
                            .pieza(p.id)
                            .map_or_else(|| p.nombre.clone(), |q| q.nombre.clone()),
                        medidas: format!("{} × {}", mm(p.largo), mm(p.ancho)),
                    })
                    .collect(),
            });
        }
    }
    (hojas, no_entran)
}

#[cfg(test)]
mod tests_cortes {
    use super::*;
    use nucleo::Catalogo;

    /// El bajo mesada de plantilla en melamina: sus piezas de placa salen en hojas de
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
        let (hojas, no_entran) = hojas_de_corte(&doc);
        assert_eq!(no_entran, 0);
        assert!(hojas.len() >= 2, "melamina y hardboard: {}", hojas.len());
        let dibujadas: usize = hojas.iter().map(|h| h.piezas.len()).sum();
        assert_eq!(dibujadas, doc.proyecto.piezas.len());
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        for h in &hojas {
            assert!(medidor.tiene_todo(&h.titulo), "{}", h.titulo);
            assert!(medidor.tiene_todo(&h.subtitulo), "{}", h.subtitulo);
            for p in &h.piezas {
                assert!(medidor.tiene_todo(&p.medidas) && medidor.tiene_todo(&p.nombre));
            }
        }
        let dibujo = Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let laminas = exportar::cortes::laminas(&hojas, &medidor);
        let pdf = exportar::planos::laminas_a_pdf(&laminas, &dibujo, "Cortes", &medidor)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(pdf.starts_with(b"%PDF"));
        // Para mirarlo: GARLOPA_CORTES_PDF=ruta.pdf cargo test cortes_de_un_bajo_mesada
        if let Ok(ruta) = std::env::var("GARLOPA_CORTES_PDF") {
            std::fs::write(ruta, &pdf).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
