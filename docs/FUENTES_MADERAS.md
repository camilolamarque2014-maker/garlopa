# Fuentes de los datos de maderas y tableros

Bibliografía de `data/maderas.json` y `data/tableros.json`. Todas las fuentes se consultaron el **2026-12-04**. En los JSON, cada número lleva una cita corta en `fuente` y su tipo en `tipo_fuente`; acá está la referencia completa.

**Regla (decidida por Camilo):** primero fuentes primarias (ensayos de laboratorio publicados por institutos de investigación, normas, papers, fichas de fabricantes). Si no hay primaria, una secundaria seria, marcada como `secundaria`. Si no hay nada confiable, `null` y la madera queda con `datos_incompletos: true`. No se estimó ni se inventó ningún valor.

**Conversiones que se hicieron (no son estimaciones):**
- Tropix da la *specific gravity* al 12 % de humedad (masa y volumen al 12 %); multiplicada por 1000 da la densidad en kg/m³ al 12 %.
- The Wood Database da el MOE en GPa; se pasó a MPa (× 1000).
- Fenólico y multilaminado: la densidad se calculó con el peso por placa y las medidas nominales que declara el fabricante (lo dice la `nota`).

## Primarias

### CIRAD, Tropix (Francia)
CIRAD (Centre de coopération internationale en recherche agronomique pour le développement) e ITTO. *Tropix 7: fichas técnicas de maderas*. Propiedades medidas en madera madura, al 12 % de humedad: densidad, flexión estática (MOR), módulo de elasticidad, contracción total tangencial y radial. **No dan dureza Janka** (dan dureza Monnin, que no se convierte).
Índice: https://tropix.cirad.fr/en

| Ficha (cita en el JSON) | Especies que cubre la ficha | Se usó para | URL |
|---|---|---|---|
| IPE (act. 22/07/2025) | *Handroanthus* spp. (incluye *H. impetiginosa*) | lapacho | https://tropix.cirad.fr/FichiersComplementaires/EN/America/IPE%202026_EN.PDF |
| PAU MARFIM (act. 20/06/2024) | *Balfourodendron riedelianum* | guatambú blanco | https://tropix.cirad.fr/FichiersComplementaires/EN/America/PAU_MARFIM%202026_EN.PDF |
| MUIRACATIARA / GONÇALO ALVES (act. 16/05/2025) | *Astronium* spp. (incluye *A. balansae*) | urunday | https://tropix.cirad.fr/FichiersComplementaires/EN/America/MUIRACATIARA___GONCALO_ALVES%202026_EN.PDF |
| CEDRO (act. 04/06/2024) | *Cedrela* spp. (incluye *C. fissilis* y *C. odorata*) | cedro misionero | https://tropix.cirad.fr/FichiersComplementaires/EN/America/CEDRO%202026_EN.PDF |
| FREIJO (act. 16/05/2025) | *Cordia goeldiana*, *C. trichotoma*, *Cordia* p.p. | petiribí | https://tropix.cirad.fr/FichiersComplementaires/EN/America/FREIJO%202026_EN.PDF |
| CEREJEIRA (act. 04/06/2024) | *Amburana cearensis* | cerejeira | https://tropix.cirad.fr/FichiersComplementaires/EN/America/CEREJEIRA%202026_EN.PDF |
| RED GRANDIS (act. 30/10/2024) | *Eucalyptus grandis* | eucalipto grandis | https://tropix.cirad.fr/FichiersComplementaires/EN/America/RED_GRANDIS%202026_EN.PDF |
| PARANA PINE (act. 30/07/2024) | *Araucaria angustifolia* | pino Paraná | https://tropix.cirad.fr/FichiersComplementaires/EN/America/PARANA_PINE%202026_EN.PDF |
| TEAK (act. 21/05/2024) | *Tectona grandis* | teca | https://tropix.cirad.fr/FichiersComplementaires/EN/America/TEAK%202026_EN.PDF |
| OAK (act. 30/08/2025) | *Quercus robur*, *Q. petraea* | roble | https://tropix.cirad.fr/FichiersComplementaires/EN/Tempered/OAK%202026_EN.PDF |
| BEECH (act. 30/10/2024) | *Fagus sylvatica* | haya | https://tropix.cirad.fr/FichiersComplementaires/EN/Tempered/BEECH%202026_EN.PDF |
| ASH (act. 30/03/2026) | *Fraxinus excelsior* | fresno | https://tropix.cirad.fr/FichiersComplementaires/EN/Tempered/ASH%202026_EN.PDF |
| WALNUT (act. 20/05/2024) | *Juglans regia* | nogal | https://tropix.cirad.fr/FichiersComplementaires/EN/Tempered/WALNUT%202026_EN.PDF |
| POPLAR (act. 11/09/2024) | *Populus* p.p. | álamo | https://tropix.cirad.fr/FichiersComplementaires/EN/Tempered/POPLAR%202026_EN.PDF |

Fichas descargadas y descartadas porque son de otra especie: CABREUVA (es *Myroxylon*, no el incienso *Myrocarpus*), TIMBORANA (es *Pseudopiptadenia*, no el timbó), CHERRY (*Prunus avium*, no *P. serotina*), GREAT MAPLE (*Acer pseudoplatanus*, no *A. saccharum*).

### Pérez Galaz 1987 (INFOR, Chile)
Pérez Galaz, V. (1987). Agrupamiento de especies madereras que crecen en Chile según sus propiedades mecánicas. *Ciencia & Investigación Forestal*, 1(1), 89–103. Instituto Forestal (INFOR). https://doi.org/10.52904/0718-4646.1987.27 — PDF: https://revista.infor.cl/index.php/infor/article/download/27/22/29
- **Tabla 6** (estado seco, 12 %): módulo de rotura y módulo de elasticidad en flexión, ensayos del INFOR con probetas libres de defectos. Se usó para raulí, lenga, coihue y ciprés de la cordillera.
- **Tabla 13**: densidad aparente (12 %) de las mismas especies.
- El PDF es un escaneo: los valores se leyeron mirando la imagen de la tabla, no con OCR.

### Fichas de fabricantes de tableros
- Arauco Argentina (Alto Paraná). *Ficha técnica Trupán MDF Estándar* (código 12652, septiembre de 2010). https://arauco.com/argentina/wp-content/uploads/sites/15/2018/02/Ficha-T%C3%A9cnica-Trupan-MDF-Argentina-1.pdf — densidad, MOR, MOE, espesores y placa de 1,83 × 2,60 m. Imprime las unidades como «N/m2»: por el orden de magnitud son N/mm².
- Sonae Arauco. *PB P2 Ecoboard, ficha técnica* (TDS.02.11.SAI.R01). https://www.sonaearauco.com/media/0njb2jd3/tds0211sair01_pb-p2-ecoboard_sp.pdf — aglomerado P2 según EN 312: densidad (EN 323), resistencia y módulo en flexión (EN 310, mínimos).
- LP Chile. *LP OSB 3, technical sheet* (2026). https://lpchile.cl/wp-content/uploads/2026/01/Ficha-OSB-3-ingles.pdf — requisitos EN 300 OSB/3 (flexión y módulo, EN 310), medidas y espesores.
- Sonae Arauco. *AGEPAN OSB 3 Ecoboard, ficha técnica* (mayo de 2025). https://www.sonaearauco.com/media/mgrgilok/es-tds-agepan-osb-3-ecoboard.pdf — densidad ≥ 600 kg/m³.
- Betanzos HB. *Ficha técnica Tablex ST Estándar* (tablero duro de fibras HB, valores según EN 622-2 y EN 13986). Copia consultada en: https://assets.leroymerlin.es/is/content/lmes/84956556-0170q-es/tablex-crudo-1220x610x3mm.pdf — densidad (EN 323) y resistencia a la flexión (EN 310), mínimos.
- Arauco Chile. *Ficha técnica Araucoply Estructural* (código 3849, enero de 2021), contrachapado de pino radiata con adhesivo fenol-formaldehído. https://arauco-qas.arauco.com/chile/wp-content/uploads/sites/14/2021/02/10_3849_PDF_WEB_CHILE_ARAUCO_FICHA_TECNICA_ARAUCOPLY_ESTRUCTURAL_14Ene_21.pdf — medidas, espesores y peso por placa.
- Arauco. *Ficha técnica Araucoply Mueblería* (código 2757, agosto de 2019). https://tablered.mx.arauco.com/fichas/araucoply-muebleria.pdf — medidas, espesores y peso por placa.

## Secundaria

### The Wood Database
Meier, E. *The Wood Database*. https://www.wood-database.com/ — compila valores de fuentes originales (Wood Handbook del USDA, Chudnoff, etc.); en algunas páginas no figura la fuente de cada número. Se usó para la **dureza Janka** de casi todas las especies (Tropix no la da) y para todos los datos de las especies sin ficha primaria accesible.

Páginas usadas: quebracho, algarrobo-blanco, black-mesquite (solo en notas), pink-lapacho, amendoim, english-oak, white-oak y red-oak (solo en notas), european-beech, hard-maple, chinaberry, afata, cerejeira, rose-gum, english-walnut, black-walnut (en notas), black-cherry, european-ash, white-ash (en notas), teak, loblolly-pine, slash-pine (en notas), parana-pine, eastern-cottonwood, white-willow, black-willow (en notas), paulownia. Todas con la forma `https://www.wood-database.com/<página>/`.

## Citada solo en notas
- Dirección de Producción Forestal (MAGyP, Argentina). *Pinus taeda L. Familia Pinaceae* (ficha DPF 2014). https://www.magyp.gob.ar/sitio/areas/desarrollo-foresto-industrial/silvicultura/_archivos/000000_Pinus%20taeda%20L.%20Familia%20Pinaceae.pdf — densidad 0,43 g/cm³ del pino taeda argentino.

## Lo que no se pudo usar (para completar más adelante)
- **Wood Handbook** (USDA FPL, FPL-GTR-282, 2021; también GTR-190, 2010) y **Chudnoff, *Tropical Timbers of the World*** (USDA Agriculture Handbook 607, 1984): son las primarias de referencia para casi todas las especies importadas y muchas sudamericanas, pero los servidores (research.fs.usda.gov, fpl.fs.usda.gov, apps.dtic.mil y la copia de arb.ca.gov) rechazaron la descarga automática (HTTP 403). Con el PDF a mano se pueden pasar a primarias muchos datos que hoy son secundarios (roble blanco, arce, cerezo, pinos, sauce, kiri, quebracho, algarrobo, viraró).
- **INTI**, Martinuzzi, F. (2013), *Fichas tecnológicas de maderas nativas y exóticas comerciales cultivadas de la República Argentina*: figura en el catálogo de INTI, pero no se encontró el texto en línea. Es la mejor candidata para incienso, anchico, guayubira y timbó.
- **Tortorelli, *Maderas y bosques argentinos***: no está en línea.
- **DELTA, *Commercial timbers*** (Richter y Dallwitz): solo da densidad básica, no densidad al 12 % ni propiedades mecánicas.
- **Fichas de especies de la DPF (MAGyP)**: dan la densidad al 15 % y datos cualitativos; no sirven para los campos pedidos.
- Para MOE y MOR del fenólico y del multilaminado no se encontró una ficha accesible (las de Arauco no los informan).

## Resumen de qué fuente quedó en cada dato

| Madera | Densidad kg/m³ | Janka N | MOE MPa | MOR MPa | Contr. T % | Contr. R % |
|---|---|---|---|---|---|---|
| Quebracho colorado | 1205 (WDb) | 15702 (WDb) | 14580 (WDb) | 144.9 (WDb) | 6 (WDb) | 3.8 (WDb) |
| Algarrobo | 785 (WDb) | 7560 (WDb) | 6080 (WDb) | 63.1 (WDb) | 3.1 (WDb) | 2.2 (WDb) |
| Lapacho | 1040 (Tropix) | 11850 (WDb) | 22760 (Tropix) | 166 (Tropix) | 6.4 (Tropix) | 5.1 (Tropix) |
| Incienso | — | — | — | — | — | — |
| Anchico colorado | — | — | — | — | — | — |
| Viraró | 800 (WDb) | 7940 (WDb) | 12210 (WDb) | 108.8 (WDb) | 6 (WDb) | 3.4 (WDb) |
| Guatambú blanco | 820 (Tropix) | — | 15850 (Tropix) | 131 (Tropix) | 8.6 (Tropix) | 4.9 (Tropix) |
| Guayubira | — | — | — | — | — | — |
| Urunday | 800 (Tropix) | — | 16500 (Tropix) | 96 (Tropix) | 7.9 (Tropix) | 4.3 (Tropix) |
| Roble | 740 (Tropix) | 4980 (WDb) | 13300 (Tropix) | 105 (Tropix) | 9.7 (Tropix) | 4.5 (Tropix) |
| Haya | 710 (Tropix) | 6460 (WDb) | 15300 (Tropix) | 111 (Tropix) | 11.6 (Tropix) | 5.7 (Tropix) |
| Arce duro | 705 (WDb) | 6450 (WDb) | 12620 (WDb) | 109 (WDb) | 9.9 (WDb) | 4.8 (WDb) |
| Cedro misionero | 460 (Tropix) | — | 9210 (Tropix) | 62 (Tropix) | 6 (Tropix) | 3.9 (Tropix) |
| Paraíso | 610 (WDb) | 4400 (WDb) | 8970 (WDb) | 97.2 (WDb) | 8.5 (WDb) | 5 (WDb) |
| Petiribí | 580 (Tropix) | 5020 (WDb) | 17270 (Tropix) | 86 (Tropix) | 6.3 (Tropix) | 4.3 (Tropix) |
| Cerejeira (roble del país) | 590 (Tropix) | 3510 (WDb) | 10980 (Tropix) | 73 (Tropix) | 4.5 (Tropix) | 2.4 (Tropix) |
| Eucalipto grandis | 600 (Tropix) | 5600 (WDb) | 15200 (Tropix) | 103 (Tropix) | 10 (Tropix) | 5.8 (Tropix) |
| Raulí | 539 (Pérez 1987) | — | 9787 (Pérez 1987) | 76.9 (Pérez 1987) | — | — |
| Lenga | 584 (Pérez 1987) | — | 9973 (Pérez 1987) | 86.6 (Pérez 1987) | — | — |
| Coihue | 663 (Pérez 1987) | — | 13043 (Pérez 1987) | 90.6 (Pérez 1987) | — | — |
| Nogal | 660 (Tropix) | 5410 (WDb) | 11800 (Tropix) | 117 (Tropix) | 7.5 (Tropix) | 5.5 (Tropix) |
| Cerezo | 560 (WDb) | 4230 (WDb) | 10300 (WDb) | 84.8 (WDb) | 7.1 (WDb) | 3.7 (WDb) |
| Fresno | 680 (Tropix) | 6580 (WDb) | 12900 (Tropix) | 113 (Tropix) | 9.6 (Tropix) | 5.7 (Tropix) |
| Teca | 670 (Tropix) | 4740 (WDb) | 13740 (Tropix) | 98 (Tropix) | 4.7 (Tropix) | 2.6 (Tropix) |
| Pino elliottii / taeda | 570 (WDb) | 3070 (WDb) | 12300 (WDb) | 88.3 (WDb) | 7.4 (WDb) | 4.8 (WDb) |
| Pino Paraná | 540 (Tropix) | 3610 (WDb) | 12980 (Tropix) | 89 (Tropix) | 7.4 (Tropix) | 3.8 (Tropix) |
| Ciprés de la cordillera | 546 (Pérez 1987) | — | 8532 (Pérez 1987) | 63.7 (Pérez 1987) | — | — |
| Álamo | 450 (Tropix) | 1910 (WDb) | 9800 (Tropix) | 62 (Tropix) | 8.3 (Tropix) | 4.8 (Tropix) |
| Sauce | 400 (WDb) | 2530 (WDb) | 7760 (WDb) | 56.2 (WDb) | 7.2 (WDb) | 4.2 (WDb) |
| Timbó | — | — | — | — | — | — |
| Kiri (paulownia) | 280 (WDb) | 1330 (WDb) | 4380 (WDb) | 37.8 (WDb) | 3.9 (WDb) | 2.4 (WDb) |

## Fase 5: corte paralelo a la veta y adhesión interna (consultado el 2026-12-07)

### Corte paralelo (`corte_paralelo_mpa` en `data/maderas.json`)
Fuente: USDA FPL, *Wood Handbook* FPL-GTR-190 (2010), capítulo 5 «Mechanical Properties of Wood» (D. E. Kretschmann), tablas 5-3a (maderas de EE. UU.) y 5-5a (importadas), columna «Shear parallel to grain», madera al 12 %. El USDA devolvió 403; se leyó la copia completa de CED Engineering (curso S04-019): https://www.cedengineering.com/userfiles/S04-019%20-%20Wood%20as%20An%20Engineering%20Material%20-%20Mechanical%20Properties%20of%20Wood%20-%20US.pdf. Son ensayos de probetas libres de defectos (ASTM D143); la tabla da kPa y se pasó a MPa (÷ 1000). Tropix, The Wood Database y Pérez Galaz 1987 no publican el corte.

Solo se cargó cuando el handbook trae **la misma especie** (o un grupo que la incluye). Cuando trae otra especie del mismo género, quedó en `null` y el número va en la nota.

| Madera | Corte MPa | Fila del handbook |
|---|---|---|
| Lapacho | 14,2 | 5-5a Ipe (Tabebuia spp., lapacho group) |
| Roble | 12,3 (máx. 13,8) | 5-3a Northern red oak / White oak |
| Arce duro | 16,1 | 5-3a Sugar maple |
| Cedro misionero | 7,6 | 5-5a Spanish-cedar (Cedrela spp.) |
| Nogal | 9,4 | 5-3a Black walnut |
| Cerezo | 11,7 | 5-3a Black cherry |
| Fresno | 13,2 | 5-3a White ash |
| Teca | 13,0 | 5-5a Teak |
| Pino elliottii / taeda | 9,6 (máx. 11,6) | 5-3a Loblolly / Slash pine |
| Pino Paraná | 11,9 | 5-5a Parana-pine |
| Álamo | 6,4 (5,9–7,4) | 5-3a Eastern cottonwood; rango con aspen |
| Sauce | 8,6 | 5-3a Black willow |

**En `null`:** quebracho, algarrobo, incienso, anchico, viraró, guatambú (el handbook lo trae sin corte), guayubira, urunday (el handbook trae *Astronium graveolens*, 13,5 MPa), haya (trae *Fagus grandifolia*, 13,9 MPa), paraíso, petiribí, cerejeira, eucalipto grandis, raulí, lenga, coihue, ciprés, timbó y kiri. Candidatas para completar: las fichas de INTI (Martinuzzi 2013, no están en línea), el estudio del INTA Montecarlo sobre *E. grandis*, el de Misiones sobre paraíso y kiri (Floresta 36(2)) y un paper sobre un clon de *Paulownia* (Eur. J. Wood Wood Prod., doi 10.1007/s00107-020-01497-x; 4,1 MPa según el buscador, sin verificar).

### Adhesión interna (`adhesion_interna_mpa` en `data/tableros.json`)
Se releyeron las mismas fichas de fabricante de la tabla de arriba:
- Sonae Arauco, PB P2 Ecoboard: cohesión interna (EN 319) ≥ 0,35 N/mm² de >13 a 20 mm, ≥ 0,30 de >20 a 25 mm → melamina y aglomerado.
- Arauco, Trupán MDF Estándar: «Cohesión interna» 1 (3 y 5,5 mm) y 0,9 (9 a 30 mm) → MDF y enchapado.
- LP Chile, LP OSB 3: internal bond 0,34 / 0,32 / 0,30 N/mm² según el espesor → OSB.
- Betanzos, Tablex ST: tracción perpendicular (EN 319) ≥ 0,90 N/mm² de 2,5 a 3,2 mm → hardboard.
- Fenólico y multilaminado: `null`. En el contrachapado no se ensaya la adhesión interna sino la calidad del encolado (EN 314).

Son los mínimos que declara cada fabricante (requisitos de EN 312, EN 622, EN 300), no promedios medidos.
