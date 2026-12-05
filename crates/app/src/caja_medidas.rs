//! Caja de medidas, como el VCB de SketchUp: mientras se usa una herramienta, se escribe un
//! número (sin hacer clic en ningún lado) y Enter lo aplica.
//!
//! Para no pelearse con los atajos de una letra: el texto empieza solo con un número, un
//! signo, una coma o punto, una `x`, `*` o `/`. Una vez empezado, todo lo que se escribe
//! va a la caja (así se pueden escribir unidades como `cm`), hasta Enter o Esc.

/// Qué pasó con el teclado en este cuadro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventoCaja {
    Nada,
    /// Enter con texto: hay que aplicarlo.
    Aplicar(String),
    /// Esc con la caja vacía: la herramienta tiene que cancelar.
    Cancelar,
}

#[derive(Default)]
pub struct CajaMedidas {
    texto: String,
}

impl CajaMedidas {
    pub fn texto(&self) -> &str {
        &self.texto
    }

    /// Si se está escribiendo: mientras tanto no corren los atajos de una letra.
    pub fn escribiendo(&self) -> bool {
        !self.texto.is_empty()
    }

    pub fn limpiar(&mut self) {
        self.texto.clear();
    }

    /// Lee el teclado. Consume solo lo que usa.
    pub fn leer_teclado(&mut self, ctx: &egui::Context) -> EventoCaja {
        let mut evento = EventoCaja::Nada;
        ctx.input_mut(|i| {
            let mut usados = Vec::new();
            for (n, e) in i.events.iter().enumerate() {
                match e {
                    egui::Event::Text(texto) => {
                        for c in texto.chars() {
                            if self.acepta(c) {
                                self.texto.push(c);
                                usados.push(n);
                            }
                        }
                    }
                    egui::Event::Key {
                        key, pressed: true, ..
                    } if self.escribiendo() => match key {
                        egui::Key::Backspace => {
                            self.texto.pop();
                            usados.push(n);
                        }
                        egui::Key::Enter => {
                            evento = EventoCaja::Aplicar(std::mem::take(&mut self.texto));
                            usados.push(n);
                        }
                        egui::Key::Escape => {
                            self.texto.clear();
                            usados.push(n);
                        }
                        // Mientras se escribe, ninguna tecla dispara atajos.
                        _ => usados.push(n),
                    },
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        pressed: true,
                        ..
                    } => {
                        evento = EventoCaja::Cancelar;
                        usados.push(n);
                    }
                    _ => {}
                }
            }
            usados.dedup();
            for n in usados.into_iter().rev() {
                i.events.remove(n);
            }
        });
        evento
    }

    fn acepta(&self, c: char) -> bool {
        if c.is_control() {
            return false;
        }
        if self.escribiendo() {
            return true;
        }
        c.is_ascii_digit() || matches!(c, '-' | '+' | ',' | '.' | 'x' | 'X' | '*' | '/')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_empieza_con_numeros_o_simbolos() {
        let caja = CajaMedidas::default();
        assert!(caja.acepta('6'));
        assert!(caja.acepta('-'));
        assert!(caja.acepta('x'));
        assert!(!caja.acepta('p'), "la P es el atajo de Pieza nueva");
        assert!(
            !caja.acepta(' '),
            "la barra espaciadora es el atajo de Seleccionar"
        );
    }

    #[test]
    fn una_vez_empezada_acepta_unidades_y_espacios() {
        let caja = CajaMedidas { texto: "60".into() };
        assert!(caja.acepta('c'));
        assert!(caja.acepta(' '));
        assert!(!caja.acepta('\n'));
    }
}
