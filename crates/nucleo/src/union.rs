//! Uniones entre piezas (ensambles y herrajes): qué unión se pidió y con qué medidas.
//!
//! Dónde va cada agujero no se guarda: lo calcula `geometria::uniones` a partir de cómo se
//! tocan las dos piezas en ese momento. Así, si una pieza cambia de medida, los elementos
//! se reacomodan solos. Lo que sale de ese cálculo son [`Operacion`]es (mecanizados, en
//! coordenadas de cada pieza) y [`Herraje`]s (lo que se compra o se coloca, en el modelo).

use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::pieza::IdPieza;

/// Identificador de una unión, de un contador del proyecto que nunca retrocede.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdUnion(pub u64);

/// Qué clase de unión es. La clave coincide con el `id` de `data/ensambles.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoUnion {
    Tarugos,
    Tornillos,
    /// Ranura para el fondo: una pieza (el fondo) entra en una canaleta de la otra.
    Ranura,
    /// Rebaje: como la ranura, pero abierta hacia un borde de la pieza que recibe.
    Rebaje,
    /// Minifix: excéntrica en la cara de una pieza y perno en la cara de la otra.
    Minifix,
    /// Tornillo oculto (pocket): agujero inclinado en la pieza que topa.
    TornilloOculto,
    /// Soportes de estante en agujeros del sistema 32.
    Sistema32,
    /// Bisagras de cazoleta de 35 mm entre una puerta y un lateral.
    Bisagras,
    /// Corredera telescópica entre el costado de un cajón y el lateral.
    Correderas,
    CajaEspigaCiega,
    CajaEspigaPasante,
    MediaMaderaEsquina,
    MediaMaderaT,
    MediaMaderaCruz,
    /// A tope, solo con cola (sin cortes ni herrajes).
    ATopeEncolado,
    /// Ranura (dado) en la cara de un lateral donde entra un estante.
    RanuraEstante,
    /// Lengüeta en el canto de una pieza que entra en una ranura de la otra.
    RanuraLengueta,
    /// Una ranura en cada pieza y una lengüeta suelta que las une.
    LenguetaSuelta,
    Galletas,
    /// Horquilla: la punta de una pieza abierta en tres, la del medio en la otra.
    Horquilla,
    /// Dedos rectos alternados en una esquina de caja.
    UnionDedos,
    ColaMilanoPasante,
    /// Cola de milano ciega (a media madera): no se ve de frente.
    ColaMilanoCiega,
    /// Una canaleta con forma de cola de milano donde entra la punta de un estante.
    ColaMilanoDeslizante,
    IngleteSimple,
    IngleteLengueta,
    IngleteEstaquillas,
}

impl TipoUnion {
    pub const TODAS: [TipoUnion; 27] = [
        TipoUnion::Tarugos,
        TipoUnion::Tornillos,
        TipoUnion::Minifix,
        TipoUnion::TornilloOculto,
        TipoUnion::Sistema32,
        TipoUnion::Ranura,
        TipoUnion::Rebaje,
        TipoUnion::Bisagras,
        TipoUnion::Correderas,
        TipoUnion::CajaEspigaCiega,
        TipoUnion::CajaEspigaPasante,
        TipoUnion::MediaMaderaEsquina,
        TipoUnion::MediaMaderaT,
        TipoUnion::MediaMaderaCruz,
        TipoUnion::ATopeEncolado,
        TipoUnion::RanuraEstante,
        TipoUnion::RanuraLengueta,
        TipoUnion::LenguetaSuelta,
        TipoUnion::Galletas,
        TipoUnion::Horquilla,
        TipoUnion::UnionDedos,
        TipoUnion::ColaMilanoPasante,
        TipoUnion::ColaMilanoCiega,
        TipoUnion::ColaMilanoDeslizante,
        TipoUnion::IngleteSimple,
        TipoUnion::IngleteLengueta,
        TipoUnion::IngleteEstaquillas,
    ];

    /// El `id` en `data/ensambles.json` y `data/herramientas.json`.
    pub fn clave(self) -> &'static str {
        match self {
            TipoUnion::Tarugos => "tarugos",
            TipoUnion::Tornillos => "tornillos",
            TipoUnion::Ranura => "ranura_fondo",
            TipoUnion::Rebaje => "rebaje",
            TipoUnion::Minifix => "minifix",
            TipoUnion::TornilloOculto => "tornillo_oculto",
            TipoUnion::Sistema32 => "sistema_32",
            TipoUnion::Bisagras => "bisagra_cazoleta",
            TipoUnion::Correderas => "corredera_telescopica",
            TipoUnion::CajaEspigaCiega => "caja_espiga_ciega",
            TipoUnion::CajaEspigaPasante => "caja_espiga_pasante",
            TipoUnion::MediaMaderaEsquina => "media_madera_esquina",
            TipoUnion::MediaMaderaT => "media_madera_t",
            TipoUnion::MediaMaderaCruz => "media_madera_cruz",
            TipoUnion::ATopeEncolado => "a_tope_encolado",
            TipoUnion::RanuraEstante => "ranura_estante",
            TipoUnion::RanuraLengueta => "ranura_lengueta",
            TipoUnion::LenguetaSuelta => "lengueta_suelta",
            TipoUnion::Galletas => "galletas",
            TipoUnion::Horquilla => "horquilla",
            TipoUnion::UnionDedos => "union_dedos",
            TipoUnion::ColaMilanoPasante => "cola_milano_pasante",
            TipoUnion::ColaMilanoCiega => "cola_milano_ciega",
            TipoUnion::ColaMilanoDeslizante => "cola_milano_deslizante",
            TipoUnion::IngleteSimple => "inglete_simple",
            TipoUnion::IngleteLengueta => "inglete_lengueta",
            TipoUnion::IngleteEstaquillas => "inglete_estaquillas",
        }
    }
}

/// Las medidas de una unión. Todo en mm. Los elementos (tarugos, tornillos…) se reparten
/// a lo largo del contacto: el primero y el último a `margen` de los extremos, y el resto
/// a la misma distancia entre sí.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parametros {
    Tarugos {
        cantidad: u32,
        diametro: f64,
        largo: f64,
        margen: f64,
        /// Cuánto entra el tarugo en la pieza que recibe por la cara. El resto del largo
        /// entra por el canto de la otra.
        profundidad_base: f64,
        /// Lo que se agujerea de más en el agujero del canto, para la cola (0 = justo).
        holgura: f64,
    },
    Tornillos {
        cantidad: u32,
        diametro: f64,
        largo: f64,
        margen: f64,
        /// Agujero de paso en la pieza que atraviesa el tornillo.
        agujero_paso: f64,
        /// Agujero guía (pre-agujero) en la pieza donde muerde la rosca. 0 = sin
        /// pre-agujero (o sin dato: el panel lo avisa).
        agujero_guia: f64,
        /// Diámetro del avellanado para la cabeza fresada (0 = sin avellanar).
        avellanado: f64,
    },
    /// La canaleta es la parte de la entrante que está metida en la base: su profundidad
    /// y su largo salen de cómo están ubicadas las piezas.
    Ranura {
        /// Lo que se agranda el ancho de la canaleta (en total, mitad a cada lado) para
        /// que la pieza entre sin forzar. 0 = justa.
        holgura: f64,
    },
    Rebaje {
        /// Como en la ranura: lo que se agranda el ancho del rebaje.
        holgura: f64,
    },
    /// La excéntrica va en la cara de la pieza que apoya el canto, a `centro_al_canto` del
    /// contacto; un agujero en su canto lleva el perno hasta la excéntrica, y el perno se
    /// atornilla en la cara de la otra pieza.
    Minifix {
        cantidad: u32,
        margen: f64,
        diametro_excentrica: f64,
        profundidad_excentrica: f64,
        /// Del centro de la excéntrica al canto que apoya (la cota B).
        centro_al_canto: f64,
        /// Agujero del canto, por donde pasa el perno.
        diametro_canto: f64,
        diametro_perno: f64,
        profundidad_perno: f64,
        /// La excéntrica en la otra cara de la pieza.
        otro_lado: bool,
    },
    /// Tornillo inclinado que sale por el medio del canto de la pieza que topa y muerde en
    /// la otra. Va en una cajera, del lado de una cara.
    TornilloOculto {
        cantidad: u32,
        margen: f64,
        diametro: f64,
        largo: f64,
        /// Ángulo del tornillo con la cara de la pieza, en radianes.
        angulo: f64,
        /// Cuánto del tornillo entra en la pieza que recibe, medido sobre el tornillo.
        penetracion: f64,
        diametro_cajera: f64,
        /// La cajera en la otra cara de la pieza.
        otro_lado: bool,
    },
    /// Agujeros en la cara de la pieza que recibe, justo debajo de la que apoya (el
    /// estante), con un perno soporte en cada uno. `hilera` suma esa cantidad de agujeros
    /// arriba y abajo de cada soporte, cada `paso`, para poder mover el estante.
    Sistema32 {
        cantidad: u32,
        margen: f64,
        diametro: f64,
        profundidad: f64,
        largo_soporte: f64,
        hilera: u32,
        paso: f64,
    },
    /// Bisagras de cazoleta: la cazoleta en la cara de atrás de la puerta, a
    /// `distancia_c` de su canto, y la base en el lateral, en dos agujeros del sistema 32.
    Bisagras {
        cantidad: u32,
        margen: f64,
        /// 0 (superpuesta), 9 (semisuperpuesta) o 18 (interior).
        codo: u32,
        /// Del canto de la puerta al borde de la cazoleta (la cota C).
        distancia_c: f64,
        diametro_cazoleta: f64,
        profundidad_cazoleta: f64,
        diametro_base: f64,
        profundidad_base: f64,
        /// De la base al frente del lateral.
        retiro_base: f64,
        /// Entre los dos agujeros de la base.
        separacion_base: f64,
        /// Ángulo de apertura del modelo de bisagra (radianes). `None` en archivos de antes
        /// del formato 7: se abre a 90°.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        apertura: Option<f64>,
    },
    /// Una corredera por costado. Sus tornillos van en agujeros del sistema 32 del
    /// lateral: el primero a `retiro_primer` del frente y después cada `paso`.
    Correderas {
        largo: f64,
        alto: f64,
        /// Cuánto queda la corredera hacia atrás del frente del costado.
        retroceso: f64,
        diametro: f64,
        profundidad: f64,
        retiro_primer: f64,
        paso: f64,
    },
    /// La espiga es la parte de la entrante metida en la base, adelgazada a
    /// `espesor_espiga` (centrada); la caja, el hueco que la recibe.
    CajaEspiga {
        /// Atraviesa la base (pasante) o no (ciega).
        pasante: bool,
        espesor_espiga: f64,
        /// Lo que la caja es más profunda que la espiga, para la cola (en la ciega).
        holgura_fondo: f64,
    },
    /// Las dos piezas se cruzan al mismo nivel: a cada una se le saca su parte del cruce.
    MediaMadera {
        forma: FormaMediaMadera,
        /// Lo que se le saca a la primera pieza, como fracción del espesor.
        fraccion: f64,
        /// Cambia cuál pieza queda arriba.
        invertir: bool,
    },
    /// A tope, solo con cola.
    Encolado,
    /// Como la ranura del fondo: la canaleta es la parte del estante metida en el lateral.
    RanuraEstante { holgura: f64 },
    /// Como la caja y espiga, pero a todo lo largo: la lengüeta es la parte de la entrante
    /// metida en la base, adelgazada a `espesor_lengueta` (centrada).
    RanuraLengueta {
        espesor_lengueta: f64,
        holgura_fondo: f64,
    },
    /// A tope: una ranura en la cara de la base y otra en el canto de la entrante, a todo
    /// lo largo del contacto, y una lengüeta de `espesor` × `ancho` (la mitad en cada una).
    LenguetaSuelta { espesor: f64, ancho: f64 },
    /// A tope: una ranura para cada galleta en la cara de la base y en el canto de la
    /// entrante. La galleta mide `largo` × `ancho` × `espesor`; cada ranura, `largo` ×
    /// `espesor` × `profundidad`.
    Galletas {
        cantidad: u32,
        margen: f64,
        largo: f64,
        ancho: f64,
        espesor: f64,
        profundidad: f64,
    },
    /// Dos piezas cruzadas al mismo nivel: a la base se le sacan los dos tercios de afuera
    /// del cruce y le queda la espiga, de `espesor_espiga`, centrada; a la otra, la del
    /// medio (la horquilla). Con `invertir`, al revés.
    Horquilla { espesor_espiga: f64, invertir: bool },
    /// Esquina de caja: el cruce se parte en dedos de `ancho_dedo` (o un poco menos, para
    /// que entren enteros), alternados entre las dos tablas.
    Dedos { ancho_dedo: f64, invertir: bool },
    /// Esquina de caja: las colas en la base y los pines en la otra (con `invertir`, al
    /// revés). Medio pin en cada punta; los pines miden `ancho_pin` en su lado angosto, y
    /// las colas se reparten el resto. `pendiente`: lo que se abre la cola por cada mm
    /// (1:8 = 0,125). En la ciega, la tabla de los pines tapa las colas con `solape` mm.
    ColaMilano {
        ciega: bool,
        pendiente: f64,
        cantidad: u32,
        ancho_pin: f64,
        solape: f64,
        invertir: bool,
    },
    /// Como la ranura de un estante, pero con los costados inclinados: mide `boca` en la
    /// cara del lateral y se abre `pendiente` por cada mm hacia el fondo.
    ColaDeslizante { pendiente: f64, boca: f64 },
    /// Las dos piezas cortadas en la diagonal del cruce.
    IngleteSimple,
    /// Inglete con una lengüeta suelta de `espesor` × `ancho` atravesando el corte.
    IngleteLengueta { espesor: f64, ancho: f64 },
    /// Inglete con estaquillas: cortes de `espesor` en la esquina de afuera, a lo largo
    /// del cruce, cada uno con una chapa encolada. El corte llega hasta `al_interior` mm
    /// antes de la esquina de adentro.
    IngleteEstaquillas {
        cantidad: u32,
        margen: f64,
        espesor: f64,
        al_interior: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormaMediaMadera {
    Esquina,
    T,
    Cruz,
}

impl Parametros {
    pub fn tipo(&self) -> TipoUnion {
        match self {
            Parametros::Tarugos { .. } => TipoUnion::Tarugos,
            Parametros::Tornillos { .. } => TipoUnion::Tornillos,
            Parametros::Ranura { .. } => TipoUnion::Ranura,
            Parametros::Rebaje { .. } => TipoUnion::Rebaje,
            Parametros::Minifix { .. } => TipoUnion::Minifix,
            Parametros::TornilloOculto { .. } => TipoUnion::TornilloOculto,
            Parametros::Sistema32 { .. } => TipoUnion::Sistema32,
            Parametros::Bisagras { .. } => TipoUnion::Bisagras,
            Parametros::Correderas { .. } => TipoUnion::Correderas,
            Parametros::CajaEspiga { pasante: false, .. } => TipoUnion::CajaEspigaCiega,
            Parametros::CajaEspiga { pasante: true, .. } => TipoUnion::CajaEspigaPasante,
            Parametros::MediaMadera { forma, .. } => match forma {
                FormaMediaMadera::Esquina => TipoUnion::MediaMaderaEsquina,
                FormaMediaMadera::T => TipoUnion::MediaMaderaT,
                FormaMediaMadera::Cruz => TipoUnion::MediaMaderaCruz,
            },
            Parametros::Encolado => TipoUnion::ATopeEncolado,
            Parametros::RanuraEstante { .. } => TipoUnion::RanuraEstante,
            Parametros::RanuraLengueta { .. } => TipoUnion::RanuraLengueta,
            Parametros::LenguetaSuelta { .. } => TipoUnion::LenguetaSuelta,
            Parametros::Galletas { .. } => TipoUnion::Galletas,
            Parametros::Horquilla { .. } => TipoUnion::Horquilla,
            Parametros::Dedos { .. } => TipoUnion::UnionDedos,
            Parametros::ColaMilano { ciega: false, .. } => TipoUnion::ColaMilanoPasante,
            Parametros::ColaMilano { ciega: true, .. } => TipoUnion::ColaMilanoCiega,
            Parametros::ColaDeslizante { .. } => TipoUnion::ColaMilanoDeslizante,
            Parametros::IngleteSimple => TipoUnion::IngleteSimple,
            Parametros::IngleteLengueta { .. } => TipoUnion::IngleteLengueta,
            Parametros::IngleteEstaquillas { .. } => TipoUnion::IngleteEstaquillas,
        }
    }

    /// Si la unión lleva elementos repartidos a lo largo del contacto (tarugos,
    /// tornillos…). Una ranura o un rebaje es un solo corte.
    pub fn tiene_elementos(&self) -> bool {
        self.cantidad_y_margen().is_some()
    }

    /// La cantidad y el margen de las uniones con elementos repartidos.
    fn cantidad_y_margen(&self) -> Option<(u32, f64)> {
        match *self {
            Parametros::Tarugos {
                cantidad, margen, ..
            }
            | Parametros::Tornillos {
                cantidad, margen, ..
            }
            | Parametros::Minifix {
                cantidad, margen, ..
            }
            | Parametros::TornilloOculto {
                cantidad, margen, ..
            }
            | Parametros::Sistema32 {
                cantidad, margen, ..
            }
            | Parametros::Bisagras {
                cantidad, margen, ..
            }
            | Parametros::Galletas {
                cantidad, margen, ..
            }
            | Parametros::IngleteEstaquillas {
                cantidad, margen, ..
            } => Some((cantidad, margen)),
            Parametros::Ranura { .. }
            | Parametros::Rebaje { .. }
            | Parametros::Correderas { .. }
            | Parametros::CajaEspiga { .. }
            | Parametros::MediaMadera { .. }
            | Parametros::Encolado
            | Parametros::RanuraEstante { .. }
            | Parametros::RanuraLengueta { .. }
            | Parametros::LenguetaSuelta { .. }
            | Parametros::Horquilla { .. }
            | Parametros::Dedos { .. }
            | Parametros::ColaMilano { .. }
            | Parametros::ColaDeslizante { .. }
            | Parametros::IngleteSimple
            | Parametros::IngleteLengueta { .. } => None,
        }
    }

    /// La cantidad de elementos, para cambiarla (en las uniones que los tienen).
    pub fn cantidad_mut(&mut self) -> Option<&mut u32> {
        match self {
            Parametros::Tarugos { cantidad, .. }
            | Parametros::Tornillos { cantidad, .. }
            | Parametros::Minifix { cantidad, .. }
            | Parametros::TornilloOculto { cantidad, .. }
            | Parametros::Sistema32 { cantidad, .. }
            | Parametros::Bisagras { cantidad, .. }
            | Parametros::Galletas { cantidad, .. }
            | Parametros::IngleteEstaquillas { cantidad, .. } => Some(cantidad),
            _ => None,
        }
    }

    /// Cuántos elementos lleva (1 en una unión sin elementos: el corte).
    pub fn cantidad(&self) -> u32 {
        self.cantidad_y_margen().map_or(1, |(c, _)| c)
    }

    pub fn margen(&self) -> f64 {
        self.cantidad_y_margen().map_or(0.0, |(_, m)| m)
    }

    /// Medidas positivas y que tengan sentido entre sí (por ejemplo, que el tarugo entre
    /// en las dos piezas).
    pub fn son_validos(&self) -> bool {
        let positivo = |v: f64| v.is_finite() && v > 0.0;
        let no_negativo = |v: f64| v.is_finite() && v >= 0.0;
        match *self {
            Parametros::Tarugos {
                cantidad,
                diametro,
                largo,
                margen,
                profundidad_base,
                holgura,
            } => {
                cantidad > 0
                    && positivo(diametro)
                    && positivo(largo)
                    && no_negativo(margen)
                    && positivo(profundidad_base)
                    && profundidad_base < largo
                    && no_negativo(holgura)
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
                cantidad > 0
                    && positivo(diametro)
                    && positivo(largo)
                    && no_negativo(margen)
                    && positivo(agujero_paso)
                    && no_negativo(agujero_guia)
                    && no_negativo(avellanado)
                    && (avellanado == 0.0 || avellanado > agujero_paso)
            }
            Parametros::Ranura { holgura } | Parametros::Rebaje { holgura } => no_negativo(holgura),
            Parametros::Minifix {
                cantidad,
                margen,
                diametro_excentrica,
                profundidad_excentrica,
                centro_al_canto,
                diametro_canto,
                diametro_perno,
                profundidad_perno,
                ..
            } => {
                cantidad > 0
                    && no_negativo(margen)
                    && positivo(diametro_excentrica)
                    && positivo(profundidad_excentrica)
                    && positivo(centro_al_canto)
                    && positivo(diametro_canto)
                    && positivo(diametro_perno)
                    && positivo(profundidad_perno)
            }
            Parametros::TornilloOculto {
                cantidad,
                margen,
                diametro,
                largo,
                angulo,
                penetracion,
                diametro_cajera,
                ..
            } => {
                cantidad > 0
                    && no_negativo(margen)
                    && positivo(diametro)
                    && positivo(largo)
                    && positivo(angulo)
                    && angulo < std::f64::consts::FRAC_PI_2
                    && positivo(penetracion)
                    && penetracion < largo
                    && diametro_cajera > diametro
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
                cantidad > 0
                    && no_negativo(margen)
                    && positivo(diametro)
                    && positivo(profundidad)
                    && positivo(largo_soporte)
                    && (hilera == 0 || positivo(paso))
            }
            Parametros::Bisagras {
                cantidad,
                margen,
                distancia_c,
                diametro_cazoleta,
                profundidad_cazoleta,
                diametro_base,
                profundidad_base,
                retiro_base,
                separacion_base,
                apertura,
                ..
            } => {
                apertura.is_none_or(|a| a.is_finite() && a > 0.0 && a <= std::f64::consts::PI)
                    && cantidad > 0
                    && no_negativo(margen)
                    && no_negativo(distancia_c)
                    && positivo(diametro_cazoleta)
                    && positivo(profundidad_cazoleta)
                    && positivo(diametro_base)
                    && positivo(profundidad_base)
                    && no_negativo(retiro_base)
                    && no_negativo(separacion_base)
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
                positivo(largo)
                    && positivo(alto)
                    && no_negativo(retroceso)
                    && positivo(diametro)
                    && positivo(profundidad)
                    && no_negativo(retiro_primer)
                    && positivo(paso)
            }
            Parametros::CajaEspiga {
                espesor_espiga,
                holgura_fondo,
                ..
            } => positivo(espesor_espiga) && no_negativo(holgura_fondo),
            Parametros::MediaMadera { fraccion, .. } => positivo(fraccion) && fraccion < 1.0,
            Parametros::Encolado | Parametros::IngleteSimple => true,
            Parametros::RanuraEstante { holgura } => no_negativo(holgura),
            Parametros::RanuraLengueta {
                espesor_lengueta,
                holgura_fondo,
            } => positivo(espesor_lengueta) && no_negativo(holgura_fondo),
            Parametros::LenguetaSuelta { espesor, ancho }
            | Parametros::IngleteLengueta { espesor, ancho } => {
                positivo(espesor) && positivo(ancho)
            }
            Parametros::Galletas {
                cantidad,
                margen,
                largo,
                ancho,
                espesor,
                profundidad,
            } => {
                cantidad > 0
                    && no_negativo(margen)
                    && positivo(largo)
                    && positivo(ancho)
                    && positivo(espesor)
                    && positivo(profundidad)
            }
            Parametros::Horquilla { espesor_espiga, .. } => positivo(espesor_espiga),
            Parametros::Dedos { ancho_dedo, .. } => positivo(ancho_dedo),
            Parametros::ColaMilano {
                pendiente,
                cantidad,
                ancho_pin,
                solape,
                ..
            } => {
                positivo(pendiente)
                    && pendiente < 1.0
                    && cantidad > 0
                    && no_negativo(ancho_pin)
                    && no_negativo(solape)
            }
            Parametros::ColaDeslizante { pendiente, boca } => {
                positivo(pendiente) && pendiente < 1.0 && positivo(boca)
            }
            Parametros::IngleteEstaquillas {
                cantidad,
                margen,
                espesor,
                al_interior,
            } => {
                cantidad > 0 && no_negativo(margen) && positivo(espesor) && no_negativo(al_interior)
            }
        }
    }
}

/// Una unión entre dos piezas. El orden de las piezas no importa: cuál recibe y cuál
/// apoya sale del contacto.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Union {
    pub id: IdUnion,
    pub piezas: [IdPieza; 2],
    pub parametros: Parametros,
    /// Dónde va cada elemento, ubicado a mano: mm a lo largo del contacto, desde su
    /// extremo inicial. `None`: se reparten parejo según la cantidad y el margen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posiciones: Option<Vec<f64>>,
}

impl Union {
    pub fn tipo(&self) -> TipoUnion {
        self.parametros.tipo()
    }

    pub fn une(&self, pieza: IdPieza) -> bool {
        self.piezas.contains(&pieza)
    }

    /// Cuántos elementos tiene: los ubicados a mano o la cantidad pedida.
    pub fn cantidad(&self) -> u32 {
        match &self.posiciones {
            Some(p) => u32::try_from(p.len()).unwrap_or(u32::MAX),
            None => self.parametros.cantidad(),
        }
    }

    /// Las medidas son válidas y, si hay posiciones a mano, son números no negativos y
    /// hay al menos una.
    pub fn es_valida(&self) -> bool {
        let posiciones_bien = match &self.posiciones {
            None => true,
            Some(p) => {
                self.parametros.tiene_elementos()
                    && !p.is_empty()
                    && p.iter().all(|x| x.is_finite() && *x >= 0.0)
            }
        };
        self.parametros.son_validos() && posiciones_bien
    }

    /// La otra pieza de la unión.
    pub fn otra(&self, pieza: IdPieza) -> Option<IdPieza> {
        match self.piezas {
            [a, b] if a == pieza => Some(b),
            [a, b] if b == pieza => Some(a),
            _ => None,
        }
    }
}

/// Un mecanizado sobre una pieza, en sus coordenadas propias (la caja va de (0, 0, 0) a
/// (largo, ancho, espesor)). Lo usan el corte CSG, el despiece y los planos.
#[derive(Clone, Debug, PartialEq)]
pub enum Operacion {
    /// Agujero cilíndrico: centro de la boca (sobre la cara), dirección hacia adentro
    /// (unitaria), diámetro y profundidad.
    Agujero {
        boca: DVec3,
        eje: DVec3,
        diametro: f64,
        profundidad: f64,
    },
    /// Avellanado cónico de 90° para una cabeza fresada: va del `diametro` en la boca al
    /// `diametro_fondo` (el del agujero de paso), así que su profundidad es la mitad de
    /// la diferencia.
    Avellanado {
        boca: DVec3,
        eje: DVec3,
        diametro: f64,
        diametro_fondo: f64,
    },
    /// Un prisma alineado con los ejes de la pieza que se saca entero (ranura, rebaje,
    /// caja): de la esquina `min` a la `max`.
    Caja { min: DVec3, max: DVec3 },
    /// Un prisma cualquiera (convexo) que se saca entero: la cara `cara` (un
    /// cuadrilátero plano y convexo; un triángulo repite un vértice) corrida `hondo`.
    /// Para los cortes inclinados: colas de milano, ingletes.
    Prisma { cara: [DVec3; 4], hondo: DVec3 },
}

impl Operacion {
    /// Los números que definen la operación, para armar una clave de caché.
    pub fn numeros(&self) -> Vec<f64> {
        match self {
            Operacion::Agujero {
                boca,
                eje,
                diametro,
                profundidad,
            } => vec![
                0.0,
                boca.x,
                boca.y,
                boca.z,
                eje.x,
                eje.y,
                eje.z,
                *diametro,
                *profundidad,
            ],
            Operacion::Avellanado {
                boca,
                eje,
                diametro,
                diametro_fondo,
            } => vec![
                1.0,
                boca.x,
                boca.y,
                boca.z,
                eje.x,
                eje.y,
                eje.z,
                *diametro,
                *diametro_fondo,
            ],
            Operacion::Caja { min, max } => vec![2.0, min.x, min.y, min.z, max.x, max.y, max.z],
            Operacion::Prisma { cara, hondo } => {
                let mut v = vec![3.0];
                for p in cara.iter().chain([hondo]) {
                    v.extend([p.x, p.y, p.z]);
                }
                v
            }
        }
    }
}

/// Qué herraje es, con sus medidas en mm.
#[derive(Clone, Debug, PartialEq)]
pub enum TipoHerraje {
    Tarugo {
        diametro: f64,
        largo: f64,
    },
    /// `cabeza`: diámetro de la cabeza (0 si no se conoce).
    Tornillo {
        diametro: f64,
        largo: f64,
        cabeza: f64,
    },
    /// Cilindro de metal: el perno del minifix, el soporte de estante.
    Perno {
        diametro: f64,
        largo: f64,
    },
    /// La excéntrica del minifix: un disco de `alto` mm.
    Excentrica {
        diametro: f64,
        alto: f64,
    },
    /// La cazoleta de una bisagra: un disco de `alto` mm. El brazo va de `inicio` hasta
    /// `brazo` (en el modelo), donde está la base, atornillada en dos agujeros de
    /// `diametro_base` separados `separacion` a lo largo de `vertical` (el eje de giro).
    Cazoleta {
        diametro: f64,
        alto: f64,
        brazo: DVec3,
        vertical: DVec3,
        separacion: f64,
        diametro_base: f64,
    },
    /// Una corredera: una caja de `largo` (a lo largo de `eje`) por `alto` (hacia
    /// `arriba`) por `espesor` (hacia `costado`, del lateral al cajón). `inicio` es la
    /// esquina de adelante, abajo, contra el lateral.
    Corredera {
        largo: f64,
        alto: f64,
        espesor: f64,
        arriba: DVec3,
        costado: DVec3,
    },
    /// Una pieza chica de madera que se encola en sus ranuras (lengüeta suelta, galleta,
    /// estaquilla), como un prisma: la cara `cara` (en el modelo; un triángulo repite un
    /// vértice) corrida `hondo`.
    Taco {
        cara: [DVec3; 4],
        hondo: DVec3,
    },
}

/// Un herraje colocado en el modelo: arranca en `inicio` (la cabeza de un tornillo, una
/// punta de un tarugo) y sigue la dirección `eje` (unitaria) a lo largo de su largo.
#[derive(Clone, Debug, PartialEq)]
pub struct Herraje {
    pub union: IdUnion,
    pub tipo: TipoHerraje,
    pub inicio: DVec3,
    pub eje: DVec3,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tarugos() -> Parametros {
        Parametros::Tarugos {
            cantidad: 3,
            diametro: 8.0,
            largo: 35.0,
            margen: 32.0,
            profundidad_base: 12.0,
            holgura: 1.0,
        }
    }

    #[test]
    fn parametros_validos_e_invalidos() {
        assert!(tarugos().son_validos());
        let Parametros::Tarugos {
            cantidad,
            diametro,
            largo,
            margen,
            holgura,
            ..
        } = tarugos()
        else {
            unreachable!()
        };
        // El tarugo no puede entrar entero en una sola pieza.
        let todo_en_una = Parametros::Tarugos {
            cantidad,
            diametro,
            largo,
            margen,
            profundidad_base: 35.0,
            holgura,
        };
        assert!(!todo_en_una.son_validos());
        let ninguno = Parametros::Tarugos {
            cantidad: 0,
            diametro,
            largo,
            margen,
            profundidad_base: 12.0,
            holgura,
        };
        assert!(!ninguno.son_validos());
    }

    #[test]
    fn la_union_se_guarda_y_se_lee_igual() {
        let mut u = Union {
            id: IdUnion(4),
            piezas: [IdPieza(1), IdPieza(2)],
            parametros: tarugos(),
            posiciones: None,
        };
        let json = serde_json::to_string(&u).unwrap_or_else(|e| panic!("{e}"));
        assert!(json.contains("\"tipo\":\"tarugos\""));
        // Repartidas parejo no se escribe la lista.
        assert!(!json.contains("posiciones"));
        let leida: Union = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(leida, u);
        u.posiciones = Some(vec![20.0, 150.5]);
        assert_eq!(u.cantidad(), 2);
        assert!(u.es_valida());
        let json = serde_json::to_string(&u).unwrap_or_else(|e| panic!("{e}"));
        let leida: Union = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(leida, u);
        u.posiciones = Some(Vec::new());
        assert!(!u.es_valida());
        assert_eq!(leida.otra(IdPieza(2)), Some(IdPieza(1)));
        assert_eq!(leida.otra(IdPieza(9)), None);
    }
}
