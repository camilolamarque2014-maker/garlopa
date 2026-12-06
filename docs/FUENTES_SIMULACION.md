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
