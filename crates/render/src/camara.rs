//! Cámara orbital estilo SketchUp.
//!
//! Convenciones (CLAUDE.md): milímetros, Z hacia arriba, mano derecha. La cámara se describe
//! con un punto de pivote, una distancia y dos ángulos:
//!
//! - `acimut`: ángulo alrededor de Z, medido desde +X hacia +Y, de la dirección *pivote → ojo*.
//! - `elevacion`: ángulo sobre el plano XY de esa misma dirección (90° = mirando desde arriba).
//!
//! Se usa `f32`: alcanza de sobra para la cámara (precisión de micrones a 10 m) y es lo que
//! consume la GPU. El modelo, en `nucleo`, trabaja en `f64`.

use glam::camera::rh::{proj::directx, view::look_to_mat4};
use glam::{Mat4, Quat, Vec2, Vec3};

/// Ángulo de visión vertical en perspectiva (similar al de SketchUp).
pub const FOV_VERTICAL: f32 = 35.0_f32.to_radians();
const DISTANCIA_MINIMA: f32 = 5.0;
const DISTANCIA_MAXIMA: f32 = 500_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proyeccion {
    Perspectiva,
    Ortografica,
}

/// Vistas rápidas, como en SketchUp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vista {
    Frontal,
    Posterior,
    Izquierda,
    Derecha,
    Superior,
    Inferior,
    Isometrica,
}

impl Vista {
    pub const TODAS: [Vista; 7] = [
        Vista::Isometrica,
        Vista::Superior,
        Vista::Frontal,
        Vista::Derecha,
        Vista::Posterior,
        Vista::Izquierda,
        Vista::Inferior,
    ];

    /// (acimut, elevación) en grados de la dirección pivote → ojo.
    fn angulos_grados(self) -> (f32, f32) {
        match self {
            // Frontal: el ojo está en -Y y mira hacia +Y.
            Vista::Frontal => (-90.0, 0.0),
            Vista::Posterior => (90.0, 0.0),
            Vista::Izquierda => (180.0, 0.0),
            Vista::Derecha => (0.0, 0.0),
            // Superior e inferior con acimut -90° para que +X quede a la derecha.
            Vista::Superior => (-90.0, 90.0),
            Vista::Inferior => (-90.0, -90.0),
            // Isométrica verdadera desde (-X, -Y, +Z): elevación = atan(1/√2) ≈ 35,264°.
            Vista::Isometrica => (-135.0, 35.264_39),
        }
    }
}

/// Base ortonormal de la cámara en coordenadas del mundo.
#[derive(Clone, Copy, Debug)]
pub struct Base {
    /// Hacia dónde mira la cámara.
    pub adelante: Vec3,
    /// Derecha de la pantalla.
    pub derecha: Vec3,
    /// Arriba de la pantalla.
    pub arriba: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camara {
    pub pivote: Vec3,
    pub distancia: f32,
    /// Radianes.
    pub acimut: f32,
    /// Radianes, entre -90° y 90°.
    pub elevacion: f32,
    pub proyeccion: Proyeccion,
}

impl Default for Camara {
    fn default() -> Self {
        let mut c = Self {
            pivote: Vec3::ZERO,
            distancia: 3000.0,
            acimut: 0.0,
            elevacion: 0.0,
            proyeccion: Proyeccion::Perspectiva,
        };
        c.poner_vista(Vista::Isometrica);
        c
    }
}

impl Camara {
    /// Dirección unitaria pivote → ojo.
    fn direccion_al_ojo(&self) -> Vec3 {
        let (sa, ca) = self.acimut.sin_cos();
        let (se, ce) = self.elevacion.sin_cos();
        Vec3::new(ce * ca, ce * sa, se)
    }

    pub fn ojo(&self) -> Vec3 {
        self.pivote + self.direccion_al_ojo() * self.distancia
    }

    /// Base de la cámara. La derecha depende solo del acimut, así que la base está bien
    /// definida incluso mirando exactamente desde arriba o desde abajo.
    pub fn base(&self) -> Base {
        let adelante = -self.direccion_al_ojo();
        let (sa, ca) = self.acimut.sin_cos();
        let derecha = Vec3::new(-sa, ca, 0.0);
        let arriba = derecha.cross(adelante).normalize();
        Base {
            adelante,
            derecha,
            arriba,
        }
    }

    /// Alto visible (en mm) en el plano del pivote. En ortográfica es el alto de la vista;
    /// en perspectiva, el alto del cono de visión a la distancia del pivote. Usar la misma
    /// fórmula en las dos hace que alternar entre ellas conserve la escala en el pivote.
    pub fn alto_visible(&self) -> f32 {
        2.0 * self.distancia * (FOV_VERTICAL / 2.0).tan()
    }

    pub fn matriz_vista(&self) -> Mat4 {
        let b = self.base();
        look_to_mat4(self.ojo(), b.adelante, b.arriba)
    }

    /// Proyección con profundidad 0..1 e Y de pantalla hacia arriba: la convención de wgpu,
    /// que en glam 0.34 es el módulo `directx`.
    pub fn matriz_proyeccion(&self, aspecto: f32) -> Mat4 {
        let aspecto = aspecto.max(1e-3);
        let alcance = self.distancia * 50.0 + 50_000.0;
        match self.proyeccion {
            Proyeccion::Perspectiva => {
                let cerca = (self.distancia * 0.002).max(0.5);
                directx::perspective(FOV_VERTICAL, aspecto, cerca, alcance)
            }
            Proyeccion::Ortografica => {
                let alto = self.alto_visible();
                let ancho = alto * aspecto;
                directx::orthographic(
                    -ancho / 2.0,
                    ancho / 2.0,
                    -alto / 2.0,
                    alto / 2.0,
                    -alcance,
                    alcance,
                )
            }
        }
    }

    pub fn matriz_vista_proyeccion(&self, aspecto: f32) -> Mat4 {
        self.matriz_proyeccion(aspecto) * self.matriz_vista()
    }

    /// Rayo que sale de la cámara y pasa por un punto de la pantalla (en coordenadas
    /// normalizadas, -1..1). Devuelve el origen y la dirección (unitaria). En ortográfica
    /// todos los rayos son paralelos y salen desde atrás del plano cercano.
    pub fn rayo(&self, ndc: Vec2, aspecto: f32) -> (Vec3, Vec3) {
        let punto = self.punto_en_plano_del_pivote(ndc, aspecto);
        match self.proyeccion {
            Proyeccion::Perspectiva => {
                let ojo = self.ojo();
                (ojo, (punto - ojo).normalize_or(self.base().adelante))
            }
            Proyeccion::Ortografica => {
                let adelante = self.base().adelante;
                let alcance = self.distancia * 50.0 + 50_000.0;
                (punto - adelante * (self.distancia + alcance), adelante)
            }
        }
    }

    /// Lleva un punto del modelo a la pantalla (coordenadas normalizadas, -1..1). `None`
    /// si queda detrás de la cámara.
    pub fn proyectar(&self, punto: Vec3, aspecto: f32) -> Option<Vec2> {
        let c = self.matriz_vista_proyeccion(aspecto) * punto.extend(1.0);
        (c.w > 1e-6).then(|| Vec2::new(c.x / c.w, c.y / c.w))
    }

    pub fn poner_vista(&mut self, vista: Vista) {
        let (acimut, elevacion) = vista.angulos_grados();
        self.acimut = acimut.to_radians();
        self.elevacion = elevacion.to_radians();
    }

    pub fn alternar_proyeccion(&mut self) {
        self.proyeccion = match self.proyeccion {
            Proyeccion::Perspectiva => Proyeccion::Ortografica,
            Proyeccion::Ortografica => Proyeccion::Perspectiva,
        };
    }

    /// Orbita la cámara alrededor de `centro` (girando primero la elevación y después el
    /// acimut). Los ángulos están en radianes. La elevación se limita a ±90°.
    pub fn orbitar(&mut self, delta_acimut: f32, delta_elevacion: f32, centro: Vec3) {
        let limite = std::f32::consts::FRAC_PI_2;
        let nueva_elevacion = (self.elevacion + delta_elevacion).clamp(-limite, limite);
        let delta_elevacion = nueva_elevacion - self.elevacion;

        // Subir la elevación es girar alrededor del eje "derecha" en sentido negativo.
        let giro_elevacion = Quat::from_axis_angle(self.base().derecha, -delta_elevacion);
        let giro_acimut = Quat::from_rotation_z(delta_acimut);
        let giro = giro_acimut * giro_elevacion;

        self.pivote = centro + giro * (self.pivote - centro);
        self.elevacion = nueva_elevacion;
        self.acimut = normalizar_angulo(self.acimut + delta_acimut);
    }

    /// Desplaza la vista en el plano de la pantalla. `delta_px` es lo que se movió el mouse
    /// (y hacia abajo), y `alto_px` el alto del visor en píxeles: así el punto del pivote
    /// acompaña al cursor.
    pub fn desplazar(&mut self, delta_px: Vec2, alto_px: f32) {
        let mm_por_px = self.alto_visible() / alto_px.max(1.0);
        let b = self.base();
        self.pivote += (-b.derecha * delta_px.x + b.arriba * delta_px.y) * mm_por_px;
    }

    /// Acerca (`factor` < 1) o aleja (`factor` > 1) manteniendo fijo el punto que está bajo
    /// el cursor. `cursor_ndc` va de -1 a 1 en cada eje (y hacia arriba).
    pub fn zoom_hacia(&mut self, factor: f32, cursor_ndc: Vec2, aspecto: f32) {
        let factor_real =
            (self.distancia * factor).clamp(DISTANCIA_MINIMA, DISTANCIA_MAXIMA) / self.distancia;
        let punto = self.punto_en_plano_del_pivote(cursor_ndc, aspecto);
        self.pivote += (punto - self.pivote) * (1.0 - factor_real);
        self.distancia *= factor_real;
    }

    /// Punto del plano que pasa por el pivote (perpendicular a la vista) que se ve en la
    /// posición `ndc` de la pantalla. Vale igual para perspectiva y ortográfica, porque el
    /// alto visible en ese plano es el mismo.
    pub fn punto_en_plano_del_pivote(&self, ndc: Vec2, aspecto: f32) -> Vec3 {
        let alto = self.alto_visible();
        let ancho = alto * aspecto;
        let b = self.base();
        self.pivote + b.derecha * (ndc.x * ancho / 2.0) + b.arriba * (ndc.y * alto / 2.0)
    }

    /// Encuadra una caja (mínimo, máximo) en la vista, sin cambiar la orientación.
    pub fn encuadrar(&mut self, minimo: Vec3, maximo: Vec3, aspecto: f32) {
        let centro = (minimo + maximo) / 2.0;
        let radio = ((maximo - minimo).length() / 2.0).max(10.0);
        let fov_horizontal = 2.0 * ((FOV_VERTICAL / 2.0).tan() * aspecto).atan();
        let fov = FOV_VERTICAL.min(fov_horizontal);
        self.pivote = centro;
        self.distancia =
            (radio * 1.1 / (fov / 2.0).sin()).clamp(DISTANCIA_MINIMA, DISTANCIA_MAXIMA);
    }
}

/// Lleva un ángulo al rango (-π, π].
fn normalizar_angulo(angulo: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let a = angulo.rem_euclid(tau);
    if a > std::f32::consts::PI { a - tau } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASPECTO: f32 = 16.0 / 9.0;

    fn cerca(a: Vec3, b: Vec3, tolerancia: f32) -> bool {
        (a - b).length() <= tolerancia
    }

    /// Proyecta un punto del mundo a coordenadas normalizadas de pantalla (-1..1).
    fn a_pantalla(c: &Camara, punto: Vec3) -> Vec2 {
        let p = c.matriz_vista_proyeccion(ASPECTO).project_point3(punto);
        Vec2::new(p.x, p.y)
    }

    #[test]
    fn cada_vista_mira_hacia_donde_corresponde() {
        let casos = [
            (Vista::Frontal, Vec3::Y),
            (Vista::Posterior, -Vec3::Y),
            (Vista::Izquierda, Vec3::X),
            (Vista::Derecha, -Vec3::X),
            (Vista::Superior, -Vec3::Z),
            (Vista::Inferior, Vec3::Z),
        ];
        let mut c = Camara::default();
        for (vista, adelante) in casos {
            c.poner_vista(vista);
            assert!(
                cerca(c.base().adelante, adelante, 1e-5),
                "{vista:?}: mira hacia {:?}",
                c.base().adelante
            );
        }
    }

    #[test]
    fn en_las_vistas_laterales_z_queda_arriba_y_en_la_superior_x_a_la_derecha() {
        let mut c = Camara::default();
        for vista in [
            Vista::Frontal,
            Vista::Posterior,
            Vista::Izquierda,
            Vista::Derecha,
        ] {
            c.poner_vista(vista);
            assert!(cerca(c.base().arriba, Vec3::Z, 1e-5), "{vista:?}");
        }
        // En la frontal (como en un plano ISO-E), +X va a la derecha.
        c.poner_vista(Vista::Frontal);
        assert!(cerca(c.base().derecha, Vec3::X, 1e-5));
        c.poner_vista(Vista::Superior);
        assert!(cerca(c.base().derecha, Vec3::X, 1e-5));
        assert!(cerca(c.base().arriba, Vec3::Y, 1e-5));
    }

    #[test]
    fn la_isometrica_ve_los_tres_ejes_igual_de_inclinados() {
        // En una isométrica verdadera, los tres ejes forman el mismo ángulo con la vista.
        let mut c = Camara::default();
        c.poner_vista(Vista::Isometrica);
        let a = c.base().adelante;
        let (x, y, z) = (
            a.dot(Vec3::X).abs(),
            a.dot(Vec3::Y).abs(),
            a.dot(Vec3::Z).abs(),
        );
        assert!((x - y).abs() < 1e-4 && (y - z).abs() < 1e-4, "{a:?}");
    }

    #[test]
    fn la_base_es_ortonormal_incluso_mirando_desde_arriba() {
        let mut c = Camara::default();
        c.poner_vista(Vista::Superior);
        let b = c.base();
        assert!(b.adelante.is_finite() && b.derecha.is_finite() && b.arriba.is_finite());
        assert!(b.adelante.dot(b.derecha).abs() < 1e-6);
        assert!(b.adelante.dot(b.arriba).abs() < 1e-6);
        assert!((b.arriba.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn el_zoom_hacia_el_cursor_deja_quieto_el_punto_apuntado() {
        for proyeccion in [Proyeccion::Perspectiva, Proyeccion::Ortografica] {
            let mut c = Camara {
                proyeccion,
                ..Camara::default()
            };
            let cursor = Vec2::new(0.6, -0.3);
            let punto = c.punto_en_plano_del_pivote(cursor, ASPECTO);
            assert!((a_pantalla(&c, punto) - cursor).length() < 1e-4);

            c.zoom_hacia(0.5, cursor, ASPECTO);
            let despues = a_pantalla(&c, punto);
            assert!(
                (despues - cursor).length() < 1e-3,
                "{proyeccion:?}: el punto se movió a {despues:?}"
            );
            assert!((c.distancia - 1500.0).abs() < 1e-2);
        }
    }

    #[test]
    fn el_zoom_respeta_los_limites() {
        let mut c = Camara::default();
        for _ in 0..200 {
            c.zoom_hacia(0.5, Vec2::ZERO, ASPECTO);
        }
        assert!(c.distancia >= DISTANCIA_MINIMA - 1e-3);
        for _ in 0..200 {
            c.zoom_hacia(2.0, Vec2::ZERO, ASPECTO);
        }
        assert!(c.distancia <= DISTANCIA_MAXIMA + 1.0);
    }

    #[test]
    fn alternar_la_proyeccion_conserva_la_escala_en_el_pivote() {
        // Un objeto de 100 mm junto al pivote ocupa lo mismo en perspectiva y en ortográfica.
        let mut c = Camara::default();
        c.poner_vista(Vista::Frontal);
        let borde = c.pivote + c.base().arriba * 100.0;
        let alto_persp = a_pantalla(&c, borde).y - a_pantalla(&c, c.pivote).y;
        c.alternar_proyeccion();
        assert_eq!(c.proyeccion, Proyeccion::Ortografica);
        let alto_orto = a_pantalla(&c, borde).y - a_pantalla(&c, c.pivote).y;
        assert!((alto_persp - alto_orto).abs() < 1e-4);
    }

    #[test]
    fn desplazar_mueve_el_pivote_junto_con_el_cursor() {
        // Si el mouse baja 100 px en un visor de 1000 px de alto, el punto que estaba en el
        // centro tiene que bajar el 10 % del alto visible (0,2 en coordenadas normalizadas).
        let mut c = Camara::default();
        c.poner_vista(Vista::Frontal);
        let punto = c.pivote;
        c.desplazar(Vec2::new(0.0, 100.0), 1000.0);
        let p = a_pantalla(&c, punto);
        assert!(p.x.abs() < 1e-4 && (p.y + 0.2).abs() < 1e-4, "{p:?}");
    }

    #[test]
    fn orbitar_alrededor_del_pivote_no_mueve_el_pivote_y_limita_la_elevacion() {
        let mut c = Camara::default();
        let pivote = c.pivote;
        c.orbitar(0.3, 0.2, pivote);
        assert!(cerca(c.pivote, pivote, 1e-3));
        c.orbitar(0.0, 10.0, pivote);
        assert!((c.elevacion - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn orbitar_alrededor_de_otro_punto_lo_deja_en_el_mismo_lugar_de_la_pantalla() {
        // Es lo que hace SketchUp: el punto alrededor del que se gira no se mueve.
        let mut c = Camara::default();
        let centro = Vec3::new(400.0, -200.0, 150.0);
        let antes = a_pantalla(&c, centro);
        c.orbitar(0.4, -0.15, centro);
        let despues = a_pantalla(&c, centro);
        assert!((antes - despues).length() < 1e-3, "{antes:?} → {despues:?}");
    }

    #[test]
    fn el_rayo_pasa_por_el_punto_que_se_ve_en_esa_posicion_de_pantalla() {
        for proyeccion in [Proyeccion::Perspectiva, Proyeccion::Ortografica] {
            let mut c = Camara {
                proyeccion,
                ..Camara::default()
            };
            c.pivote = Vec3::new(200.0, -100.0, 50.0);
            let punto = Vec3::new(350.0, 80.0, 120.0);
            let ndc = c
                .proyectar(punto, ASPECTO)
                .unwrap_or_else(|| panic!("está adelante"));
            assert!(cerca(
                Vec3::from((ndc, 0.0)),
                Vec3::from((a_pantalla(&c, punto), 0.0)),
                1e-5
            ));
            let (origen, dir) = c.rayo(ndc, ASPECTO);
            // Distancia del punto a la recta del rayo.
            let v = punto - origen;
            let dist = (v - dir * v.dot(dir)).length();
            assert!(dist < 0.05, "{proyeccion:?}: {dist}");
            assert!(v.dot(dir) > 0.0, "el punto está adelante del origen");
        }
    }

    #[test]
    fn un_punto_detras_de_la_camara_no_se_proyecta() {
        let c = Camara::default();
        let detras = c.ojo() - c.base().adelante * 100.0;
        assert_eq!(c.proyectar(detras, ASPECTO), None);
    }

    #[test]
    fn encuadrar_deja_la_caja_entera_a_la_vista() {
        let mut c = Camara::default();
        let (min, max) = (
            Vec3::new(-300.0, -200.0, 0.0),
            Vec3::new(900.0, 400.0, 750.0),
        );
        c.encuadrar(min, max, ASPECTO);
        for x in [min.x, max.x] {
            for y in [min.y, max.y] {
                for z in [min.z, max.z] {
                    let p = a_pantalla(&c, Vec3::new(x, y, z));
                    assert!(p.x.abs() <= 1.0 && p.y.abs() <= 1.0, "esquina fuera: {p:?}");
                }
            }
        }
    }
}
