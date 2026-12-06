# Fuentes de insumos

Bibliografía de `data/insumos.json` (cola, tapacantos, sobremedidas del macizo y espesor de la hoja de sierra). Consultadas el **2026-12-05**. Cada número lleva en el JSON una cita corta en `fuente` y su tipo en `tipo_fuente`.

**Regla (decidida por Camilo):** primero fuentes primarias (fabricantes, normas, bibliografía de carpintería). Si no hay, una secundaria seria marcada `secundaria`. Si no hay nada, `null`. No se inventó ningún número.

**Convenciones:**
- Pulgadas a mm: × 25,4 (1" = 25,4 mm; 1/4" = 6,35 mm).
- `consumo_g_m2` es por metro cuadrado de superficie encolada y por una cara. Si se encolan las dos caras, el doble.
- `sobrante_por_canto_mm` es el largo extra total de cada tira de tapacanto (los dos extremos juntos), que después se refila.
- Las sobremedidas del macizo son totales (no por lado): la pieza en bruto mide terminado + sobremedida.

## Primarias

| Fuente | Qué se tomó |
|---|---|
| Henkel, ficha técnica *Ponal Classic* (PVAc, D2), edición 08/09/2021. Copia: https://media.hornbach.ch/hb/technicaldatasheet/as.190312450.pdf | Consumo 150 g/m² según la absorción de la madera, cola aplicada en una cara en capa fina; en maderas duras, conviene encolar las dos caras. |
| Henkel Chile, ficha técnica *Agorex Cola Fría Madera*. https://dm.henkel-dam.com/is/content/henkel/tds-chile-agorex-cola-fria-madera | Consumo aprox. 200 g/m² (máximo del rango). |
| Canplast Sud, *Especificaciones Técnicas Tapacantos PVC* (2017), tabla 12.1. https://neufert-cdn.archdaily.net/uploads/product_file/file/28360/CPS_Especificaciones_Te%CC%81cnicas_cantos_de_PVC__1___1_.pdf | Espesor 0,45 mm (0,41 a 0,50) y 2,00 mm (1,80 a 2,20); anchos de 16 a 300 mm según el diseño; tolerancia de ancho ±0,5 mm. |
| Ostermann, *Real Wood Edgings* (https://www.ostermann.eu/en/advice/product-knowledge/edgings/real-wood-edgings) y ficha 070.8400 *Wood veneer edging Afzelia sanded* (https://ostermann.eu/en/product/0708400-wood-veneer-edging-afzelia-sanded) | Chapa de 0,5 mm (una hoja, respaldo de vellón); ancho 24 mm, rollo de 50 m. |
| Ostermann, *Manual Processing of Edgings*. https://www.ostermann.eu/en/advice/services/expert-advice/edgings/manual-processing-of-edgings | Refiladores de mano para cantos de hasta 1 mm; para 2 mm o más, fresadora. Para piezas redondas, sobrante de 2 a 5 cm (no se usó: es un caso especial). |
| Mersey Timber Ltd, *Melamine Edging Tape Fitting Guide* (2026). https://media.diy.com/is/content/KingfisherDigital/Marketplace/8974563211340_PRD_MP | Cortar el tapacanto unos 25 mm más largo que el canto y dejar un poco de sobrante en cada punta. |
| Freud, catálogo *LU Range – A complete range of circular saw blades for squaring saws* (MKFRM 269, F03FA25828 rev. 0). https://www.freudtools.com/gb/media/downloads/fr_k_csb_lu_product_finder_mkfrm_269_f03fa25828_rev0_eng_psw.pdf | Espesor de corte (B): LU3D para placa con incisor, 3,2 mm (250 y 300 mm) y 3,5 mm (350 mm); LU3A, igual. LU1C para cortar macizo al hilo, 3,2 mm (250, 300, 315 mm) y 3,5 mm (350 mm). LU1E de corte fino, 2,5 a 3,0 mm. |

## Secundarias

| Fuente | Qué se tomó |
|---|---|
| Multiplacas (distribuidor de placas y herrajes, Argentina), catálogo web *Tapacanto PVC – ABS*. https://www.multiplacas.com.ar/productos/tapacantos/tapacanto-pvc-abs/ | Anchos que se venden en Argentina: PVC 0,45 en 22, 29 y 50 mm; PVC 2 mm en 22 y 29 mm. Marcas: Rehau, Masisa, Uniborde, Artecola. |
| Fine Homebuilding, *Installing iron-on edging* (2005). https://finehomebuilding.com/2005/09/01/installing-iron-on-edging | Cortar cada tira de tapacanto «an inch or two» (25 a 51 mm) más larga, porque se refilan las puntas. |
| Woodcraft, *A Pro's Guide to Cut Lists*. https://www.woodcraft.com/blogs/shop-knowledge-guides/a-pro-s-guide-to-cut-lists | Sobremedida del macizo: al menos 1" de largo y 1/4" de ancho antes de cepillar. |
| WWGOA, *9 Steps to Sizing Rough Lumber*. https://www.wwgoa.com/post/9-steps-to-sizing-rough-lumber | Largo en bruto 1" más largo; ancho en bruto 1/4" más ancho; tablas de al menos 1/2" más anchas que la pieza. |
| Woodcraft Magazine, *Dressing Stock*. https://www.woodcraft.com/blogs/magazine/dressing-stock | Por lo menos 1/4" de ancho y «a couple inches» (unas 2") de largo de sobremedida; juntar piezas cortas en una tira. |

## Qué quedó en `null` o sin buscar
- Ninguno de los valores del JSON quedó en `null`.
- No se encontró la ficha de una cola vinílica de carpintería argentina con consumo en g/m². La ficha de Kekol K-1004 (800 g/m²) es de un adhesivo para parquet y no sirve. La propaganda de Fanacola habla de 200 g/m², pero no es una ficha técnica.
- No se encontró una ficha argentina de tapacanto de chapa natural con espesor y anchos. De Ostermann solo se pudo verificar el ancho de 24 mm.
- Espesor de corte de la sierra circular de mano: no se buscó (el JSON usa la sierra de mesa o escuadradora para el macizo).
- No se encontró sobremedida de espesor del macizo para cepillar (el esquema no la pide). WWGOA aconseja comprar la madera en bruto 1/4" más gruesa que la terminada.

## Para revisar
- Las sobremedidas del macizo vienen de revistas y sitios de carpintería de EE. UU. Si aparece un manual de carpintería en castellano (por ejemplo, de escuela técnica) con sobremedidas en mm, conviene reemplazarlas.
- Los anchos de tapacanto dependen del distribuidor: si la escuela compra en otro lado, ajustar la lista.
