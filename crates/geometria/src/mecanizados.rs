//! Los mecanizados de todas las uniones, juntos, para el despiece y la lista de compras
//! (`nucleo::despiece` y `nucleo::compras`).

use nucleo::Proyecto;
use nucleo::compras::lleva_cola;
use nucleo::despiece::Mecanizados;

use crate::uniones::{Estado, calcular_en};

/// Calcula cada unión una vez y junta sus operaciones, herrajes y superficie encolada.
/// Las uniones sueltas o que ya no sirven no cortan ni suman herrajes.
///
/// La superficie encolada es el rectángulo de contacto entre las dos piezas: es lo que se
/// encola (en una unión con tarugos, el canto contra la cara). Es una estimación.
pub fn mecanizados(proyecto: &Proyecto) -> Mecanizados {
    let mut m = Mecanizados::default();
    for u in proyecto.uniones.values() {
        let r = calcular_en(u, proyecto);
        if r.estado != Estado::Bien {
            continue;
        }
        for (pieza, op) in r.operaciones {
            m.operaciones.entry(pieza).or_default().push(op);
        }
        m.herrajes.extend(r.herrajes);
        if lleva_cola(u.tipo())
            && let Some(c) = &r.contacto
        {
            m.encolado_mm2.push((u.id, c.largo * c.ancho));
        }
    }
    m
}
