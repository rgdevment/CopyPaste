# Pegar como…

La misma tarjeta se puede pegar de otra forma sin cambiar lo que está guardado. Copiaste un texto con negritas y lo necesitas limpio; copiaste un color en hex y tu CSS lo pide en `rgb()`; copiaste un JSON de una línea y quieres leerlo ordenado. Para eso está *Pegar como…*.

![El menú Pegar como sobre un token](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/es-3-paste-as.png)

## Las tres formas de pegar

| Tecla (Windows · Mac) | Qué pega |
| :-- | :-- |
| `Enter` · `⏎` | La tarjeta tal cual la copiaste |
| `Shift+Enter` · `⇧⏎` | Solo el texto, sin formato |
| `Alt+Enter` o `Ctrl+Enter` · `⌥⏎` o `⌘⏎` | Abre la hoja *Pegar como…* con las demás formas |

En la hoja *Pegar como…*:

- muévete con `↑` `↓` y pega con `Enter`;
- o presiona el **número** de una forma (`1` a `9`) para pegarla directo;
- `Esc` o `Tab` cierran la hoja sin pegar.

Con una tarjeta grande la hoja se abre de inmediato. Si la vista previa de una forma aún no está lista, la fila dice cuánto tardará (*≈ 3 s · se calcula al elegir*). Si al elegirla tarda, ves lo que falta y puedes cancelarla con `Esc`; el portapapeles queda como estaba.

## Sin abrir el panel

Dos atajos globales pegan lo último de tu historial (lo que está arriba en el panel) desde cualquier app:

- `Alt+Shift+V` (`⌃⇧V` en Mac) lo pega **en texto plano**: un texto con formato llega como el puro texto, una imagen como el texto que CoPanda leyó en ella (nada, si no tiene) y los archivos como sus rutas.
- `Ctrl+Alt+P` (`⌃⌥P` en Mac) muestra una tarjeta pequeña **Pegar como…** junto al puntero con las mismas formas que la hoja. Presiona el número de una forma (`1` a `9`), o muévete con `↑` `↓` y pega con `Enter`; `←` `→` pasan a algo más antiguo o más reciente del historial; `Esc` o un clic fuera la cierran sin pegar.

Lo que eliges cae donde estabas escribiendo. Puedes cambiar o quitar ambos atajos en [[Ajustes|Ajustes#atajos-de-teclado]].

## Qué formas ofrece cada tipo

| Tipo | Formas |
| :-- | :-- |
| Texto con formato | En texto plano · Como Markdown |
| Texto | Como cita · TODO EN MAYÚSCULAS · todo en minúsculas |
| JSON | Formateado · Minificado · Solo las claves · Como tabla |
| Color | En hex · En `rgb()` · En `hsl()` · Por su nombre |
| Enlace | En Markdown · Solo el dominio · Con su título |
| Código | Sin saltos de línea · Bloque Markdown · Sin indentación |
| Token | Como cabecera · Su contenido · Como curl |
| Imagen | Como JPEG · El texto que leyó |
| Archivo o carpeta | Su ruta · Su nombre |

Una forma aparece solo cuando tiene sentido para esa tarjeta: un color sin nombre conocido no ofrece *Por su nombre*, y una imagen sin texto no ofrece *El texto que leyó*.

## Algunos ejemplos

**Un color.** Copiaste `#1E90FF` de un diseño:

- *En `rgb()`* → `rgb(30, 144, 255)`
- *En `hsl()`* → `hsl(210, 100%, 56%)`
- *Por su nombre* → `dodgerblue`, el nombre CSS del color, o el más parecido si está lo bastante cerca

**Un enlace.** Copiaste `https://github.com/rgment-dev/CopyPaste`:

- *En Markdown* → `[título de la página](https://github.com/rgment-dev/CopyPaste)`, si el enlace vino con su título; si no, usa la misma dirección como texto
- *Con su título* → `título de la página — https://github.com/rgment-dev/CopyPaste`
- *Solo el dominio* → `github.com`

**Un token.** Copiaste un token de acceso:

- *Como cabecera* → `Authorization: Bearer <token>`
- *Como curl* → `curl -H 'Authorization: Bearer <token>' "$URL"`
- *Su contenido* → lo que trae dentro un JWT, decodificado

**Código.** *Sin indentación* le quita la sangría común a todas las líneas, ideal cuando copiaste un trozo desde el medio de una función. *Bloque Markdown* lo envuelve entre ```` ``` ```` para pegarlo en un issue o en un chat.

## Copiar sin pegar

A veces no quieres pegar ahora: quieres dejar algo listo en el portapapeles y pegarlo tú después. La acción **copiar sin pegar** de la tarjeta hace eso: la pone en el portapapeles y no escribe nada.

También sirve cuando la app de destino no deja que otra app pegue por ella.

Ver también: [[El panel|El-panel]] · [[Tipos de contenido|Tipos-de-contenido]]
