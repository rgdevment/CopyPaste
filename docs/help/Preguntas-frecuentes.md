# Preguntas frecuentes

## Lo básico

**¿CoPanda es gratis?**
Sí, completamente. Sin versiones premium, sin suscripciones, sin funciones bloqueadas. Puedes usarlo donde quieras, también en toda una empresa. Lo único que necesita otros términos es redistribuirlo dentro de un producto propio: ver [COMMERCIAL.md](https://github.com/rgment-dev/CopyPaste/blob/main/COMMERCIAL.md).

**¿Necesito una cuenta?**
No. No hay cuentas, ni registro, ni inicio de sesión.

**¿Necesito internet?**
No. Funciona completamente sin conexión. Fuera de la Microsoft Store, solo consulta si hay una versión nueva, una vez al día mientras está abierto y cuando presionas **Buscar ahora**, sin enviar ningún dato tuyo.

**¿En qué sistemas funciona?**
Windows 10 (1809 o posterior), Windows 11 y macOS Ventura 13.3 o posterior, en Mac con Apple Silicon o Intel. No hay versión para Linux.

**¿En qué idiomas está?**
Español, inglés, y chino simplificado y tradicional. Toma el idioma de tu sistema y puedes cambiarlo en **Ajustes › General › Idioma**.

## Privacidad

**¿Sube lo que copio a algún lado?**
No. Todo se queda en tu equipo. No hay nube, ni servidor, ni sincronización.

**¿Guarda mis contraseñas?**
No guarda lo que una app marca como secreto, y la mayoría de los gestores de contraseñas lo marcan. En Mac, si la marca llega un momento tarde, lo copiado se saca en unos dos segundos. Pero una contraseña copiada desde un lugar común, como un archivo de texto, no lleva marca y se guarda como cualquier texto. Detalles en [[Privacidad]].

**¿Usa IA para analizar lo que copio?**
No, y no lo hará. El texto de tus capturas lo lee el propio sistema operativo, en tu equipo.

**¿Sincroniza entre mis equipos?**
No, a propósito. Para llevar tu historial a otro equipo, [[exporta un `.cpbackup` e impórtalo allá|Respaldo-y-migración#pasar-a-otro-equipo]].

**¿Dónde está guardado mi historial?**
En Windows, en `%USERPROFILE%\.copanda\`; en macOS, en `~/Library/Application Support/CopyPaste/`. **Ajustes › Copia de seguridad › Carpeta de datos › Abrir carpeta** te lleva ahí.

## Uso

**¿Reemplaza a `Ctrl+V`?**
No. `Ctrl+V` sigue pegando lo último que copiaste, como siempre. CoPanda se abre con su propio atajo, `Ctrl+Alt+V` (`⌃⌥V` en Mac).

**¿Puede reemplazar el historial de Windows (Win+V)?**
Sí. Win+V guarda los últimos 25 elementos y olvida los no anclados cuando reinicias Windows. CoPanda guarda lo que copias el tiempo que tú elijas, lo encuentra en milisegundos y te deja anclar, nombrar y pegar en otra forma. Usa su propio atajo y deja Win+V a Windows. Si quieres que Win+V abra CoPanda, puedes liberarlo tú en Windows: [[Atajos de teclado|Atajos-de-teclado#abrir-el-panel-con-winv]] explica cómo y cómo deshacerlo.

**¿Cómo pego solo el texto, sin formato?**
Abre el panel y presiona **Shift+Enter** (`⇧⏎` en Mac). **Alt+Enter** (`⌥⏎`) te ofrece las demás formas: Markdown, JSON formateado, un color en otra notación, etc. Ver [[Pegar como…|Pegar-como]].

**¿Puedo arrastrar una imagen o un archivo del historial a otra app?**
Sí, en Windows y en Mac. Arrastra la tarjeta a una página web, un chat o una carpeta.

**¿Cuánto tiempo guarda las cosas?**
30 días por defecto. En **Ajustes › Historial** puedes elegir desde una hora hasta Siempre, o que se borre en cada reinicio del equipo. Lo anclado nunca se borra solo.

**¿Cuánto espacio ocupa?**
5 GB por defecto. Puedes elegir 512 MB, 1, 2, 5 o 10 GB, o sin límite, en **Ajustes › Historial › Espacio del historial**; al llegar, se borra lo más antiguo que no esté anclado.

**¿Arranca solo al prender el equipo?**
Sí, desde el primer inicio. Para evitarlo, desactiva **Ajustes › General › Arranca con la sesión**. No necesita permisos de administrador.

**¿Por qué en Mac me pide permiso de Accesibilidad?**
Para poder pegar en la app donde estabas: el permiso le deja enviar `⌘V`. No lee lo que escribes. Sin el permiso, lo elegido queda en el portapapeles y lo pegas tú.

## Instalación y versiones

**¿Funciona en Mac con Intel?**
Sí. Hay una versión para cada chip. Homebrew elige la correcta.

**¿Por qué Windows me advierte al instalar el `.exe`?**
Porque está firmado con un certificado propio: los certificados comerciales cuestan entre 200 y 800 dólares al año. El código es abierto y cada versión trae sus sumas SHA256. Si prefieres evitar la advertencia, usa la Microsoft Store.

**Uso CopyPaste 2. ¿Pierdo mi historial?**
No. La 3 te ofrece traerlo y la 2 queda intacta. Ver [[Respaldo y migración|Respaldo-y-migración#venir-desde-copypaste-2]].

## Comparado con otros

**¿Es una alternativa a Ditto, Maccy o CopyQ?**
Sí. La diferencia principal: es una sola app en Windows y macOS, lee el texto de tus capturas, reconoce quince tipos de contenido y pega la misma tarjeta en otra forma. Pero cada una de esas es mejor en algo: CopyQ se puede programar y corre en Linux, Maccy es más chico y rápido, Ditto sincroniza entre equipos. El [README](https://github.com/rgment-dev/CopyPaste#alternatives) tiene una comparación honesta.

**¿Quién está detrás?**
Un desarrollador, no una empresa. CoPanda nació como herramienta personal y se compartió por si a alguien más le servía.
