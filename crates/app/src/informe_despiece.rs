//! Arma el informe del despiece y de la lista de compras con los textos de la interfaz.
//! El mismo informe se muestra en la pestaña Despiece y se exporta a CSV y PDF.

use exportar::informe::{Alineacion, Columna, Informe, Seccion};
use exportar::planos::{FichaPieza, TextosLamina};
use nucleo::compras::{self, ClaseHerraje, Compras, ItemHerraje};
use nucleo::despiece::{self, DatoFaltante, Despiece, FilaDespiece, ResumenOperaciones};
use nucleo::medida::formatear;
use nucleo::pieza::{Medidas, Tapacanto, Veta};
use nucleo::union::TipoUnion;
use nucleo::{IdMaterial, IdPieza};

use crate::cadenas as t;
use crate::documento::Documento;

/// Cuántas secciones del informe son del despiece (las demás son de compras).
pub const SECCIONES_DESPIECE: usize = 1;

/// Calcula el despiece y las compras del proyecto del documento.
pub fn calcular(doc: &Documento) -> (Despiece, Compras) {
    let mecanizados = geometria::mecanizados::mecanizados(&doc.proyecto);
    let material = |id: &IdMaterial| doc.material(id);
    let d = despiece::despiece(
        &doc.proyecto,
        &mecanizados,
        &material,
        doc.catalogo.comerciales(),
        &doc.insumos,
        &doc.proyecto.opciones_despiece,
    );
    let c = compras::compras(
        &doc.proyecto,
        &d,
        &mecanizados,
        &material,
        doc.catalogo.comerciales(),
        &doc.insumos,
    );
    (d, c)
}

/// Las fichas de las láminas de pieza de los planos: una por fila del despiece, con la
/// primera pieza de la fila.
pub fn fichas_planos(doc: &Documento) -> Vec<FichaPieza> {
    let (d, _) = calcular(doc);
    d.filas
        .iter()
        .filter_map(|f| {
            let id = *f.piezas.first()?;
            let p = doc.proyecto.pieza(id)?;
            let mut notas = vec![t::lamina_cantidad(f.cantidad(), f.en_espejo)];
            let tc = p.tapacantos;
            let cantos =
                [tc.largo_1, tc.largo_2, tc.ancho_1, tc.ancho_2].map(|c| c != Tapacanto::Ninguno);
            if cantos.iter().any(|c| *c) {
                notas.push(format!(
                    "{} {}",
                    t::LAMINA_NOTA_TAPACANTO,
                    texto_tapacantos(f)
                ));
            }
            if p.veta != Veta::SinVeta {
                notas.push(format!("{} {}", t::LAMINA_NOTA_VETA, nombre_veta(p.veta)));
            }
            Some(FichaPieza {
                pieza: id,
                titulo: f.nombres.join(", "),
                material: nombre_material(doc, &f.material),
                notas,
                veta: p.veta,
                tapacantos: cantos,
            })
        })
        .collect()
}

/// Los textos fijos de las láminas de pieza.
pub fn textos_lamina() -> TextosLamina {
    TextosLamina {
        caras: t::LAMINA_CARAS.map(str::to_owned),
        columnas: [
            t::LAMINA_COLUMNA_CARA,
            t::LAMINA_COLUMNA_MECANIZADO,
            t::LAMINA_COLUMNA_CANTIDAD,
        ]
        .map(str::to_owned),
        pasante: t::LAMINA_PASANTE.to_owned(),
        avellanado: t::LAMINA_AVELLANADO.to_owned(),
        ranura: t::LAMINA_RANURA.to_owned(),
        corte: t::LAMINA_CORTE.to_owned(),
        veta: t::LAMINA_VETA.to_owned(),
    }
}

fn mm(v: f64) -> String {
    formatear(v, 2)
}

fn medidas(m: &Medidas) -> String {
    format!("{} × {} × {}", mm(m.largo), mm(m.ancho), mm(m.espesor))
}

fn nombre_material(doc: &Documento, id: &IdMaterial) -> String {
    doc.material(id)
        .map_or_else(|| id.0.clone(), |m| m.nombre().to_owned())
}

fn nombre_tapacanto(t: Tapacanto) -> &'static str {
    match t {
        Tapacanto::Ninguno => t::TAPACANTO_NINGUNO,
        Tapacanto::Pvc045 => t::TAPACANTO_PVC045,
        Tapacanto::Pvc2 => t::TAPACANTO_PVC2,
        Tapacanto::Chapa => t::TAPACANTO_CHAPA,
    }
}

fn nombre_veta(v: Veta) -> &'static str {
    match v {
        Veta::Largo => t::VETA_LARGO,
        Veta::Ancho => t::VETA_ANCHO,
        Veta::SinVeta => t::VETA_SIN,
    }
}

/// «PVC 2: 2 largos, 1 corto», por tipo.
fn texto_tapacantos(f: &FilaDespiece) -> String {
    let tc = f.tapacantos;
    let mut tipos: Vec<Tapacanto> = Vec::new();
    for x in [tc.largo_1, tc.largo_2, tc.ancho_1, tc.ancho_2] {
        if x != Tapacanto::Ninguno && !tipos.contains(&x) {
            tipos.push(x);
        }
    }
    if tipos.is_empty() {
        return t::DESPIECE_SIN_TAPACANTO.to_owned();
    }
    tipos
        .into_iter()
        .map(|x| {
            let largos = [tc.largo_1, tc.largo_2].iter().filter(|c| **c == x).count();
            let cortos = [tc.ancho_1, tc.ancho_2].iter().filter(|c| **c == x).count();
            t::tapacanto_en(nombre_tapacanto(x), largos, cortos)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn texto_operaciones(r: &ResumenOperaciones) -> String {
    if r.esta_vacio() {
        return t::DESPIECE_SIN_OPERACIONES.to_owned();
    }
    let mut partes = Vec::new();
    for g in &r.agujeros {
        partes.push(if g.pasante {
            t::agujeros_pasantes(g.cantidad, &mm(g.diametro))
        } else {
            t::agujeros(g.cantidad, &mm(g.diametro), &mm(g.profundidad))
        });
    }
    if r.avellanados > 0 {
        partes.push(t::avellanados(r.avellanados));
    }
    for g in &r.ranuras {
        partes.push(t::ranuras(g.cantidad, &mm(g.ancho), &mm(g.profundidad)));
    }
    for g in &r.rebajes {
        partes.push(t::rebajes(g.cantidad, &mm(g.ancho), &mm(g.profundidad)));
    }
    for g in &r.cajas {
        partes.push(t::cajas(
            g.cantidad,
            &mm(g.largo),
            &mm(g.ancho),
            &mm(g.profundidad),
        ));
    }
    if r.inclinados > 0 {
        partes.push(t::cortes_inclinados(r.inclinados));
    }
    partes.join(", ")
}

fn texto_faltante(f: DatoFaltante) -> String {
    match f {
        DatoFaltante::SobremedidaLargo => t::FALTA_SOBREMEDIDA_LARGO.to_owned(),
        DatoFaltante::SobremedidaAncho => t::FALTA_SOBREMEDIDA_ANCHO.to_owned(),
        DatoFaltante::HojaPlaca => t::FALTA_HOJA_PLACA.to_owned(),
        DatoFaltante::HojaMacizo => t::FALTA_HOJA_MACIZO.to_owned(),
        DatoFaltante::ConsumoCola => t::FALTA_CONSUMO_COLA.to_owned(),
        DatoFaltante::EspesorTapacanto(x) => t::falta_espesor_tapacanto(nombre_tapacanto(x)),
        DatoFaltante::SobranteTapacanto(x) => t::falta_sobrante_tapacanto(nombre_tapacanto(x)),
    }
}

fn nombres_de(doc: &Documento, ids: &[IdPieza]) -> String {
    ids.iter()
        .filter_map(|id| doc.proyecto.pieza(*id))
        .map(|p| p.nombre.clone())
        .collect::<Vec<_>>()
        .join(", ")
}

fn seccion_despiece(doc: &Documento, d: &Despiece) -> Seccion {
    let filas = d
        .filas
        .iter()
        .map(|f| {
            let mut nombre = f.nombres.join(", ");
            if f.en_espejo > 0 {
                nombre = t::con_espejo(&nombre, f.en_espejo);
            }
            let mut corte = medidas(&f.corte);
            if let Some(e) = &f.espesor_comercial {
                corte = format!("{corte} ({})", e.nombre);
            }
            if f.tablas_a_lo_ancho > 1 {
                corte = t::con_tablas_encoladas(
                    &corte,
                    f.tablas_a_lo_ancho,
                    &mm(f.ancho_de_cada_tabla(d.valores.sobremedida_ancho)),
                );
            }
            vec![
                nombre,
                f.cantidad().to_string(),
                nombre_material(doc, &f.material),
                medidas(&f.medidas),
                corte,
                nombre_veta(f.veta).to_owned(),
                texto_tapacantos(f),
                texto_operaciones(&f.operaciones),
            ]
        })
        .collect();
    let v = &d.valores;
    let mut notas = vec![t::nota_corte(
        &mm(v.sobremedida_largo),
        &mm(v.sobremedida_ancho),
        v.descontar_tapacanto,
    )];
    notas.extend(d.faltan.iter().map(|f| texto_faltante(*f)));
    if !d.sin_material.is_empty() {
        notas.push(t::sin_material(&nombres_de(doc, &d.sin_material)));
    }
    Seccion {
        titulo: t::DESPIECE_TITULO.to_owned(),
        columnas: vec![
            Columna::new(t::COL_PIEZA, 3.0, Alineacion::Izquierda),
            Columna::new(t::COL_CANTIDAD, 0.8, Alineacion::Derecha),
            Columna::new(t::COL_MATERIAL, 2.0, Alineacion::Izquierda),
            Columna::new(t::COL_TERMINADO, 2.0, Alineacion::Derecha),
            Columna::new(t::COL_CORTE, 2.2, Alineacion::Derecha),
            Columna::new(t::COL_VETA, 1.2, Alineacion::Izquierda),
            Columna::new(t::COL_TAPACANTO, 2.2, Alineacion::Izquierda),
            Columna::new(t::COL_OPERACIONES, 4.5, Alineacion::Izquierda),
        ],
        filas,
        notas,
    }
}

pub(crate) fn nombre_herraje(i: &ItemHerraje) -> (String, String) {
    match &i.clase {
        ClaseHerraje::Tarugo { diametro, largo } => (
            t::HERRAJE_TARUGO.to_owned(),
            format!("Ø{} × {}", mm(*diametro), mm(*largo)),
        ),
        ClaseHerraje::Tornillo { diametro, largo } => (
            match i.union {
                TipoUnion::TornilloOculto => t::HERRAJE_TORNILLO_OCULTO,
                _ => t::HERRAJE_TORNILLO,
            }
            .to_owned(),
            format!("{} × {}", mm(*diametro), mm(*largo)),
        ),
        ClaseHerraje::Perno { diametro, largo } => (
            match i.union {
                TipoUnion::Sistema32 => t::HERRAJE_SOPORTE_ESTANTE,
                _ => t::HERRAJE_PERNO_MINIFIX,
            }
            .to_owned(),
            format!("Ø{} × {}", mm(*diametro), mm(*largo)),
        ),
        ClaseHerraje::Excentrica { diametro } => (
            t::HERRAJE_EXCENTRICA.to_owned(),
            format!("Ø{}", mm(*diametro)),
        ),
        ClaseHerraje::Bisagra { codo } => (t::HERRAJE_BISAGRA.to_owned(), t::codo(*codo)),
        ClaseHerraje::Corredera { largo } => (
            t::HERRAJE_CORREDERA.to_owned(),
            format!("{} mm", mm(*largo)),
        ),
        ClaseHerraje::Taco {
            largo,
            ancho,
            espesor,
        } => (
            match i.union {
                TipoUnion::Galletas => t::HERRAJE_GALLETA,
                TipoUnion::IngleteEstaquillas => t::HERRAJE_ESTAQUILLA,
                _ => t::HERRAJE_LENGUETA,
            }
            .to_owned(),
            format!("{} × {} × {}", mm(*largo), mm(*ancho), mm(*espesor)),
        ),
    }
}

fn secciones_compras(doc: &Documento, c: &Compras) -> Vec<Seccion> {
    let mut v = Vec::new();
    let no_entran = (!c.no_entran.is_empty()).then(|| t::no_entran(&nombres_de(doc, &c.no_entran)));

    if !c.maderas.is_empty() {
        let mut filas = Vec::new();
        for m in &c.maderas {
            let material = nombre_material(doc, &m.material);
            for tabla in &m.tablas {
                let seccion = if tabla.liston {
                    tabla.ancho.clone()
                } else {
                    format!("{} × {}", tabla.espesor, tabla.ancho)
                };
                filas.push(vec![
                    material.clone(),
                    seccion,
                    format!("{} m", formatear(tabla.largo_mm / 1000.0, 2)),
                    tabla.cantidad.to_string(),
                    formatear(
                        f64::from(tabla.cantidad)
                            * compras::pies_tablares(
                                tabla.largo_mm,
                                tabla.ancho_mm,
                                tabla.espesor_mm,
                            ),
                        2,
                    ),
                ]);
            }
            filas.push(vec![
                t::total_de(&material),
                String::new(),
                String::new(),
                String::new(),
                t::pies_piezas_y_tablas(
                    &formatear(m.pies_tablares_piezas, 2),
                    &formatear(m.pies_tablares_tablas, 2),
                ),
            ]);
        }
        let mut notas = vec![t::NOTA_ESTIMADO_MACIZO.to_owned()];
        if c.faltan.contains(&DatoFaltante::HojaMacizo) {
            notas.push(texto_faltante(DatoFaltante::HojaMacizo));
        }
        notas.extend(no_entran.clone());
        v.push(Seccion {
            titulo: t::COMPRAS_MACIZO.to_owned(),
            columnas: vec![
                Columna::new(t::COL_MATERIAL, 2.5, Alineacion::Izquierda),
                Columna::new(t::COL_SECCION, 2.0, Alineacion::Izquierda),
                Columna::new(t::COL_LARGO, 1.2, Alineacion::Derecha),
                Columna::new(t::COL_CANTIDAD, 1.0, Alineacion::Derecha),
                Columna::new(t::COL_PIES_TABLARES, 2.5, Alineacion::Derecha),
            ],
            filas,
            notas,
        });
    }

    if !c.placas.is_empty() {
        let filas = c
            .placas
            .iter()
            .map(|p| {
                vec![
                    nombre_material(doc, &p.material),
                    format!("{} mm", mm(p.espesor)),
                    format!("{} × {}", mm(p.placa[0]), mm(p.placa[1])),
                    p.cantidad.to_string(),
                    format!("{} m²", formatear(p.area_piezas_m2, 2)),
                    format!("{} %", formatear(p.aprovechamiento * 100.0, 0)),
                ]
            })
            .collect();
        let mut notas = vec![t::NOTA_ESTIMADO_PLACAS.to_owned()];
        if c.faltan.contains(&DatoFaltante::HojaPlaca) {
            notas.push(texto_faltante(DatoFaltante::HojaPlaca));
        }
        if c.maderas.is_empty() {
            notas.extend(no_entran);
        }
        v.push(Seccion {
            titulo: t::COMPRAS_PLACAS.to_owned(),
            columnas: vec![
                Columna::new(t::COL_MATERIAL, 2.5, Alineacion::Izquierda),
                Columna::new(t::COL_ESPESOR, 1.0, Alineacion::Derecha),
                Columna::new(t::COL_PLACA, 1.6, Alineacion::Derecha),
                Columna::new(t::COL_CANTIDAD, 1.0, Alineacion::Derecha),
                Columna::new(t::COL_AREA_PIEZAS, 1.4, Alineacion::Derecha),
                Columna::new(t::COL_APROVECHAMIENTO, 1.4, Alineacion::Derecha),
            ],
            filas,
            notas,
        });
    }

    if !c.herrajes.is_empty() {
        let filas = c
            .herrajes
            .iter()
            .map(|i| {
                let (nombre, medida) = nombre_herraje(i);
                let cantidad = match i.clase {
                    ClaseHerraje::Corredera { .. } => t::correderas_pares(i.cantidad),
                    _ => i.cantidad.to_string(),
                };
                vec![nombre, medida, cantidad]
            })
            .collect();
        v.push(Seccion {
            titulo: t::COMPRAS_HERRAJES.to_owned(),
            columnas: vec![
                Columna::new(t::COL_HERRAJE, 3.0, Alineacion::Izquierda),
                Columna::new(t::COL_MEDIDA, 2.0, Alineacion::Izquierda),
                Columna::new(t::COL_CANTIDAD, 1.2, Alineacion::Derecha),
            ],
            filas,
            notas: vec![t::NOTA_HERRAJES.to_owned()],
        });
    }

    if !c.tiradores.is_empty() {
        let filas = c
            .tiradores
            .iter()
            .map(|x| {
                vec![
                    t::nombre_tirador(x.tipo, x.entre_agujeros),
                    x.modelo.clone(),
                    x.cantidad.to_string(),
                ]
            })
            .collect();
        v.push(Seccion {
            titulo: t::COMPRAS_TIRADORES.to_owned(),
            columnas: vec![
                Columna::new(t::COL_HERRAJE, 3.0, Alineacion::Izquierda),
                Columna::new(t::COL_MODELO, 2.0, Alineacion::Izquierda),
                Columna::new(t::COL_CANTIDAD, 1.2, Alineacion::Derecha),
            ],
            filas,
            notas: Vec::new(),
        });
    }

    let mut filas = Vec::new();
    for tc in &c.tapacantos {
        filas.push(vec![
            nombre_tapacanto(tc.tipo).to_owned(),
            format!("{} m", formatear(tc.metros, 2)),
            t::en_cantos(tc.cantos),
        ]);
    }
    if let Some(cola) = &c.cola {
        filas.push(vec![
            t::INSUMO_COLA.to_owned(),
            cola.gramos.map_or_else(
                || t::SIN_DATO.to_owned(),
                |g| format!("{} g", formatear(g, 0)),
            ),
            t::area_encolada(&formatear(cola.area_m2, 2)),
        ]);
    }
    if !filas.is_empty() {
        let mut notas = vec![t::NOTA_INSUMOS.to_owned()];
        notas.extend(
            c.faltan
                .iter()
                .filter(|f| {
                    matches!(
                        f,
                        DatoFaltante::ConsumoCola
                            | DatoFaltante::EspesorTapacanto(_)
                            | DatoFaltante::SobranteTapacanto(_)
                    )
                })
                .map(|f| texto_faltante(*f)),
        );
        v.push(Seccion {
            titulo: t::COMPRAS_INSUMOS.to_owned(),
            columnas: vec![
                Columna::new(t::COL_INSUMO, 2.5, Alineacion::Izquierda),
                Columna::new(t::COL_CANTIDAD, 1.2, Alineacion::Derecha),
                Columna::new(t::COL_DETALLE, 3.0, Alineacion::Izquierda),
            ],
            filas,
            notas,
        });
    }
    v
}

/// El informe completo: despiece primero ([`SECCIONES_DESPIECE`] secciones), compras
/// después.
pub fn informe(doc: &Documento, d: &Despiece, c: &Compras) -> Informe {
    let mut secciones = vec![seccion_despiece(doc, d)];
    secciones.extend(secciones_compras(doc, c));
    Informe {
        titulo: t::informe_titulo(&doc.nombre_visible()),
        encabezado: vec![t::informe_fecha(&hoy()), t::INFORME_MEDIDAS.to_owned()],
        secciones,
        pie: t::INFORME_PIE.to_owned(),
    }
}

/// La fecha de hoy en la zona horaria de la PC: «05/12/2026».
fn hoy() -> String {
    jiff::ZonedDateTime::now().strftime("%d/%m/%Y").to_string()
}
