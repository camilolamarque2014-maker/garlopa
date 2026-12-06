use glam::DVec3;

use super::*;
use crate::despiece::tests::{catalogo, insumos_prueba, pieza};
use crate::despiece::{OpcionesDespiece, despiece};
use crate::pieza::IdPieza;
use crate::union::{Herraje, IdUnion, Union};

fn calcular(pr: &Proyecto, m: &Mecanizados, insumos: &Insumos) -> Compras {
    let cat = catalogo();
    let d = despiece(
        pr,
        m,
        &|id| cat.get(id),
        cat.comerciales(),
        insumos,
        &OpcionesDespiece::default(),
    );
    compras(pr, &d, m, &|id| cat.get(id), cat.comerciales(), insumos)
}

#[test]
fn un_pie_tablar() {
    // 1 pie × 1 pie × 1 pulgada.
    assert!((pies_tablares(304.8, 304.8, 25.4) - 1.0).abs() < 1e-12);
}

#[test]
fn cuatro_patas_salen_de_un_tirante() {
    // Cuatro patas de 720 × 45 × 45 en algarrobo: en bruto 740 × 50 × 50,8 (2").
    // La sección más angosta de 2" que da 50 de ancho es el tirante 2" × 2" (50,8).
    // Con hoja de 3 mm, las cuatro en fila suman 4 × 740 + 3 × 3 = 2969 mm: entran en un
    // tirante de 3,05 m (con tirantes de 2,44 m harían falta dos: 4,88 m).
    let mut pr = Proyecto::nuevo();
    for _ in 0..4 {
        pieza(&mut pr, "Pata", [720.0, 45.0, 45.0], "algarrobo");
    }
    let c = calcular(&pr, &Mecanizados::default(), &insumos_prueba());
    assert_eq!(c.maderas.len(), 1);
    let m = &c.maderas[0];
    assert_eq!(m.tablas.len(), 1);
    let t = &m.tablas[0];
    assert!(t.liston);
    assert_eq!(t.ancho, "2\"×2\"");
    assert!((t.largo_mm - 3050.0).abs() < 1e-9);
    assert_eq!(t.cantidad, 1);
    // Piezas: 4 × 740 × 50 × 50,8 / 2 359 737 = 3,186 pies tablares.
    assert!((m.pies_tablares_piezas - 4.0 * 740.0 * 50.0 * 50.8 / PIE_TABLAR_MM3).abs() < 1e-9);
    assert!((m.pies_tablares_piezas - 3.186).abs() < 0.001);
    // Tirante: 3050 × 50,8 × 50,8 / 2 359 737 = 3,336.
    assert!((m.pies_tablares_tablas - 3.336).abs() < 0.001);
    assert!(c.no_entran.is_empty());
}

#[test]
fn una_tapa_ancha_se_arma_con_tablas_encoladas() {
    // Tapa de 1200 × 700 × 25 en algarrobo. La tabla más ancha es de 12" (304,8): con
    // dos tablas cada una tendría 350 + 5 = 355 (no entra), con tres 233,3 + 5 = 238,3,
    // que sale de una de 10" (254). Espesor: 1 1/2" (la de 1" cepillada da hasta 22,4).
    // Largos: tres de 1220 (1200 + 20). En fila suman 3 × 1220 + 2 × 3 = 3666: entran
    // en una tabla de 4,27 m (con 3,66 no alcanza por 6 mm).
    let mut pr = Proyecto::nuevo();
    pieza(&mut pr, "Tapa", [1200.0, 700.0, 25.0], "algarrobo");
    let cat = catalogo();
    let ins = insumos_prueba();
    let d = despiece(
        &pr,
        &Mecanizados::default(),
        &|id| cat.get(id),
        cat.comerciales(),
        &ins,
        &OpcionesDespiece::default(),
    );
    assert_eq!(d.filas[0].tablas_a_lo_ancho, 3);
    assert!((d.filas[0].ancho_de_cada_tabla(5.0) - (700.0 / 3.0 + 5.0)).abs() < 1e-9);
    let c = calcular(&pr, &Mecanizados::default(), &ins);
    assert!(c.no_entran.is_empty());
    let t = &c.maderas[0].tablas;
    assert_eq!(t.len(), 1);
    assert_eq!(
        (t[0].espesor.as_str(), t[0].ancho.as_str()),
        ("1 1/2\"", "10\"")
    );
    assert!((t[0].largo_mm - 4270.0).abs() < 1e-9);
    assert_eq!(t[0].cantidad, 1);
}

#[test]
fn seis_piezas_de_placa_en_dos_placas() {
    // Melamina de 2600 × 1830, sin veta, hoja de 3,2 mm. Seis piezas de 1000 × 800:
    // en cada franja de 800 entran dos (1000 + 3,2 + 1000 = 2003,2; la tercera llegaría a
    // 3006,4 > 2600), y entran dos franjas (800 + 3,2 + 800 = 1603,2 ≤ 1830): cuatro por
    // placa, así que hacen falta dos. Aprovechamiento: 6 × 0,8 m² / (2 × 4,758 m²) = 50,4 %.
    let mut pr = Proyecto::nuevo();
    for _ in 0..6 {
        let id = pieza(&mut pr, "Panel", [1000.0, 800.0, 18.0], "melamina");
        if let Some(p) = pr.piezas.get_mut(&id) {
            p.veta = crate::pieza::Veta::SinVeta;
        }
    }
    let c = calcular(&pr, &Mecanizados::default(), &insumos_prueba());
    assert_eq!(c.placas.len(), 1);
    let p = &c.placas[0];
    assert_eq!(p.cantidad, 2);
    assert!((p.area_piezas_m2 - 4.8).abs() < 1e-9);
    assert!((p.aprovechamiento - 4.8 / (2.0 * 2.6 * 1.83)).abs() < 1e-9);
}

#[test]
fn una_pieza_mas_grande_que_la_placa_no_entra() {
    let mut pr = Proyecto::nuevo();
    let id = pieza(&mut pr, "Mesada", [3000.0, 600.0, 18.0], "melamina");
    let c = calcular(&pr, &Mecanizados::default(), &insumos_prueba());
    assert_eq!(c.no_entran, [id]);
}

fn union_tarugos(pr: &mut Proyecto, a: IdPieza, b: IdPieza) -> IdUnion {
    let id = pr.reservar_id_union();
    pr.uniones.insert(
        id,
        Union {
            id,
            piezas: [a, b],
            parametros: Parametros::Tarugos {
                cantidad: 4,
                diametro: 8.0,
                largo: 35.0,
                margen: 37.0,
                profundidad_base: 12.0,
                holgura: 2.0,
            },
            posiciones: None,
        },
    );
    id
}

fn tarugo(union: IdUnion, diametro: f64, largo: f64) -> Herraje {
    Herraje {
        union,
        tipo: TipoHerraje::Tarugo { diametro, largo },
        inicio: DVec3::ZERO,
        eje: DVec3::X,
    }
}

#[test]
fn herrajes_contados_por_medida() {
    let mut pr = Proyecto::nuevo();
    let a = pieza(&mut pr, "Lateral", [700.0, 400.0, 18.0], "melamina");
    let b = pieza(&mut pr, "Piso", [564.0, 400.0, 18.0], "melamina");
    let u = union_tarugos(&mut pr, a, b);
    // Tres de 8 × 35 y uno de 8 × 30: dos renglones.
    let m = Mecanizados {
        herrajes: vec![
            tarugo(u, 8.0, 35.0),
            tarugo(u, 8.0, 35.0),
            tarugo(u, 8.0, 35.0),
            tarugo(u, 8.0, 30.0),
        ],
        ..Mecanizados::default()
    };
    let c = calcular(&pr, &m, &insumos_prueba());
    assert_eq!(c.herrajes.len(), 2);
    assert_eq!(c.herrajes[0].union, TipoUnion::Tarugos);
    assert_eq!(c.herrajes[0].cantidad, 3);
    assert_eq!(
        c.herrajes[1].clase,
        ClaseHerraje::Tarugo {
            diametro: 8.0,
            largo: 30.0
        }
    );
}

#[test]
fn metros_de_tapacanto() {
    // Dos piezas de 600 × 400 con PVC 0,45 en un canto largo: 2 × (600 + 30 de sobrante)
    // = 1,26 m en 2 cantos.
    let mut pr = Proyecto::nuevo();
    for _ in 0..2 {
        let id = pieza(&mut pr, "Estante", [600.0, 400.0, 18.0], "melamina");
        if let Some(p) = pr.piezas.get_mut(&id) {
            p.tapacantos.largo_1 = Tapacanto::Pvc045;
        }
    }
    let c = calcular(&pr, &Mecanizados::default(), &insumos_prueba());
    assert_eq!(c.tapacantos.len(), 1);
    assert_eq!(c.tapacantos[0].tipo, Tapacanto::Pvc045);
    assert_eq!(c.tapacantos[0].cantos, 2);
    assert!((c.tapacantos[0].metros - 1.26).abs() < 1e-9);
}

#[test]
fn cola_por_area_encolada() {
    // 0,5 m² encolados con 150 g/m²: 75 g.
    let pr = Proyecto::nuevo();
    let m = Mecanizados {
        encolado_mm2: vec![(IdUnion(1), 300_000.0), (IdUnion(2), 200_000.0)],
        ..Mecanizados::default()
    };
    let c = calcular(&pr, &m, &insumos_prueba());
    let cola = c.cola.unwrap_or_else(|| panic!("sin cola"));
    assert!((cola.area_m2 - 0.5).abs() < 1e-12);
    assert!((cola.gramos.unwrap_or_default() - 75.0).abs() < 1e-9);

    // Sin el dato de consumo: el área sí, los gramos no, y se avisa.
    let vacios = Insumos::desde_json(r#"{"version_esquema": 1}"#).unwrap_or_else(|e| panic!("{e}"));
    let c = calcular(&pr, &m, &vacios);
    assert_eq!(c.cola.as_ref().and_then(|c| c.gramos), None);
    assert!(c.faltan.contains(&DatoFaltante::ConsumoCola));
}

#[test]
fn las_uniones_desarmables_no_llevan_cola() {
    assert!(lleva_cola(TipoUnion::Tarugos));
    assert!(lleva_cola(TipoUnion::CajaEspigaCiega));
    assert!(!lleva_cola(TipoUnion::Minifix));
    assert!(!lleva_cola(TipoUnion::Bisagras));
    assert!(!lleva_cola(TipoUnion::Ranura));
}
