# Ajustes

Abre **Ajustes** desde el ícono de la bandeja o de la barra de menús (clic derecho › *Ajustes…*), o con `F1` desde el panel (`⌘,` en Mac).

![La sección Apariencia de Ajustes](https://raw.githubusercontent.com/rgdevment/CopyPaste/main/resources/screens/3.2/es-5-settings.png)

No hay botones de *Guardar* ni *Cancelar*: cada cambio se aplica y se guarda en el momento.

Ajustes tiene seis secciones.

## General

**Idioma**

- **Idioma**: español o inglés. Por defecto, *El del sistema*: si tu equipo está en español (de cualquier país), CoPanda habla español; en cualquier otro idioma, habla inglés.

**Comportamiento**

- **Arranca con la sesión**: CoPanda se abre al iniciar sesión y espera en la bandeja. Viene activado desde el primer inicio. No necesita permisos de administrador.
- **Ocultar al hacer clic fuera**: el panel se va solo en cuanto haces clic en otra ventana.
- **Permiso para pegar** (solo Mac): muestra si macOS le dio a CoPanda el permiso de Accesibilidad. Sin él, lo que eliges queda en el portapapeles y lo pegas tú. El botón **Conceder** te lleva a Ajustes del Sistema. Más en [[Primeros pasos|Primeros-pasos#en-mac-el-permiso-para-pegar]].

## Apariencia

**Tema y color**

- **Tema**: *El del sistema*, *Claro* u *Oscuro*.
- **Color de acento**: el que marca la tarjeta elegida y lo que encuentras al buscar. Índigo, Azul, Verde azulado, Verde, Ámbar o Rosa.
- **Colores del panel**: un color tuyo para cada parte del panel (acento, fondo, texto, tarjeta, borde y resaltado), en claro y en oscuro. Lo que dejes vacío sigue el acento y el tema. Si dos colores quedan con poco contraste, un aviso te lo dice. *Restablecer los colores* los quita todos. Con *Contraste alto* activo, el panel usa sus propios colores y deja estos de lado.

**Texto**

- **Tamaño**: agranda o achica el panel completo, texto incluido. Pequeño, Normal, Grande o Más grande.
- **Fuente**: la del texto de las tarjetas.
- **Fuente del código**: la de los fragmentos de código y JSON.

**Tarjetas**

- **Altura de las tarjetas**: cuántas líneas muestra una tarjeta cerrada. Compacta, Normal o Amplia. El código muestra hasta dos.

La **vista previa** cambia mientras ajustas. **Restablecer la apariencia** vuelve todo a como venía.

## Atajos de teclado

**En cualquier parte**

- **Atajo del panel**: el que abre el panel desde cualquier parte. Por defecto `Ctrl+Alt+V` (Windows) o `⌃⌥V` (Mac). **Cambiar**, presiona la combinación nueva y listo; *Dejarlo como está* cancela.
- **Pegar como se copió**: `Ctrl+V` (`⌘V` en Mac), el pegar normal de la app donde estás. Está como recordatorio y no se puede cambiar.
- **Pegar en texto plano**: pega lo último como texto solo, sin abrir el panel. Por defecto `Alt+Shift+V` (Windows) o `⌃⇧V` (Mac).
- **Pegar como…**: muestra una tarjeta pequeña junto al puntero con las formas de pegar lo último. Por defecto `Ctrl+Alt+P` (Windows) o `⌃⌥P` (Mac).

Los dos últimos también tienen **Quitar**, que los deja *Sin asignar*; entonces el botón dice **Asignar** para ponerles uno otra vez.

Si eliges una combinación que ya usa otro atajo de CoPanda, no se acepta y un mensaje te dice por qué. Si otro programa ya la usa, en esa línea aparece un aviso y una lista de combinaciones libres en este momento.

- **Lo que responde el panel**: la lista de teclas que funcionan con el panel abierto. Está completa en [[Atajos de teclado|Atajos-de-teclado]].

## Historial

**Filtros del panel**

Eliges qué tipos y cuáles de tus etiquetas aparecen como filtros sobre la lista, y en qué orden: *Por uso* o *A mano*, arrastrándolos o con las flechas. El ojo oculta un filtro; ocultarlo no borra nada y el recorte se sigue guardando. *+ Nueva* crea una etiqueta antes de ponérsela a algo, y *Restablecer* vuelve al orden y a los filtros de siempre.

**Tipos que guarda CoPanda**

Cada tipo de recorte tiene su interruptor, encendido por defecto. Apaga uno y CoPanda deja de guardarlo desde ese momento. El portapapeles del sistema sigue igual: lo que copias se pega donde quieras. Lo que ya estaba guardado no se borra.

**Cuánto se guarda cada tipo**

Cada tipo que guardas puede tener su propio tiempo en vez del del historial: *Hasta que se reinicie el equipo*, 1 hora, 1 día, 3 días, 1 semana, 30 días, 90 días, *Siempre*, *Como el historial* (por defecto) u *Otro…* para un número de horas, días o semanas. Junto a cada tipo ves cuántos elementos tiene y cuánto ocupan. Si dejas de guardar un tipo que tiene su propio tiempo, ese tiempo sigue valiendo para lo ya guardado, y el tipo sigue en la lista hasta que lo devuelvas a *Como el historial*. Lo anclado nunca se borra y el límite de espacio del historial sigue valiendo.

*Por aplicación* agrega una regla para una aplicación, para todos sus tipos o solo uno, y gana a la regla del tipo. Una regla de aplicación también puede ser *No guardar*. La aplicación es la que dejó la copia en el portapapeles; si no lo dice, se usa la ventana de delante, así que una herramienta de capturas puede aparecer con el nombre del juego en el que estabas. Cuando un tiempo más corto borraría elementos al momento, CoPanda te dice antes cuántos y cuánto ocupan, y pregunta.

**Qué se guarda**

- **Conservar**: 7 días, 30 días (por defecto), 90 días o Siempre. Lo más antiguo se borra solo. Lo anclado nunca caduca.
- **Espacio del historial**: 512 MB, 1, 2, 5 (por defecto) o 10 GB, o sin límite. Al llegar al tope se borra lo más antiguo, sea lo que sea; lo anclado se queda. Debajo ves cuánto ocupa hoy.

**Tus datos**

- **Carpeta de datos**: dónde vive tu historial. **Abrir carpeta** la abre.
- **Borrar el historial**: borra lo que copiaste en la última hora, semana o mes, o todo, y **conserva lo anclado**. Pide confirmación y no se puede deshacer.

## Copia de seguridad

**Exportar e importar**

- **Exportar…**: escribe un archivo `.cpbackup` con todo tu historial: textos, imágenes y lo anclado.
- **Elegir archivo…**: importa un `.cpbackup` y **suma** lo que trae a lo que ya tienes. Nada se pierde ni se duplica.

**La versión anterior**

- **Traer el historial**: importa lo que guardaste en CopyPaste 2.
- **Borrar los datos de CopyPaste 2**: cuando ya no los quieras.

Todo esto se explica en [[Respaldo y migración|Respaldo-y-migración]].

## Acerca de

- La versión que tienes y, fuera de la Microsoft Store, si hay una más nueva: **Buscar ahora** y **Actualizar**.
- **Recibir versiones candidatas**: **Actualizar** te ofrece también las versiones de prueba, que salen antes de que una versión esté terminada. Viene activado si la copia que tienes es de prueba. Si lo desactivas, la que tienes se queda hasta que la reemplace la siguiente versión estable. No está en la copia de la Microsoft Store.
- **Buscar actualizaciones por mi cuenta**: viene activado. Si lo desactivas, CoPanda no pregunta nada en segundo plano ni descarga nada por adelantado; **Buscar ahora** sigue funcionando. No está en la copia de la Microsoft Store.
- **Tu propia fuente de actualizaciones**: una opción avanzada, plegada. Una dirección https que sirve el feed firmado de CoPanda y se consulta antes que las nuestras; lo que dice solo se cree con nuestra firma. Déjala vacía para usar las nuestras. Mira [[Privacidad|Privacidad#la-única-petición-de-red]].
- **Si algo va mal**: **Guardar informe…** y **Abrir el registro**. Ver [[Solución de problemas|Solución-de-problemas#armar-un-informe]].
- Enlaces al repositorio, la política de privacidad, los avisos de terceros y los textos de las licencias.
- **Apoyar**: dar una estrella, valorarla en la Store, patrocinar el proyecto o invitar un café.
- **Ver la bienvenida de nuevo**.

## Dónde se guardan los ajustes

En el archivo `config.toml` dentro de la carpeta de datos:

- Windows: `%USERPROFILE%\.copanda\config.toml`
- macOS: `~/Library/Application Support/CopyPaste/config.toml`

Los ajustes **no** van dentro de un `.cpbackup`.
