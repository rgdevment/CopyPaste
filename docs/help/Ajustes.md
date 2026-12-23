# Ajustes

Abre **Ajustes** desde el ícono de la bandeja o de la barra de menús (clic derecho › *Ajustes…*), o con `F1` desde el panel (`⌘,` en Mac).

![La sección Apariencia de Ajustes](https://raw.githubusercontent.com/rgdevment/CopyPaste/main/resources/screens/3.2/es-5-settings.png)

No hay botones de *Guardar* ni *Cancelar*: cada cambio se aplica y se guarda en el momento.

Lo que borra elementos del historial pregunta antes: una barra al pie de la ventana dice cuántos son y cuánto ocupan, y no se borra nada hasta que lo confirmas. **Cancelar**, `Esc` o cambiar de sección lo dejan todo como estaba.

Ajustes tiene siete secciones.

## General

**Sistema**

- **Idioma**: por defecto, *El del sistema*. También puedes elegir español, inglés, chino simplificado o chino tradicional.
- **Arranca con la sesión**: CoPanda se abre al iniciar sesión y espera en la bandeja. Viene activado desde el primer inicio. No necesita permisos de administrador.
- **Permiso para pegar** (solo Mac): muestra si macOS le dio a CoPanda el permiso de Accesibilidad. Sin él, lo que eliges queda en el portapapeles y lo pegas tú. El botón **Conceder** te lleva a Ajustes del Sistema. Más en [[Primeros pasos|Primeros-pasos#en-mac-el-permiso-para-pegar]].

**Panel**

- **Abrir el panel en**: *Lo más reciente* o *Donde lo dejé*, el elemento que tenías elegido al cerrarlo.
- **Pegar con**: *Un clic* o *Doble clic*. Con un clic, `Mayús + clic` pega en texto plano y la flecha derecha abre la tarjeta.
- **Ocultar al hacer clic fuera**: el panel se va solo en cuanto haces clic en otra ventana.

## Apariencia

La **vista previa** queda siempre a la vista, junto a los controles, y cambia mientras ajustas.

**Tema**

- **Tema**: *El del sistema*, *Claro* u *Oscuro*.
- **Color de acento**: el que marca la tarjeta elegida y lo que encuentras al buscar. Índigo, Azul, Verde azulado, Verde, Ámbar o Rosa.
- **Contraste alto**: texto y bordes de las tarjetas más marcados.
- **Colores del panel**: **Personalizar** abre un color para cada parte del panel (acento, fondo, texto, tarjeta, borde y resaltado), en claro y en oscuro. Lo que dejes vacío sigue los colores que elegiste y se mantiene legible sobre ellos: el texto sobre el fondo, los iconos, los bordes y la barra de desplazamiento. Los colores que eliges no se cambian nunca; si dos de ellos quedan con poco contraste, un aviso te lo dice. *Restablecer los colores* los quita todos. Con *Contraste alto* activo, el panel usa sus propios colores y deja estos de lado.

**Texto**

- **Tamaño del texto**: agranda o achica el panel completo, texto incluido. Pequeño, Normal, Grande o Más grande.
- **Fuente**: la del texto de las tarjetas y de estos ajustes.
- **Fuente del código**: la de los fragmentos de código y JSON.

**Panel**

- **Tamaño del panel**: Normal, Grande o Alto, que ocupa todo el alto de la pantalla.
- **Densidad**: cuántas líneas muestra una tarjeta cerrada. Compacta, Normal o Amplia; *Lista* muestra una fila por elemento.
- **Calidad de las vistas previas**: qué tan nítidas se ven las imágenes en las tarjetas. Más calidad usa más memoria y disco.

**Burbuja**

- **Burbuja de texto completo**: muestra entero el texto largo de la tarjeta elegida, junto al panel. Puedes cambiar su color, su forma y su tamaño.

**Restablecer la apariencia** devuelve el tamaño, las fuentes, los colores, la densidad y el tamaño del panel a como venían.

## Atajos de teclado

**En cualquier parte**

- **Atajo del panel**: el que abre el panel desde cualquier parte. Por defecto `Ctrl+Alt+V` (Windows) o `⌃⌥V` (Mac); en una instalación nueva de Windows es `Ctrl+Alt+Shift+V` si `AltGr+V` escribe un carácter en uno de tus teclados. **Cambiar**, presiona la combinación nueva y listo; *Dejarlo como está* cancela.
- **Pegar como se copió**: `Ctrl+V` (`⌘V` en Mac), el pegar normal de la app donde estás. Está como recordatorio y no se puede cambiar.
- **Pegar en texto plano**: pega lo último como texto solo, sin abrir el panel. Por defecto `Alt+Shift+V` (Windows) o `⌃⇧V` (Mac).
- **Pegar como…**: muestra una tarjeta pequeña junto al puntero con las formas de pegar lo último. Por defecto `Ctrl+Alt+P` (Windows) o `⌃⌥P` (Mac).

Los dos últimos también tienen **Quitar**, que los deja *Sin asignar*; entonces el botón dice **Asignar** para ponerles uno otra vez.

Si eliges una combinación que ya usa otro atajo de CoPanda, no se acepta y un mensaje te dice por qué. Si otro programa ya la usa, en esa línea aparece un aviso y una lista de combinaciones libres en este momento.

- **Con el panel abierto**: la lista de teclas que funcionan mientras lo ves. Está completa en [[Atajos de teclado|Atajos-de-teclado]].

## Filtros

Eliges qué tipos y cuáles de tus etiquetas aparecen como filtros sobre la lista del panel. *Así se verá* muestra el resultado.

- **El ojo** oculta un filtro o lo vuelve a mostrar. Ocultarlo no borra nada: CoPanda guarda siempre todos los tipos y los sigue contando.
- **Orden**: *Por uso* o *A mano*, arrastrándolos o con las flechas. *Restablecer* vuelve al orden y a los filtros de siempre.
- **Tus etiquetas**: *+ Nueva* crea una antes de ponérsela a algo. La que no tiene ningún recorte se puede quitar.
- **El lápiz** abre la regla de una etiqueta, para que se ponga sola. Cada etiqueta tiene una:
  - *Contiene* busca un texto, sin distinguir mayúsculas ni tildes. *Regex* usa una expresión regular, que sí las distingue: `FAC-\d{4,}` encuentra `FAC-20481`. Con `(?i)` delante deja de distinguir mayúsculas. No admite `(?=…)`, `(?!…)`, `(?<=…)`, `(?<!…)` ni `\1`.
  - Antes de guardarla ves con cuántos elementos del historial coincide. Mira el texto copiado o la ruta del archivo, hasta los primeros 64 KB; el texto que CoPanda lee dentro de una imagen no cuenta.
  - Actúa sobre lo que copies desde entonces, también si vuelves a copiar algo que ya tenías. Con *Ponerla también a lo ya guardado* la recibe además lo que ya está.
  - Si le quitas la etiqueta a una tarjeta, la regla no se la vuelve a poner. *Quitar la regla* deja la etiqueta donde ya estaba. La etiqueta solo clasifica: no cambia cuánto dura nada.

## Historial

Junto al título ves cuántos elementos hay y cuánto ocupan.

**Límites**

- **Conservar**: *Hasta que se reinicie el equipo*, 1 hora, 1 día, 3 días, 1 semana, 30 días (por defecto), 90 días, *Siempre* u *Otro…* para un número de horas, días o semanas. Lo más antiguo se borra solo. Lo anclado nunca caduca. Con *Hasta que se reinicie el equipo*, cada reinicio borra todo lo copiado, menos lo anclado y los tipos o aplicaciones con su propio tiempo.
- **Espacio del historial**: 512 MB, 1, 2, 5 (por defecto) o 10 GB, o sin límite. Al llegar al tope se borra lo más antiguo, sea lo que sea; lo anclado se queda. Debajo ves cuánto ocupa hoy.

**Por tipo**

Una fila por cada tipo, con cuántos elementos tiene y cuánto ocupan.

- **Conservar**: cada tipo puede tener su propio tiempo en vez del del historial: *Hasta que se reinicie el equipo*, 1 hora, 1 día, 3 días, 1 semana, 30 días, 90 días, *Siempre*, *Como el historial* (por defecto) u *Otro…* para un número de horas, días o semanas. El límite de espacio del historial sigue valiendo. En Windows, *Hasta que se reinicie el equipo* cuenta cuando eliges **Reiniciar**; apagar con el **inicio rápido** activado no cuenta, así que esos elementos siguen ahí al volver a encender.
- **La papelera** borra ese tipo ahora, sin cambiar su tiempo. Lo anclado se queda.

**Por aplicación**

Una regla para una aplicación, para todos sus tipos o solo uno, que gana a la del tipo. También puede ser *No guardar*, útil para dejar fuera un gestor de contraseñas. La aplicación es la que dejó la copia en el portapapeles; si no lo dice, se usa la ventana de delante, así que una herramienta de capturas puede aparecer con el nombre del juego en el que estabas.

**Ventanas privadas** (solo Windows)

- **Guardar lo copiado en ventanas privadas**: apagado por defecto. Al encenderlo eliges cuánto se conserva lo privado. Más en [[Privacidad|Privacidad]].

**Capturas de pantalla** (solo Mac)

- **Guardar las capturas de pantalla**: las que macOS guarda como archivo entran a tu historial. Apagado por defecto.

**Borrar el historial**

- **Borrar lo copiado**: lo de la última hora, semana o mes, o todo, y **conserva lo anclado**. No se puede deshacer.

## Copia de seguridad

**Carpeta de datos**

- Dónde vive tu historial. **Abrir carpeta** la abre y **Mover…** lleva el historial, las imágenes y los ajustes a una carpeta vacía. Si la moviste, **Volver a la de siempre** los trae de vuelta.

**Exportar e importar**

- **Exportar…**: escribe un archivo `.cpbackup` con todo tu historial: textos, imágenes y lo anclado. **Proteger con contraseña** lo cifra.
- **Elegir archivo…**: importa un `.cpbackup` y **suma** lo que trae a lo que ya tienes. Nada se pierde ni se duplica. Si **Conservar** está en menos de una semana o en *Hasta que se reinicie el equipo*, pregunta antes: lo que ya haya pasado ese tiempo y no esté anclado se borrará. El archivo no se toca.
- **Datos de CopyPaste 2**: solo aparece si quedan en este equipo. **Traer el historial** los importa y **Borrar sus datos…** los quita cuando ya no los quieras.

Todo esto se explica en [[Respaldo y migración|Respaldo-y-migración]].

## Acerca de

**Actualizaciones**

- La versión que tienes y si hay una más nueva: **Buscar ahora** y **Actualizar**, con el avance de la descarga. La copia de la Microsoft Store la actualiza la Store.
- **Actualizar automáticamente**: la versión nueva se instala al arrancar, nunca mientras la usas.
- **Recibir versiones candidatas**: **Actualizar** te ofrece también las versiones de prueba, que salen antes de que una versión esté terminada. Viene activado si la copia que tienes es de prueba. Si lo desactivas, la que tienes se queda hasta que la reemplace la siguiente versión estable. No está en la copia de la Microsoft Store.
- **Buscar actualizaciones por mi cuenta**: viene activado. Si lo desactivas, CoPanda no pregunta nada en segundo plano ni descarga nada por adelantado; **Buscar ahora** sigue funcionando. No está en la copia de la Microsoft Store.
- **Tu propia fuente de actualizaciones**: una opción avanzada, detrás de **Configurar**. Una dirección https que sirve el feed firmado de CoPanda y se consulta antes que las nuestras; lo que dice solo se cree con nuestra firma. Déjala vacía para usar las nuestras. Mira [[Privacidad|Privacidad#la-única-petición-de-red]].

**Lo demás**

- **Si algo va mal**: **Guardar informe…** y **Abrir el registro**. Ver [[Solución de problemas|Solución-de-problemas#armar-un-informe]].
- **Apoyar**: dar una estrella, valorarla en la Store, patrocinar el proyecto o invitar un café.
- **Ver la bienvenida**, y enlaces al repositorio, la política de privacidad, los avisos de terceros y los textos de las licencias.

## Dónde se guardan los ajustes

En el archivo `config.toml` dentro de la carpeta de datos:

- Windows: `%USERPROFILE%\.copanda\config.toml`
- macOS: `~/Library/Application Support/CopyPaste/config.toml`

Los ajustes **no** van dentro de un `.cpbackup`.
