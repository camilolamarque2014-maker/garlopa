"""Arma en Blender la escena que exportó Garlopa y, si se pide, la renderiza con Cycles.

Uso:
- Para renderizar sin abrir la ventana (así lo usa Garlopa):
    blender --background --python garlopa_blender.py -- escena.json render imagen.png
- Para abrirla y retocarla: en Blender, Scripting -> Abrir -> este archivo -> Ejecutar.
  Busca "escena.json" en la misma carpeta.

Los materiales de madera repiten con nodos el dibujo del modo realista de Garlopa
(crates/render/src/sombreador.wgsl, `dibujo_veta`): anillos de un tronco cuyo eje corre
paralelo a la veta, deformados con ruido según la figura, poros y una variación lenta de
tono. Las coordenadas son las del objeto, en mm (X largo, Y ancho, Z espesor de la pieza).

Anda con Blender 3.6 o más nuevo. Imprime líneas "GARLOPA ..." para que Garlopa siga el
avance.
"""

import json
import math
import os
import sys

import bpy
from mathutils import Matrix, Quaternion, Vector


def avisar(*partes):
    print("GARLOPA", *partes, flush=True)


def avisar_estado(texto, *_):
    """El estado del render (por ejemplo «Sample 12/128»), para la barra de Garlopa."""
    avisar("ESTADO", texto)


# --- Argumentos ---


def argumentos():
    """(ruta de escena.json, acción, salida). La acción es "render" o "abrir"."""
    extra = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if extra:
        escena = extra[0]
    else:
        escena = os.path.join(carpeta_del_script(), "escena.json")
    accion = extra[1] if len(extra) > 1 else "abrir"
    salida = extra[2] if len(extra) > 2 else None
    return escena, accion, salida


def carpeta_del_script():
    # Corriendo desde el editor de textos de Blender, __file__ puede no ser el archivo.
    for texto in bpy.data.texts:
        if texto.name.startswith("garlopa_blender") and texto.filepath:
            return os.path.dirname(bpy.path.abspath(texto.filepath))
    try:
        return os.path.dirname(os.path.abspath(__file__))
    except NameError:
        return os.getcwd()


# --- Colores ---

# Cuánto más fuerte que en el modo realista se marca la veta: con la luz de Cycles los
# contrastes chicos se pierden.
CONTRASTE_VETA = 1.6


def lineal(c):
    """Un canal sRGB (0..255) en lineal, como lo usa Blender."""
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rgba(color):
    return (lineal(color[0]), lineal(color[1]), lineal(color[2]), 1.0)


def rgb(color):
    return Vector((lineal(color[0]), lineal(color[1]), lineal(color[2])))


# --- Nodos ---


class Nodos:
    """Ayuda para armar un árbol de nodos de material."""

    def __init__(self, material):
        material.use_nodes = True
        self.arbol = material.node_tree
        self.arbol.nodes.clear()
        self.x = 0

    def nodo(self, tipo, **propiedades):
        n = self.arbol.nodes.new(tipo)
        n.location = (self.x, 0)
        self.x += 40
        for k, v in propiedades.items():
            setattr(n, k, v)
        return n

    def unir(self, salida, entrada):
        self.arbol.links.new(salida, entrada)

    def mate(self, operacion, a, b=None, c=None):
        """Un nodo Math. `a`, `b`, `c`: un socket o un número."""
        n = self.nodo("ShaderNodeMath", operation=operacion)
        for i, valor in enumerate((a, b, c)):
            if valor is None:
                continue
            if isinstance(valor, (int, float)):
                n.inputs[i].default_value = valor
            else:
                self.unir(valor, n.inputs[i])
        return n.outputs[0]

    def ruido(self, a, u, v, escalas, desplazamiento):
        """Ruido 0..1 en (a*ea, u*eu, v*ev) + desplazamiento."""
        punto = self.nodo("ShaderNodeCombineXYZ")
        for i, (eje, escala) in enumerate(zip((a, u, v), escalas)):
            self.unir(self.mate("MULTIPLY_ADD", eje, escala, desplazamiento), punto.inputs[i])
        n = self.nodo("ShaderNodeTexNoise")
        n.inputs["Scale"].default_value = 1.0
        n.inputs["Detail"].default_value = 1.0
        self.unir(punto.outputs[0], n.inputs["Vector"])
        return n.outputs["Fac"]

    def ruido2(self, a, u, v, escalas, desplazamiento):
        """Ruido de -1 a 1 (centrado)."""
        return self.mate("MULTIPLY_ADD", self.ruido(a, u, v, escalas, desplazamiento), 2.0, -1.0)

    def suave(self, valor, desde, hasta):
        """smoothstep(desde, hasta, valor)."""
        n = self.nodo("ShaderNodeMapRange", interpolation_type="SMOOTHSTEP")
        self.unir(valor, n.inputs["Value"])
        n.inputs["From Min"].default_value = desde
        n.inputs["From Max"].default_value = hasta
        n.inputs["To Min"].default_value = 0.0
        n.inputs["To Max"].default_value = 1.0
        return n.outputs["Result"]


def azar(semilla, a, b):
    """Un número fijo entre 0 y 1 para cada semilla (como `azar` del sombreador)."""
    x = math.sin(semilla * 12.9898 + a * 78.233 + b * 37.719) * 43758.5453
    return x - math.floor(x)


def material_madera(datos):
    m = bpy.data.materials.new(datos["nombre"])
    n = Nodos(m)
    escala = max(float(datos["escala_veta_mm"]), 0.1)
    semilla = float(datos["semilla"])
    figura = datos["figura"]

    coordenadas = n.nodo("ShaderNodeTexCoord")
    ejes = n.nodo("ShaderNodeSeparateXYZ")
    n.unir(coordenadas.outputs["Object"], ejes.inputs[0])
    # a: a lo largo de la veta; (u, v): el corte del tronco (v es el espesor).
    x, y, z = ejes.outputs[0], ejes.outputs[1], ejes.outputs[2]
    a, u = (y, x) if datos["a_lo_ancho"] else (x, y)
    v = z

    # Distancia al eje del tronco, que queda lejos de la pieza.
    cu = (azar(semilla, 1.0, 7.0) - 0.5) * 300.0
    cv = -120.0 - azar(semilla, 5.0, 3.0) * 250.0
    du = n.mate("SUBTRACT", u, cu)
    dv = n.mate("SUBTRACT", v, cv)
    r = n.mate("SQRT", n.mate("ADD", n.mate("MULTIPLY", du, du), n.mate("MULTIPLY", dv, dv)))

    # Los anillos no son perfectos.
    p_ruido = n.ruido2(a, u, v, (0.002, 0.02, 0.02), semilla * 3.1)
    r = n.mate("MULTIPLY_ADD", p_ruido, escala * 0.35, r)
    lento = n.ruido2(a, u, v, (0.0008, 0.002, 0.0), semilla)
    r = n.mate("MULTIPLY_ADD", lento, escala * 0.9, r)
    if figura == "entrelazada":
        banda = n.mate("SINE", n.mate("MULTIPLY_ADD", u, 0.06, n.mate("MULTIPLY", p_ruido, 1.5)))
        r = n.mate("MULTIPLY_ADD", banda, escala * 0.5, r)
    elif figura == "ondulada":
        onda = n.mate("SINE", n.mate("MULTIPLY_ADD", a, 0.03, semilla))
        r = n.mate("MULTIPLY_ADD", onda, escala * 0.8, r)

    anillo = n.mate("FRACT", n.mate("DIVIDE", r, escala))
    # Madera de verano (oscura) al final de cada anillo.
    sube = n.suave(anillo, 0.62, 0.86)
    baja = n.mate("SUBTRACT", 1.0, n.suave(anillo, 0.93, 1.0))
    t = n.mate("MULTIPLY", n.mate("MULTIPLY", sube, baja), 0.85)
    # Poros.
    poros = n.ruido(a, u, v, (0.05, 1.3, 1.3), semilla)
    t = n.mate("MULTIPLY_ADD", n.suave(poros, 0.75, 0.95), 0.25, t)
    # Vetas largas: franjas a lo largo de la fibra, más anchas que un anillo. Los anillos
    # (de 2 a 8 mm) quedan más finos que un píxel en una imagen del mueble entero y se
    # funden en un color parejo; estas franjas le dan dibujo a la cara a cualquier distancia.
    fibras = n.ruido(a, u, v, (0.003, 0.08, 0.08), semilla + 23.0)
    t = n.mate("MULTIPLY_ADD", n.mate("SUBTRACT", fibras, 0.5), 1.1, t)
    if figura == "jaspeada":
        manchas = n.ruido(a, u, v, (0.02, 0.12, 0.12), semilla)
        t = n.mate("MULTIPLY_ADD", n.suave(manchas, 0.55, 0.8), 0.45, t)
    # Variación lenta de tono a lo largo de la tabla.
    tono = n.ruido2(a, u, v, (0.002, 0.004, 0.0), semilla + 11.0)
    t = n.mate("MULTIPLY_ADD", tono, 0.35, t)
    t = n.mate("MINIMUM", n.mate("MAXIMUM", t, 0.0), 1.0)

    # color = base + (veta - base) * t * CONTRASTE_VETA, sin el nodo Mix (cambió entre
    # versiones), y sin bajar de 0.
    base = rgb(datos["color_base"])
    veta = rgb(datos["color_veta"])
    escalado = n.nodo("ShaderNodeVectorMath", operation="SCALE")
    escalado.inputs[0].default_value = (veta - base) * CONTRASTE_VETA
    n.unir(t, escalado.inputs["Scale"])
    color = n.nodo("ShaderNodeVectorMath", operation="ADD")
    n.unir(escalado.outputs[0], color.inputs[0])
    color.inputs[1].default_value = base
    positivo = n.nodo("ShaderNodeVectorMath", operation="MAXIMUM")
    n.unir(color.outputs[0], positivo.inputs[0])
    positivo.inputs[1].default_value = (0.0, 0.0, 0.0)

    bsdf = n.nodo("ShaderNodeBsdfPrincipled")
    n.unir(positivo.outputs[0], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.55
    # Un relieve muy leve en la veta, como la madera lijada con un acabado satinado.
    relieve = n.nodo("ShaderNodeBump")
    relieve.inputs["Strength"].default_value = 0.08
    relieve.inputs["Distance"].default_value = 0.0005
    n.unir(t, relieve.inputs["Height"])
    n.unir(relieve.outputs["Normal"], bsdf.inputs["Normal"])
    salida = n.nodo("ShaderNodeOutputMaterial")
    n.unir(bsdf.outputs[0], salida.inputs["Surface"])
    return m


def material_liso(datos):
    m = bpy.data.materials.new(datos["nombre"])
    n = Nodos(m)
    bsdf = n.nodo("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = rgba(datos["color"])
    if datos["metal"]:
        bsdf.inputs["Metallic"].default_value = 1.0
        bsdf.inputs["Roughness"].default_value = 0.3
    else:
        bsdf.inputs["Roughness"].default_value = 0.5
    salida = n.nodo("ShaderNodeOutputMaterial")
    n.unir(bsdf.outputs[0], salida.inputs["Surface"])
    return m


# --- Escena ---


def vaciar():
    for coleccion in (bpy.data.objects, bpy.data.meshes, bpy.data.materials, bpy.data.cameras, bpy.data.lights):
        for cosa in list(coleccion):
            coleccion.remove(cosa)


def agregar_objeto(datos, materiales, coleccion):
    v = datos["vertices"]
    t = datos["triangulos"]
    vertices = [(v[i], v[i + 1], v[i + 2]) for i in range(0, len(v) - 2, 3)]
    caras = [(t[i], t[i + 1], t[i + 2]) for i in range(0, len(t) - 2, 3)]
    malla = bpy.data.meshes.new(datos["nombre"])
    malla.from_pydata(vertices, [], caras)
    malla.validate()
    malla.update()
    clave = json.dumps(datos["material"], sort_keys=True)
    if clave not in materiales:
        mat = datos["material"]
        materiales[clave] = material_madera(mat) if mat["tipo"] == "madera" else material_liso(mat)
    malla.materials.append(materiales[clave])
    objeto = bpy.data.objects.new(datos["nombre"], malla)
    objeto.location = Vector(datos["posicion"]) / 1000.0
    x, y, z, w = datos["rotacion"]
    objeto.rotation_mode = "QUATERNION"
    objeto.rotation_quaternion = Quaternion((w, x, y, z))
    objeto.scale = (0.001, 0.001, 0.001)
    coleccion.objects.link(objeto)
    return objeto


def limites(objetos):
    minimo = Vector((math.inf,) * 3)
    maximo = Vector((-math.inf,) * 3)
    for o in objetos:
        for esquina in o.bound_box:
            p = o.matrix_world @ Vector(esquina)
            minimo = Vector(map(min, minimo, p))
            maximo = Vector(map(max, maximo, p))
    if math.isinf(minimo.x):
        return Vector((0, 0, 0)), Vector((1, 1, 1))
    return minimo, maximo


def agregar_piso(coleccion, minimo, maximo, fondo):
    tamano = max((maximo - minimo).length * 6.0, 10.0)
    malla = bpy.data.meshes.new("Piso")
    m = tamano / 2.0
    malla.from_pydata([(-m, -m, 0), (m, -m, 0), (m, m, 0), (-m, m, 0)], [], [(0, 1, 2, 3)])
    piso = bpy.data.objects.new("Piso", malla)
    centro = (minimo + maximo) / 2.0
    piso.location = (centro.x, centro.y, minimo.z)
    material = material_liso({"nombre": "Piso", "color": [235, 233, 228], "metal": False})
    malla.materials.append(material)
    if fondo == "transparente":
        # Solo recibe las sombras: el fondo queda transparente.
        piso.is_shadow_catcher = True
    coleccion.objects.link(piso)


def agregar_luz(coleccion, minimo, maximo, fondo):
    # Sol de la tarde, de costado y un poco desde adelante, como en el modo realista.
    sol = bpy.data.lights.new("Sol", type="SUN")
    sol.energy = 2.2
    sol.angle = math.radians(3.0)
    objeto = bpy.data.objects.new("Sol", sol)
    objeto.rotation_euler = (math.radians(50.0), 0.0, math.radians(-35.0))
    coleccion.objects.link(objeto)
    # Cielo: luz pareja que aclara las sombras.
    mundo = bpy.data.worlds.get("Garlopa") or bpy.data.worlds.new("Garlopa")
    mundo.use_nodes = True
    fondo_nodo = mundo.node_tree.nodes.get("Background")
    if fondo_nodo is None:
        fondo_nodo = mundo.node_tree.nodes.new("ShaderNodeBackground")
    color = {"blanco": (1.0, 1.0, 1.0, 1.0), "gris": (0.45, 0.46, 0.48, 1.0)}.get(fondo, (0.9, 0.92, 0.95, 1.0))
    fondo_nodo.inputs["Color"].default_value = color
    fondo_nodo.inputs["Strength"].default_value = 0.45
    bpy.context.scene.world = mundo


def agregar_camara(coleccion, datos):
    camara = bpy.data.cameras.new("Camara")
    camara.sensor_fit = "VERTICAL"
    camara.clip_start = 0.01
    camara.clip_end = 1000.0
    if datos["perspectiva"]:
        camara.type = "PERSP"
        camara.angle_y = datos["fov_vertical"]
    else:
        camara.type = "ORTHO"
        camara.ortho_scale = datos["alto_visible"] / 1000.0
    objeto = bpy.data.objects.new("Camara", camara)
    adelante = Vector(datos["adelante"]).normalized()
    arriba = Vector(datos["arriba"]).normalized()
    derecha = adelante.cross(arriba).normalized()
    arriba = derecha.cross(adelante).normalized()
    # La cámara de Blender mira hacia -Z, con Y arriba y X a la derecha.
    rotacion = Matrix((derecha, arriba, -adelante)).transposed()
    objeto.matrix_world = Matrix.Translation(Vector(datos["ojo"]) / 1000.0) @ rotacion.to_4x4()
    coleccion.objects.link(objeto)
    bpy.context.scene.camera = objeto


def usar_placa_de_video(escena):
    """Cycles con la placa de video si hay una que sirva; si no, con el procesador."""
    try:
        preferencias = bpy.context.preferences.addons["cycles"].preferences
    except (KeyError, AttributeError):
        return "CPU"
    for tipo in ("OPTIX", "CUDA", "HIP", "ONEAPI", "METAL"):
        try:
            preferencias.compute_device_type = tipo
        except TypeError:
            continue
        try:
            if hasattr(preferencias, "refresh_devices"):
                preferencias.refresh_devices()
            else:
                preferencias.get_devices()
        except Exception:
            continue
        placas = [d for d in preferencias.devices if d.type == tipo]
        if placas:
            for d in preferencias.devices:
                d.use = d.type == tipo
            escena.cycles.device = "GPU"
            return tipo
    preferencias.compute_device_type = "NONE"
    escena.cycles.device = "CPU"
    return "CPU"


def colores_fieles(escena):
    """Que la madera salga con su color. AgX (lo que usa Blender 4 y 5 por defecto) aclara
    y apaga los colores; «Khronos PBR Neutral» los respeta (Blender 4.2 o más nuevo), y si
    no está, «Standard». Con un poco más de contraste, para que se lea la veta."""
    vista = escena.view_settings
    for transformacion in ("Khronos PBR Neutral", "Standard"):
        try:
            vista.view_transform = transformacion
            break
        except TypeError:
            continue
    try:
        vista.look = "Medium High Contrast"
    except TypeError:
        pass


def armar(datos):
    vaciar()
    escena = bpy.context.scene
    coleccion = escena.collection
    materiales = {}
    objetos = [agregar_objeto(o, materiales, coleccion) for o in datos["objetos"]]
    bpy.context.view_layer.update()
    minimo, maximo = limites(objetos)
    opciones = datos["opciones"]
    agregar_piso(coleccion, minimo, maximo, opciones["fondo"])
    agregar_luz(coleccion, minimo, maximo, opciones["fondo"])
    agregar_camara(coleccion, datos["camara"])

    escena.render.engine = "CYCLES"
    escena.cycles.samples = int(opciones["muestras"])
    escena.cycles.use_denoising = True
    escena.render.resolution_x = int(opciones["ancho"])
    escena.render.resolution_y = int(opciones["alto"])
    escena.render.resolution_percentage = 100
    escena.render.film_transparent = opciones["fondo"] == "transparente"
    escena.render.image_settings.file_format = "PNG"
    escena.render.image_settings.color_mode = "RGBA" if escena.render.film_transparent else "RGB"
    escena.render.image_settings.color_depth = "8"
    escena.unit_settings.system = "METRIC"
    colores_fieles(escena)
    avisar("ARMADA", len(objetos))


def main():
    ruta, accion, salida = argumentos()
    # utf-8-sig: acepta también la marca BOM que agregan algunos editores de Windows.
    with open(ruta, encoding="utf-8-sig") as f:
        datos = json.load(f)
    armar(datos)
    if accion == "render":
        escena = bpy.context.scene
        avisar("DISPOSITIVO", usar_placa_de_video(escena))
        escena.render.filepath = salida or os.path.join(os.path.dirname(ruta), "render.png")
        # Blender 5 ya no imprime el avance en segundo plano: se pide con un manejador.
        if hasattr(bpy.app.handlers, "render_stats"):
            bpy.app.handlers.render_stats.append(avisar_estado)
        bpy.ops.render.render(write_still=True)
        avisar("LISTO", escena.render.filepath)


main()
