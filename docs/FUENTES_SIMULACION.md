# Fuentes de los datos de simulación (`data/simulacion.json`)

Búsqueda hecha el 6 de diciembre de 2026 para la Fase 4 (flexión de estantes y vuelco). Regla: no inventar números. Las normas EN, ISO y ASTM son pagas, así que los valores salen de reproducciones o resúmenes serios y van marcados como `secundaria`. Lo que no tiene fuente quedó en `null`, con una nota.

## Fluencia (creep)

**Qué se usó.** El Eurocódigo 5 (EN 1995-1-1:2004, 3.1.4) da el coeficiente k_def según el material y la clase de servicio. Para una carga permanente, la flecha final es `u_fin = u_inst · (1 + k_def)` (EN 1995-1-1, 2.3.2.2). Por eso el factor del JSON es `1 + k_def`, en clase de servicio 1 (interior seco, que es el caso de un mueble).

La tabla se leyó en una reproducción: Swedish Wood (Swedish Forest Industries Federation), *Design of timber structures – Volume 2: Rules and formulas according to Eurocode 5*, UK Edition 1:2022, tabla 9.1, pág. 32, que cita «EN 1995-1-1:2004, 3.1.4».
PDF: https://www.universityofgalway.ie/media/timberengineeringresearchgroup/Design-of-timber-structures_Volume2_Rules-and-formulas-according-to-Eurocode-5.pdf

| Material (norma) | k_def clase 1 | Factor 1 + k_def |
|---|---|---|
| Madera maciza estructural (EN 14081-1), laminada, LVL | 0,60 | 1,60 |
| Contrachapado / multilaminado (EN 636, tipos 1–3) | 0,80 | 1,80 |
| OSB/3 y OSB/4 (EN 300) | 1,50 | 2,50 |
| OSB/2 | 2,25 | 3,25 |
| Aglomerado P4 y P5 (EN 312) | 2,25 | 3,25 |
| Aglomerado P6 y P7 | 1,50 | 2,50 |
| MDF.LA y MDF.HLS (EN 622-5) | 2,25 | 3,25 |
| Tablero duro (EN 622-2) | 2,25 | 3,25 |
| Tablero de densidad media MBH (EN 622-3) | 3,00 | 4,00 |

**Contraste con EE. UU.** El American Wood Council, en su FAQ «What is creep and how can I address it?» (27/09/2021, https://awc.org/faq/what-is-creep-and-how-can-i-address-it/), remite al NDS 3.5.2. Dice que la flecha a largo plazo es en promedio 1,5 veces la inicial en madera estacionada y 2,0 en madera verde, y que la flecha por fluencia puede ir de cero a dos veces la inicial. De ahí salen el `min` y el `max` de la madera maciza. Coincide con el «≈1,5–2» de la especificación.

**Ojo.** Los tableros de mueble comunes (aglomerado P2, melamina, MDF sin clasificar) no son estructurales y el Eurocódigo no los cubre. Para ellos se usó la clase estructural más parecida, y su fluencia real puede ser mayor. Para tableros el factor da bastante más que el «1,5–2» de la especificación: es un hallazgo y conviene que la sesión principal lo tenga en cuenta (y lo anote en DECISIONES.md).

**No se pudo leer.** El Wood Handbook (FPL-GTR-282, capítulo 5) devolvió 403 desde el sitio del Forest Products Laboratory, así que no se cita directamente.

## Empotramiento de un estante en ranura

No se encontró ninguna fuente seria que dé un grado de empotramiento para un estante encolado en una ranura. Queda en `null` y se recomienda calcular como apoyo simple, que es lo conservador.

## Presets de carga

- **Libros: 52,1 kg/m.** Harris Hyman, P.E., «Down With Sagging Shelves», *Journal of Light Construction*, New England Edition, abril de 1995 (https://www.jlconline.com/wp-content/uploads/sites/4/1995/practical-engineering-down-with-sagging-shelves-tcm96-1152873.pdf). El autor pesó sus libros técnicos: 35 lb/pie lineal (= 52,1 kg/m). El artículo también calcula con 60 lb/pie (89,3 kg/m) como carga pesada, y cita a *Architectural Graphic Standards*: 25 lb/pie³ (≈ 400 kg/m³). Es una revista técnica de construcción, así que va como fuente secundaria. Los 25 kg/m de la especificación quedan cortos para libros de tapa dura.
- **Estante de ensayo EN 16121: 150 kg/m² (200 en severidad 2).** Es un preset agregado. Danish Technological Institute, informe de ensayo 804821-1 rev 1 (25-06-2018), estantería ensayada según EN 16121:2017+A1:2017 y EN 16122:2012, ensayo 6.1.4 «Deflection of shelves»: 1,5 / 2,0 kg/dm². PDF: https://sbnl.be/media/24800/804821-1-rev-1-60_30-classic-steel-shelving-en-16121-uk.pdf
- **Vajilla: `null`.** No se encontró fuente.
- **Ropa doblada: `null` por m², con densidad en la nota.** La única fuente seria es la carga simulada de ropa de ASTM F2057-23: 8,5 lb/pie³ = 136 kg/m³ de volumen de cajón (resumen de la CPSC, ver abajo). No es una carga por superficie, por eso el valor queda en `null` y la nota explica cómo pasarla a kg/m² multiplicando por la altura del hueco.
- **Persona sentada: 110 kg.** Ficha de BSI de BS EN 12520:2010 (asientos domésticos): según el alcance, los ensayos se basan en personas de hasta 110 kg (https://knowledge.bsigroup.com/products/furniture-strength-durability-and-safety-requirements-for-domestic-seating-1). Esa edición está retirada; no se pudo verificar la de 2024 (la página de SGS devolvió 403). Las fuerzas de ensayo (1600 N, 1000 N, etc.) no se pudieron verificar y no se cargaron.
- **Televisor o equipo: `null`.** Depende del modelo; el usuario carga el peso de la ficha del fabricante.

## Vuelco

Fuente principal: CPSC, *Federal Register* 88 FR 28403, 4 de mayo de 2023, «Safety Standard for Clothing Storage Units» (16 CFR 1261), que hace obligatoria la ASTM F2057-23 para los muebles fabricados desde el 1 de septiembre de 2023 (https://www.govinfo.gov/content/pkg/FR-2023-05-04/html/2023-08997.htm). Complemento: CPSC, FAQ «Clothing Storage Units» (https://www.cpsc.gov/FAQ/Clothing-Storage-Units). Son resúmenes oficiales del organismo, no el texto de la norma: van como secundaria.

- **Alcance (1.1):** muebles de 27 in (686 mm) o más de alto, 30 lb (13,6 kg) o más de masa y 3,2 pie³ (90,6 dm³) o más de guardado cerrado. Excluye estanterías, bibliotecas, muebles de TV, de oficina y de comedor, entre otros.
- **9.2.1, carga de ropa simulada:** piso duro y nivelado, todas las puertas y cajones abiertos (menos los bloqueados por interbloqueo). Si lo extendido es el 50 % o más del volumen, los cajones se cargan con 8,5 lb/pie³. No debe volcar en 30 s. (La FAQ dice «más del 50 %».)
- **9.2.2, fuerza horizontal dinámica:** 10 lbf (44,5 N) en el agarre más alto, a no más de 56 in (1422 mm), aplicada en 5 s o más y mantenida 10 s o más.
- **9.2.3, alfombra con peso de niño:** taco de 0,43 in (10,9 mm) bajo las patas traseras, todo abierto, 60 lb (27,2 kg) en el frente del cajón o puerta que más favorezca el vuelco, durante 30 s.
- **Versión anterior:** según ASTM Newsroom, el peso de ensayo pasó de 50 lb a 60 lb en una revisión de F2057. Los 22,7 kg (50 lb) de la especificación corresponden a esas versiones viejas; en la versión vigente (F2057-23) son 27,2 kg.
- **No se pudo verificar:** cuánto se extiende cada cajón en el ensayo (hasta el tope, 2/3, etc.). Los resúmenes no lo dicen y la norma es paga. Por eso `como_se_abren_los_cajones` lo aclara.

**Referencia europea (en notas, no en valores):** según el informe DTI 804821-1, EN 16121 aplica estabilidad desde 650 mm de altura (450 mm en su anexo A). El ensayo EN 16122:2012, 11.2.2 (muebles de más de 1000 mm, cerrados) usa 350 N vertical + 50 N horizontal hacia afuera. No se pudo verificar dónde se aplica esa fuerza. El borrador EN 14749 + FprA1:2021 (resumen de CATAS) menciona 200 N horizontales en el medio del borde frontal superior, pero para muebles cargados y anclados al edificio, y es un borrador: no se usó.

## Qué quedó en `null`

- `empotramiento_ranura`: no hay fuente seria.
- Presets `vajilla` y `televisor`: no hay fuente (el televisor depende del modelo).
- Preset `ropa_doblada`: la fuente da kg/m³, no kg/m²; la conversión va en la nota.

---

# Fase 5: fijaciones, encolados y capacidad de uniones

Búsqueda hecha el 7 de diciembre de 2026. Misma regla: primaria primero, secundaria marcada, y `null` con nota si no hay nada. Todo lo nuevo está en `data/simulacion.json`, en `fijaciones` y `capacidades_uniones`.

## Fórmulas del Wood Handbook (`fijaciones`)

**Fuente.** USDA Forest Products Laboratory, *Wood Handbook: Wood as an Engineering Material*, FPL-GTR-190 (2010), capítulo 8 «Fastenings» (D. R. Rammer). Los servidores del USDA (research.fs.usda.gov, fpl.fs.usda.gov) devolvieron 403, igual que en la Fase 4. Se leyó la copia completa del capítulo que distribuye CED Engineering (curso S03-019), con las páginas originales del handbook (numeración 8-1 a 8-28): https://www.cedengineering.com/userfiles/S03-019%20-%20Wood%20as%20An%20Engineering%20Material%20-%20Fastenings%20-%20US.pdf. Las ecuaciones son imágenes dentro del PDF: se leyeron renderizando las páginas. La edición 2021 (FPL-GTR-282) no se pudo bajar (403), así que no se verificó si cambió algo.

| Clave | Fórmula (métrica) | Ecuación y página | Qué dice el original |
|---|---|---|---|
| `tornillo_extraccion` | p = 108,25 · G² · D · L | (8-10a), p. 8-10; variables en p. 8-11 | **Se confirma el 108,25 de la especificación.** p = carga última de extracción (N), alcanzada en 5–10 min. D = diámetro de la caña (mm). **L = penetración de la parte roscada** (mm). G = densidad relativa con peso anhidro y volumen al 12 %. Cara o canto de madera estacionada. Pre-agujero ~70 % del diámetro de raíz en coníferas y ~90 % en latifoliadas. Vale para los largos y calibres de la tabla 8-8 (12,7 a 76,2 mm); fuera de eso, el valor real suele ser menor. En pulgadas: 15 700. |
| `clavo_extraccion` | p = 54,12 · G^(5/2) · D · L | (8-1a), p. 8-2 | Clavo común liso, en la cara o el canto. L = penetración del clavo en la pieza que recibe la punta. Promedio de muchos ensayos. Clavo anillado: (8-2a) p = 73,11 · G² · D · L. |
| `tornillo_lateral` | p = K · D² | (8-13), p. 8-11; K en tabla 8-4, p. 8-5 | Es el método «pre-1991»: **carga en el límite de proporcionalidad**, no de rotura (deslizamiento de 0,18–0,25 mm, madera al ~15 %). K va de 23,17 a 44,13 N/mm² según el grupo y el rango de G (cargado en `k_por_densidad`). Con penetración de 7 D, la carga última es ~4 veces p. Condiciones: penetración ≥ 7 D, pieza lateral de densidad parecida y espesor ≈ la mitad de la penetración. |
| `tornillo_extraccion_tablero` (agregado) | P = K · D^(1/2) · (L − D/3)^(5/4) · G² | (8-12), p. 8-11 | Tornillos en aglomerado (K = 41,1 en cara, 31,8 en canto) y tablero de fibras (57,3 y 44,3). Se agregó porque los muebles de la app son casi todos de placa. |
| `tornillo_testa_fraccion` (agregado) | 0,75 | p. 8-11 | Tornillos en la testa: resultados erráticos, pero promedian el 75 % de los de cara o canto si no se raja. |
| `clavo_testa_fraccion` (agregado) | 0,5 (rango 0,5–0,75) | p. 8-4 | Clavos en la testa: del 50 al 75 % de la extracción lateral. Se cargó el mínimo por prudencia. |

**Ojo con G.** El handbook usa la densidad relativa con **peso anhidro** y volumen al 12 %. La app guarda la densidad al 12 % (masa y volumen al 12 %). Como la masa al 12 % es 1,12 veces la anhidra, G = ρ12 / (1000 · 1,12). Está escrito en la nota de cada `k` para que la sesión de código no use ρ12/1000 directo (daría un 25 % más de carga con G²).

## Encolado en la testa (`fijaciones.encolado_testa_fraccion`)

Wood Handbook FPL-GTR-190, capítulo 10 «Adhesives with Wood Materials: Bond Formation and Performance» (C. R. Frihart y C. G. Hunt), p. 10-18, «End-Grain Joints» y «End-to-Edge-Grain Joints». Copia: https://www.cedengineering.com/userfiles/S03-020%20-%20Wood%20as%20An%20Engineering%20Material%20-%20Adhesives%20with%20Wood%20Materials%20-%20US.pdf

- Testa contra canto (el caso del mueble): «difícil diseñar una unión simple que soporte una carga apreciable»; hay que usar tarugos, caja y espiga o rebajes. → **valor 0** (no cuenta). Es una conclusión cualitativa del handbook, no un número medido; la nota lo aclara.
- Testa contra testa: prácticamente imposible con técnicas comunes; con técnicas especiales, ~25 % de la resistencia a **tracción** paralela (no al corte, así que no se usó como fracción).
- Canto con canto: «casi tan fuerte como la madera» al corte paralelo. Respalda usar el corte paralelo de la madera sin reducción en ese caso.

## Capacidad de uniones (`capacidades_uniones`)

Cada fila tiene un campo extra `unidad` («N» o «N·mm»): en las filas de `momento` el `valor_n` está en **N·mm**, no en N.

| Fuente | Qué se tomó |
|---|---|
| Yüksel, M., Kılıç, H., Kuşkun, T. y Kasal, A. (2022). *Predictive expressions for withdrawal force capacity of various size of dowels from particleboard and medium density fiberboard*. Maderas. Ciencia y tecnología 24:36. doi 10.4067/s0718-221x2022000100436. HTML: https://www.redalyc.org/journal/485/48575019036/html/ | Tabla 1 (imagen): extracción de tarugos de haya Ø 8 con PVA, de canto (25 mm) y de cara (12 mm), en aglomerado de 610 kg/m³ y MDF de 740 kg/m³. Las otras penetraciones van en la nota. También hay Ø 6, Ø 10 y colas PU y D2 en la misma tabla. |
| Hu, W., Zhao, Y., Xu, W. y Liu, Y. (2024). *The Influences of Selected Factors on Bending Moment Capacity of Case Furniture Joints*. Applied Sciences 14(21):10044. doi 10.3390/app142110044. https://www.mdpi.com/2076-3417/14/21/10044 | Tabla 5: momento de esquinas en L de aglomerado de 18 mm (660 kg/m³), 80 mm de ancho: 2 excéntricas Hettich 6,1 N·m; 2 tarugos 5,9 N·m; excéntrica + tarugo 4,4 N·m. Pasado a N·mm. |
| Satinová, V., Jánošíková, S., Langová, N., Vidholdová, Z. e Iždinský, J. (2024). *The effect of type of wood-based recyclate and low-quality timber in particleboard on mechanical properties of furniture joints*. Acta Facultatis Xylologiae Zvolen 66(1):17-31. doi 10.17423/afx.2024.66.1.02. PDF: https://df.tuzvo.sk/sites/default/files/02.pdf | Solo la fila del aglomerado comercial P2 de 16 mm (719 kg/m³). Tabla 2: momento de esquina con 1 confirmat Ø 5 × 50 (10 410 N·mm) y con 1 tarugo Ø 6 × 30 encolado (5727 N·mm). Tabla 4: extracción de tornillo 3,5 × 30 de cara (864 N) y de canto (625 N). |
| Häfele U.K., catálogo *TCH Technology* 2023, p. 7.173. https://files.hafele.co.uk/CatalogFiles/www/23T7-173.pdf | Soportes de estante 282.04.711 y 282.38.502 (los de `herrajes.json`): «Load carrying capacity 80 kg» para 4 soportes con carga repartida, ensayo DIN EN 1727:1998-06. Se cargó 784,8 N por estante y 196,2 N por soporte (g = 9,81). |

**Leídos y no usados.** Podlena y otros (2018), BioResources 13(3):5179 (tarugos en probetas de haya: da tensiones en MPa, no fuerzas). Smardzewski y otros (2016), BioResources 11(1):1224 (uniones impresas en 3D). Janíková y otros (2025), Materials 18(9):2114 (Minifix en aglomerado, pero los valores solo están en gráficos). Häfele 23T7-156 (soporte oculto Triade, 15 kg por soporte: no es el herraje de la app).

**Sin dato (`null`).**
- `galletas`: el ensayo candidato (Turkish J. Agric. For. 28(5), 2004, esquinas con galletas en aglomerado y MDF) devolvió 403.
- `tornillo_oculto`: no se encontró un ensayo publicado y revisado; solo pruebas de aficionados.
- Minifix en extracción pura y tarugos en macizo: no se encontró un ensayo en N que se pudiera leer completo.

## Qué conviene que sepa la sesión de código
- Las filas de `momento` están en N·mm (campo `unidad`).
- `tornillo_lateral.k.valor` es `null` a propósito: K sale de `k_por_densidad` según el grupo (latifoliada o conífera) y G. Da carga de servicio (límite de proporcionalidad), no de rotura.
- `fijaciones` trae cuatro claves más que el esquema pedido (`tornillo_extraccion_tablero`, `tornillo_testa_fraccion`, `clavo_testa_fraccion` y los arreglos `k_por_densidad` / `k_por_caso`). Son campos nuevos: serde los ignora si la estructura no los declara.
