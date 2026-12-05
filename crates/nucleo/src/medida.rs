//! Lectura de lo que se escribe en la caja de medidas, y formato de números.
//!
//! En Argentina la coma es el separador decimal, así que varios valores se separan con
//! punto y coma (como SketchUp con coma decimal) o con una "x": `600;400`, `600 x 400`.
//! Se aceptan unidades: `mm` (por defecto), `cm`, `m` y pulgadas (`"` o `pulg`).

/// Lo que el usuario escribió en la caja de medidas.
#[derive(Clone, Debug, PartialEq)]
pub enum Entrada {
    /// Uno o más valores en mm.
    Valores(Vec<f64>),
    /// `x4`: repetir la copia 4 veces (arreglo).
    Multiplicar(u32),
    /// `/4`: repartir 4 copias en la distancia.
    Dividir(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorEntrada {
    Vacia,
    /// Un pedazo que no es un número; lleva el texto para mostrarlo.
    NoEsNumero(String),
    UnidadDesconocida(String),
    CantidadInvalida,
}

const MM_POR_PULGADA: f64 = 25.4;

/// Lee el texto de la caja de medidas.
pub fn leer(texto: &str) -> Result<Entrada, ErrorEntrada> {
    let t = texto.trim();
    if t.is_empty() {
        return Err(ErrorEntrada::Vacia);
    }
    if let Some(resto) = t.strip_prefix(['x', 'X', '*']) {
        return leer_cantidad(resto).map(Entrada::Multiplicar);
    }
    if let Some(resto) = t.strip_prefix('/') {
        return leer_cantidad(resto).map(Entrada::Dividir);
    }
    let valores = t
        .split([';', 'x', 'X', '*'])
        .map(leer_valor)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Entrada::Valores(valores))
}

fn leer_cantidad(texto: &str) -> Result<u32, ErrorEntrada> {
    match texto.trim().parse::<u32>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err(ErrorEntrada::CantidadInvalida),
    }
}

/// Un valor con unidad opcional, en mm. Un pedazo vacío (por ejemplo `;400`) es un error.
fn leer_valor(texto: &str) -> Result<f64, ErrorEntrada> {
    let t = texto.trim();
    if t.is_empty() {
        return Err(ErrorEntrada::Vacia);
    }
    let fin_numero = t
        .char_indices()
        .find(|(i, c)| {
            !(c.is_ascii_digit() || *c == ',' || *c == '.' || (*i == 0 && (*c == '-' || *c == '+')))
        })
        .map_or(t.len(), |(i, _)| i);
    let (numero, unidad) = t.split_at(fin_numero);
    let numero = numero.replace(',', ".");
    let valor: f64 = numero
        .parse()
        .ok()
        .filter(|v: &f64| v.is_finite())
        .ok_or_else(|| ErrorEntrada::NoEsNumero(t.to_owned()))?;
    let factor = match unidad.trim().to_lowercase().as_str() {
        "" | "mm" => 1.0,
        "cm" => 10.0,
        "m" => 1000.0,
        "\"" | "pulg" | "in" => MM_POR_PULGADA,
        otra => return Err(ErrorEntrada::UnidadDesconocida(otra.to_owned())),
    };
    Ok(valor * factor)
}

/// Un número con coma decimal y hasta `decimales` decimales, sin ceros de más:
/// 600 → "600", 18,5 → "18,5", 0,333… → "0,33" (con 2 decimales).
pub fn formatear(valor: f64, decimales: usize) -> String {
    let texto = format!("{valor:.decimales$}");
    let texto = if texto.contains('.') {
        texto.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        texto
    };
    let texto = if texto == "-0" { "0".to_owned() } else { texto };
    texto.replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valores(t: &str) -> Vec<f64> {
        match leer(t) {
            Ok(Entrada::Valores(v)) => v,
            otro => panic!("{t}: {otro:?}"),
        }
    }

    #[test]
    fn un_valor_en_mm() {
        assert_eq!(valores("18"), vec![18.0]);
        assert_eq!(valores(" 600 "), vec![600.0]);
        assert_eq!(valores("-250"), vec![-250.0]);
    }

    #[test]
    fn coma_y_punto_decimal() {
        assert_eq!(valores("18,5"), vec![18.5]);
        assert_eq!(valores("18.5"), vec![18.5]);
    }

    #[test]
    fn varios_valores() {
        assert_eq!(valores("600;400"), vec![600.0, 400.0]);
        assert_eq!(valores("600 x 400"), vec![600.0, 400.0]);
        assert_eq!(valores("600;400;18"), vec![600.0, 400.0, 18.0]);
        assert_eq!(valores("1,5;0,5"), vec![1.5, 0.5]);
    }

    #[test]
    fn unidades() {
        assert_eq!(valores("60cm"), vec![600.0]);
        assert_eq!(valores("1,2 m"), vec![1200.0]);
        assert!(
            leer("3/4\"").is_err(),
            "las fracciones no se aceptan todavía"
        );
    }

    #[test]
    fn pulgadas() {
        // 1" = 25,4 mm (definición exacta).
        assert_eq!(valores("1\""), vec![25.4]);
        assert_eq!(valores("2 pulg"), vec![50.8]);
    }

    #[test]
    fn arreglos() {
        assert_eq!(leer("x4"), Ok(Entrada::Multiplicar(4)));
        assert_eq!(leer("*3"), Ok(Entrada::Multiplicar(3)));
        assert_eq!(leer("/4"), Ok(Entrada::Dividir(4)));
        assert_eq!(leer("x0"), Err(ErrorEntrada::CantidadInvalida));
        assert_eq!(leer("/a"), Err(ErrorEntrada::CantidadInvalida));
    }

    #[test]
    fn errores() {
        assert_eq!(leer(""), Err(ErrorEntrada::Vacia));
        assert_eq!(leer("600;"), Err(ErrorEntrada::Vacia));
        assert_eq!(leer("abc"), Err(ErrorEntrada::NoEsNumero("abc".into())));
        assert_eq!(
            leer("12km"),
            Err(ErrorEntrada::UnidadDesconocida("km".into()))
        );
    }

    #[test]
    fn formato_con_coma() {
        assert_eq!(formatear(600.0, 1), "600");
        assert_eq!(formatear(18.5, 1), "18,5");
        assert_eq!(formatear(1.0 / 3.0, 2), "0,33");
        assert_eq!(formatear(-0.0001, 1), "0");
        assert_eq!(formatear(1200.0, 0), "1200");
    }
}
