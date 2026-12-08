// Sombreadores del visor.
//
// Modo técnico: caras con color plano y una luz suave, líneas de un píxel (aristas, ejes) y
// la grilla del piso, que se desvanece con la distancia.
//
// Modo realista: la misma geometría, con la veta de cada madera dibujada por el sombreador
// (anillos alrededor de un eje paralelo a la veta, deformados con ruido según la figura),
// luz de un sol fijo con sombra (mapa de sombras), cielo y un brillo suave.
//
// Los colores llegan ya en espacio sRGB (como los usa egui) y se escriben tal cual en la
// textura Rgba8Unorm que egui muestra en el visor. Para iluminar en el modo realista se
// pasan a lineal y se vuelven a sRGB al final.
//
// Las piezas no traen su color en los vértices sino su número: el color sale de la tabla
// (una textura con dos texeles por pieza, cara y arista). El número 0 es "sin pieza": el
// vértice usa su propio color (herrajes, ejes, grilla, vistas previas).

struct Globales {
    vista_proyeccion: mat4x4<f32>,
    // Del mundo al mapa de sombras (proyección ortográfica desde el sol).
    sombra_vp: mat4x4<f32>,
    // xyz: dirección hacia la luz del modo técnico (sigue a la cámara). w: sin uso.
    luz: vec4<f32>,
    // xy: centro de la grilla. z: radio donde empieza a desvanecerse. w: radio donde desaparece.
    grilla: vec4<f32>,
    // xyz: posición del ojo (mm). w: sin uso.
    ojo: vec4<f32>,
    // xyz: dirección hacia el sol del modo realista (fija en el mundo). w: sin uso.
    sol: vec4<f32>,
    // x: 1 = realista. y: 1 = con sombras. z: 1 / lado del mapa de sombras. w: 1 = suavizado
    // de sombras (PCF 3 × 3).
    modo: vec4<f32>,
    // xy: centro del piso con sombra. z: radio donde empieza a desvanecerse. w: radio final.
    piso: vec4<f32>,
    // Plano de sección: se descarta lo que cumple dot(xyz, punto) > w. Sin sección,
    // (0, 0, 0, 1): no se descarta nada.
    seccion: vec4<f32>,
    // Color (sRGB) del interior que deja ver el corte, rayado.
    color_seccion: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globales;
@group(0) @binding(1) var tabla: texture_2d<f32>;
@group(0) @binding(2) var mapa_sombras: texture_depth_2d;
@group(0) @binding(3) var muestreo_sombras: sampler_comparison;

// Tiene que coincidir con ANCHO_TABLA en renderer.rs.
const ANCHO_TABLA: u32 = 1024u;

// Color de un vértice: el de la tabla (k = 0 cara, k = 1 arista) o el propio.
fn color_de(pieza: u32, k: u32, propio: vec4<f32>) -> vec4<f32> {
    if pieza == 0u {
        return propio;
    }
    let i = pieza * 2u + k;
    return textureLoad(tabla, vec2<i32>(i32(i % ANCHO_TABLA), i32(i / ANCHO_TABLA)), 0);
}

// --- Color: sRGB y lineal ---

fn a_lineal(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn a_srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
}

// --- Ruido (valor, 3D) para la veta ---

fn azar(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yxz + 33.33);
    return fract((r.x + r.y) * r.z);
}

fn ruido(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(
        mix(azar(i), azar(i + vec3<f32>(1.0, 0.0, 0.0)), u.x),
        mix(azar(i + vec3<f32>(0.0, 1.0, 0.0)), azar(i + vec3<f32>(1.0, 1.0, 0.0)), u.x),
        u.y,
    );
    let b = mix(
        mix(azar(i + vec3<f32>(0.0, 0.0, 1.0)), azar(i + vec3<f32>(1.0, 0.0, 1.0)), u.x),
        mix(azar(i + vec3<f32>(0.0, 1.0, 1.0)), azar(i + vec3<f32>(1.0, 1.0, 1.0)), u.x),
        u.y,
    );
    return mix(a, b, u.z);
}

// Ruido de dos octavas, centrado en 0 (más o menos entre -1 y 1).
fn ruido2(p: vec3<f32>) -> f32 {
    return (ruido(p) + 0.5 * ruido(p * 2.03 + 17.0)) / 1.5 * 2.0 - 1.0;
}

// Cuánto de color de veta lleva un punto de la pieza (0 = madera clara, 1 = veta).
//
// La pieza sale de un tronco: los anillos son cilindros alrededor de un eje paralelo a la
// veta, que queda lejos de la pieza (por eso en las caras anchas se ven líneas casi rectas
// y en las testas, arcos). `veta` viene empaquetada como en `escena::Veta::empaquetar`.
fn dibujo_veta(local: vec3<f32>, veta: u32) -> f32 {
    let escala = f32(veta & 0xFFu) / 10.0;
    let a_lo_ancho = ((veta >> 8u) & 0xFFu) == 1u;
    let figura = (veta >> 16u) & 0xFFu;
    let semilla = f32((veta >> 24u) & 0xFFu);

    // a: a lo largo de la veta. (u, v): el corte del tronco (v es el espesor).
    var a = local.x;
    var u = local.y;
    if a_lo_ancho {
        a = local.y;
        u = local.x;
    }
    let v = local.z;
    // El centro del tronco, distinto en cada pieza.
    let centro = vec2<f32>(
        (azar(vec3<f32>(semilla, 1.0, 7.0)) - 0.5) * 300.0,
        -120.0 - azar(vec3<f32>(semilla, 5.0, 3.0)) * 250.0,
    );
    let p_ruido = vec3<f32>(a * 0.002, u * 0.02, v * 0.02) + semilla * 3.1;
    var r = distance(vec2<f32>(u, v), centro);
    // Los anillos no son perfectos: se deforman un poco y despacio a lo largo de la veta
    // (menos que la separación entre anillos, para que no queden «curvas de nivel»).
    r = r + ruido2(p_ruido) * escala * 0.35 + ruido2(vec3<f32>(a * 0.0008, u * 0.002, semilla)) * escala * 0.9;
    if figura == 1u {
        // Entrelazada: la fibra cambia de dirección en bandas (reflejos en cinta).
        r = r + sin(u * 0.06 + ruido2(p_ruido) * 1.5) * escala * 0.5;
    } else if figura == 2u {
        // Ondulada: los anillos ondulan a lo largo de la veta.
        r = r + sin(a * 0.03 + semilla) * escala * 0.8;
    }
    let anillo = fract(r / max(escala, 0.1));
    // Madera de verano (oscura) al final de cada anillo, con el borde suave.
    var t = smoothstep(0.62, 0.86, anillo) * (1.0 - smoothstep(0.93, 1.0, anillo)) * 0.85;
    // Poros: rayitas finas a lo largo de la veta.
    let poros = ruido(vec3<f32>(a * 0.05, u * 1.3, v * 1.3) + semilla);
    t = t + smoothstep(0.75, 0.95, poros) * 0.25;
    if figura == 3u {
        // Jaspeada: manchas irregulares.
        t = t + smoothstep(0.55, 0.8, ruido(vec3<f32>(a * 0.02, u * 0.12, v * 0.12) + semilla)) * 0.45;
    }
    // Variación lenta de tono a lo largo de la tabla.
    t = t + ruido2(vec3<f32>(a * 0.002, u * 0.004, semilla)) * 0.12;
    return clamp(t, 0.0, 1.0);
}

// --- Sombras ---

// 1 = al sol, 0 = en sombra.
fn luz_del_sol(mundo: vec3<f32>, normal: vec3<f32>) -> f32 {
    if g.modo.y < 0.5 {
        return 1.0;
    }
    // Empuja el punto un poco hacia afuera para que la cara no se haga sombra a sí misma.
    let empujado = mundo + normal * 1.5;
    let p = g.sombra_vp * vec4<f32>(empujado, 1.0);
    let ndc = p.xyz / p.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || ndc.z > 1.0 {
        return 1.0;
    }
    let profundidad = ndc.z - 0.0015;
    if g.modo.w < 0.5 {
        return textureSampleCompareLevel(mapa_sombras, muestreo_sombras, uv, profundidad);
    }
    var suma = 0.0;
    for (var x = -1; x <= 1; x = x + 1) {
        for (var y = -1; y <= 1; y = y + 1) {
            let d = vec2<f32>(f32(x), f32(y)) * g.modo.z;
            suma = suma + textureSampleCompareLevel(mapa_sombras, muestreo_sombras, uv + d, profundidad);
        }
    }
    return suma / 9.0;
}

// Luz del modo realista sobre un color (sRGB). `brillo`: cuánto reflejo especular tiene
// (barniz suave para la madera, más para el metal).
fn iluminar(base_srgb: vec3<f32>, normal_in: vec3<f32>, mundo: vec3<f32>, brillo: f32) -> vec3<f32> {
    let base = a_lineal(base_srgb);
    let n = normalize(normal_in);
    let l = normalize(g.sol.xyz);
    let ver = normalize(g.ojo.xyz - mundo);
    let sol = luz_del_sol(mundo, n);
    let difusa = max(dot(n, l), 0.0) * sol;
    // Cielo: más claro desde arriba, un poco del piso desde abajo.
    let cielo = mix(0.24, 0.42, n.z * 0.5 + 0.5);
    let h = normalize(l + ver);
    let especular = pow(max(dot(n, h), 0.0), 48.0) * brillo * sol;
    let color = base * (cielo + difusa * 0.7) + vec3<f32>(especular);
    return a_srgb(color);
}

// --- Plano de sección ---

fn cortado(mundo: vec3<f32>) -> bool {
    return dot(g.seccion.xyz, mundo) > g.seccion.w;
}

// El interior de una pieza cortada (sus caras de atrás, que se ven por el corte): rayas a
// 45° en la pantalla, como el rayado de un corte en un plano.
fn rayado(pantalla: vec2<f32>) -> vec4<f32> {
    let raya = fract((pantalla.x + pantalla.y) / 9.0) < 0.35;
    let c = g.color_seccion.rgb;
    return vec4<f32>(select(c, c * 0.55, raya), 1.0);
}

// --- Caras ---

struct EntradaCara {
    @location(0) posicion: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) pieza: u32,
    @location(4) local: vec3<f32>,
    @location(5) veta: u32,
    @location(6) tono: u32,
};

struct SalidaCara {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) mundo: vec3<f32>,
    @location(3) local: vec3<f32>,
    @location(4) @interpolate(flat) veta: u32,
    @location(5) @interpolate(flat) tono: u32,
    @location(6) @interpolate(flat) es_pieza: u32,
};

@vertex
fn vs_cara(v: EntradaCara) -> SalidaCara {
    var s: SalidaCara;
    s.clip = g.vista_proyeccion * vec4<f32>(v.posicion, 1.0);
    s.normal = v.normal;
    s.color = color_de(v.pieza, 0u, v.color);
    s.mundo = v.posicion;
    s.local = v.local;
    s.veta = v.veta;
    s.tono = v.tono;
    s.es_pieza = select(0u, 1u, v.pieza != 0u || v.veta != 0u);
    return s;
}

@fragment
fn fs_cara(s: SalidaCara) -> @location(0) vec4<f32> {
    return color_cara(s);
}

// Las piezas con el plano de sección: lo de un lado no se dibuja y, por el corte, el
// interior se ve rayado (sin descartar las caras de atrás).
@fragment
fn fs_cara_cortada(s: SalidaCara, @builtin(front_facing) de_frente: bool) -> @location(0) vec4<f32> {
    if cortado(s.mundo) {
        discard;
    }
    if !de_frente {
        return rayado(s.clip.xy);
    }
    return color_cara(s);
}

fn color_cara(s: SalidaCara) -> vec4<f32> {
    if g.modo.x < 0.5 {
        // Técnico: luz ambiente alta y una difusa suave; las caras se distinguen sin parecer
        // "plástico".
        let difusa = max(dot(normalize(s.normal), g.luz.xyz), 0.0);
        let brillo = 0.62 + 0.38 * difusa;
        return vec4<f32>(s.color.rgb * brillo, s.color.a);
    }
    var base = s.color.rgb;
    if s.veta != 0u {
        let tono = unpack4x8unorm(s.tono).rgb;
        let t = dibujo_veta(s.local, s.veta);
        base = base * mix(vec3<f32>(1.0), tono, t);
    }
    // La madera con un barniz suave; los herrajes (metal) brillan más.
    let brillo = select(0.35, 0.08, s.es_pieza == 1u);
    return vec4<f32>(iluminar(base, s.normal, s.mundo, brillo), s.color.a);
}

// Solo profundidad, desde el sol (mapa de sombras). Lo que saca el plano de sección no
// hace sombra.
struct SalidaSombra {
    @builtin(position) clip: vec4<f32>,
    @location(0) mundo: vec3<f32>,
};

@vertex
fn vs_sombra(v: EntradaCara) -> SalidaSombra {
    var s: SalidaSombra;
    s.clip = g.sombra_vp * vec4<f32>(v.posicion, 1.0);
    s.mundo = v.posicion;
    return s;
}

@fragment
fn fs_sombra(s: SalidaSombra) {
    if cortado(s.mundo) {
        discard;
    }
}

// --- Líneas ---

struct EntradaLinea {
    @location(0) posicion: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) pieza: u32,
};

struct SalidaLinea {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) mundo: vec3<f32>,
};

@vertex
fn vs_linea(v: EntradaLinea) -> SalidaLinea {
    var s: SalidaLinea;
    s.clip = g.vista_proyeccion * vec4<f32>(v.posicion, 1.0);
    s.color = color_de(v.pieza, 1u, v.color);
    s.mundo = v.posicion;
    return s;
}

@fragment
fn fs_linea(s: SalidaLinea) -> @location(0) vec4<f32> {
    return s.color;
}

@fragment
fn fs_linea_cortada(s: SalidaLinea) -> @location(0) vec4<f32> {
    if cortado(s.mundo) {
        discard;
    }
    return s.color;
}

@fragment
fn fs_grilla(s: SalidaLinea) -> @location(0) vec4<f32> {
    let d = distance(s.mundo.xy, g.grilla.xy);
    let opacidad = 1.0 - smoothstep(g.grilla.z, g.grilla.w, d);
    return vec4<f32>(s.color.rgb, s.color.a * opacidad);
}

// El piso del modo realista: transparente, solo oscurece donde cae la sombra del mueble.
@fragment
fn fs_piso(s: SalidaLinea) -> @location(0) vec4<f32> {
    let sol = luz_del_sol(s.mundo, vec3<f32>(0.0, 0.0, 1.0));
    let d = distance(s.mundo.xy, g.piso.xy);
    let opacidad = (1.0 - sol) * 0.4 * (1.0 - smoothstep(g.piso.z, g.piso.w, d));
    return vec4<f32>(0.0, 0.0, 0.0, opacidad);
}
