"""Arma `actualizacion.json`, lo que lee la app para avisar que hay una versión nueva.

Uso (lo corre el CI al publicar una Release):
    python3 empaquetado/datos_actualizacion.py <version> <carpeta con los instaladores> <repo>

- Toma de CAMBIOS.md la sección de esa versión (y falla si no está).
- Verifica que la versión sea la de Cargo.toml: si no, la app instalada se creería vieja
  para siempre y avisaría en cada arranque.
- Anota de cada instalador su nombre, su dirección de descarga, su tamaño y su SHA-256,
  que la app verifica antes de instalar.

Solo usa la biblioteca estándar de Python.
"""

import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent


def seccion(version: str) -> tuple[str, list[str]]:
    """La fecha y los cambios de `version` en CAMBIOS.md."""
    texto = (RAIZ / "CAMBIOS.md").read_text(encoding="utf-8")
    patron = re.compile(r"^## (\S+) \((\d{4}-\d{2}-\d{2})\)\s*$", re.MULTILINE)
    encabezados = list(patron.finditer(texto))
    for i, m in enumerate(encabezados):
        if m.group(1) != version:
            continue
        fin = encabezados[i + 1].start() if i + 1 < len(encabezados) else len(texto)
        cambios = [
            linea[2:].strip()
            for linea in texto[m.end() : fin].splitlines()
            if linea.startswith("- ") and linea[2:].strip()
        ]
        if not cambios:
            sys.exit(f"CAMBIOS.md: la sección de la {version} no tiene cambios («- …»).")
        return m.group(2), cambios
    sys.exit(f"CAMBIOS.md no tiene la sección «## {version} (AAAA-MM-DD)».")


def plataforma(nombre: str) -> str | None:
    if nombre.endswith(".exe"):
        return "windows"
    if nombre.endswith(".AppImage"):
        return "appimage"
    if nombre.endswith(".deb"):
        return "deb"
    return None


def main() -> None:
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    version, carpeta, repo = sys.argv[1].removeprefix("v"), Path(sys.argv[2]), sys.argv[3]
    cargo = tomllib.loads((RAIZ / "Cargo.toml").read_text(encoding="utf-8"))
    de_cargo = cargo["workspace"]["package"]["version"]
    if de_cargo != version:
        sys.exit(f"La etiqueta dice {version} pero Cargo.toml dice {de_cargo}.")
    fecha, cambios = seccion(version)
    archivos = []
    for ruta in sorted(carpeta.iterdir()):
        clave = plataforma(ruta.name)
        if clave is None:
            continue
        datos = ruta.read_bytes()
        archivos.append(
            {
                "plataforma": clave,
                "nombre": ruta.name,
                "url": f"https://github.com/{repo}/releases/download/v{version}/{ruta.name}",
                "tamano": len(datos),
                "sha256": hashlib.sha256(datos).hexdigest(),
            }
        )
    if not archivos:
        sys.exit(f"No hay instaladores en {carpeta}.")
    salida = {"version": version, "fecha": fecha, "cambios": cambios, "archivos": archivos}
    (carpeta / "actualizacion.json").write_text(
        json.dumps(salida, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    # Los cambios, para las notas de la Release.
    (carpeta.parent / "cambios.md").write_text(
        "".join(f"- {c}\n" for c in cambios), encoding="utf-8"
    )


if __name__ == "__main__":
    main()
