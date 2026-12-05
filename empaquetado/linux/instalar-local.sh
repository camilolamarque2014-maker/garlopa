#!/usr/bin/env bash
# Registra Garlopa en el escritorio del usuario actual (Ubuntu y otros Linux con
# freedesktop): ícono de la app, tipo de archivo .garlopa con el mismo ícono, y doble
# clic en un .garlopa abre Garlopa con ese proyecto.
#
# Es para desarrollo: el paquete .deb (Fase 8) instala estos mismos archivos solo.
# No necesita sudo: todo va a ~/.local/share.
#
# Uso:  empaquetado/linux/instalar-local.sh [ruta/al/binario/garlopa]
#       (por defecto, el más nuevo entre target/release/garlopa y target/debug/garlopa)
set -euo pipefail

AQUI="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$AQUI/../.." && pwd)"
ICONOS="$REPO/empaquetado/icono"
DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"

BIN="${1:-}"
if [[ -z "$BIN" ]]; then
    # El más nuevo: un release viejo no tendría lo último (por ejemplo, abrir archivos).
    BIN="$REPO/target/debug/garlopa"
    if [[ -x "$REPO/target/release/garlopa" && "$REPO/target/release/garlopa" -nt "$BIN" ]]; then
        BIN="$REPO/target/release/garlopa"
    fi
fi
if [[ ! -x "$BIN" ]]; then
    echo "No encuentro el programa en $BIN. Compilalo antes con: cargo build -p garlopa" >&2
    exit 1
fi
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"

for lado in 16 24 32 48 64 128 256 512; do
    install -Dm644 "$ICONOS/garlopa-$lado.png" \
        "$DATOS/icons/hicolor/${lado}x${lado}/apps/garlopa.png"
    install -Dm644 "$ICONOS/garlopa-$lado.png" \
        "$DATOS/icons/hicolor/${lado}x${lado}/mimetypes/application-x-garlopa.png"
done

mkdir -p "$DATOS/applications"
sed "s|^Exec=.*|Exec=\"$BIN\" %f|" "$AQUI/garlopa.desktop" > "$DATOS/applications/garlopa.desktop"
install -Dm644 "$AQUI/garlopa-mime.xml" "$DATOS/mime/packages/garlopa.xml"

update-mime-database "$DATOS/mime"
update-desktop-database "$DATOS/applications" 2>/dev/null || true
gtk-update-icon-cache -f -t "$DATOS/icons/hicolor" 2>/dev/null || true
xdg-mime default garlopa.desktop application/x-garlopa

echo "Listo. Garlopa quedó registrada con $BIN"
echo "Si el explorador de archivos no muestra el ícono nuevo, cerralo y abrilo (nautilus -q)."
