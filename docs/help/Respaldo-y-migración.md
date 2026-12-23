# Respaldo y migración

Todo lo de esta página está en **Ajustes**, y nada de esto pasa por internet.

## Exportar tu historial

**Ajustes › Copia de seguridad › Exportar…** y elige dónde guardar. Se escribe un solo archivo `.cpbackup` con:

| | ¿Incluido? |
| :-- | :-- |
| Todo tu historial, anclado incluido | Sí |
| Imágenes y demás contenido guardado | Sí |
| Nombres y colores de las tarjetas | Sí |
| Ajustes | No |

> [!WARNING]
> Sin contraseña, el archivo lleva tu historial **sin cifrar**. Guárdalo donde guardarías el historial mismo, y piénsalo dos veces antes de subirlo a la nube o adjuntarlo a un reporte de error.

En Mac, el archivo queda legible solo para tu usuario.

## Importar

**Ajustes › Copia de seguridad › Elegir archivo…** y elige un `.cpbackup`.

Importar **suma**: agrega lo que trae el archivo a lo que ya tienes. Nunca reemplaza ni borra nada, y si importas el mismo archivo dos veces no se duplica nada. Lo que llega sigue tus tiempos: si **Ajustes › Historial › Conservar** está en menos de una semana o en *Hasta que se reinicie el equipo*, CoPanda pregunta antes, porque lo que ya haya pasado ese tiempo y no esté anclado se borrará. El archivo no se toca.

Al terminar te dice cuántos elementos llegaron y cuántos ya estaban.

## Pasar a otro equipo

1. En el equipo de origen: **Exportar…** y guarda el `.cpbackup` en un pendrive o donde prefieras.
2. En el equipo nuevo: instala CoPanda y usa **Elegir archivo…**.

Funciona también entre Windows y Mac. Si el archivo viene del otro sistema, CoPanda te avisa que algo podría no pegarse igual: por ejemplo, la ruta de un archivo que solo existía en el otro equipo.

## Venir desde CopyPaste 2

Nada de CopyPaste 2 se mueve si no lo pides.

**Traer el historial.** La primera vez que abres la 3, la bienvenida te ofrece importarlo. Si dijiste *Ahora no*, está en **Ajustes › Copia de seguridad › Traer el historial**. En Windows también encuentra el historial de la versión de la Microsoft Store.

Antes de empezar te dice qué va a pasar:

- cruzan las fechas, lo anclado, las etiquetas, el color, de qué app vino cada cosa y cuántas veces la pegaste;
- lo que pegaba con estilos llega en texto plano si la 2 guardó solo el texto;
- las imágenes que ya no están en el disco llegan sin su contenido;
- lo que sea más antiguo que el tiempo que conservas se va al llegar. Si quieres conservarlo, sube **Ajustes › Historial › Conservar** antes de traerlo.

Mientras cruza, el panel se detiene un momento y vuelve solo al terminar.

**CopyPaste 2 solo se lee.** Sus archivos se quedan donde están. Cuando ya no los quieras, **Borrar sus datos…** (en el mismo lugar y con confirmación) borra su historial, sus imágenes y sus ajustes. Los archivos que copiaste nunca se tocan: esos son tuyos.

**El instalador de Windows detecta CopyPaste 2** y te ofrece cerrarlo y desinstalarlo, para que los dos no peleen por el mismo atajo. Tu historial queda intacto de cualquier forma. Si la 2 era de la Microsoft Store y guarda su historial dentro de su paquete, solo se cierra, no se desinstala.

## Vaciar el historial

**Ajustes › Historial › Borrar el historial** borra lo que copiaste en el tiempo que elijas, o todo, y **conserva lo anclado**. No se puede deshacer.

## Empezar de cero por completo

1. Sal de CoPanda: clic derecho en el ícono › *Salir de CoPanda*.
2. Borra la carpeta de datos. **Ajustes › Copia de seguridad › Carpeta de datos › Abrir carpeta** te lleva a ella:
   - Windows: `%USERPROFILE%\.copanda\`. Las versiones anteriores a la 3.12 dejaron una copia de tu historial en `%LOCALAPPDATA%\CopyPaste\`; bórrala también
   - macOS: `~/Library/Application Support/CopyPaste/`
3. Abre CoPanda otra vez. Es como una instalación nueva, bienvenida incluida.

## Qué hay en la carpeta de datos

| Qué | Dónde |
| :-- | :-- |
| Historial | `history.db` |
| Imágenes y archivos guardados | `blobs/` |
| Miniaturas | `thumbs/` |
| Ajustes | `config.toml` |
| Registros | `logs/` |
