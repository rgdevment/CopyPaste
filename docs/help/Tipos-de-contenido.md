# Tipos de contenido

CoPanda mira lo que copiaste y lo reconoce solo. Cada tipo tiene su ícono, su filtro, su vista y sus propias formas de [[pegarse|Pegar-como]].

![Filtrando el historial con #imagen](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/es-2-filters.png)

## Los quince tipos

| Tipo | Etiqueta | Qué reconoce |
| :-- | :-- | :-- |
| Texto | `#texto` | Cualquier texto, con o sin formato |
| Código | `#codigo` | Fragmentos de código, comandos, configuraciones |
| JSON | `#json` | Un JSON válido; se abre ya ordenado y legible |
| Enlace | `#enlace` | Direcciones web |
| Correo | `#correo` | Direcciones de correo electrónico |
| Teléfono | `#telefono` | Números de teléfono |
| Color | `#color` | `#1e90ff`, `rgb(…)`, `hsl(…)`; se muestra con su muestra de color |
| IP | `#ip` | Direcciones IPv4 e IPv6 |
| UUID | `#uuid` | Identificadores como `550e8400-e29b-41d4-a716-446655440000` |
| Token | `#token` | JWT y llaves de API conocidas (GitHub, GitLab, Slack, AWS, Stripe, npm…); un JWT se abre decodificado |
| Imagen | `#imagen` | Capturas de pantalla e imágenes copiadas |
| Archivo | `#archivo` | Archivos copiados desde el Explorador o el Finder |
| Carpeta | `#carpeta` | Carpetas copiadas |
| Audio | `#audio` | Archivos de audio, con su forma de onda |
| Video | `#video` | Archivos de video, con su portada |

Las etiquetas también funcionan en inglés (`#text`, `#code`, `#link`, `#email`, `#phone`, `#image`, `#file`, `#folder`) y sin importar las tildes.

## Texto dentro de las imágenes

Cuando copias una captura de pantalla, o un archivo de imagen desde el Explorador o el Finder, el propio sistema lee el texto que contiene: **Vision** en macOS y el OCR de Windows en Windows. Windows lee con cada idioma de OCR que tenga instalado y amplía antes la letra pequeña; macOS lee en los idiomas de tu sistema y en chino. Desde ese momento puedes encontrar la imagen buscando lo que dice.

Si una captura se quedó sin texto, CoPanda la vuelve a leer la próxima vez que arranca. Un archivo de imagen se lee cuando lo copias.

¿Sacaste una captura de un mensaje de error? Busca una palabra del error y aparece la captura.

Todo eso pasa **en tu equipo**: la imagen no se sube a ninguna parte para leerla. Y si una imagen tiene texto, *Pegar como › El texto que leyó* te lo pega como texto.

## Imágenes, archivos y carpetas

- De un **archivo o carpeta** se guarda la ruta, no una copia: el archivo se queda donde está. Si lo borras o lo mueves, la tarjeta dice **No encontrado**.
- De una **imagen copiada** (una captura, una imagen copiada desde el navegador) sí se guarda el contenido, una sola vez aunque la copies muchas veces.
- Las miniaturas de imágenes, video y audio las genera el propio sistema.

## Lo que no se guarda

Si una app marca lo que copia como **secreto**, CoPanda ni siquiera lo lee. Lo hacen la mayoría de los gestores de contraseñas, como 1Password o Bitwarden.

Pero ojo: una contraseña que copias desde un archivo de texto no lleva esa marca y se guarda como cualquier texto. Los tokens tienen su propio tipo justamente para que sea fácil encontrarlos (`#token`) y borrarlos. Más en [[Privacidad]].

Ver también: [[El panel|El-panel]] · [[Pegar como…|Pegar-como]]
