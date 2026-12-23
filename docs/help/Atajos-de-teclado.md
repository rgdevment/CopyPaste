# Atajos de teclado

CoPanda deja `Ctrl+V` en manos de la app donde estás y tiene tres atajos globales propios: uno abre el panel y dos pegan lo último sin abrirlo. En Mac el panel responde a las teclas del Mac: `⌘` donde Windows usa `Ctrl`.

También puedes ver esta lista dentro de la app, en **Ajustes › Atajos de teclado**.

## Desde cualquier app

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| `Ctrl+V` | `⌘V` | Pegar normal. CoPanda no lo intercepta |
| `Ctrl+Alt+V` | `⌃⌥V` | Abrir el panel |
| `Alt+Shift+V` | `⌃⇧V` | Pegar lo último en texto plano, sin abrir el panel |
| `Ctrl+Alt+P` | `⌃⌥P` | Mostrar la tarjeta *Pegar como…* de lo último |

**Pegar en texto plano** pega lo último de tu historial (lo que está arriba en el panel) como texto solo, sin formato. Un texto con formato llega como el puro texto; una imagen, como el texto que CoPanda leyó en ella (si no tiene, no se pega nada); los archivos, como sus rutas.

**Pegar como…** muestra una tarjeta pequeña junto al puntero con las formas de pegar lo último, las mismas que le ofrece la hoja [[Pegar como…|Pegar-como]] del panel. Lo que eliges cae donde estabas escribiendo.

En algunos teclados de Windows, como el húngaro, el checo, el eslovaco o el croata, `AltGr+V` escribe `@`, y para Windows `AltGr` es lo mismo que `Ctrl+Alt`. Si uno de tus teclados escribe un carácter ahí cuando instalas CoPanda por primera vez, el panel se abre con `Ctrl+Alt+Shift+V`, para que puedas seguir escribiéndolo. Si ya usabas CoPanda, tu atajo no cambia: **Ajustes › Atajos de teclado** te avisa y te sugiere otros.

### Cambiar los atajos globales

**Ajustes › Atajos de teclado › En cualquier parte**, luego **Cambiar** en la línea que quieres y presiona la combinación nueva. *Pegar en texto plano* y *Pegar como…* también tienen **Quitar**, que los deja *Sin asignar*; **Asignar** les pone uno otra vez. *Pegar como se copió* es el mismo `Ctrl+V` y aparece ahí solo como recordatorio.

Si otro atajo de CoPanda ya usa la combinación, CoPanda no la acepta y te lo dice. Si otro programa ya la usa, CoPanda te avisa y te sugiere combinaciones libres en tu equipo.

En Windows la combinación también puede usar la tecla Windows, incluso con una sola tecla más: `Win+J`, por ejemplo. Windows se reserva la mayoría (`Win+E`, `Win+L`, `Win+V`…); cuando pasa, la tecla que presionas no llega a CoPanda, o CoPanda no puede tomarla y te lo dice.

### Abrir el panel con Win+V

`Win+V` abre el historial del portapapeles de Windows, y Windows no lo suelta por su cuenta. CoPanda tampoco se lo quita: no toca ese valor del registro ni vigila el teclado. Si quieres que `Win+V` abra CoPanda, libéralo tú en Windows:

1. Abre PowerShell o una terminal y ejecuta:

   ```powershell
   reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v DisabledHotkeys /t REG_SZ /d V /f
   ```

   Si `DisabledHotkeys` ya tiene letras (porque otra app o tú lo usaron antes), agrégales la `V` en vez de reemplazarlas.
2. Reinicia el Explorador de Windows: en el Administrador de tareas, clic derecho en **Explorador de Windows** y **Reiniciar**. Cerrar sesión y volver a entrar también sirve.
3. En CoPanda, **Ajustes › Atajos de teclado**, **Cambiar** en **Atajo del panel**, y presiona `Win+V`.

Solo cambia el atajo. El historial del portapapeles de Windows queda como estaba en **Configuración › Sistema › Portapapeles**, y puedes seguir abriéndolo desde ahí.

**Para deshacerlo**, primero ponle otro atajo a CoPanda, para que suelte `Win+V`. Luego borra el valor y reinicia otra vez el Explorador de Windows:

```powershell
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v DisabledHotkeys /f
```

Si tenías otras letras en `DisabledHotkeys`, quita solo la `V` en vez de borrar el valor.

> [!NOTE]
> En CopyPaste 2 el atajo era `Ctrl+Alt+C`. En la 3 es `Ctrl+Alt+V`.

## En el panel

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| *escribir* | *escribir* | Buscar. El buscador siempre tiene el foco |
| `↑` `↓` | `↑` `↓` | Moverse por la lista. Desde la primera tarjeta, `↑` llega al aviso de versión nueva |
| `RePág` · `AvPág` | `fn↑` · `fn↓` | Retroceder o avanzar una página |
| `Inicio` · `Fin` | `fn←` · `fn→` | Ir al principio o al final (con el buscador vacío) |
| `Enter` | `⏎` | Pegar lo seleccionado |
| `Shift+Enter` | `⇧⏎` | Pegar en texto plano |
| `Alt+Enter` · `Ctrl+Enter` | `⌥⏎` · `⌘⏎` | Abrir o cerrar *Pegar como…* |
| `Ctrl+C` | `⌘C` | Copiarla sin pegar. Si hay texto seleccionado en el buscador, copia ese texto |
| `→` | `→` | Abrir la tarjeta; otra vez, verla en grande. Con palabras en el buscador, el cursor tiene que estar al final |
| `←` | `←` | Volver un paso: de la vista grande a la tarjeta, y de ahí a la lista |
| Clic | Clic | Pegar esa tarjeta |
| `Shift` + clic | `⇧` + clic | Pegarla en texto plano |
| `Ctrl+P` | `⌘P` | Anclar o desanclar |
| `F2` · `Ctrl+E` | `F2` · `⌘E` | Ponerle nombre |
| `Ctrl+T` | `⌘3` | Ponerle o quitarle tus etiquetas |
| `Ctrl+O` | `⌘O` | Abrirla fuera, con su app |
| `Supr` | `⌘⌫` | Borrarla (con el buscador vacío). Si está anclada, primero pregunta. En Windows también borra con palabras en el buscador, si elegiste la tarjeta con las flechas |
| `Ctrl+Shift+Supr` | `⌘⇧⌫` | Borrar el historial por periodo |
| `Esc` | `Esc` | Cerrar la hoja o la tarjeta abierta; si no hay ninguna, el panel |
| `F1` | `⌘,` · `F1` | Abrir Ajustes |

Si en **Ajustes › General › Pegar con** eliges *Doble clic*, un clic abre la tarjeta, otro la cierra y el doble clic la pega.

## Filtros

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| `#imagen` · `#carpeta` | `#imagen` · `#carpeta` | Filtrar por tipo desde el buscador |
| `Retroceso` | `⌫` | Quitar la última etiqueta (con el buscador vacío) |
| `Tab` · `Shift+Tab` | `⇥` · `⇧⇥` | Recorrer los filtros |
| `Ctrl` + clic en un tipo | `⌘` + clic en un tipo | Sumar tipos en vez de cambiar |
| `Ctrl+1` · `Ctrl+2` | `⌘1` · `⌘2` | Todo · solo lo anclado |
| `Alt+G` · `Alt+T` | `⌘G` · `⌘T` | Elegir el tipo desde el teclado |
| `Ctrl+J` | `⌘J` | Cambiar la vista del tipo elegido |

## En una copia de varios archivos

Abre la tarjeta y elige un archivo con las flechas:

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| `←` `→` `↑` `↓` | `←` `→` `↑` `↓` | Elegir un archivo |
| `Espacio` | `Espacio` | Marcarlo, para pegar solo los marcados |
| `Ctrl+C` · `Ctrl+O` | `⌘C` · `⌘O` | Copiar o abrir solo ese archivo |
| `Supr` | `⌘⌫` | Quitar solo ese archivo de la copia |

## En la vista grande

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| `↑` `↓` | `↑` `↓` | Pasar a la tarjeta anterior o a la siguiente |
| `RePág` · `AvPág` | `fn↑` · `fn↓` | Desplazar el texto |
| `←` | `←` | Volver a la tarjeta |

## En la hoja «Pegar como…»

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| `↑` `↓` · `Enter` | `↑` `↓` · `⏎` | Elegir una forma y pegarla |
| `1` – `9` | `1` – `9` | Pegar directo esa forma |
| `Esc` · `Tab` | `Esc` · `⇥` | Cerrar la hoja |

## En la tarjeta «Pegar como…»

La tarjeta que `Ctrl+Alt+P` (`⌃⌥P`) muestra junto al puntero:

| Windows | macOS | Qué hace |
| :-- | :-- | :-- |
| `↑` `↓` · `Enter` | `↑` `↓` · `⏎` | Elegir una forma y pegarla |
| `1` – `9` | `1` – `9` | Pegar directo esa forma |
| `←` · `→` | `←` · `→` | Pasar a algo más antiguo · más reciente del historial |
| `Esc` · clic fuera | `Esc` · clic fuera | Cerrar la tarjeta sin pegar |

## En una tarjeta abierta

Una tarjeta abierta muestra botones con sus teclas. Puedes hacer clic en ellos:

| Botón | Qué hace |
| :-- | :-- |
| `⏎` | Pegar |
| `⇧⏎` | Pegar en texto plano |
| `Alt ⏎` · `⌥⏎` | Pegar como… |

Ver también: [[El panel|El-panel]] · [[Pegar como…|Pegar-como]]
