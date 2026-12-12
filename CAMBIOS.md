# Cambios

Lo que trae cada versión de Garlopa, de la más nueva a la más vieja.

**Cómo se escribe:** antes de etiquetar una versión (`vX.Y.Z`), sumá arriba su sección `## X.Y.Z (AAAA-MM-DD)`, con la misma versión que `version` en `Cargo.toml`. Cada línea que empieza con `- ` es un cambio: la app las muestra tal cual en el cartel de «Hay una versión nueva», así que van cortas, en español claro y pensando en quien usa la app (qué se puede hacer o qué se arregló), no en el código. Si una línea empieza con `Arreglo:`, el cartel la muestra como arreglo. El CI no publica la versión si falta su sección.

## 0.2.0 (2026-12-11)
- Avisa al abrir cuando hay una versión nueva y se actualiza con un clic (Ayuda → Buscar actualizaciones)
- Plantillas de muebles de placa (bajo mesada, alacena, cajonera, placard, rack de TV, escritorio, cama), con asistente de medidas
- Plantillas de muebles de madera maciza (mesa, silla, banco, taburete, mesa de luz, biblioteca, escalera y caja), con caja y espiga, dedos, ranuras y rebajes
- Biblioteca propia de piezas y muebles para reusar
- Optimizador de cortes de placas y de tablas de macizo, con los diagramas en PDF
- Instrucciones de armado paso a paso con vista explosionada, en PDF
- Render fotorrealista con el Blender instalado (Ver → Render con Blender), y exportar la escena para retocarla en Blender
- Historial de versiones dentro del archivo, para volver a una anterior
- Entrega en un ZIP con todos los documentos (despiece, planos, cortes, armado, simulación) y el proyecto
- Importar modelos OBJ y STL como referencia para calcar
- Habitación con paredes, piso, zócalo y aberturas
- Sección, espejo, alinear, distribuir, hacer única y bloquear
- Modo realista con veta, sol y sombra
- Perfiles de atajos (SketchUp o AutoCAD) y línea de comandos
- Resistencia de las uniones y animación del vuelco en la simulación
- AppImage para usar en cualquier distribución de Linux
- Ícono nuevo, con el logo de Garlopa
- Arreglo: guardar en carpetas donde no se puede crear un archivo temporal al lado
- Arreglo: en Linux, los íconos (el ojo, el candado) salían como cuadrados
- Arreglo: en PCs sin driver de video, la grilla del piso se veía como bloques grises

## 0.1.0 (2026-12-07)
- Primera versión de prueba para las escuelas.
