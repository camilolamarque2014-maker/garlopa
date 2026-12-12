"""Genera los íconos de Garlopa desde el logo (garlopa.svg, diseño de Camilo).

Guarda, en esta carpeta:
  - garlopa-<lado>.png para 16, 24, 32, 48, 64, 128, 256 y 512 px (Linux, ventana);
  - garlopa.ico con 16 a 256 px (Windows: el .exe, el instalador y los archivos .garlopa).

El SVG lo dibuja Chrome o Edge sin ventana (headless), cada tamaño por separado: así el
navegador suaviza los bordes al tamaño final, que a 16 px queda más nítido que achicar una
imagen grande. No hace falta instalar nada más: los PNG y el ICO se escriben acá mismo.

Uso:  python empaquetado/icono/generar_icono.py
      (o con GARLOPA_NAVEGADOR=ruta/al/chrome si no lo encuentra solo)
"""

import os
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from pathlib import Path

LADOS = [16, 24, 32, 48, 64, 128, 256, 512]
EN_EL_ICO = [16, 24, 32, 48, 64, 128, 256]
SEPARACION = 8
CARPETA = Path(__file__).resolve().parent
LOGO = CARPETA / "garlopa.svg"

NAVEGADORES = [
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    "google-chrome",
    "chromium",
    "chromium-browser",
    "microsoft-edge",
]


def navegador():
    for n in [os.environ.get("GARLOPA_NAVEGADOR")] + NAVEGADORES:
        if n and (Path(n).is_file() or shutil.which(n)):
            return n
    sys.exit("No encontré Chrome ni Edge: pasá la ruta en GARLOPA_NAVEGADOR.")


def dibujar(carpeta):
    """Todos los tamaños en una sola captura, uno al lado del otro y desde y = 0."""
    x, imgs = 0, []
    for lado in LADOS:
        imgs.append(
            f'<img src="{LOGO.as_uri()}" width="{lado}" height="{lado}" '
            f'style="position:absolute;left:{x}px;top:0">'
        )
        x += lado + SEPARACION
    pagina = carpeta / "iconos.html"
    pagina.write_text(
        "<!DOCTYPE html><html><body style='margin:0;background:transparent'>"
        + "".join(imgs)
        + "</body></html>",
        encoding="utf-8",
    )
    captura = carpeta / "iconos.png"
    subprocess.run(
        [
            navegador(),
            "--headless",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--default-background-color=00000000",
            "--allow-file-access-from-files",
            f"--window-size={x},{max(LADOS)}",
            f"--screenshot={captura}",
            pagina.as_uri(),
        ],
        check=True,
        capture_output=True,
    )
    return leer_png(captura.read_bytes())


def leer_png(datos):
    """Un PNG de 8 bits RGB o RGBA sin entrelazar (como los que guarda el navegador)."""
    assert datos[:8] == b"\x89PNG\r\n\x1a\n", "no es un PNG"
    i, comprimido = 8, b""
    while i < len(datos):
        largo, tipo = struct.unpack(">I4s", datos[i : i + 8])
        cuerpo = datos[i + 8 : i + 8 + largo]
        if tipo == b"IHDR":
            ancho, alto, bits, color, _, _, entrelazado = struct.unpack(">IIBBBBB", cuerpo)
            assert bits == 8 and color in (2, 6) and entrelazado == 0, (bits, color)
        elif tipo == b"IDAT":
            comprimido += cuerpo
        i += 12 + largo
    canales = 4 if color == 6 else 3
    crudo = zlib.decompress(comprimido)
    fila = ancho * canales
    pixeles, previa, j = bytearray(), bytearray(fila), 0
    for _ in range(alto):
        filtro, linea = crudo[j], bytearray(crudo[j + 1 : j + 1 + fila])
        j += 1 + fila
        for k in range(fila):
            a = linea[k - canales] if k >= canales else 0
            b = previa[k]
            c = previa[k - canales] if k >= canales else 0
            if filtro == 1:
                linea[k] = (linea[k] + a) & 255
            elif filtro == 2:
                linea[k] = (linea[k] + b) & 255
            elif filtro == 3:
                linea[k] = (linea[k] + (a + b) // 2) & 255
            elif filtro == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                linea[k] = (linea[k] + pred) & 255
        pixeles += linea
        previa = linea
    if canales == 3:
        pixeles = bytearray(
            b for n in range(0, len(pixeles), 3) for b in (*pixeles[n : n + 3], 255)
        )
    return ancho, alto, pixeles


def recortar(imagen, x0, lado):
    ancho, _, px = imagen
    return b"".join(
        bytes(px[(y * ancho + x0) * 4 : (y * ancho + x0 + lado) * 4]) for y in range(lado)
    )


def png(lado, rgba):
    def bloque(tipo, cuerpo):
        return (
            struct.pack(">I", len(cuerpo))
            + tipo
            + cuerpo
            + struct.pack(">I", zlib.crc32(tipo + cuerpo) & 0xFFFFFFFF)
        )

    filas = b"".join(b"\x00" + rgba[y * lado * 4 : (y + 1) * lado * 4] for y in range(lado))
    return (
        b"\x89PNG\r\n\x1a\n"
        + bloque(b"IHDR", struct.pack(">IIBBBBB", lado, lado, 8, 6, 0, 0, 0))
        + bloque(b"IDAT", zlib.compress(filas, 9))
        + bloque(b"IEND", b"")
    )


def bmp_del_ico(lado, rgba):
    """Imagen de ícono clásica: BGRA de abajo hacia arriba, más la máscara AND (vacía)."""
    cabecera = struct.pack("<IiiHHIIiiII", 40, lado, lado * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    bgra = bytearray()
    for y in reversed(range(lado)):
        for x in range(lado):
            r, g, b, a = rgba[(y * lado + x) * 4 : (y * lado + x) * 4 + 4]
            bgra += bytes((b, g, r, a))
    fila_mascara = ((lado + 31) // 32) * 4
    return cabecera + bytes(bgra) + bytes(fila_mascara * lado)


def ico(imagenes):
    """Los de 256 px van en PNG (como los guarda Windows); los demás, en BMP."""
    cuerpos = [png(l, d) if l >= 256 else bmp_del_ico(l, d) for l, d in imagenes]
    salida = struct.pack("<HHH", 0, 1, len(imagenes))
    lugar = 6 + 16 * len(imagenes)
    for (lado, _), cuerpo in zip(imagenes, cuerpos):
        medida = 0 if lado >= 256 else lado
        salida += struct.pack("<BBBBHHII", medida, medida, 0, 0, 1, 32, len(cuerpo), lugar)
        lugar += len(cuerpo)
    return salida + b"".join(cuerpos)


def main():
    with tempfile.TemporaryDirectory() as carpeta:
        imagen = dibujar(Path(carpeta))
    x, por_lado = 0, {}
    for lado in LADOS:
        por_lado[lado] = recortar(imagen, x, lado)
        x += lado + SEPARACION
        (CARPETA / f"garlopa-{lado}.png").write_bytes(png(lado, por_lado[lado]))
    (CARPETA / "garlopa.ico").write_bytes(ico([(l, por_lado[l]) for l in EN_EL_ICO]))
    print(f"Íconos guardados en {CARPETA}")


if __name__ == "__main__":
    main()
