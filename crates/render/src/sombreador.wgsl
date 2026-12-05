// Sombreadores del modo técnico: caras con color plano y una luz suave, líneas de un píxel
// (aristas, ejes) y la grilla del piso, que se desvanece con la distancia.
//
// Los colores llegan ya en espacio sRGB (como los usa egui) y se escriben tal cual en la
// textura Rgba8Unorm que egui muestra en el visor.

struct Globales {
    vista_proyeccion: mat4x4<f32>,
    // xyz: dirección hacia la luz (normalizada). w: sin uso.
    luz: vec4<f32>,
    // xy: centro de la grilla. z: radio donde empieza a desvanecerse. w: radio donde desaparece.
    grilla: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globales;

// --- Caras ---

struct EntradaCara {
    @location(0) posicion: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};

struct SalidaCara {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_cara(v: EntradaCara) -> SalidaCara {
    var s: SalidaCara;
    s.clip = g.vista_proyeccion * vec4<f32>(v.posicion, 1.0);
    s.normal = v.normal;
    s.color = v.color;
    return s;
}

@fragment
fn fs_cara(s: SalidaCara) -> @location(0) vec4<f32> {
    // Luz ambiente alta y una difusa suave: las caras se distinguen sin parecer "plástico".
    let difusa = max(dot(normalize(s.normal), g.luz.xyz), 0.0);
    let brillo = 0.62 + 0.38 * difusa;
    return vec4<f32>(s.color.rgb * brillo, s.color.a);
}

// --- Líneas ---

struct EntradaLinea {
    @location(0) posicion: vec3<f32>,
    @location(1) color: vec4<f32>,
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
    s.color = v.color;
    s.mundo = v.posicion;
    return s;
}

@fragment
fn fs_linea(s: SalidaLinea) -> @location(0) vec4<f32> {
    return s.color;
}

@fragment
fn fs_grilla(s: SalidaLinea) -> @location(0) vec4<f32> {
    let d = distance(s.mundo.xy, g.grilla.xy);
    let opacidad = 1.0 - smoothstep(g.grilla.z, g.grilla.w, d);
    return vec4<f32>(s.color.rgb, s.color.a * opacidad);
}
