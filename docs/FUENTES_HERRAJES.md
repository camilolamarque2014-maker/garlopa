# Fuentes de herrajes, ensambles y herramientas

Bibliografía de `data/herrajes.json`, `data/ensambles.json` y `data/herramientas.json`. Consultadas el **2026-12-05**. Cada número lleva en el JSON una cita corta en `fuente` y su tipo en `tipo_fuente`.

**Regla (decidida por Camilo):** primero fuentes primarias (fabricantes, normas, bibliografía de carpintería). Si no hay, una secundaria seria marcada `secundaria`. Si no hay nada, `null`. No se inventó ningún número.

**Convenciones:**
- Las medidas que dan nombre al producto (tarugo 8 × 35, tornillo 3,5 × 16, confirmat 7 × 50) son nominales: `fuente` dice «Designación comercial nominal» y `tipo_fuente` es `null`.
- `resistencia` y `facilidad` (1 a 5) son **criterio del proyecto**, no datos medidos. Cuando hay un ensayo que lo respalda, va en `fuente` y en `nota`. Si no, `fuente` es `null` y la `nota` explica el criterio.
- Pulgadas a mm: × 25,4. Libras a kg: × 0,4536. Las fracciones (por ejemplo 1/4" sobre 3/4" = 0,333) se calcularon de los ejemplos de la fuente y la `nota` lo dice.
- Interpretación de `contactos`: `a_tope_l` incluye la puerta superpuesta sobre el canto del lateral; `paralelas_con_luz`, la corredera y la puerta interior; `esquina`, encuentro de extremos (marcos, ingletes).

## Primarias

| Fuente | Qué se tomó |
|---|---|
| Blum Inc., *Concealed hinges* (catálogo, © 2016). Copia: https://s3.amazonaws.com/s3-absupply-net/pdf/blum_hinge_catalog.pdf | Quick reference (p. 2): cazoleta Ø 35 × 13, agujeros de fijación a 45 mm, Ø 8, corridos 9,5 mm; fórmula de solape; gráfico de bisagras por alto y peso (leído del gráfico). CLIP top 110°, tablas de solape: distancia fija 11 / 1,5 / −7 y solape por C de 3 a 7 mm para codos 0, 9 y 18. p. 57: placa de montaje a 37 mm, agujeros a 32 mm, tornillos sistema Ø 5. Índice: aperturas 95°, 107°, 110°, 120°, 155°, 170°. |
| Häfele America, catálogo *Connectors and Shelf Supports* (Rafix Installer Kit, pp. 11.16–11.17) y *Consumables and Tools* (p. 12.93). Copia: https://s3.amazonaws.com/s3-absupply-net/pdf/hafele/001-24-426-connectors-and-shelf-supports-connectors-s11-16-s11-17-s11-31-s12-93.pdf | Sistema 32: agujeros Ø 5, a 37 mm, paso 32. Mechas de 15 mm (001.24.443) y 35 mm (001.04.157). |
| Accuride, hoja técnica 3832E / 3834E. Copia: https://res.cloudinary.com/amerhart/image/upload/Documents/Product/3832E%20Technical%20Sheet.pdf | Luz por lado 12,7 +0,8/−0; largos 250–700 mm; carga 45,5 kg; alto 45,7; paso 32 y retiro 37,0; retroceso con frente interior; tornillos. |
| Grass America, *Epoxy Roller Slides* (RSS-06/18). https://res.cloudinary.com/amerhart/image/upload/Documents/Product/Roller%20Slides%20Spec%20Sheet.pdf | Correderas de rueditas: luz 12,7; largos 250–800; cargas 75/100/125 lb; ancho máx. 36"; paso 32. |
| USDA FPL, *Wood Handbook* FPL-GTR-190 (2010), cap. 8 *Fastenings* (Rammer). El servidor del USDA rechazó la descarga; se leyó la copia textual en https://www.cedengineering.com/userfiles/S03-019%20-%20Wood%20as%20An%20Engineering%20Material%20-%20Fastenings%20-%20US.pdf | Pre-agujero 70 % (blandas) / 90 % (duras) del diámetro de raíz; aglomerado 50–90 %; distancias al extremo y al borde; penetración 7 diámetros; testa 75 %; K del aglomerado; tirafondos; tabla 8–9 (calibre #8 = 4,17 mm). |
| Kreg Tool, manual *Kreg Jig K5* (NK8814 v3, 2018). https://www.kregtool.com/on/demandware.static/-/Library-Sites-RefArchSharedLibrary/default/dwbda477b7/manuals/K5_NA.pdf | Largo de tornillo por espesor; rosca gruesa #8 / fina #7; sin pre-agujero; primer agujero a 51 mm y luego cada 152–203 mm. |
| Kreg Tool, *Easy-Set Pocket-Hole Drill Bit* KPHA300. https://kregtool.com/store/c22/kreg-jigreg-accessories/p519/kreg-easy-set-pocket-hole-drill-bit | Mecha escalonada de 3/8". |
| Häfele U.K., catálogo *TCH Technology* 2023, sección 7: p. 7.18 «Ixconnect Minifix C100 spreading bolts» (https://files.hafele.co.uk/CatalogFiles/www/23T7-18.pdf) y p. 7.21 «Minifix standard S200 bolts» (https://files.hafele.co.uk/CatalogFiles/www/23T7-21.pdf) | Minifix: agujero del perno en la cara con 12 mm de profundidad (cota del dibujo de perforación; Ø 5, 8 o 10 según el perno); agujero del canto Ø 8; «Distance A = 1/2 wood thickness»; B 24 o 34. Perno S200: para agujero Ø 5, cabeza Ø 6,5, camisa Ø 7,5 (262.27.670 / 262.28.670). |
| Kreg Tool, *How Pocket Holes Work - A Visual Guide* (https://learn.kregtool.com/?p=1269) | Tornillo oculto: la mecha entra a 15°; el piloto llega casi hasta el extremo de la tabla, sin salir. |
| Kreg Tool, manual *Kreg Pocket-Hole Jig K4* (2023). https://www.kregtool.com/on/demandware.static/-/Library-Sites-RefArchSharedLibrary/default/dw9c8fc95d/manuals/K4_NA_2023.pdf | El tornillo debe salir cerca del centro del espesor de la pieza perforada. |
| Kreg Tool, *How To Use a Kreg Pocket Hole Jig* (https://learn.kregtool.com/learn/how-to-use-kreg-pocket-hole-jig/) | El tornillo entra por lo menos 1/2" (12,7 mm) en la segunda pieza; se perfora hasta que el tope de la mecha toca la guía. |
| wolfcraft GmbH, *ABC für Holzverbindungen* (2014). https://www.wolfcraft.com/fileadmin/users/redakteur/redakteur_upload/Projekte/Holverbindungen/Holzverbinden.pdf | Tarugos: Ø de 2/5 a 3/5 del espesor, tabla 6/8/10 mm por espesor, profundidad máx. 2/3 en la cara, 2–3 mm de luz para cola, ejemplo 18 mm / 40 mm, centrado. Galletas 0/10/20 por espesor. Undercover Jig: tornillos 4 × 25/30/40/60. Hileras de 32 mm. |
| wolfcraft GmbH, hoja *Dübel-Set Ø 10 mm* (2022). https://www.globus-baumarkt.de/media/40/82/98/1665231784/4006885291805_b3e7ee1a69e84cb1c64aa99495f8489c__109009219.pdf | Mecha de 10 mm para tarugos de 10. |
| Lamello AG, folleto *Lamello System* (EN), pp. 8–9. https://lamello.com/fileadmin/Downloads/Broschueren/Lamello_System/PDF/Lamello_System_Broschuere_EN.pdf | Galletas 0, 10 y 20: medidas, ranura de 4 mm, profundidad 8 / 10 / 12,3 mm, espesor mínimo 9 / 11 / 13 mm. |
| Fairham, W., *Woodwork Joints*, Evans Bros. (Project Gutenberg #21531). https://gutenberg.org/files/21531/21531-h/21531-h.htm | Media madera a la mitad; espiga 1/3; caja a 7/8 del montante; cuñas; horquilla en tercios; cola de milano 1 en 8 (nunca más que 1 en 6); solape de 1/4" en la cola ciega; tarugos a 9–10" en uniones de cantos; inglete a 45°; lengüetas sueltas de 7/8". |

## Secundarias

| Fuente | Qué se tomó |
|---|---|
| Datos de Häfele reproducidos en la tienda HWT-Pro (hwt-pro.com): carcasa Minifix 15 (262.26.033), perno S100 (262.28.920), Confirmat 7 × 50 (264.43.111). El sitio de Häfele rechazó las descargas (HTTP 403). | Minifix: Ø 15, profundidad y cota A por espesor, cota B de 24 o 34 mm, agujero de canto Ø 8, perno en Ø 5 con rosca de 8/11/15 mm. Confirmat: agujero Ø 5. La página de la carcasa se contradice (Ø 8 y Ø 7) en el agujero del perno: se tomó 8, que confirma la del perno. |
| Datos de Häfele reproducidos en la tienda Home Decor Hardware (homedecorhardware.com): soportes de estante 282.04.711 y 282.38.502 | Soporte de estante: agujero Ø 5, perno de 8 mm de largo; el 282.38.502 mide 23 mm de largo y asoma 3,5 mm para apoyar. |
| SPAX, mecha para confirmat FWF004427 (tienda Hranipex) y QuickScrews, mecha escalonada (tienda HardwareHut) | Piloto de 5 mm; escalones 5 / 7 / 10 mm (la tienda no dice cuál es cuál). |
| Frid, T., *Mortise and tenon*, Fine Woodworking n.º 3 (1976); Rodriguez, M., *11 Mortise-and-Tenon Variations* (FWW 2019), *All About Rabbet and Dado Joints*, *All About Box Joints*, *All About Spline Joints* (FWW 2005), *A Lesson in Basic Joinery* (FWW 2005) | Espiga 1/3 (refuerzo de Fairham); rebaje ~1/3; ranura para estante 1/3, nunca más de 1/2; dedos de la mitad del espesor; lengüeta de 1/4" en 3/4". |
| Caspar, T., *Haunched Mortise & Tenon*, Popular Woodworking | Luz de 1/16" a 1/8" en el fondo de la caja; diente a 1/2" de la punta. |
| Moore, D. y McKenna, T., *Joinery Shootout*, FWW n.º 203 (2009) | Solo el resultado visible sin suscripción: la media madera fue la más fuerte y la espiga corta la más débil. |
| Wandel, M., *Wood joint strength testing*, https://woodgears.ca/joint_strength/ | Cargas de rotura de caja y espiga, tarugos, tornillo oculto, tornillo en testa y a tope, usadas para ordenar `resistencia`. |

## Qué quedó en `null`
- Pre-agujero en mm de los tornillos de 3,5 y 4 mm: solo hay fracciones del diámetro de raíz (Wood Handbook) y no se encontró el diámetro de raíz con fuente. Diámetro de cabeza y avellanado.
- Confirmat: diámetro de cabeza y distancia mínima al canto.
- Tornillo pocket: diámetro del piloto de la mecha escalonada (una tienda daría 3/16", sin verificar) y profundidad de perforación en mm (Kreg la regula con el bloque según el largo del tornillo, sin dar mm).
- Minifix: largo del agujero del perno en el canto (el dibujo de Häfele lo muestra llegando hasta el agujero de la excéntrica, sin cota propia) y largo total del perno.
- Bisagra: profundidad de los agujeros de Ø 8; la apertura de 165° de la especificación (Blum tiene 155° y 170°).
- Sistema 32: profundidad del agujero. Solo se sabe que el perno soporte de Häfele mete 8 mm (dato de tienda).
- Correderas: largos intermedios de las de rueditas, posición de sus agujeros, y las de cierre suave.
- Ensambles: distancia mínima del tarugo al canto y separación máxima en placas, distancia de la caja al extremo, ranura del fondo (profundidad, retiro, ancho), espesor de la lengüeta en ranura y lengüeta, profundidad de la cola deslizante, estaquillas, separación de galletas.

## Para revisar
- La regla de 1:6 en blandas y 1:8 en duras de la cola de milano aparece en muchos sitios, pero no se pudo verificar en una fuente primaria; se usó Fairham (1 en 8, nunca más que 1 en 6).
- La lista de `contactos` no tiene un tipo para unir tablas canto con canto en el mismo plano.

## Tiradores (Fase 5, consultado el 2026-12-07)

| Fuente | Qué se tomó |
|---|---|
| Hettich, *Hettich data in imos* (lista de la colección de manijas ProDecor, PDF de julio de 2025). https://www.hettich.com/fileadmin/Hettich_International/Planning/imos/Infosheet_Hettich_Prodecor_Handle_collection.pdf | Manija de barra **Hale**, Ø 12: 96 mm entre agujeros, L 156, H 35 (art. 9070674 / 9070807); 128 mm, L 188, H 35 (9070750 / 9070809); 160 mm, L 220, H 35 (9070796 / 9070811). Pomo **Cirpi**: Ø 30, H 27 (9070581, 9070585, 9070586, 9070589). |
| Tienda en línea de Hettich (shop.hettich.com), títulos de los artículos 9070809 y 9306950 | Contraste: «Bar handle Hale, drill hole spacing 128 mm, L 188 mm, H 35 mm, ø 12 mm» y la de 96 mm con L 156. Coinciden con el PDF. |

- Es la ficha del fabricante: va como **primaria**. El PDF lleva la marca «Restricted» en el encabezado, pero está publicado en hettich.com sin acceso restringido.
- «sobresale» = H de Hettich (alto total de la manija sobre el frente). «diámetro» = ø de la barra o del pomo.
- La misma lista trae la manija Salvia en Ø 10, 12 y 14 con las mismas medidas, por si hace falta otro diámetro.
- **Sin dato:** un tirador de tipo `perfil` (el esquema lo admite, pero no se cargó ninguno: la lista solo trae un perfil continuo de 2900 mm, Mosena, sin cotas de sección).
