#!/usr/bin/env bash
# Deshace lo que hizo instalar-local.sh.
set -euo pipefail

DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"

for lado in 16 24 32 48 64 128 256 512; do
    rm -f "$DATOS/icons/hicolor/${lado}x${lado}/apps/garlopa.png" \
        "$DATOS/icons/hicolor/${lado}x${lado}/mimetypes/application-x-garlopa.png"
done
rm -f "$DATOS/applications/garlopa.desktop" "$DATOS/mime/packages/garlopa.xml"

update-mime-database "$DATOS/mime"
update-desktop-database "$DATOS/applications" 2>/dev/null || true
gtk-update-icon-cache -f -t "$DATOS/icons/hicolor" 2>/dev/null || true

echo "Listo. Se quitó el registro de Garlopa."
