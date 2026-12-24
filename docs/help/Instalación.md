# Instalación

CoPanda funciona en **Windows** y **macOS**. Hoy no hay versión para Linux ni para el celular.

| Sistema | Recomendado | Alternativa |
| :-- | :-- | :-- |
| **Windows** | Microsoft Store | winget o instalador `.exe` |
| **macOS** | Homebrew | Imagen `.dmg` |

## Windows

**Microsoft Store** (recomendado): un clic, actualizaciones automáticas y sin advertencias de seguridad.

> [Instalar desde la Microsoft Store](https://apps.microsoft.com/detail/9NBJRZF3K856)

**winget**: instala el mismo instalador `.exe` desde la terminal.

```powershell
winget install rgdevment.CoPanda
```

Después CoPanda se actualiza solo desde **Ajustes › Acerca de**, y `winget upgrade rgdevment.CoPanda` también funciona. `winget upgrade --all` no lo toca.

**Instalador `.exe`**: descárgalo de [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases/latest). Se llama `copanda-installer-<versión>-windows-x86_64.exe`.

El instalador está firmado con un certificado propio, no con uno comprado, así que Windows y el navegador pueden advertirte. **Es normal**:

- **Chrome o Edge** pueden bloquear la descarga: elige *Conservar* o *Conservar de todos modos*.
- **SmartScreen** muestra «Windows protegió tu PC»: haz clic en *Más información* › *Ejecutar de todas formas*. Pasa una sola vez.

Si prefieres no ver esas advertencias, usa la Microsoft Store.

> [!NOTE]
> El bucket de Scoop tiene CopyPaste 2, no la 3.

## macOS

**Homebrew** (recomendado): elige solo la versión para tu chip, Apple Silicon o Intel.

```sh
brew tap rgment-dev/tap && brew trust rgment-dev/tap && brew install --cask rgment-dev/tap/copanda
```

Después CoPanda se actualiza solo desde **Ajustes › Acerca de**, y `brew upgrade --cask` también sigue funcionando.

**Imagen `.dmg`**: descárgala de [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases/latest). Hay una por chip:

- `copanda-installer-<versión>-macos-aarch64.dmg` para Apple Silicon (M1, M2, M3…)
- `copanda-installer-<versión>-macos-x86_64.dmg` para Intel

¿No sabes cuál tienes? Menú Apple › *Acerca de esta Mac*: si hay una línea **Chip** con Apple M1, M2…, es Apple Silicon; si hay una línea **Procesador** con Intel, es Intel.

Abre el `.dmg` y arrastra CoPanda a **Aplicaciones**. Ábrelo desde ahí, no desde la imagen montada.

## Versiones de prueba

Llegan antes que a nadie y pueden fallar. Si te animas:

```sh
brew tap rgment-dev/tap && brew trust rgment-dev/tap && brew install --cask rgment-dev/tap/copanda-beta
```

En Windows, las versiones de prueba aparecen marcadas como *Pre-release* en [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases). La Microsoft Store y winget solo entregan versiones estables.

¿Ya tienes CoPanda desde GitHub, Homebrew o winget? Activa **Recibir versiones candidatas** en **Ajustes › Acerca de**, y **Actualizar** te ofrece también las versiones de prueba. Si lo desactivas, vuelves a las estables con la siguiente versión estable, sin bajar de versión. La copia de la Microsoft Store no tiene esta opción.

## Requisitos

| Sistema | Versiones | Arquitectura |
| :-- | :-- | :-- |
| **Windows** | Windows 10 (1809 o posterior) y Windows 11 | x64 |
| **macOS** | Ventura 13.3 o posterior | Apple Silicon o Intel |

No necesitas permisos de administrador para usarlo ni para que arranque con la sesión.

## Comprobar una descarga

Cada versión trae un archivo `SHA256SUMS` con la suma de verificación de cada instalador, y una atestación de GitHub que liga cada archivo con la compilación que lo produjo en el repositorio.

En Windows (PowerShell):

```powershell
Get-FileHash .\copanda-installer-3.2.0-windows-x86_64.exe -Algorithm SHA256
```

En macOS:

```sh
shasum -a 256 copanda-installer-3.2.0-macos-aarch64.dmg
```

Compara el resultado con la línea correspondiente de `SHA256SUMS`.

## Actualizaciones

- **Microsoft Store**: la Store se encarga. CoPanda no revisa nada en segundo plano; con **Ajustes** abierto le pregunta a la Store.
- **Homebrew, winget y descarga directa**: CoPanda revisa una vez al día mientras está abierto, y cuando presionas **Buscar ahora** en **Ajustes › Acerca de**. Si hay una versión nueva, ahí aparece el botón **Actualizar**: se descarga, se verifica su firma, se instala y CoPanda se reinicia solo. Con **Actualizar automáticamente** activado, la versión nueva se descarga sola y se instala la próxima vez que CoPanda arranca.

Nada se descarga ni se instala si no presionas **Actualizar** o activas **Actualizar automáticamente**. Los detalles están en [[Privacidad]].

## Desinstalar

**Windows**: *Configuración › Aplicaciones › Aplicaciones instaladas*, busca CoPanda y elige *Desinstalar*. Si lo instalaste con winget: `winget uninstall rgdevment.CoPanda`.

**macOS**: cierra CoPanda desde la barra de menús y arrastra la app de *Aplicaciones* a la papelera. Si lo instalaste con Homebrew: `brew uninstall --cask copanda`.

Desinstalar **no borra tu historial**: si reinstalas, lo encuentras como lo dejaste. Para irte del todo, borra también la carpeta de datos:

- Windows: `%USERPROFILE%\.copanda\`. Las versiones anteriores a la 3.12 dejaron una copia de tu historial en `%LOCALAPPDATA%\CopyPaste\`; bórrala también.
- macOS: `~/Library/Application Support/CopyPaste/`

Siguiente paso: [[Primeros pasos|Primeros-pasos]].
