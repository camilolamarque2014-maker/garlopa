"""Genera el ícono PROVISORIO de Garlopa (hasta que haya un logo de verdad).

Dibuja un cepillo de carpintero (garlopa) de perfil sobre un cuadrado redondeado color
madera, y guarda:
  - garlopa-<lado>.png para 16, 24, 32, 48, 64, 128, 256 y 512 px (Linux, ventana);
  - garlopa.ico con 16 a 256 px (Windows).

El mismo ícono se usa para la app y para los archivos .garlopa.

Uso (necesita Pillow):  python3 empaquetado/icono/generar_icono.py
Cuando exista el logo, reemplazar estos PNG/ICO por los del diseño (mismos nombres).
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

LADOS = [16, 24, 32, 48, 64, 128, 256, 512]
GRANDE = 1024  # se dibuja grande y se achica, para que los bordes salgan suaves
CARPETA = Path(__file__).resolve().parent


def p(x, y):
    """Coordenadas en fracción del lado a píxeles."""
    return (x * GRANDE, y * GRANDE)


def fondo():
    img = Image.new("RGBA", (GRANDE, GRANDE), (0, 0, 0, 0))
    # Degradé vertical color madera.
    arriba, abajo = (214, 160, 98), (150, 96, 46)
    degrade = Image.new("RGBA", (GRANDE, GRANDE))
    d = ImageDraw.Draw(degrade)
    for y in range(GRANDE):
        f = y / (GRANDE - 1)
        c = tuple(round(a + (b - a) * f) for a, b in zip(arriba, abajo))
        d.line([(0, y), (GRANDE, y)], fill=c + (255,))
    # Vetas suaves (en una capa aparte, para que se mezclen con el degradé).
    capa_vetas = Image.new("RGBA", (GRANDE, GRANDE), (0, 0, 0, 0))
    vetas = ImageDraw.Draw(capa_vetas)
    for i, y0 in enumerate([0.14, 0.27, 0.41, 0.80, 0.91]):
        caja = [p(-0.3, y0 - 0.05), p(1.3, y0 + 0.06 + 0.01 * i)]
        vetas.arc(caja, 195, 345, fill=(110, 66, 28, 55), width=GRANDE // 110)
    degrade.alpha_composite(capa_vetas)
    mascara = Image.new("L", (GRANDE, GRANDE), 0)
    ImageDraw.Draw(mascara).rounded_rectangle(
        [p(0.02, 0.02), p(0.98, 0.98)], radius=GRANDE * 0.21, fill=255
    )
    img.paste(degrade, (0, 0), mascara)
    return img


def cepillo():
    capa = Image.new("RGBA", (GRANDE, GRANDE), (0, 0, 0, 0))
    d = ImageDraw.Draw(capa)
    crema = (255, 246, 230, 255)
    acero = (196, 206, 216, 255)
    acero_oscuro = (120, 132, 146, 255)

    # Hierro (cuchilla) inclinado, asomando por arriba.
    d.polygon([p(0.43, 0.63), p(0.50, 0.63), p(0.40, 0.30), p(0.33, 0.30)], fill=acero)
    d.polygon([p(0.40, 0.30), p(0.33, 0.30), p(0.335, 0.27), p(0.395, 0.27)], fill=acero_oscuro)
    # Cuerpo: bloque largo con los extremos achaflanados arriba.
    d.polygon(
        [p(0.12, 0.72), p(0.88, 0.72), p(0.88, 0.62), p(0.84, 0.57),
         p(0.16, 0.57), p(0.12, 0.62)],
        fill=crema,
    )
    # Mango de atrás (cerrado, con agujero).
    d.rounded_rectangle([p(0.17, 0.37), p(0.33, 0.60)], radius=GRANDE * 0.06, fill=crema)
    d.rounded_rectangle([p(0.215, 0.425), p(0.285, 0.545)], radius=GRANDE * 0.03,
                        fill=(0, 0, 0, 0))
    # Pomo de adelante.
    d.ellipse([p(0.67, 0.43), p(0.79, 0.55)], fill=crema)
    d.rectangle([p(0.70, 0.50), p(0.76, 0.58)], fill=crema)
    # Viruta que sale por la boca.
    d.arc([p(0.50, 0.44), p(0.62, 0.56)], 170, 80, fill=crema, width=GRANDE // 40)

    # Sombra suave debajo, para que se despegue del fondo.
    alfa = capa.split()[3]
    sombra = Image.new("RGBA", capa.size, (60, 34, 12, 0))
    sombra.putalpha(alfa.point(lambda a: a * 0.45))
    sombra = sombra.filter(ImageFilter.GaussianBlur(GRANDE * 0.012))
    resultado = Image.new("RGBA", capa.size, (0, 0, 0, 0))
    resultado.alpha_composite(sombra, (0, round(GRANDE * 0.015)))
    resultado.alpha_composite(capa)
    return resultado


def main():
    img = fondo()
    img.alpha_composite(cepillo())
    for lado in LADOS:
        img.resize((lado, lado), Image.LANCZOS).save(CARPETA / f"garlopa-{lado}.png")
    img.resize((256, 256), Image.LANCZOS).save(
        CARPETA / "garlopa.ico", sizes=[(s, s) for s in [16, 24, 32, 48, 64, 128, 256]]
    )
    print(f"Íconos guardados en {CARPETA}")


if __name__ == "__main__":
    main()
