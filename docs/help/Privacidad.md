# Privacidad

**Todo se queda en tu equipo.** CoPanda no tiene cuentas, ni nube, ni un servidor que reciba lo que copias, y hoy no envía estadísticas de uso. No es una promesa de marketing: el código es abierto y puedes revisarlo, o vigilar la red mientras lo usas. Si algún día envía estadísticas de uso, te lo preguntará antes.

![CoPanda es privado por diseño](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/es-4-privacy.png)

La política completa está en [PRIVACY.md](https://github.com/rgment-dev/CopyPaste/blob/main/PRIVACY.md). Esta página es el resumen práctico.

## Qué se guarda y dónde

Tu historial vive en una carpeta, protegida por los permisos de tu usuario:

- Windows: `%USERPROFILE%\.copanda\`
- macOS: `~/Library/Application Support/CopyPaste/`

| Qué | Dónde |
| :-- | :-- |
| El texto que copiaste, su tipo y los formatos con que vino | `history.db`, `blobs/` |
| Imágenes y otros contenidos grandes, una vez cada uno | `blobs/` |
| De archivos y carpetas, la ruta. En Windows, un adjunto copiado sin ella (desde un programa de correo, un zip o un escritorio remoto) se guarda entero | `history.db`, `blobs/` |
| La dirección de la página web de la que copiaste, cuando el navegador la da | `history.db`, `blobs/` |
| El nombre y el color que le diste a una tarjeta | `history.db` |
| De qué app vino cada cosa | `history.db` |
| Cuándo la copiaste, cuándo la usaste y cuántas veces la pegaste | `history.db` |
| El texto leído dentro de las imágenes | `history.db` |
| Miniaturas | `thumbs/` |
| Ajustes | `config.toml` |
| Registros: eventos y errores, **nunca lo que copiaste** | `logs/` |

Fuera de ella, CoPanda escribe copias en la carpeta temporal del sistema cuando abres, arrastras o pegas una tarjeta como archivo. Las versiones anteriores a la 3.12 también dejaron una copia de tu historial en `%LOCALAPPDATA%\CopyPaste\`.

## Lo que CoPanda no guarda

Cuando una app marca lo que copia como secreto, CoPanda **lo deja fuera**: busca la marca primero, y no lee, no guarda ni escribe en disco lo que la lleva. Así es como los gestores de contraseñas mantienen tus claves fuera del historial.

| Sistema | Marca que respeta |
| :-- | :-- |
| Windows | `ExcludeClipboardContentFromMonitorProcessing`, o `CanIncludeInClipboardHistory` en 0 |
| macOS | `org.nspasteboard.ConcealedType` y `org.nspasteboard.TransientType` |

En Mac, algunos gestores de contraseñas ponen la marca un instante después del texto. Si llega cuando CoPanda ya guardó lo copiado, CoPanda lo saca en unos dos segundos, así que puedes ver la tarjeta un momento antes de que se vaya.

**Los límites, sin rodeos:**

- La marca la pone **la otra app**, no CoPanda. La mayoría de los gestores de contraseñas la ponen, pero depende de cada uno, de su versión y de sus ajustes.
- En Mac, una marca que llega más de unos dos segundos después del texto no se ve, y eso que copiaste se queda.
- Lo que solo *parece* sensible no se detecta: una contraseña escrita en un archivo de texto y copiada desde ahí se guarda como cualquier texto.
- **Pruébalo una vez con tu gestor**: copia una contraseña y revisa que no aparezca en el panel. Diez segundos, y te dice más que cualquier lista.

Si se te coló algo sensible, selecciónalo y bórralo con `Supr` (`⌘⌫` en Mac). Los tokens tienen su propio tipo, así que `#token` te los muestra todos juntos.

## La única petición de red

Por su cuenta, CoPanda hace un solo tipo de petición, para saber si hay una versión nueva:

- **Cuándo**: una vez al día mientras CoPanda está abierto, en segundo plano: mira poco después de arrancar y luego cada hora, pero solo vuelve a preguntar cuando su última respuesta tiene un día, o a la hora siguiente si la última vez falló. También cuando presionas **Buscar ahora**, cambias **Recibir versiones candidatas** o guardas **Tu propia fuente de actualizaciones**. Con **Buscar actualizaciones por mi cuenta** desactivado, solo pregunta cuando haces una de esas cosas o presionas **Actualizar**.
- **Qué**: descarga un archivo público pequeño con el número de la última versión. Además de las cabeceras estándar, la petición lleva solo la versión que usas (`copypaste/` y el número). **No envía ningún dato tuyo.**
- **Dónde, en orden**: tu propia fuente si pusiste una, `www.copanda.app/update/`, `rgment.dev/update/copanda/`, GitHub (`raw.githubusercontent.com`) y las direcciones que anunció una respuesta firmada. Pasa a la siguiente si una fuente no responde, si su archivo no lleva nuestra firma o si es más viejo que el último que CoPanda aceptó. Los dos dominios los sirve Cloudflare y pasan la petición a GitHub, así que Cloudflare y GitHub ven tu dirección IP, como cualquier sitio que visitas; la descarga misma viene de GitHub. Quien mantiene CoPanda ve cuántas consultas de versión llegan, por versión y país.
- **Firmado**: cada archivo del feed lleva nuestra firma SLH-DSA, que se verifica contra una llave que va dentro de la app. Una fuente que lo cambia o sirve uno viejo se salta, así que una dirección equivocada o maliciosa solo puede hacer que una búsqueda falle, nunca instalar nada.
- **Actualizar**: el instalador se descarga solo cuando presionas **Actualizar**, o por su cuenta si activaste **Actualizar automáticamente**, que lo instala la próxima vez que CoPanda arranca, nunca mientras lo usas. Su firma se verifica contra una llave pública que va dentro de la app antes de instalar nada.
- **Microsoft Store**: nada corre en segundo plano. Con **Ajustes** abierto, como máximo cada media hora o cuando presionas **Buscar ahora**, le pregunta a la Store, y lee ese mismo archivo, para saber si hay una actualización; la Store la entrega.
- **Desactivarlo**: **Ajustes › Acerca de › Buscar actualizaciones por mi cuenta** detiene la búsqueda en segundo plano y la descarga por adelantado. **Tu propia fuente de actualizaciones** te deja apuntar CoPanda a una copia del feed en la que confías; solo se cree con nuestra firma.

Los enlaces de **Ajustes › Acerca de** (repositorio, patrocinio, etc.) y los que abres desde una tarjeta los abre tu navegador porque tú hiciste clic; CoPanda no hace esas peticiones.

## Texto en imágenes, sin nube

El texto de tus capturas lo lee el propio sistema operativo: el OCR de Windows o Apple Vision en macOS. Nada se sube a ningún servicio de IA ni a ningún servidor.

## Registros e informes

Los registros (`logs/cp-gui.log` y `logs/cp-panel.log`) guardan eventos y errores de la app, **nunca lo que copiaste**, y no se envían a ninguna parte.

**Ajustes › Acerca de › Guardar informe…** junta el registro, la versión, tu sistema y tus ajustes en un archivo, con tu nombre de usuario y tu carpeta personal tapados. Lleva los nombres de las etiquetas que creaste, sin el texto de sus reglas, y tu propia fuente de actualizaciones, así que léelo antes. Se guarda donde tú elijas y solo lo adjuntas a un reporte si quieres.

## El historial de Windows (Win+V)

CoPanda funciona aparte del historial del portapapeles de Windows. Tus ajustes de CoPanda no cambian el de Windows, ni al revés. CoPanda nunca escribe en el registro para quedarse con Win+V: si tú lo liberas para usarlo con CoPanda, solo cambia el atajo y el historial de Windows queda como estaba.

## Borrar todo

Ver [[Respaldo y migración|Respaldo-y-migración#empezar-de-cero-por-completo]].
