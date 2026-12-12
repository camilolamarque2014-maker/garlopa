//! Meter en el proyecto un mueble armado con una plantilla: sus piezas, sus uniones, un
//! grupo con el nombre de la plantilla y los tiradores de los frentes, en un solo paso de
//! deshacer.

use glam::DVec3;
use nucleo::pieza::Veta;
use nucleo::plantillas::{self, ErrorPlantilla, Mueble, Plantilla, Valores};
use nucleo::{Comando, Grupo, IdMaterial, IdPieza, Material, Tirador, Transformacion};

use super::Documento;
use super::aperturas::lugar_del_tirador;
use crate::cadenas as t;

/// El material de los fondos de los muebles de placa (`data/tableros.json`).
const MATERIAL_FONDO: &str = "hardboard";
/// Separación entre un mueble nuevo y lo que ya había, al insertarlo al costado.
const SEPARACION_INSERTAR: f64 = 100.0;

impl Documento {
    /// Dónde va un mueble nuevo: en el origen si el proyecto está vacío; si no, a la
    /// derecha de lo que hay, apoyado en el piso.
    pub fn lugar_para_mueble(&self) -> DVec3 {
        match self.proyecto.caja_envolvente() {
            Some((min, max)) => DVec3::new(max.x + SEPARACION_INSERTAR, min.y, 0.0),
            None => DVec3::ZERO,
        }
    }

    /// Arma el mueble de la plantilla y lo mete en el proyecto. Queda elegido.
    pub fn insertar_plantilla(
        &mut self,
        plantilla: &Plantilla,
        valores: &Valores,
        material: &IdMaterial,
    ) -> Result<(), ErrorPlantilla> {
        let origen = self.lugar_para_mueble();
        let mueble = plantillas::armar(
            plantilla,
            valores,
            material,
            &self.herrajes,
            &mut self.proyecto,
            origen,
        )?;
        self.insertar_mueble(mueble);
        Ok(())
    }

    fn insertar_mueble(&mut self, mut m: Mueble) {
        self.poner_materiales(&mut m);
        let ids: Vec<IdPieza> = m.piezas.iter().map(|p| p.id).collect();
        let posicion = m
            .piezas
            .iter()
            .map(|p| p.caja_envolvente().0)
            .reduce(DVec3::min)
            .unwrap_or(DVec3::ZERO);
        let grupo = Grupo {
            id: self.proyecto.reservar_id_grupo(),
            nombre: m.nombre.clone(),
            piezas: ids.clone(),
            componente: None,
            transformacion: Transformacion {
                posicion,
                ..Transformacion::default()
            },
        };
        let mut pasos = vec![
            Comando::CrearPiezas(m.piezas),
            Comando::CrearGrupos(vec![grupo]),
        ];
        if !m.uniones.is_empty() {
            pasos.push(Comando::CrearUniones(m.uniones));
        }
        if !m.anclajes.is_empty() {
            pasos.push(Comando::CrearAnclajes(m.anclajes));
        }
        // Los tiradores necesitan saber hacia dónde abre cada frente: se prueba el mueble
        // en una copia del proyecto.
        if let Some(modelo) = self.modelo_de_tirador() {
            let mut copia = self.proyecto.clone();
            if Comando::Lote(pasos.clone()).aplicar(&mut copia).is_ok() {
                let moviles = simulacion::cinematica::moviles(&copia);
                let mut tiradores = Vec::new();
                for id in &m.frentes {
                    let Some(p) = copia.pieza(*id) else {
                        continue;
                    };
                    let (afuera, libre) = lugar_del_tirador(&moviles, p);
                    let nuevo = self.proyecto.reservar_id_tirador();
                    tiradores.extend(Tirador::nuevo(nuevo, p, &modelo, afuera, libre));
                }
                if !tiradores.is_empty() {
                    pasos.push(Comando::CrearTiradores(tiradores));
                }
            }
        }
        if self.ejecutar(Comando::Lote(pasos), t::ACCION_INSERTAR_PLANTILLA) {
            self.seleccionar(ids, false);
            self.avisar(t::mensaje_plantilla_insertada(&m.nombre));
        }
    }

    /// Los fondos de un mueble de placa van en hardboard (el tablero de 3 mm del
    /// catálogo), si está. Las piezas de un material sin veta quedan sin veta.
    fn poner_materiales(&self, m: &mut Mueble) {
        let de_placa = m
            .piezas
            .first()
            .and_then(|p| self.material(&p.material))
            .is_some_and(|x| matches!(x, Material::Tablero(_)));
        let hardboard = IdMaterial::from(MATERIAL_FONDO);
        let con_hardboard = de_placa && self.material(&hardboard).is_some();
        for p in &mut m.piezas {
            if con_hardboard && m.fondos.contains(&p.id) {
                p.material = hardboard.clone();
            }
            if self.material(&p.material).is_some_and(Material::sin_veta) {
                p.veta = Veta::SinVeta;
            }
        }
    }
}

/// Medidas de prueba de las plantillas de macizo (no son datos), para los tests y para
/// `GARLOPA_PLANTILLA=todas`.
pub(crate) const MACIZO_DE_PRUEBA: &[(&str, &[(&str, f64)])] = &[
    (
        "mesa",
        &[
            ("espesor_faldon", 22.0),
            ("retiro_faldon", 6.0),
            ("vuelo_tapa", 50.0),
        ],
    ),
    (
        "banco",
        &[
            ("ancho", 300.0),
            ("espesor_asiento", 30.0),
            ("seccion_pata", 45.0),
            ("vuelo_asiento", 40.0),
            ("espesor_travesano", 22.0),
        ],
    ),
    (
        "taburete",
        &[
            ("lado_asiento", 350.0),
            ("seccion_pata", 40.0),
            ("espesor_asiento", 30.0),
            ("vuelo_asiento", 20.0),
            ("espesor_travesano", 20.0),
        ],
    ),
    (
        "silla_simple",
        &[
            ("ancho_asiento", 420.0),
            ("alto_respaldo", 400.0),
            ("seccion_pata", 40.0),
            ("espesor_asiento", 22.0),
            ("espesor_travesano", 20.0),
            ("retiro_faldon", 5.0),
            ("vuelo_asiento", 15.0),
        ],
    ),
    (
        "mesa_de_luz",
        &[
            ("seccion_pata", 40.0),
            ("espesor_tapa", 20.0),
            ("espesor_tabla", 18.0),
            ("retiro_faldon", 4.0),
            ("vuelo_tapa", 15.0),
            ("espesor_fondo", 3.0),
        ],
    ),
    (
        "biblioteca",
        &[("espesor_tabla", 20.0), ("espesor_fondo", 3.0)],
    ),
    (
        "escalera_3_peldanos",
        &[("ancho", 400.0), ("espesor_tabla", 20.0)],
    ),
    (
        "caja_con_tapa",
        &[("espesor_tabla", 12.0), ("espesor_fondo", 4.0)],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::Catalogo;
    use nucleo::herrajes::DatosHerrajes;
    use simulacion::flexion::Semaforo;
    use simulacion::uniones::Estado;
    use simulacion::vuelco::{self, Escenarios, Estado as EstadoVuelco};

    fn documento_con_datos() -> Documento {
        let mut doc = Documento::new(Catalogo::incluido().unwrap_or_else(|e| panic!("{e}")));
        doc.herrajes = DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        doc.datos_simulacion = nucleo::datos_simulacion::DatosSimulacion::incluidos()
            .unwrap_or_else(|e| panic!("{e}"));
        doc
    }

    fn bajo_mesada() -> Plantilla {
        plantillas::incluidas()
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .find(|p| p.id == "bajo_mesada")
            .unwrap_or_else(|| panic!("falta data/plantillas/bajo_mesada.json"))
    }

    /// Criterio de cierre de la Fase 7 (FASES.md: «pasa la simulación y saca planos sin
    /// tocar nada»), como lo decidió Camilo: el bajo mesada con los valores por defecto,
    /// en melamina, entra en un solo paso de deshacer, no tiene avisos de uniones, con la
    /// carga del ensayo EN 16121 en el estante (150 kg/m²; la vajilla no tiene dato con
    /// fuente) todas las uniones que trabajan dan verde, no vuelca (ni vacío ni con las
    /// puertas abiertas y la carga) y los planos se generan.
    ///
    /// La flexión del estante no entra en el criterio: 764 × 547 × 18 de melamina con
    /// 62,7 kg sostenidos flexa unos 29 mm con fluencia (rojo; verde pide L/600 = 1,3 mm).
    /// Es un resultado honesto, y la app sugiere un apoyo al medio.
    #[test]
    fn bajo_mesada_por_defecto_cierra_la_entrega() {
        let mut doc = documento_con_datos();
        let plantilla = bajo_mesada();
        let valores = plantilla.valores_por_defecto();
        doc.insertar_plantilla(&plantilla, &valores, &IdMaterial::from("melamina"))
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(doc.proyecto.grupos.len(), 1);
        let fondo = doc
            .proyecto
            .piezas
            .values()
            .find(|p| p.nombre == "Fondo")
            .unwrap_or_else(|| panic!("el bajo mesada tiene fondo"));
        assert_eq!(fondo.material, IdMaterial::from("hardboard"));
        let n = doc.proyecto.piezas.len();
        assert!(n >= 8, "{n} piezas");

        doc.actualizar_avisos();
        assert!(doc.avisos().is_empty(), "{:#?}", doc.avisos());

        // El estante con la carga de ensayo (preset con fuente en data/simulacion.json).
        let estante = doc
            .proyecto
            .piezas
            .values()
            .find(|p| p.nombre.starts_with("Estante"))
            .cloned()
            .unwrap_or_else(|| panic!("el bajo mesada tiene estante"));
        let preset = doc
            .datos_simulacion
            .presets_carga
            .iter()
            .find(|p| p.id == "estante_ensayo_en16121")
            .cloned()
            .unwrap_or_else(|| panic!("preset de ensayo"));
        let kg = preset
            .kg_para(estante.medidas.largo, estante.medidas.ancho)
            .unwrap_or_else(|| panic!("el preset tiene dato"));
        let carga = nucleo::Carga {
            id: doc.proyecto.reservar_id_carga(),
            pieza: estante.id,
            tipo: nucleo::TipoCarga::Distribuida { kg },
            sostenida: preset.sostenida,
            nombre: preset.nombre.clone(),
        };
        assert!(doc.ejecutar(Comando::CrearCargas(vec![carga]), "cargar"));
        let r = simulacion::flexion::flexion(&doc.proyecto, &crate::simulador::propiedades(&doc));
        assert_eq!(r.len(), 1);
        let c = r[0].resultado.as_ref().unwrap_or_else(|e| panic!("{e:?}"));
        assert!(c.flecha > 0.0, "{kg} kg: {c:#?}");
        let moviles = simulacion::cinematica::moviles(&doc.proyecto);
        let du = crate::simulador::datos_uniones(&doc, &crate::simulador::datos_vuelco(&doc));
        let uniones = simulacion::uniones::uniones(&doc.proyecto, &r, &moviles, &du);
        let mut calculadas = 0;
        for u in &uniones {
            match u.estado {
                Estado::SinCarga | Estado::PorContacto => {}
                Estado::Calculada { semaforo, .. } => {
                    calculadas += 1;
                    assert_eq!(semaforo, Semaforo::Verde, "{u:#?}");
                }
                ref otro => panic!("{:?}: {otro:?}", u.tipo),
            }
        }
        // Los soportes del estante y las bisagras de las dos puertas.
        assert!(calculadas >= 4, "{uniones:#?}");

        let datos = crate::simulador::datos_vuelco(&doc);
        for escenarios in [
            Escenarios::default(),
            Escenarios {
                abiertos: true,
                cargas_uso: true,
                ..Escenarios::default()
            },
        ] {
            let v = vuelco::vuelco(&doc.proyecto, &datos, escenarios)
                .unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(v.estado, EstadoVuelco::NoVuelca, "{escenarios:?}: {v:#?}");
        }

        let dibujo = nucleo::dibujo::Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let armado = exportar::planos::armar(
            &exportar::planos::EntradaPlanos {
                proyecto: &doc.proyecto,
                dibujo: &dibujo,
                planos: &doc.proyecto.planos,
                rotulo: std::collections::HashMap::new(),
                por_pieza: None,
            },
            &medidor,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(!armado.laminas.is_empty());

        // La carga, y después todo el mueble (piezas, uniones, grupo y tiradores) de una
        // vez.
        doc.deshacer();
        doc.deshacer();
        assert!(doc.proyecto.piezas.is_empty() && doc.proyecto.grupos.is_empty());
    }

    /// Las demás plantillas de placa, con valores de prueba en las medidas sin dato: entran,
    /// sin avisos ni choques al abrir, no vuelcan vacías y salen los planos. Con las puertas
    /// y los cajones abiertos y la carga del ensayo en el cajón, la cajonera suelta vuelca
    /// (va bajo una mesada o anclada: el panel lo dice); la alacena está anclada y las demás
    /// no vuelcan.
    #[test]
    fn las_plantillas_de_placa_entran_sin_avisos() {
        /// La plantilla, las medidas de prueba y cómo queda con todo abierto.
        type Caso<'a> = (&'a str, &'a [(&'a str, f64)], EstadoVuelco);
        let casos: &[Caso] = &[
            ("alacena", &[("alto", 700.0)], EstadoVuelco::Anclado),
            ("placard", &[("alto", 2400.0)], EstadoVuelco::NoVuelca),
            (
                "rack_tv",
                &[("alto", 500.0), ("profundidad", 400.0)],
                EstadoVuelco::NoVuelca,
            ),
            (
                "escritorio",
                &[("ancho", 1200.0), ("profundidad", 600.0)],
                EstadoVuelco::NoVuelca,
            ),
            (
                "cama_una_plaza",
                &[("alto_colchon", 200.0), ("luz_colchon", 10.0)],
                EstadoVuelco::NoVuelca,
            ),
            ("cajonera", &[], EstadoVuelco::Vuelca),
        ];
        let dibujo = nucleo::dibujo::Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        for (id, extra, abierto) in casos {
            let mut doc = documento_con_datos();
            let plantilla = plantillas::incluidas()
                .unwrap_or_else(|e| panic!("{e}"))
                .into_iter()
                .find(|p| p.id == *id)
                .unwrap_or_else(|| panic!("falta {id}"));
            let mut valores = plantilla.valores_por_defecto();
            for (k, v) in *extra {
                valores.insert((*k).to_owned(), *v);
            }
            doc.insertar_plantilla(&plantilla, &valores, &IdMaterial::from("melamina"))
                .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            doc.actualizar_avisos();
            assert!(doc.avisos().is_empty(), "{id}: {:#?}", doc.avisos());
            let moviles = simulacion::cinematica::moviles(&doc.proyecto);
            assert!(
                simulacion::choques::barrido(&doc.proyecto, &moviles).is_empty(),
                "{id} choca al abrir"
            );
            let datos = crate::simulador::datos_vuelco(&doc);
            let estado = |escenarios| {
                vuelco::vuelco(&doc.proyecto, &datos, escenarios)
                    .unwrap_or_else(|e| panic!("{id}: {e:?}"))
                    .estado
            };
            let vacio = estado(Escenarios::default());
            assert!(
                matches!(vacio, EstadoVuelco::NoVuelca | EstadoVuelco::Anclado),
                "{id} vacío: {vacio:?}"
            );
            let abiertos = Escenarios {
                abiertos: true,
                carga_cajon: true,
                ..Escenarios::default()
            };
            assert_eq!(estado(abiertos), *abierto, "{id} abierto");
            exportar::planos::armar(
                &exportar::planos::EntradaPlanos {
                    proyecto: &doc.proyecto,
                    dibujo: &dibujo,
                    planos: &doc.proyecto.planos,
                    rotulo: std::collections::HashMap::new(),
                    por_pieza: None,
                },
                &medidor,
            )
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
    /// Las plantillas de macizo, en pino y con medidas de prueba: entran sin avisos ni
    /// choques al abrir, no vuelcan vacías y salen los planos. Con el cajón abierto y la
    /// carga del ensayo adentro, la mesa de luz vuelca, como la cajonera suelta (va contra
    /// la pared o anclada: el panel lo dice); las demás no.
    #[test]
    fn las_plantillas_de_macizo_entran_sin_avisos() {
        let dibujo = nucleo::dibujo::Dibujo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let medidor = exportar::planos::Medidor::nuevo().unwrap_or_else(|e| panic!("{e}"));
        let mut fallas = Vec::new();
        for (id, extra) in super::MACIZO_DE_PRUEBA {
            let mut doc = documento_con_datos();
            let plantilla = plantillas::incluidas()
                .unwrap_or_else(|e| panic!("{e}"))
                .into_iter()
                .find(|p| p.id == *id)
                .unwrap_or_else(|| panic!("falta {id}"));
            let mut valores = plantilla.valores_por_defecto();
            for (k, v) in *extra {
                valores.insert((*k).to_owned(), *v);
            }
            doc.insertar_plantilla(
                &plantilla,
                &valores,
                &IdMaterial::from("pino_elliottii_taeda"),
            )
            .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            doc.actualizar_avisos();
            if !doc.avisos().is_empty() {
                fallas.push(format!("{id}: {:#?}", doc.avisos()));
            }
            let moviles = simulacion::cinematica::moviles(&doc.proyecto);
            let choques = simulacion::choques::barrido(&doc.proyecto, &moviles);
            if !choques.is_empty() {
                let nombres: Vec<(&nucleo::IdPieza, &str)> = doc
                    .proyecto
                    .piezas
                    .iter()
                    .map(|(i, p)| (i, p.nombre.as_str()))
                    .collect();
                fallas.push(format!("{id} choca al abrir: {choques:?} {nombres:?}"));
            }
            let datos = crate::simulador::datos_vuelco(&doc);
            let abiertos = Escenarios {
                abiertos: true,
                carga_cajon: true,
                ..Escenarios::default()
            };
            for (escenarios, vuelca) in [
                (Escenarios::default(), false),
                (abiertos, *id == "mesa_de_luz"),
            ] {
                let estado = vuelco::vuelco(&doc.proyecto, &datos, escenarios)
                    .unwrap_or_else(|e| panic!("{id}: {e:?}"))
                    .estado;
                let bien = if vuelca {
                    estado == EstadoVuelco::Vuelca
                } else {
                    matches!(estado, EstadoVuelco::NoVuelca | EstadoVuelco::Anclado)
                };
                if !bien {
                    fallas.push(format!("{id} ({escenarios:?}): {estado:?}"));
                }
            }
            exportar::planos::armar(
                &exportar::planos::EntradaPlanos {
                    proyecto: &doc.proyecto,
                    dibujo: &dibujo,
                    planos: &doc.proyecto.planos,
                    rotulo: std::collections::HashMap::new(),
                    por_pieza: None,
                },
                &medidor,
            )
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        }
        assert!(fallas.is_empty(), "{}", fallas.join("\n"));
    }
}
