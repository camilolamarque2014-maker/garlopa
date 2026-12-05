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
}

impl TipoUnion {
    pub const TODAS: [TipoUnion; 2] = [TipoUnion::Tarugos, TipoUnion::Tornillos];

    /// El `id` en `data/ensambles.json` y `data/herramientas.json`.
    pub fn clave(self) -> &'static str {
        match self {
            TipoUnion::Tarugos => "tarugos",
            TipoUnion::Tornillos => "tornillos",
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
}

impl Parametros {
    pub fn tipo(&self) -> TipoUnion {
        match self {
            Parametros::Tarugos { .. } => TipoUnion::Tarugos,
            Parametros::Tornillos { .. } => TipoUnion::Tornillos,
        }
    }

    pub fn cantidad(&self) -> u32 {
        match self {
            Parametros::Tarugos { cantidad, .. } | Parametros::Tornillos { cantidad, .. } => {
                *cantidad
            }
        }
    }

    pub fn margen(&self) -> f64 {
        match self {
            Parametros::Tarugos { margen, .. } | Parametros::Tornillos { margen, .. } => *margen,
        }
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
        self.parametros.son_validos()
            && self
                .posiciones
                .as_ref()
                .is_none_or(|p| !p.is_empty() && p.iter().all(|x| x.is_finite() && *x >= 0.0))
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
