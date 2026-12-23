# El panel

El panel es CoPanda. Aparece con `Ctrl+Alt+V` (Windows) o `⌃⌥V` (Mac) sobre lo que estabas haciendo, y lo que eliges se pega en esa misma app, no en una ventana que después tienes que cerrar.

![El panel de CoPanda con el historial de lo copiado](https://raw.githubusercontent.com/rgdevment/CopyPaste/main/resources/screens/3.2/es-1-hero.png)

## Buscar

El buscador tiene el foco desde que se abre el panel: **solo escribe**. No hace falta hacer clic.

La búsqueda:

- no distingue tildes ni mayúsculas: `cancion` encuentra «Canción»;
- busca en lo que copiaste, en el **nombre** que le diste a una tarjeta y en el **texto leído dentro de tus imágenes** (más en [[Tipos de contenido|Tipos-de-contenido]]);
- muestra la miniatura de una imagen encontrada directamente en los resultados.

Qué encuentra una palabra:

- **El inicio de una palabra**, aunque esté a medias: `fact` encuentra «factura» y «facts».
- **Otras formas de la palabra**, en español y en inglés: `facturar` encuentra «facturas» y «Facturación», `copying` encuentra «copied». Cada clip se lee en el idioma en que está escrito.
- **Cuatro letras o más dentro de una palabra**: `paste` encuentra «Copypaste», `config` encuentra «reconfigure». Con tres letras o menos solo cuenta el inicio de cada palabra, para que una búsqueda corta no llene la lista.
- **Una errata pequeña**, en una palabra de cuatro letras o más, si la primera letra está bien: `contrsena` encuentra «contraseña».
- **Chino, japonés y coreano** en cualquier parte de una frase: un carácter o un trozo encuentra la frase que lo contiene, no solo desde su inicio.

Los resultados salen de lo más parecido a lo menos: la palabra exacta, luego la que empieza igual, después otras formas y erratas, y al final un trozo dentro de una palabra. En cada nivel, lo más nuevo va primero. Se marca solo lo que se encontró: el trozo, no la palabra entera.

Si no aparece nada, el panel te sugiere probar con menos letras.

## Filtrar por tipo

Hay tres formas de quedarte solo con un tipo de cosa:

- **Con `#` en el buscador.** Escribe `#imagen`, `#enlace`, `#carpeta`, `#color`… y un espacio: la palabra se vuelve una etiqueta y filtra en vez de buscar. Funciona en español y en inglés (`#image`, `#link`), con o sin tilde. Puedes combinarla con texto: `#enlace github`. La lista completa de etiquetas está en [[Tipos de contenido|Tipos-de-contenido]].
- **Con la franja de tipos** sobre la lista. Un clic cambia de tipo; si activas el botón de capas, o mantienes `Ctrl` (`⌘` en Mac) mientras haces clic, los clics **suman** tipos en vez de reemplazarlos.
- **Con el teclado.** `Tab` y `Shift+Tab` recorren los filtros. `Alt+G` o `Alt+T` (`⌘G` o `⌘T` en Mac) abren el selector para elegir el tipo.

Con el buscador vacío, **Retroceso** quita la última etiqueta.

Y dos vistas rápidas: `Ctrl+1` muestra todo y `Ctrl+2` solo lo anclado (`⌘1` y `⌘2` en Mac).

## Tus etiquetas

Además de los tipos que reconoce CoPanda, puedes ponerle tus propias etiquetas a cualquier tarjeta. La acción **Etiquetas** (`Ctrl+T` · `⌘3`) abre una hoja: escribe para buscar entre tus etiquetas, marca o desmarca las que quieras, o presiona `Enter` en *Crear* para hacer una nueva. Abajo ves el tipo que puso CoPanda, que no cambia.

Cada etiqueta se ve en la tarjeta y tiene su propio filtro, después de los tipos. También filtras con `#trabajo` en el buscador, si no es el nombre de un tipo o un color, o con `tag:trabajo`, que siempre llega a la etiqueta. Varias etiquetas juntas suman, igual que los tipos. Un nombre que ya es de un tipo o de un color no se acepta como etiqueta.

En [[Ajustes|Ajustes#filtros]] eliges el orden de los filtros, ocultas los que no usas y le das a una etiqueta una regla para que se ponga sola.

## La lista

Lo más reciente va arriba, agrupado en **Ahora**, **Hoy**, **Ayer** y **Antes**, y cada tarjeta muestra hace cuánto la copiaste.

Si copias dos veces lo mismo, no se duplica: la tarjeta que ya existía sube al principio. El mismo texto es una sola tarjeta, venga con formato o sin él: una copia sin formato conserva el de la tarjeta, y una con otros estilos trae los suyos.

Cada tipo se muestra como le acomoda, y puedes cambiar la vista de cada uno con la flecha de su filtro o con `Ctrl+J` (`⌘J` en Mac):

| Tipo | Vistas |
| :-- | :-- |
| Imágenes | Grilla o filas |
| Video | Por su portada o compacto |
| Audio | Como onda o compacto |
| JSON | Por sus claves o tal cual |
| Archivos, enlaces y carpetas | Agrupados o lo más nuevo primero |

El panel recuerda la vista que elegiste para cada tipo.

## Abrir una tarjeta

Presiona **→** en una tarjeta y se despliega ahí mismo con una vista previa de lo que tiene: el texto completo, la imagen en grande, el JSON ordenado. **←** la cierra.

Una tarjeta abierta muestra botones con sus teclas: **⏎** para pegar, **⇧⏎** para pegar en plano y **Alt ⏎** (`⌥⏎` en Mac) para [[pegar como…|Pegar-como]]. Puedes hacer clic en ellos.

Un **clic** pega la tarjeta directamente. Si prefieres que el clic la abra y el doble clic la pegue, elige *Doble clic* en **Ajustes › General › Pegar con**.

## Las acciones de cada tarjeta

Pasa el mouse sobre una tarjeta, o selecciónala con las flechas, y aparecen sus acciones:

| Acción | Atajo (Windows · Mac) | Qué hace |
| :-- | :-- | :-- |
| **Abrir** | `Ctrl+O` · `⌘O` | Abre el archivo, la imagen, el enlace, el correo o el teléfono con la app que ya usa tu sistema |
| **Poner nombre** | `F2` o `Ctrl+E` · `⌘E` | Le da un nombre con el que la encuentras después |
| **Etiquetas** | `Ctrl+T` · `⌘3` | Le pone o le quita [[tus etiquetas|El-panel#tus-etiquetas]] |
| **Copiar sin pegar** | `Ctrl+C` · `⌘C` | La deja en el portapapeles para que la pegues tú, más tarde, donde quieras |
| **Pegar como** | `Alt+Enter` · `⌥⏎` | Ofrece otras formas de pegarla. Es la acción destacada |
| **Anclar** | `Ctrl+P` · `⌘P` | La fija arriba y la protege de todo borrado automático |
| **Borrar** | `Supr` · `⌘⌫` | La quita del historial. Si está anclada, primero te pregunta |

Los enlaces se abren con [TaBear](https://www.tabear.app/) si lo tienes instalado, para que elija el navegador; si no, con tu navegador predeterminado.

Si el archivo detrás de una tarjeta ya no existe (lo borraste o lo moviste), la tarjeta dice **No encontrado** y solo te deja ponerle nombre, anclarla o borrarla.

## Ponerle nombre a una tarjeta

Ese comando de terminal que usas todos los días, la dirección de despacho, la firma del correo: ponles nombre con `F2` y búscalos por ese nombre. Así dejas de bajar por la lista buscándolos.

## Anclar

Lo anclado se queda arriba y **nada lo borra solo**: ni el tiempo que configuraste, ni el límite de espacio, ni *Borrar el historial*. Solo se va si tú lo borras, y antes de borrar algo anclado el panel te pregunta si estás seguro.

## Arrastrar a otra app

Arrastra una tarjeta de imagen, archivo, carpeta, audio o video directo a otra app: la zona de subida de una página web, un chat, un editor o una carpeta.

Una imagen llega con el nombre que le diste a su tarjeta, o con uno único, así que un formulario nunca te rechaza una segunda imagen por llamarse igual que la primera (`image.png`).

## Imágenes en la terminal

Si pegas una imagen en una terminal, llega como **la ruta de su archivo**, que es lo que una terminal sabe recibir. Los editores con terminal propia, como VS Code, siguen recibiendo la imagen.

En Windows, una imagen pegada en el navegador llega con su propio nombre, igual que al arrastrarla.

## Cerrar el panel

**Esc**, o haz clic en otra ventana. Si prefieres que no se cierre al hacer clic fuera, desactiva **Ajustes › General › Ocultar al hacer clic fuera**.

Ver también: [[Atajos de teclado|Atajos-de-teclado]] · [[Pegar como…|Pegar-como]]
