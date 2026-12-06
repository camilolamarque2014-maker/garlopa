use glam::DVec3;

use super::*;
use crate::material::Catalogo;
use crate::pieza::Tapacanto;

/// Insumos de prueba (no son los del archivo): tapacanto de 2 mm con 30 mm de sobrante,
/// sobremedidas de 20 y 5 mm, hojas de 3,2 y 3 mm.
pub(crate) fn insumos_prueba() -> Insumos {
    let dato = |v: f64| format!(r#"{{"valor": {v}, "fuente": "prueba"}}"#);
    let texto = format!(
        r#"{{
        "version_esquema": 1,
        "colas": [{{"id": "cola_vinilica", "nombre": "Cola", "consumo_g_m2": {cola}}}],
        "tapacantos": [
            {{"id": "pvc_045", "nombre": "PVC 0,45", "espesor_mm": {e045}, "sobrante_por_canto_mm": {s}}},
            {{"id": "pvc_2", "nombre": "PVC 2", "espesor_mm": {e2}, "sobrante_por_canto_mm": {s}}}
        ],
        "sobremedidas_macizo": {{"largo_mm": {sl}, "ancho_mm": {sa}}},
        "hoja_de_sierra_mm": {{"placa": {hp}, "macizo": {hm}}}
    }}"#,
        cola = dato(150.0),
        e045 = dato(0.45),
        e2 = dato(2.0),
        s = dato(30.0),
        sl = dato(20.0),
        sa = dato(5.0),
        hp = dato(3.2),
        hm = dato(3.0),
    );
    Insumos::desde_json(&texto).unwrap_or_else(|e| panic!("{e}"))
}

pub(crate) fn catalogo() -> Catalogo {
    Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"))
}

/// Una pieza en el origen con los ejes del modelo (largo en X, ancho en Y, espesor en Z).
pub(crate) fn pieza(
    proyecto: &mut Proyecto,
    nombre: &str,
    medidas: [f64; 3],
    material: &str,
) -> IdPieza {
    let id = proyecto.reservar_id();
    let mut p = Pieza::desde_caja(
        id,
        DVec3::ZERO,
        [DVec3::X, DVec3::Y, DVec3::Z],
        medidas,
        IdMaterial::from(material),
    )
    .unwrap_or_else(|| panic!("medidas inválidas"));
    p.nombre = nombre.to_owned();
    proyecto.piezas.insert(id, p);
    id
}

fn agujero(boca: [f64; 3], eje: [f64; 3], diametro: f64, profundidad: f64) -> Operacion {
    Operacion::Agujero {
        boca: DVec3::from(boca),
        eje: DVec3::from(eje),
        diametro,
        profundidad,
    }
}

fn armar(proyecto: &Proyecto, mecanizados: &Mecanizados, opciones: &OpcionesDespiece) -> Despiece {
    let cat = catalogo();
    despiece(
        proyecto,
        mecanizados,
        &|id| cat.get(id),
        cat.comerciales(),
        &insumos_prueba(),
        opciones,
    )
}

#[test]
fn laterales_en_espejo_van_en_la_misma_fila() {
    // Dos laterales de 700 × 400 × 18 con un tarugo cada uno, en la cara de adentro: el
    // izquierdo en la cara de arriba (z = 18), el derecho en la de abajo (z = 0), los dos
    // a 37 mm del canto de adelante (y = 37). Para que coincidan hay que reflejar en Z
    // (si se gira media vuelta, el agujero queda a 37 del canto de atrás): en espejo.
    let mut pr = Proyecto::nuevo();
    let izq = pieza(
        &mut pr,
        "Lateral izquierdo",
        [700.0, 400.0, 18.0],
        "melamina",
    );
    let der = pieza(&mut pr, "Lateral derecho", [700.0, 400.0, 18.0], "melamina");
    let mut m = Mecanizados::default();
    m.operaciones.insert(
        izq,
        vec![agujero([100.0, 37.0, 18.0], [0.0, 0.0, -1.0], 8.0, 12.0)],
    );
    m.operaciones.insert(
        der,
        vec![agujero([100.0, 37.0, 0.0], [0.0, 0.0, 1.0], 8.0, 12.0)],
    );
    let d = armar(&pr, &m, &OpcionesDespiece::default());
    assert_eq!(d.filas.len(), 1);
    let f = &d.filas[0];
    assert_eq!(f.cantidad(), 2);
    assert_eq!(f.en_espejo, 1);
    assert_eq!(f.nombres, ["Lateral izquierdo", "Lateral derecho"]);
}

#[test]
fn una_pieza_dada_vuelta_es_la_misma() {
    // Agujeros a 37 mm de los dos cantos (y = 37 y y = 363), uno en cada lateral en caras
    // opuestas: girando media vuelta sobre el largo (y → 400 − y, z → 18 − z) coinciden.
    let mut pr = Proyecto::nuevo();
    let a = pieza(&mut pr, "Lateral", [700.0, 400.0, 18.0], "melamina");
    let b = pieza(&mut pr, "Lateral", [700.0, 400.0, 18.0], "melamina");
    let mut m = Mecanizados::default();
    m.operaciones.insert(
        a,
        vec![
            agujero([100.0, 37.0, 18.0], [0.0, 0.0, -1.0], 8.0, 12.0),
            agujero([100.0, 363.0, 18.0], [0.0, 0.0, -1.0], 8.0, 12.0),
        ],
    );
    m.operaciones.insert(
        b,
        vec![
            agujero([100.0, 363.0, 0.0], [0.0, 0.0, 1.0], 8.0, 12.0),
            agujero([100.0, 37.0, 0.0], [0.0, 0.0, 1.0], 8.0, 12.0),
        ],
    );
    let d = armar(&pr, &m, &OpcionesDespiece::default());
    assert_eq!(d.filas.len(), 1);
    assert_eq!(d.filas[0].cantidad(), 2);
    assert_eq!(d.filas[0].en_espejo, 0);
    assert_eq!(d.filas[0].nombres, ["Lateral"]);
}

#[test]
fn con_otros_mecanizados_van_en_otra_fila() {
    let mut pr = Proyecto::nuevo();
    let a = pieza(&mut pr, "Estante", [564.0, 380.0, 18.0], "melamina");
    let b = pieza(&mut pr, "Estante", [564.0, 380.0, 18.0], "melamina");
    let _c = pieza(&mut pr, "Estante", [564.0, 380.0, 18.0], "melamina");
    let mut m = Mecanizados::default();
    m.operaciones.insert(
        a,
        vec![agujero([0.0, 37.0, 9.0], [1.0, 0.0, 0.0], 8.0, 22.0)],
    );
    m.operaciones.insert(
        b,
        vec![agujero([0.0, 37.0, 9.0], [1.0, 0.0, 0.0], 10.0, 22.0)],
    );
    let d = armar(&pr, &m, &OpcionesDespiece::default());
    // Ø8, Ø10 y sin agujeros: tres filas de una pieza.
    assert_eq!(d.filas.len(), 3);
    assert!(d.filas.iter().all(|f| f.cantidad() == 1));
}

#[test]
fn la_placa_se_corta_sin_el_tapacanto() {
    // 600 × 400 × 18 con PVC de 2 mm en un canto largo y en un canto corto: el canto
    // corto está en la punta del largo, así que se corta 598 × 398.
    let mut pr = Proyecto::nuevo();
    let id = pieza(&mut pr, "Puerta", [600.0, 400.0, 18.0], "melamina");
    if let Some(p) = pr.piezas.get_mut(&id) {
        p.tapacantos.largo_1 = Tapacanto::Pvc2;
        p.tapacantos.ancho_1 = Tapacanto::Pvc2;
    }
    let d = armar(&pr, &Mecanizados::default(), &OpcionesDespiece::default());
    let c = d.filas[0].corte;
    assert!((c.largo - 598.0).abs() < 1e-9);
    assert!((c.ancho - 398.0).abs() < 1e-9);
    assert!((c.espesor - 18.0).abs() < 1e-9);
    assert!(d.filas[0].tablero);

    // Sin descontar: la medida terminada.
    let sin = OpcionesDespiece {
        descontar_tapacanto: false,
        ..OpcionesDespiece::default()
    };
    let d = armar(&pr, &Mecanizados::default(), &sin);
    assert!((d.filas[0].corte.largo - 600.0).abs() < 1e-9);
}

#[test]
fn el_macizo_se_corta_en_bruto() {
    // Pata de 720 × 45 × 45 en algarrobo: sobremedidas de 20 y 5 mm → 740 × 50. De
    // espesor, la tabla de 2" (50,8 bruta), porque cepillada da hasta 47,8 mm y la de
    // 1 1/2" solo hasta 35,1.
    let mut pr = Proyecto::nuevo();
    pieza(&mut pr, "Pata", [720.0, 45.0, 45.0], "algarrobo");
    let d = armar(&pr, &Mecanizados::default(), &OpcionesDespiece::default());
    let f = &d.filas[0];
    assert!(!f.tablero);
    assert!((f.corte.largo - 740.0).abs() < 1e-9);
    assert!((f.corte.ancho - 50.0).abs() < 1e-9);
    assert!((f.corte.espesor - 50.8).abs() < 1e-9);
    assert_eq!(
        f.espesor_comercial.as_ref().map(|e| e.nombre.as_str()),
        Some("2\"")
    );

    // La sobremedida propia gana a la de los datos.
    let propia = OpcionesDespiece {
        sobremedida_largo_mm: Some(50.0),
        ..OpcionesDespiece::default()
    };
    let d = armar(&pr, &Mecanizados::default(), &propia);
    assert!((d.filas[0].corte.largo - 770.0).abs() < 1e-9);
}

#[test]
fn sin_datos_avisa_lo_que_falta() {
    // Con un archivo de insumos vacío, la sobremedida es 0 y se avisa (hay macizo).
    let vacios = Insumos::desde_json(r#"{"version_esquema": 1}"#).unwrap_or_else(|e| panic!("{e}"));
    let cat = catalogo();
    let mut pr = Proyecto::nuevo();
    pieza(&mut pr, "Pata", [720.0, 45.0, 45.0], "algarrobo");
    let d = despiece(
        &pr,
        &Mecanizados::default(),
        &|id| cat.get(id),
        cat.comerciales(),
        &vacios,
        &OpcionesDespiece::default(),
    );
    assert!((d.filas[0].corte.largo - 720.0).abs() < 1e-9);
    assert_eq!(
        d.faltan,
        [
            DatoFaltante::SobremedidaLargo,
            DatoFaltante::SobremedidaAncho
        ]
    );
}

#[test]
fn resumen_de_mecanizados() {
    // Lateral de 700 × 400 × 18:
    // - ranura para el fondo de 3 mm de ancho y 8 de hondo, de punta a punta (en X), a
    //   10 mm del canto de atrás: y de 387 a 390, z de 10 a 18;
    // - rebaje de 10 × 8 en el canto de adelante: y de 0 a 10, z de 10 a 18;
    // - caja de 40 × 10 × 30 de hondo, entrando por la cara de abajo;
    // - un agujero ciego Ø8 × 12 y uno pasante Ø5 (atraviesa los 18 mm).
    let medidas = Medidas {
        largo: 700.0,
        ancho: 400.0,
        espesor: 18.0,
    };
    let ops = vec![
        Operacion::Caja {
            min: DVec3::new(-1.0, 387.0, 10.0),
            max: DVec3::new(701.0, 390.0, 19.0),
        },
        Operacion::Caja {
            min: DVec3::new(-1.0, -1.0, 10.0),
            max: DVec3::new(701.0, 10.0, 19.0),
        },
        Operacion::Caja {
            min: DVec3::new(300.0, 100.0, -1.0),
            max: DVec3::new(340.0, 110.0, 12.0),
        },
        agujero([50.0, 50.0, 18.0], [0.0, 0.0, -1.0], 8.0, 12.0),
        agujero([60.0, 60.0, 18.0], [0.0, 0.0, -1.0], 5.0, 20.0),
    ];
    let r = resumir(&ops, &medidas);
    assert_eq!(
        r.ranuras,
        [GrupoCortes {
            largo: 700.0,
            ancho: 3.0,
            profundidad: 8.0,
            cantidad: 1
        }]
    );
    assert_eq!(
        r.rebajes,
        [GrupoCortes {
            largo: 700.0,
            ancho: 10.0,
            profundidad: 8.0,
            cantidad: 1
        }]
    );
    // La caja, recortada a la pieza: 40 × 10, de z = 0 a 12 (12 de hondo).
    assert_eq!(
        r.cajas,
        [GrupoCortes {
            largo: 40.0,
            ancho: 10.0,
            profundidad: 12.0,
            cantidad: 1
        }]
    );
    assert_eq!(r.agujeros.len(), 2);

    // Ranura para el fondo que se abre por una punta y no llega a la otra (como en un
    // lateral de 700 donde el fondo empieza a 10 mm del piso): de x = 10 a 701, 3 de
    // ancho, 8 de hondo desde la cara. La profundidad es la de la cara (8), no el largo.
    let ciega = resumir(
        &[Operacion::Caja {
            min: DVec3::new(10.0, 387.0, 10.0),
            max: DVec3::new(701.0, 390.0, 19.0),
        }],
        &medidas,
    );
    assert_eq!(
        ciega.cajas,
        [GrupoCortes {
            largo: 690.0,
            ancho: 3.0,
            profundidad: 8.0,
            cantidad: 1
        }]
    );
    assert!(r.agujeros.iter().any(|g| g.diametro == 8.0 && !g.pasante));
    assert!(r.agujeros.iter().any(|g| g.diametro == 5.0 && g.pasante));
}
