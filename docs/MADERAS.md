# Catálogo de maderas y tableros

> **Importante para Claude Code:** las densidades son aproximadas (madera seca al aire, ~12% de humedad) y sirven como punto de partida. Al generar `data/maderas.json`:
> - verificá cada valor y completá Janka, MOE, MOR y contracciones con fuentes confiables (Wood Handbook del USDA, INTI, bibliografía forestal argentina, fichas técnicas de fabricantes para tableros);
> - citá la fuente en cada dato;
> - si no hay dato confiable, poné `null`. No inventes.

**Cómo se clasifican:** "dura / semidura / blanda" es la clasificación que se usa en el comercio y en el taller. Tiene que ver con la densidad y la dureza, pero no es un corte exacto. Ojo: en inglés, *hardwood* significa "árbol de hoja ancha" (botánica), no "madera dura": la balsa es hardwood y es blandísima.

---

## Maderas duras
Muy resistentes y pesadas, aguantan el desgaste. Son más difíciles de trabajar: desafilan rápido las herramientas y casi siempre hay que pre-agujerear para atornillar o clavar.

### Quebracho colorado (*Schinopsis balansae*, *S. lorentzii*) · ≈ 1200–1300 kg/m³
- **Para qué:** postes, durmientes, vigas, pisos de alto tránsito, exterior.
- **Usala cuando:** necesitás durabilidad extrema, contacto con el suelo o con la intemperie.
- **Evitala cuando:** querés un mueble liviano o con detalles finos; o no tenés herramientas eléctricas buenas.
- **Al trabajarla:** muy dura, desafila; tiene mucho tanino y se mancha de negro con hierro y humedad (usá tornillería inoxidable).

### Algarrobo (*Prosopis alba*, *P. nigra*) · ≈ 750–850 kg/m³
- **Para qué:** mesas, sillas, bancos, puertas, pisos, muebles rústicos y de campo.
- **Usala cuando:** buscás un mueble macizo y estable; es de las maderas que menos se mueven con la humedad.
- **Evitala cuando:** necesitás tablas largas y sin defectos (suele venir en piezas cortas y con nudos).
- **Al trabajarla:** se trabaja bien; los taninos tiñen con el agua (cuidado al lavar o al apoyar algo mojado sin terminación).

### Lapacho (*Handroanthus impetiginosus*) · ≈ 1000–1100 kg/m³
- **Para qué:** decks, pisos, aberturas, muebles de jardín, exterior.
- **Usala cuando:** el mueble va a la intemperie y tiene que durar décadas.
- **Evitala cuando:** necesitás encolar mucho (es aceitosa) o te molesta el polvo.
- **Al trabajarla:** el polvo es irritante (barbijo); antes de encolar, limpiá con solvente.

### Incienso (*Myrocarpus frondosus*) · ≈ 900–1000 kg/m³
- **Para qué:** pisos, aberturas, exterior, muebles pesados.
- **Usala cuando:** querés una madera durable, linda y con aroma.
- **Evitala cuando:** buscás algo liviano o fácil de trabajar a mano.
- **Al trabajarla:** dura; buen pulido.

### Anchico colorado (*Parapiptadenia rigida*) · ≈ 900–1000 kg/m³
- **Para qué:** pisos, estructuras pesadas, durmientes.
- **Usala cuando:** hace falta resistencia mecánica alta.
- **Evitala cuando:** querés detalles finos o es un mueble de interior liviano.
- **Al trabajarla:** veta entrelazada, se repela al cepillar.

### Viraró (*Pterogyne nitens*) · ≈ 800–900 kg/m³
- **Para qué:** pisos, aberturas, carpintería de obra, muebles.
- **Usala cuando:** querés una dura más fácil de conseguir y trabajar que el quebracho.
- **Evitala cuando:** necesitás estabilidad máxima en piezas muy anchas.
- **Al trabajarla:** se trabaja bien; buen acabado.

### Guatambú blanco (*Balfourodendron riedelianum*) · ≈ 750–800 kg/m³ (límite con semidura)
- **Para qué:** mangos de herramientas, tornería, pisos, cucharas y utensilios, muebles claros.
- **Usala cuando:** querés una madera clara, dura y de grano fino; ideal para torno.
- **Evitala cuando:** va a la intemperie.
- **Al trabajarla:** excelente para tornear y lijar.

### Guayubira (*Cordia americana*) · ≈ 850–950 kg/m³
- **Para qué:** tornería, mangos, pisos, piezas que necesitan resistir golpes.
- **Usala cuando:** buscás tenacidad (aguanta impactos sin quebrarse).
- **Evitala cuando:** necesitás tablas grandes.
- **Al trabajarla:** dura; buen torneado.

### Urunday (*Astronium balansae*) · ≈ 1100–1200 kg/m³
- **Para qué:** postes, exterior, estructuras rurales.
- **Usala cuando:** va en contacto con tierra o agua.
- **Evitala cuando:** es un mueble de interior (es pesadísima y difícil).
- **Al trabajarla:** muy dura.

### Roble (*Quercus robur*, *Q. alba*, *Q. rubra*; importado) · ≈ 650–750 kg/m³
- **Para qué:** muebles finos, mesas, sillas, pisos, barricas (el roble blanco).
- **Usala cuando:** querés el mueble "clásico", con veta marcada y buena resistencia.
- **Evitala cuando:** el presupuesto es corto. Si va al exterior, solo roble blanco y con terminación.
- **Al trabajarla:** se trabaja bien; tiene taninos (mancha con hierro).

### Haya (*Fagus sylvatica*; importada) · ≈ 700–730 kg/m³
- **Para qué:** sillas, juguetes, tornería, curvado al vapor, mangos.
- **Usala cuando:** querés madera clara, uniforme y fácil de curvar.
- **Evitala cuando:** va al exterior o a lugares húmedos (se mueve bastante).
- **Al trabajarla:** muy buena para tornear y curvar.

### Arce duro (*Acer saccharum*; importado) · ≈ 700–740 kg/m³
- **Para qué:** tablas de cocina, mesadas de banco, pisos deportivos, instrumentos.
- **Usala cuando:** necesitás superficie dura, clara y resistente al desgaste.
- **Evitala cuando:** querés teñirla parejo (se mancha desparejo).
- **Al trabajarla:** dura; quema con la fresa si vas lento.

---

## Maderas semiduras
El equilibrio: resistencia razonable, peso medio y buena trabajabilidad. Son las más usadas para muebles de interior.

### Cedro misionero (*Cedrela fissilis*) · ≈ 450–550 kg/m³
- **Para qué:** muebles finos, aberturas, enchapados, instrumentos, cajones.
- **Usala cuando:** querés una madera linda, aromática, liviana y muy fácil de trabajar.
- **Evitala cuando:** la superficie va a recibir golpes o desgaste (se marca), o necesitás mucha rigidez en estantes largos.
- **Al trabajarla:** excelente a mano y a máquina; encola muy bien.

### Paraíso (*Melia azedarach*) · ≈ 500–600 kg/m³
- **Para qué:** muebles, aberturas, revestimientos; buen reemplazo del cedro.
- **Usala cuando:** querés una semidura linda y más accesible.
- **Evitala cuando:** necesitás resistencia alta a la intemperie.
- **Al trabajarla:** fácil; buen acabado.

### Petiribí (*Cordia trichotoma*) · ≈ 600–700 kg/m³
- **Para qué:** muebles finos, aberturas, enchapados, pisos.
- **Usala cuando:** buscás muy buena estabilidad y una veta linda.
- **Evitala cuando:** es exterior sin protección.
- **Al trabajarla:** muy buena; buen pulido.

### Cerejeira / roble del país (*Amburana cearensis*) · ≈ 550–650 kg/m³
- **Para qué:** muebles, aberturas, revestimientos.
- **Usala cuando:** querés un tono cálido y una madera estable.
- **Evitala cuando:** necesitás alta resistencia al desgaste.
- **Al trabajarla:** fácil; aroma característico.

### Eucalipto grandis (*Eucalyptus grandis*) · ≈ 450–600 kg/m³
- **Para qué:** muebles, estructuras, tableros alistonados, carpintería general.
- **Usala cuando:** querés una opción económica y de plantación (sustentable).
- **Evitala cuando:** necesitás estabilidad perfecta sin secado bien hecho (si está mal secado, se raja y se tuerce).
- **Al trabajarla:** pedila bien seca; puede tener tensiones internas.

### Raulí (*Nothofagus alpina*) · ≈ 500–580 kg/m³
- **Para qué:** muebles, aberturas, pisos, revestimientos.
- **Usala cuando:** querés una madera patagónica de tono rosado y fácil de trabajar.
- **Evitala cuando:** va a la intemperie sin protección.
- **Al trabajarla:** fácil; buen acabado.

### Lenga (*Nothofagus pumilio*) · ≈ 550–620 kg/m³
- **Para qué:** muebles, aberturas, pisos, revestimientos.
- **Usala cuando:** buscás una semidura patagónica muy usada en mueblería.
- **Evitala cuando:** es exterior.
- **Al trabajarla:** buena; estable si está bien seca.

### Coihue (*Nothofagus dombeyi*) · ≈ 600–700 kg/m³
- **Para qué:** estructuras, pisos, muebles robustos.
- **Usala cuando:** necesitás más resistencia que la lenga.
- **Evitala cuando:** necesitás estabilidad dimensional fina (se mueve).
- **Al trabajarla:** media.

### Nogal (*Juglans regia*, *J. nigra*; importado o de plantación) · ≈ 600–650 kg/m³
- **Para qué:** muebles finos, culatas, tornería, piezas de lujo.
- **Usala cuando:** el mueble es "de lucimiento".
- **Evitala cuando:** el presupuesto es limitado.
- **Al trabajarla:** excelente.

### Cerezo (*Prunus serotina*; importado) · ≈ 550–600 kg/m³
- **Para qué:** muebles finos, gabinetes.
- **Usala cuando:** buscás un tono que oscurece lindo con el tiempo.
- **Evitala cuando:** necesitás color parejo desde el primer día.
- **Al trabajarla:** fácil; quema con la fresa.

### Fresno (*Fraxinus excelsior*, *F. americana*; importado) · ≈ 650–700 kg/m³
- **Para qué:** mangos, bates, sillas, curvado al vapor.
- **Usala cuando:** necesitás tenacidad y flexibilidad.
- **Evitala cuando:** es exterior.
- **Al trabajarla:** buena; se curva muy bien.

### Teca (*Tectona grandis*; importada o de plantación) · ≈ 630–700 kg/m³
- **Para qué:** muebles de exterior, náutica, baños.
- **Usala cuando:** va a la intemperie o a la humedad y querés que dure.
- **Evitala cuando:** necesitás encolar mucho sin preparar la superficie (es aceitosa).
- **Al trabajarla:** desafila (tiene sílice); limpiá con solvente antes de encolar.

---

## Maderas blandas
Livianas, baratas y fáciles de trabajar. Se marcan con facilidad y retienen peor los tornillos. Son ideales para aprender, para estructuras ocultas y para muebles económicos.

### Pino elliottii / taeda (*Pinus elliottii*, *P. taeda*) · ≈ 450–550 kg/m³
- **Para qué:** muebles económicos, estructuras, estanterías, bastidores, encofrados, práctica de taller.
- **Usala cuando:** el presupuesto es bajo, es para aprender o va a ir pintado.
- **Evitala cuando:** la superficie va a recibir golpes (mesa de trabajo, piso), o es exterior sin tratamiento (para exterior: pino impregnado CCA, no apto para contacto con alimentos).
- **Al trabajarla:** resina y nudos; los nudos pueden saltar. Usá tarugos o tornillos más largos para compensar la retención.

### Pino Paraná (*Araucaria angustifolia*; hoy casi todo de plantación) · ≈ 500–550 kg/m³
- **Para qué:** muebles, aberturas, machimbre, estructuras livianas.
- **Usala cuando:** querés un pino de mejor calidad, más parejo y con menos resina.
- **Evitala cuando:** es exterior.
- **Al trabajarla:** muy fácil y buen acabado.

### Ciprés de la cordillera (*Austrocedrus chilensis*) · ≈ 450–500 kg/m³
- **Para qué:** revestimientos, aberturas, muebles rústicos, exterior moderado.
- **Usala cuando:** buscás aroma y una durabilidad natural aceptable.
- **Evitala cuando:** necesitás resistencia estructural alta.
- **Al trabajarla:** fácil.

### Álamo (*Populus* spp.) · ≈ 400–450 kg/m³
- **Para qué:** cajones (laterales y fondos), cajonería, embalajes, interiores de muebles, terciados.
- **Usala cuando:** la pieza no se ve o va pintada y querés que pese poco.
- **Evitala cuando:** la pieza es estructural o visible y de calidad.
- **Al trabajarla:** fácil, pero tiende a quedar "peludo" al cepillar.

### Sauce (*Salix* spp.) · ≈ 380–450 kg/m³
- **Para qué:** cajonería, embalajes, juguetes, piezas livianas.
- **Usala cuando:** el peso importa más que la resistencia.
- **Evitala cuando:** es estructural o exterior.
- **Al trabajarla:** fácil.

### Timbó (*Enterolobium contortisiliquum*) · ≈ 350–450 kg/m³
- **Para qué:** canoas, cajonería, tallas, interiores de muebles.
- **Usala cuando:** buscás una madera liviana para tallar.
- **Evitala cuando:** es estructural. Además, el polvo es irritante.
- **Al trabajarla:** fácil; usá barbijo.

### Kiri / paulownia (*Paulownia* spp.) · ≈ 250–300 kg/m³
- **Para qué:** muebles livianos, cajones, tablas de surf, instrumentos, maquetas.
- **Usala cuando:** el peso es lo más importante.
- **Evitala cuando:** la pieza lleva carga, recibe golpes o tiene que sostener tornillos firmes.
- **Al trabajarla:** muy fácil; usá tarugos o insertos en lugar de tornillos directos.

---

## Tableros
Medidas de placa y espesores habituales en Argentina. **Verificar con proveedores locales.**

### Melamina (aglomerado o MDF con laminado melamínico)
- **Medidas habituales:** 2,60 × 1,83 m / 2,75 × 1,83 m · 15, 18, 25 mm (18 es el estándar).
- **Para qué:** placares, bajo mesadas, alacenas, escritorios, racks.
- **Usala cuando:** buscás terminación lista, económica y fácil de limpiar.
- **Evitala cuando:** hay humedad constante (en la base de bajo mesada, usá melamina sobre MDF hidrófugo) o necesitás estantes largos con mucha carga.
- **Al trabajarla:** siempre con tapacanto; uniones con minifix, tarugos y tornillo fix/confirmat. Nada de clavos. Sierra con incisor para que no se astille.

### MDF crudo (fibra de densidad media)
- **Medidas habituales:** 2,60 × 1,83 / 2,75 × 1,83 m · 3; 5,5; 9; 12; 15; 18; 25; 30 mm.
- **Para qué:** muebles pintados, frentes ruteados, molduras, plantillas, CNC.
- **Usala cuando:** va pintado o laqueado, o necesitás ruteados limpios.
- **Evitala cuando:** hay humedad (salvo MDF hidrófugo) o necesitás atornillar en el canto sin pre-agujerear.
- **Al trabajarla:** el polvo es muy fino (barbijo y aspiración); los cantos absorben pintura (sellar antes).

### Aglomerado crudo
- **Medidas habituales:** 2,60 × 1,83 m · 15, 18 mm.
- **Para qué:** interiores ocultos y base de enchapados.
- **Usala cuando:** el costo manda y no se ve.
- **Evitala cuando:** hay humedad o la pieza va expuesta.
- **Al trabajarla:** retiene mal los tornillos; usá tarugos o fix.

### Fenólico (multilaminado con cola fenólica)
- **Medidas habituales:** 2,44 × 1,22 m · 9, 12, 15, 18, 25 mm.
- **Para qué:** encofrados, muebles de estilo industrial con canto a la vista, muebles de exterior protegidos, bases de trabajo.
- **Usala cuando:** necesitás un tablero resistente a la humedad y fuerte.
- **Evitala cuando:** querés una superficie fina sin tratar.
- **Al trabajarla:** buen agarre de tornillos; el canto queda lindo lijado y barnizado.

### Multilaminado / terciado
- **Medidas habituales:** 2,44 × 1,22 / 2,20 × 1,60 m · 3 a 25 mm.
- **Para qué:** fondos, cajones, muebles livianos y fuertes, piezas curvas (terciado fino), maquetas, láser.
- **Usala cuando:** querés estabilidad y resistencia sin el peso de la madera maciza.
- **Evitala cuando:** es exterior y la cola no es fenólica.
- **Al trabajarla:** se puede astillar la cara al cortar (cinta de papel o hoja fina).

### OSB (tablero de virutas orientadas)
- **Medidas habituales:** 2,44 × 1,22 m · 9,5; 11,1; 15; 18 mm.
- **Para qué:** construcción en seco, bases, muebles de estética industrial.
- **Usala cuando:** buscás un tablero barato y resistente.
- **Evitala cuando:** necesitás una superficie lisa o cantos prolijos.
- **Al trabajarla:** los cantos se desgranan.

### Hardboard / chapadur
- **Medidas habituales:** 2,44 × 1,22 / 2,60 × 1,83 m · 3 mm.
- **Para qué:** fondos de muebles y de cajones.
- **Usala cuando:** el fondo no lleva carga (para fondos de cajón con carga, mejor MDF o terciado de 5,5–9 mm).
- **Evitala cuando:** el fondo es estructural o hay humedad.
- **Al trabajarla:** se fija con clavos o grampas en un rebaje o en una ranura.

### Enchapados (MDF o aglomerado con chapa de madera natural)
- **Medidas habituales:** como la placa base · 18 mm habitual.
- **Para qué:** muebles con aspecto de madera maciza a menor costo y con más estabilidad.
- **Usala cuando:** querés la apariencia de una especie noble en superficies grandes.
- **Evitala cuando:** la pieza se va a lijar mucho (la chapa es finita: 0,5 mm aprox.).
- **Al trabajarla:** tapacanto de chapa de la misma especie.

---

## Medidas comerciales de madera maciza (orientativas)
- Se vende por **pie cuadrado (pie tablar)**: 1 pie × 1 pie × 1 pulgada ≈ 2,36 dm³.
- **Espesores:** 1/2", 3/4", 1", 1½", 2", 3" (en bruto; cepillada queda unos 3–6 mm menos).
- **Anchos:** 3", 4", 5", 6", 8", 10", 12".
- **Largos:** 2,44 / 3,05 / 3,66 / 4,27 m (las duras suelen venir más cortas).
- **Listones y tirantes:** 1"×2", 2"×2", 2"×3", 2"×4", 3"×3".
