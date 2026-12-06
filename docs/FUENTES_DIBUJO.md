# Fuentes de dibujo técnico

Bibliografía de `data/dibujo.json` (formatos, rótulo, líneas, escalas, vistas, acotación y letra) y de la tipografía en `data/fuentes/`. Consultadas el **2026-12-05**. Cada número lleva en el JSON una cita corta en `fuente` y su tipo en `tipo_fuente`.

**Regla (decidida por Camilo):** primero fuentes primarias (normas, fabricantes, bibliografía de dibujo técnico). Si no hay, una secundaria seria marcada `secundaria`. Si no hay nada, `null`. No se inventó ningún número.

**Sobre las normas IRAM:** son pagas y no se consultaron directamente. Los valores IRAM salen de apuntes de cátedras universitarias y de cartillas de escuelas técnicas argentinas, que las reproducen; por eso van como `secundaria`. Cuando la norma ISO equivalente dice lo mismo, se cita como `primaria`. Las ISO tampoco son gratuitas: se leyeron en la **SP 46:2003** de la Oficina de Normas de la India (BIS), que reproduce las IS idénticas a las ISO de dibujo y está publicada en Public.Resource.Org, y en la muestra oficial de ISO 128-20 que publica iTeh. No se usaron copias de normas subidas a Scribd o Studocu.

**Equivalencias usadas:** IRAM 4504 ↔ ISO 5457 (formatos); IRAM 4508 ↔ ISO 7200 (rótulo, pero con medidas distintas: el IRAM mide 175 mm de ancho); IRAM 4502-20 ↔ ISO 128-20 (líneas; lo dice la UNC); IRAM 4505 ↔ ISO 5455 (escalas, con diferencias); IRAM 4501 ↔ ISO 5456-2 / ISO 128-30 (método E = primer diedro); IRAM 4513 ↔ ISO 129 (acotación); IRAM 4503 ↔ ISO 3098 (letra).

**Coordenadas del rótulo:** en mm desde la esquina inferior izquierda del rótulo, eje y hacia arriba.

## Primarias

| Fuente | Qué se tomó |
|---|---|
| Bureau of Indian Standards, *SP 46:2003 – Engineering Drawing Practice for Schools and Colleges*. https://law.resource.org/pub/in/bis/S01/is.sp.46.2003.pdf | Tabla 1.1: serie A (A4 210 × 297, A3 297 × 420, A2 420 × 594). §1.4: las hojas se pueden usar apaisadas o verticales. §1.5–1.6: rótulo abajo a la derecha; bordes de al menos 10 mm en A2–A4. Tabla 6.3 (= ISO 128-20, tabla 3): punto ≤ 0,5d, espacio 3d, trazo 12d, raya larga 24d. §5.4 (= ISO 5455): escalas recomendadas. §7.4.3 (= ISO 3098): alturas de letra 1,8 a 20 mm. §8B.3.1 (= ISO 5456-2): ubicación de las vistas en el primer diedro. §12.3 (= ISO 129): flecha de 15° a 90°, auxiliares que sobresalen «slightly», cifra arriba de la línea de cota. |
| ISO 128-20:1996, *Technical drawings – General principles of presentation – Part 20: Basic conventions for lines*, muestra oficial. https://cdn.standards.iteh.ai/samples/1408/f62555427b87436eafe1e6abc5271860/ISO-128-20-1996.pdf | §4.1: serie de espesores 0,13 a 2 mm en razón √2; extragruesa, gruesa y fina en relación 4:2:1. (La tabla 3 no está en la muestra; se tomó de SP 46.) |

## Secundarias

| Fuente | Qué se tomó |
|---|---|
| Escuela de Educación Técnica N.º 3134, *Dibujo Técnico I*, cartilla del ciclo lectivo 2022 (Orán, Salta). https://tecnica3134.edu.ar/cartilladt.pdf | IRAM 4504: margen de archivo 25 mm a la izquierda, 10 mm en los demás bordes, recuadro de línea continua de 0,7 mm, plegado a A4. IRAM 4508: rótulo de 175 mm de ancho; contorno del ancho del recuadro y líneas internas ≤ 0,35 mm; **figura acotada del rótulo (p. 11)**: columnas 26, 20, 10, 19, [45], 55 mm y filas 17, 17, 8,5, 8,5 mm (= 51 mm), con «Fecha», «Nombre», «Dib.», «Rev.», «Apr.», «Esc.», símbolo del método y «Tol. Rug.». IRAM 4502-24: tipos de línea y grupos (preferidos 0,5 y 0,7). IRAM 4503: alturas 2,5 a 20 mm, tipo A = h/14, tipo B = h/10. IRAM 4513: cotas paralelas a unos 7 mm. |
| Universidad Nacional de Jujuy, Facultad de Ingeniería, *Medios de Representación – Normalización* (2024). https://virtual.unju.edu.ar/pluginfile.php/802525/mod_resource/content/0/NORMALIZACION%20%20%20M%20R%20%20%202024.pdf | IRAM 4504: 25 mm a la izquierda, 10 mm arriba, abajo y a la derecha. IRAM 4508: ancho del rótulo siempre 175 mm, alto variable; lista de los elementos de un rótulo. IRAM 4501: «Método ISO (E)». |
| Escuela Industrial Superior (UNL), *Dibujo mecánico – Normas IRAM 4502-24, 4504, 4505* (10/05/2011). https://www.eis.unl.edu.ar/z/adjuntos/121/Norma_4502-24,_4504,_4505.pdf | IRAM 4504: formatos y «margen de 25 mm respecto del borde izquierdo, y de 10 mm en el resto de los bordes»; rótulo en el ángulo inferior derecho. IRAM 4502-24: grupos de líneas. IRAM 4505: escalas 1:1,25, 1:2, 1:2,5, 1:5, 1:7,5 y sus ampliaciones. |
| Universidad Nacional de San Juan, Facultad de Ingeniería, *Dibujo y Diseño Asistido por Computadora – Unidad IV: Acotación y escalas* (2020). https://sistemasycad.fi.unsj.edu.ar/wp-content/uploads/04-Unidad-IV-ACOTACI%C3%93N-Y-ESCALAS.pdf | IRAM 4513: líneas de cota y auxiliares tipo B; flecha de proporción 1:4; separación de la primera cota y entre cotas 10 mm; auxiliar a 1–2 mm del vértice; sobresale 2 mm; texto de 4 mm; cifra a 2–3 mm de la línea. IRAM 4505: escalas para construcciones civiles y mecánicas. |
| Universidad Nacional de Córdoba, FAUD, Rodríguez Cimino, E. y otros, *Representación gráfica de estructuras* (2018–2019). https://rdu.unc.edu.ar/bitstream/handle/11086/15080/Representacion%20grafica%20de%20estructuras%20B%26N%202019.pdf | IRAM 4502-20:2005 se hizo «de acuerdo con la ISO 128-20:1996»; proporción fina 1 / gruesa 2 / extragruesa 4. |

## Tipografía

| Archivo | Qué es |
|---|---|
| `data/fuentes/OpenGostTypeA-Regular.ttf` | **OpenGost Type A**, versión 0.4.0 (2026-07-17), de N. Volchenkov (2011–2012), V. Filippov (2012) y Nadeŭka (2026). Letra técnica de la norma rusa GOST 2.304-81. Descargada de https://codeberg.org/nadevko/opengostfonts/releases/tag/v0.4.0. SHA-256: `728d1419079431e7d1cc3336df8dc144dc06d9a2fdb59b59f99a43ac0183867c`. |
| `data/fuentes/OpenGostTypeA-LICENSE.txt` | Licencia **SIL Open Font License 1.1**, copiada tal cual del paquete (tiene unos caracteres mal codificados de origen, se dejó sin tocar). Nombre reservado: «OpenGost Type A»; si se modifica la fuente, hay que cambiarle el nombre. |

**Por qué esta:** se buscó una letra abierta parecida a la IRAM 4503 / ISO 3098 con licencia permisiva (OFL, Apache, MIT o Bitstream Vera, nada GPL).
- **osifont** (la letra ISO 3098 que usa FreeCAD) se descartó: es GPL 3, GPL 2 o LGPL 3, todas con excepción de fuentes.
- **Normschrift** (J. Kutilek, ISO 3098) no tiene licencia libre ni descarga.
- **OpenGost Type B** no tiene vocales con tilde, ñ ni Ø.
- **OpenGost Type A** tiene todo lo pedido: á é í ó ú Á É Í Ó Ú ñ Ñ ü Ü ¿ ¡ Ø ø ° × (y también ⌀ ± ²), verificado con `fc-query`. Es angosta, de palo seco y trazo uniforme, como la letra normalizada, aunque no es idéntica a la IRAM 4503.
- Si hiciera falta un respaldo, DejaVu Sans (licencia Bitstream Vera) tiene todos los caracteres, pero no se parece a la letra técnica.

## Qué quedó en `null`
- **Largo de la flecha de cota en mm.** Solo se encontró la proporción 1:4 (UNSJ) y, en ISO 129, que el tamaño sea proporcional al dibujo. Ninguna fuente pública da un largo en mm.
- **Qué va en cada casilla vacía del rótulo IRAM 4508.** La figura de la EET N.º 3134 da la retícula acotada pero solo nombra «Fecha», «Nombre», «Dib.», «Rev.», «Apr.», «Esc.», el símbolo del método y «Tol. Rug.». Las demás casillas (escuela, curso, título, lámina, material, logo, unidades) se asignaron por **criterio del proyecto**, explicado en la `nota` del rótulo.
- `separacion_texto_mm` y `separacion_pieza_mm` tienen `valor` en `null` porque las fuentes dan un rango (2–3 mm y 1–2 mm); el rango está en `min` y `max`.

## Criterio del proyecto (declarado en el JSON)
- Orientación de los formatos: A4 vertical, A3 y A2 apaisadas.
- Grupo de líneas 0,5 (gruesa 0,5 mm, fina 0,25 mm), uno de los dos preferidos de IRAM 4502-24.
- Altura del texto de cota: 3,5 mm (la UNSJ dice 4 mm, que no está en la serie normalizada).
- Ángulo de la flecha: 15°, el mínimo de ISO 129, el más cercano a la proporción 1:4.
- Vista posterior a la derecha (la norma permite derecha o izquierda).
- Alto del rótulo: 51 mm (suma de las cotas de la figura; el texto de la misma cartilla dice 50 mm).
- La clave `editable` de los campos del rótulo.

## Para revisar
- **Escalas:** las fuentes no coinciden. La UNSJ da para construcciones mecánicas 1:2,5 … 1:200 sin 1:2; la EIS-UNL da 1:1,25, 1:2, 1:2,5, 1:5, 1:7,5; ISO 5455 da 1:2, 1:5, 1:10… El JSON une ISO 5455 con la lista de la UNSJ. Conviene verificarlo con la IRAM 4505 vigente.
- **Margen de archivo:** las tres fuentes argentinas dicen 25 mm. La ISO 5457:1999 pediría 20 mm (dato de búsqueda, no verificado en la norma); se dejó el IRAM.
- **Rótulo:** la figura de la EET N.º 3134 debería coincidir con la figura 1 de la IRAM 4508:2008, pero no se pudo comparar con la norma. Si un profesor tiene la norma, conviene que revise la retícula.
- La norma IRAM 4502-24 (2008) usada en la EET N.º 3134 y la EIS-UNL fija los grupos; las longitudes de los trazos salen de ISO 128-20, que la IRAM 4502-20 adopta.
