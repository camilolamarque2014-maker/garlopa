//! Archivo → Exportar → Entrega (el «paquete enriquecido» de la ESPECIFICACION 8): un ZIP
//! con una carpeta con los documentos para entregar (despiece y compras en PDF y CSV,
//! planos, diagramas de corte, instrucciones de armado y resultados de simulación) y, al
//! lado, el proyecto `.garlopa` para abrirlo en la app.
//!
//! Lo que necesita el documento se junta en la interfaz ([`Entrada::de`]); los PDF se
//! arman en un hilo ([`armar`]).

use std::collections::HashMap;

use exportar::archivo::Manifiesto;
use exportar::entrega::Adjunto;
use exportar::historial::Versiones;
use exportar::informe::{Alineacion, Columna, Informe, Seccion};
use exportar::instrucciones::HojaPaso;
use exportar::planos::{EntradaPlanos, Medidor, PorPieza};
use nucleo::dibujo::{Dibujo, Planos};
use nucleo::{IdPieza, Proyecto};
use simulacion::vuelco;

use crate::cadenas as t;
use crate::documento::Documento;
use crate::exportaciones::{Cortes, armado_a_pdf, cortes_a_pdf, hojas_de_armado, hojas_de_corte};
use crate::simulador::Simulador;

/// Todo lo que hace falta para armar el paquete fuera de la interfaz.
pub struct Entrada {
    proyecto: Proyecto,
    manifiesto: Manifiesto,
    versiones: Versiones,
    titulo: String,
    despiece: Informe,
    planos: Planos,
    rotulo: HashMap<String, String>,
    por_pieza: Option<PorPieza>,
    cortes: Cortes,
    armado: Vec<HojaPaso>,
    simulacion: Informe,
}

impl Entrada {
    /// Junta lo del documento. Si la simulación todavía se está calculando, error: los
    /// resultados tienen que ser del modelo de ahora.
    pub fn de(doc: &Documento, sim: &Simulador) -> Result<Self, String> {
        if sim.calculando(doc) {
            return Err(t::PAQUETE_SIMULANDO.to_owned());
        }
        let (d, c) = crate::informe_despiece::calcular(doc);
        let planos = doc.proyecto.planos.clone();
        let mut manifiesto = doc.manifiesto.clone();
        manifiesto.al_guardar(env!("CARGO_PKG_VERSION"));
        Ok(Self {
            proyecto: doc.proyecto.clone(),
            manifiesto,
            versiones: doc.versiones.clone(),
            titulo: doc.nombre_visible(),
            despiece: crate::informe_despiece::informe(doc, &d, &c),
            rotulo: crate::dialogo_planos::valores_rotulo(doc, &planos),
            por_pieza: planos.por_pieza.then(|| PorPieza {
                fichas: crate::informe_despiece::fichas_planos(doc),
                textos: crate::informe_despiece::textos_lamina(),
            }),
            planos,
            cortes: hojas_de_corte(doc),
            armado: hojas_de_armado(doc),
            simulacion: informe_simulacion(doc, sim),
        })
    }
}

/// Arma el ZIP. Devuelve sus bytes y los nombres de los archivos que lleva (lo que
/// no corresponde, como los cortes sin piezas o el armado sin pasos, no va).
pub fn armar(e: &Entrada) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut adjuntos = Vec::new();
    let mut sumar = |nombre: &str, datos: Vec<u8>| {
        adjuntos.push(Adjunto {
            nombre: nombre.to_owned(),
            datos,
        });
    };
    sumar(
        "despiece.pdf",
        exportar::pdf::informe_a_pdf(&e.despiece).map_err(|e| e.to_string())?,
    );
    sumar("despiece.csv", exportar::csv::informe_a_csv(&e.despiece));
    let medidor = Medidor::nuevo().map_err(|e| e.to_string())?;
    let dibujo = Dibujo::incluido().map_err(|e| e.to_string())?;
    let planos = exportar::planos::armar(
        &EntradaPlanos {
            proyecto: &e.proyecto,
            dibujo: &dibujo,
            planos: &e.planos,
            rotulo: e.rotulo.clone(),
            por_pieza: e.por_pieza.clone(),
        },
        &medidor,
    );
    // Sin piezas visibles no hay planos: el resto del paquete va igual.
    if let Ok(p) = planos {
        let titulo = e.rotulo.get("titulo").cloned().unwrap_or_default();
        sumar(
            "planos.pdf",
            exportar::planos::laminas_a_pdf(&p.laminas, &dibujo, &titulo, &medidor)
                .map_err(|e| e.to_string())?,
        );
    }
    if !e.cortes.placas.is_empty() || !e.cortes.tablas.is_empty() {
        sumar("cortes.pdf", cortes_a_pdf(&e.cortes, &e.titulo)?);
    }
    if !e.armado.is_empty() {
        sumar(
            "armado.pdf",
            armado_a_pdf(&e.proyecto, &e.armado, &e.titulo)?,
        );
    }
    sumar(
        "simulacion.pdf",
        exportar::pdf::informe_a_pdf(&e.simulacion).map_err(|e| e.to_string())?,
    );
    sumar(
        "simulacion.csv",
        exportar::csv::informe_a_csv(&e.simulacion),
    );
    // El proyecto va aparte, al lado de los documentos: abre en Garlopa como siempre.
    let base = match crate::exportaciones::nombre_de_archivo(&e.titulo) {
        n if n.is_empty() => t::EXPORTAR_ARCHIVO_PAQUETE.to_owned(),
        n => n,
    };
    let garlopa = exportar::archivo::a_bytes(&e.proyecto, &e.manifiesto, None, &e.versiones)
        .map_err(|e| e.to_string())?;
    sumar(&format!("{base}.{}", exportar::archivo::EXTENSION), garlopa);
    let nombres = adjuntos.iter().map(|a| a.nombre.clone()).collect();
    let bytes =
        exportar::entrega::zip(&t::carpeta_entrega(&base), &adjuntos).map_err(|e| e.to_string())?;
    Ok((bytes, nombres))
}

/// Los resultados de la simulación como informe: flexión de las piezas cargadas, vuelco,
/// uniones que sostienen algo y choques al abrir. Con el aviso de que son orientativos.
pub fn informe_simulacion(doc: &Documento, sim: &Simulador) -> Informe {
    let nombre = |id: IdPieza| {
        doc.proyecto
            .pieza(id)
            .map_or_else(String::new, |p| p.nombre.clone())
    };
    let col = |titulo: &str, peso: f32| Columna::new(titulo, peso, Alineacion::Izquierda);
    let mut secciones = Vec::new();

    let mut flexion = Seccion {
        titulo: t::PAQUETE_FLEXION.to_owned(),
        columnas: vec![
            col(t::PAQUETE_PIEZA, 3.0),
            col(t::PAQUETE_ESTADO, 2.0),
            col(t::SIMULACION_FLECHA, 2.0),
            col(t::SIMULACION_SEGURIDAD, 1.5),
            col(t::SIMULACION_CARGA_MAXIMA, 1.5),
        ],
        ..Default::default()
    };
    for r in sim.resultados() {
        flexion.filas.push(match &r.resultado {
            Ok(c) => vec![
                nombre(r.pieza),
                t::semaforo(c.semaforo).to_owned(),
                t::flecha(c.flecha, c.luz),
                c.factor_seguridad
                    .map_or(t::SIN_DATO.to_owned(), t::factor_seguridad),
                c.carga_maxima_kg.map_or(t::SIN_DATO.to_owned(), t::kg),
            ],
            Err(m) => vec![nombre(r.pieza), t::sin_calcular(*m).to_owned()],
        });
    }
    if flexion.filas.is_empty() {
        flexion.notas.push(t::PAQUETE_SIN_CARGAS.to_owned());
    }
    secciones.push(flexion);

    let mut vuelco_s = Seccion {
        titulo: t::PAQUETE_VUELCO.to_owned(),
        columnas: vec![col(t::PAQUETE_DATO, 2.0), col(t::PAQUETE_VALOR, 3.0)],
        ..Default::default()
    };
    match sim.vuelco() {
        Some(Ok(r)) => {
            let estado = match r.estado {
                vuelco::Estado::NoVuelca => t::VUELCO_NO_VUELCA,
                vuelco::Estado::Vuelca => t::VUELCO_VUELCA,
                vuelco::Estado::Anclado => t::VUELCO_ANCLADO,
            };
            vuelco_s.filas = vec![
                vec![t::PAQUETE_ESTADO.to_owned(), estado.to_owned()],
                vec![t::VUELCO_MASA.to_owned(), t::kg(r.masa_kg)],
                vec![t::VUELCO_MARGEN.to_owned(), t::margen_vuelco(r.margen)],
                vec![
                    t::VUELCO_FUERZA_QUE_VUELCA.to_owned(),
                    t::fuerza_vuelco(r.fuerza_vuelco_n, r.altura_fuerza),
                ],
            ];
            vuelco_s
                .notas
                .push(t::explicacion_vuelco(r, doc.escenarios_vuelco));
        }
        Some(Err(m)) => vuelco_s.notas.push(t::vuelco_sin_calcular(*m).to_owned()),
        None => {}
    }
    secciones.push(vuelco_s);

    let mut uniones = Seccion {
        titulo: t::PAQUETE_UNIONES.to_owned(),
        columnas: vec![col(t::PAQUETE_UNION, 3.0), col(t::PAQUETE_DETALLE, 5.0)],
        ..Default::default()
    };
    for r in sim.uniones() {
        let (Some(texto), Some(u)) = (
            crate::paneles::simulacion::texto_resistencia(doc, r),
            doc.proyecto.uniones.get(&r.union),
        ) else {
            continue;
        };
        uniones.filas.push(vec![
            t::resistencia_titulo(
                crate::paneles::uniones::nombre_union(r.tipo),
                &nombre(u.piezas[0]),
                &nombre(u.piezas[1]),
            ),
            texto,
        ]);
    }
    if uniones.filas.is_empty() {
        uniones.notas.push(t::PAQUETE_SIN_UNIONES.to_owned());
    }
    secciones.push(uniones);

    let mut choques = Seccion {
        titulo: t::PAQUETE_CHOQUES.to_owned(),
        columnas: vec![col(t::PAQUETE_QUE_CHOCA, 1.0)],
        ..Default::default()
    };
    if doc.moviles().moviles.is_empty() {
        choques.notas.push(t::CHOQUES_SIN_MOVILES.to_owned());
    } else {
        let lista = sim.choques().unwrap_or_default();
        if lista.is_empty() {
            choques.notas.push(t::CHOQUES_NINGUNO.to_owned());
        }
        for c in lista {
            choques.filas.push(vec![doc.mensaje_choque(c)]);
        }
    }
    secciones.push(choques);

    Informe {
        titulo: t::paquete_titulo_simulacion(&doc.nombre_visible()),
        encabezado: vec![
            t::SIMULACION_ORIENTATIVA.to_owned(),
            t::SIMULACION_ORIENTATIVA_DETALLE.to_owned(),
        ],
        secciones,
        pie: t::INFORME_PIE.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::{Catalogo, Comando};

    /// El bajo mesada de plantilla con 20 kg en el estante: el ZIP lleva despiece, planos,
    /// cortes y simulación (no armado: no tiene pasos), y el proyecto, que abre. En la
    /// simulación está el estante, y cada letra de los textos está en la fuente del PDF.
    #[test]
    fn paquete_de_un_bajo_mesada() {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.herrajes =
            nucleo::herrajes::DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        doc.insumos = nucleo::insumos::Insumos::incluidos().unwrap_or_else(|e| panic!("{e}"));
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
        let estante = doc
            .proyecto
            .piezas
            .values()
            .find(|p| p.nombre.starts_with("Estante"))
            .map(|p| p.id)
            .unwrap_or_else(|| panic!("falta el estante"));
        let carga = nucleo::Carga {
            id: doc.proyecto.reservar_id_carga(),
            pieza: estante,
            tipo: nucleo::TipoCarga::Distribuida { kg: 20.0 },
            sostenida: true,
            nombre: "Platos".into(),
        };
        assert!(doc.ejecutar(Comando::CrearCargas(vec![carga]), "cargar"));
        // La app lo hace en cada cuadro: las puertas, para los choques y los nombres.
        doc.actualizar_moviles();

        // Con la simulación sin calcular, no se arma.
        assert!(Entrada::de(&doc, &Simulador::default()).is_err());
        let sim = Simulador::calculado(&doc);
        let entrada = Entrada::de(&doc, &sim).unwrap_or_else(|e| panic!("{e}"));
        let flexion = &entrada.simulacion.secciones[0];
        assert_eq!(flexion.filas.len(), 1);
        assert!(flexion.filas[0][0].starts_with("Estante"));
        let medidor = Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        for s in &entrada.simulacion.secciones {
            for texto in s.filas.iter().flatten().chain(&s.notas) {
                assert!(medidor.tiene_todo(texto), "{texto}");
            }
        }

        let (bytes, nombres) = armar(&entrada).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            nombres,
            [
                "despiece.pdf",
                "despiece.csv",
                "planos.pdf",
                "cortes.pdf",
                "simulacion.pdf",
                "simulacion.csv",
                "Sin título.garlopa"
            ]
        );
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..]))
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(zip.len(), nombres.len());
        let mut garlopa = Vec::new();
        std::io::Read::read_to_end(
            &mut zip
                .by_name("Sin título - entrega/Sin título.garlopa")
                .unwrap_or_else(|e| panic!("{e}")),
            &mut garlopa,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let abierto = exportar::archivo::desde_bytes(&garlopa).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(abierto.proyecto.piezas.len(), doc.proyecto.piezas.len());
        // Para mirarlo: GARLOPA_PAQUETE=ruta.zip cargo test paquete_de_un_bajo_mesada
        if let Ok(ruta) = std::env::var("GARLOPA_PAQUETE") {
            std::fs::write(ruta, &bytes).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
