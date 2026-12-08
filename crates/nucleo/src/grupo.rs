//! Grupos y componentes.
//!
//! - Un **grupo** junta piezas que se seleccionan y se mueven juntas.
//! - Un **componente** es un grupo cuyas instancias comparten definición: editar una pieza
//!   de una instancia cambia la pieza que le corresponde en todas las demás (por ejemplo,
//!   cuatro puertas iguales).
//!
//! Las piezas siguen estando todas en [`crate::Proyecto::piezas`], sin anidar: así el
//! render, el picking y el despiece no cambian. Cada instancia guarda su lista de piezas en
//! el mismo orden que las otras y un marco propio (`transformacion`). Para propagar un
//! cambio se pasa la pieza al marco de su instancia y de ahí al de cada una de las otras.
//! Por ahora un grupo no puede tener grupos adentro.

use serde::{Deserialize, Serialize};

use crate::pieza::{IdPieza, Pieza, Transformacion};
use crate::proyecto::Proyecto;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdGrupo(pub u64);

/// Identifica la definición que comparten las instancias de un componente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdComponente(pub u64);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grupo {
    pub id: IdGrupo,
    pub nombre: String,
    /// Las piezas del grupo. En un componente, la pieza `k` de una instancia corresponde a
    /// la pieza `k` de las otras.
    pub piezas: Vec<IdPieza>,
    #[serde(default)]
    pub componente: Option<IdComponente>,
    /// Marco del grupo: cuando se mueve el grupo entero, se mueve con él.
    #[serde(default)]
    pub transformacion: Transformacion,
}

impl Grupo {
    pub fn contiene(&self, id: IdPieza) -> bool {
        self.piezas.contains(&id)
    }
}

/// Las piezas que hay que reemplazar para que un cambio en `editada` (que pertenece a una
/// instancia de un componente) llegue a todas las instancias. Incluye a la propia
/// `editada`. Si la pieza no está en un componente, devuelve solo `editada`.
///
/// De las otras instancias se conservan el id, el nombre y el bloqueo de cada pieza; el resto (medidas,
/// material, veta, posición dentro de la instancia…) se copia.
pub fn propagar_a_instancias(proyecto: &Proyecto, editada: &Pieza) -> Vec<Pieza> {
    let mut resultado = vec![editada.clone()];
    let Some(grupo) = proyecto.grupo_de(editada.id) else {
        return resultado;
    };
    let (Some(componente), Some(k)) = (
        grupo.componente,
        grupo.piezas.iter().position(|id| *id == editada.id),
    ) else {
        return resultado;
    };
    // La pieza en el marco de su instancia.
    let local = a_marco(&grupo.transformacion, &editada.transformacion);
    for otra in proyecto.instancias(componente).filter(|g| g.id != grupo.id) {
        let Some(id) = otra.piezas.get(k) else {
            continue;
        };
        let Some(anterior) = proyecto.pieza(*id) else {
            continue;
        };
        let mut copia = editada.clone();
        copia.id = *id;
        copia.nombre = anterior.nombre.clone();
        // Bloquear es de cada copia: no se contagia.
        copia.bloqueada = anterior.bloqueada;
        copia.transformacion = desde_marco(&otra.transformacion, &local);
        resultado.push(copia);
    }
    resultado
}

/// Expresa `t` (en el modelo) en el marco `marco`.
pub fn a_marco(marco: &Transformacion, t: &Transformacion) -> Transformacion {
    let inversa = marco.rotacion.inverse();
    Transformacion {
        posicion: inversa * (t.posicion - marco.posicion),
        rotacion: (inversa * t.rotacion).normalize(),
    }
}

/// Lleva `local` (en el marco `marco`) al modelo.
pub fn desde_marco(marco: &Transformacion, local: &Transformacion) -> Transformacion {
    Transformacion {
        posicion: marco.aplicar(local.posicion),
        rotacion: (marco.rotacion * local.rotacion).normalize(),
    }
}

#[cfg(test)]
mod tests {
    use glam::{DQuat, DVec3};

    use super::*;
    use crate::comando::Comando;
    use crate::material::IdMaterial;

    fn tabla(p: &mut Proyecto, origen: DVec3) -> Pieza {
        let id = p.reservar_id();
        Pieza::desde_caja(
            id,
            origen,
            [DVec3::X, DVec3::Y, DVec3::Z],
            [400.0, 300.0, 18.0],
            IdMaterial::from("melamina"),
        )
        .unwrap_or_else(|| panic!("medidas válidas"))
    }

    fn ok(r: Result<Comando, crate::comando::ErrorModelo>) {
        if let Err(e) = r {
            panic!("{e}");
        }
    }

    #[test]
    fn editar_una_instancia_cambia_las_otras() {
        // Dos puertas iguales: la segunda es la primera girada 90° alrededor de Z y
        // trasladada a x = 1000.
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, DVec3::ZERO);
        let marco_b = Transformacion {
            posicion: DVec3::new(1000.0, 0.0, 0.0),
            rotacion: DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2),
        };
        let mut b = a.clone();
        b.id = p.reservar_id();
        b.nombre = "Puerta B".into();
        b.transformacion = desde_marco(&marco_b, &a.transformacion);
        let componente = Some(IdComponente(1));
        let ga = Grupo {
            id: p.reservar_id_grupo(),
            nombre: "Puerta".into(),
            piezas: vec![a.id],
            componente,
            transformacion: Transformacion::default(),
        };
        let gb = Grupo {
            id: p.reservar_id_grupo(),
            piezas: vec![b.id],
            transformacion: marco_b,
            ..ga.clone()
        };
        ok(Comando::Lote(vec![
            Comando::CrearPiezas(vec![a.clone(), b.clone()]),
            Comando::CrearGrupos(vec![ga, gb]),
        ])
        .aplicar(&mut p));

        // Se agranda la puerta A y se corre 50 mm en Y dentro de su instancia.
        let mut editada = a.clone();
        editada.medidas.largo = 500.0;
        editada.transformacion.posicion.y += 50.0;
        let cambios = propagar_a_instancias(&p, &editada);
        assert_eq!(cambios.len(), 2);
        let nueva_b = &cambios[1];
        assert_eq!(nueva_b.id, b.id);
        assert_eq!(nueva_b.nombre, "Puerta B", "conserva su nombre");
        assert_eq!(nueva_b.medidas.largo, 500.0);
        // En B, el +Y de la instancia es el -X del modelo (girada 90°).
        let d = nueva_b.transformacion.posicion - b.transformacion.posicion;
        assert!((d - DVec3::new(-50.0, 0.0, 0.0)).length() < 1e-9, "{d:?}");
    }

    #[test]
    fn una_pieza_suelta_no_propaga() {
        let mut p = Proyecto::nuevo();
        let a = tabla(&mut p, DVec3::ZERO);
        ok(Comando::CrearPiezas(vec![a.clone()]).aplicar(&mut p));
        assert_eq!(propagar_a_instancias(&p, &a).len(), 1);
    }

    #[test]
    fn marco_ida_y_vuelta() {
        let marco = Transformacion {
            posicion: DVec3::new(5.0, -3.0, 2.0),
            rotacion: DQuat::from_rotation_y(0.4),
        };
        let t = Transformacion {
            posicion: DVec3::new(1.0, 2.0, 3.0),
            rotacion: DQuat::from_rotation_x(1.1),
        };
        let vuelta = desde_marco(&marco, &a_marco(&marco, &t));
        assert!((vuelta.posicion - t.posicion).length() < 1e-9);
        assert!(vuelta.rotacion.angle_between(t.rotacion) < 1e-9);
    }
}
