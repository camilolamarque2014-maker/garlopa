//! Biblioteca de piezas y muebles propios: armar un elemento con lo elegido y meter uno en
//! el proyecto (la lógica está en `nucleo::biblioteca`; el disco, en `crate::biblioteca`).

use nucleo::Proyecto;
use nucleo::biblioteca;

use super::Documento;
use crate::cadenas as t;

impl Documento {
    /// Un nombre para guardar lo elegido: el del grupo si es un grupo entero, si no uno
    /// genérico.
    pub fn nombre_para_biblioteca(&self) -> String {
        let elegidas = self.seleccion();
        self.proyecto
            .grupos
            .values()
            .find(|g| {
                g.piezas.len() == elegidas.len() && g.piezas.iter().all(|id| elegidas.contains(id))
            })
            .map_or_else(
                || t::BIBLIOTECA_NOMBRE_GENERICO.to_owned(),
                |g| g.nombre.clone(),
            )
    }

    /// Lo elegido, listo para guardar en la biblioteca. `None` si no hay nada elegido.
    pub fn elemento_de_biblioteca(&self, nombre: &str) -> Option<Proyecto> {
        let ids: Vec<_> = self.seleccion().iter().copied().collect();
        biblioteca::extraer(&self.proyecto, &ids, nombre)
    }

    /// Mete el elemento en el proyecto, al costado de lo que hay, en un solo paso de
    /// deshacer. Queda elegido.
    pub fn insertar_de_biblioteca(&mut self, item: &Proyecto) {
        if item.piezas.is_empty() {
            self.avisar_error(t::ERROR_BIBLIOTECA_VACIO.to_owned());
            return;
        }
        let origen = self.lugar_para_mueble();
        let (lote, ids) = biblioteca::insertar(item, &mut self.proyecto, origen);
        if self.ejecutar(lote, t::ACCION_INSERTAR_BIBLIOTECA) {
            self.seleccionar(ids, false);
            self.avisar(t::mensaje_biblioteca_insertado(&item.nombre));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo::Catalogo;

    /// Del bajo mesada de plantilla sale un elemento con todo; insertarlo en otro proyecto
    /// trae las mismas piezas, uniones y tiradores, sin avisos, y se deshace de una vez.
    #[test]
    fn guardar_e_insertar_un_bajo_mesada() {
        let catalogo = Catalogo::incluido().unwrap_or_else(|e| panic!("{e}"));
        let mut origen = Documento::new(catalogo.clone());
        origen.herrajes =
            nucleo::herrajes::DatosHerrajes::incluidos().unwrap_or_else(|e| panic!("{e}"));
        let plantilla = nucleo::plantillas::incluidas()
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .find(|p| p.id == "bajo_mesada")
            .unwrap_or_else(|| panic!("falta el bajo mesada"));
        origen
            .insertar_plantilla(
                &plantilla,
                &plantilla.valores_por_defecto(),
                &nucleo::IdMaterial::from("melamina"),
            )
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(origen.nombre_para_biblioteca(), plantilla.nombre);
        let item = origen
            .elemento_de_biblioteca("Mi bajo mesada")
            .unwrap_or_else(|| panic!("hay piezas elegidas"));

        let mut destino = Documento::new(catalogo);
        destino.herrajes = origen.herrajes.clone();
        destino.insertar_de_biblioteca(&item);
        let (a, b) = (&origen.proyecto, &destino.proyecto);
        assert_eq!(a.piezas.len(), b.piezas.len());
        assert_eq!(a.uniones.len(), b.uniones.len());
        assert_eq!(a.tiradores.len(), b.tiradores.len());
        assert_eq!(b.grupos.len(), 1);
        destino.actualizar_avisos();
        assert!(destino.avisos().is_empty(), "{:#?}", destino.avisos());
        destino.deshacer();
        assert!(destino.proyecto.piezas.is_empty());
    }
}
