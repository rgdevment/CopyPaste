import { ZH } from "./locales.zh";
import { ZH_HANT } from "./locales.zh-Hant";

const ES = {
  railGeneral: "General",
  railHistory: "Historial",
  railKeys: "Atajos de teclado",
  railBackup: "Copia de seguridad",
  railAbout: "Acerca de",
  railSections: "Secciones",
  updateGoTo: "Ver la {one} disponible",
  updateWaiting: "hay una versión nueva",
  railLook: "Apariencia",
  bandTheme: "Tema y color",
  bandText: "Texto",
  bandPanel: "Panel",
  accent: "Color de acento",
  accentWhy: "Marca la tarjeta elegida y lo que encuentras al buscar",
  contrast: "Contraste alto",
  contrastWhy: "Texto más marcado, tarjetas con borde y letra un punto más gruesa",
  accentIndigo: "Índigo",
  accentBlue: "Azul",
  accentTeal: "Verde azulado",
  accentGreen: "Verde",
  accentAmber: "Ámbar",
  accentRose: "Rosa",
  byDefault: "predeterminado",
  size: "Tamaño del texto",
  sizeWhy: "Agranda o achica el texto y, con él, todo el panel",
  sizeSmall: "Pequeño",
  sizeNormal: "Normal",
  sizeLarge: "Grande",
  sizeLarger: "Más grande",
  font: "Fuente",
  fontWhy: "La del texto del panel y de estos ajustes",
  fontSystem: "Sistema",
  fontSearch: "Buscar una fuente",
  fontNone: "Ninguna fuente se llama así",
  codeFont: "Fuente del código",
  codeFontWhy: "La de los fragmentos de código y JSON",
  density: "Densidad",
  densityWhy: "Cuántas líneas muestra una tarjeta cerrada; Lista muestra una fila por elemento",
  densityCompact: "Compacta",
  densityNormal: "Normal",
  densityComfortable: "Amplia",
  densityList: "Lista",
  panelSize: "Tamaño del panel",
  panelSizeWhy:
    "Normal 480 × 620, Grande 560 × 800 y Alto, todo el alto de la pantalla; siempre cabe en la pantalla donde se abre",
  panelNormal: "Normal",
  panelLarge: "Grande",
  panelTall: "Alto",
  preview: "Vista previa",
  previewKind: "Texto",
  previewCode: "Código",
  previewAge: "hace 2 min",
  previewSearch: "Busca o filtra con #",
  previewToday: "Hoy",
  previewText:
    "El despliegue del jueves queda a las 10:00. Revisa la lista antes de la reunión y avísame si falta algo. Después de publicar, mira los registros durante la primera hora y deja una nota en el canal con lo que veas, aunque todo salga bien.",
  lookReset: "Restablecer la apariencia",

  chromeMinimise: "Minimizar",
  chromeClose: "Cerrar",

  readyTitle: "CoPanda está listo",
  readyWatching: "Cuidando tu portapapeles",
  readySaved: "guardados",
  readyToday: "hoy",
  readyPinned: "fijados",
  readyOnDisk: "en disco",
  readyEmpty: "Todavía no hay nada guardado. Copia algo y aparecerá aquí.",
  readyOpenWith: "Ábrelo con",
  readyShow: "Ver historial",
  readySettings: "Ajustes",

  bandTongue: "Idioma",
  bandDoes: "Comportamiento",
  tongue: "Idioma",
  tongueWhy: "El de tu equipo, salvo que elijas otro",
  tongueTheirs: "El del sistema",
  look: "Tema",
  lookWhy: "Claro, oscuro o el que use tu equipo",
  lookTheirs: "El del sistema",
  lookLight: "Claro",
  lookDark: "Oscuro",
  wake: "Arranca con la sesión",
  wakeWhy: "CoPanda se abre al iniciar sesión y espera en la bandeja",
  wakeTheirs:
    "Windows tiene el arranque de CoPanda desactivado. Actívalo en Configuración › Aplicaciones › Inicio.",
  wakeManaged:
    "Windows gestiona el arranque de CoPanda. Cámbialo en Configuración › Aplicaciones › Inicio.",
  keys: "Atajo del panel",
  keysWhy: "Presiónalo en cualquier parte: lo que elijas se pega donde estabas escribiendo",
  keysChange: "Cambiar",
  keysAsk: "Presiona la combinación que quieres",
  keysStop: "Dejarlo como está",
  panelTrouble:
    "El panel no está funcionando: {one}. Lo copiado no se está guardando hasta que se resuelva",
  panelNotice: "Aviso del panel: {one}. Lo que copias se sigue guardando",
  panelUnstarted: "no pudo arrancar",
  panelHistoryReplaced: "el historial estaba dañado y se empezó uno nuevo",
  panelHistoryUnopened: "no se pudo abrir el historial",
  panelUndrawn: "no se pudo dibujar",
  panelUnwatched: "nada está vigilando el portapapeles",
  panelUnemptied: "no se pudo vaciar el historial",
  panelClipboardDenied: "el sistema no deja que CoPanda lea el portapapeles",
  panelStopped: "dejó de vigilar el portapapeles",
  panelUnsteady: "no se mantiene abierto; reinicia CoPanda",
  panelUnanswering: "no responde",
  panelUnreachable:
    "no llega a la carpeta donde vive el historial; vuelve solo cuando esté disponible otra vez",
  panelUnknown: "algo salió mal",
  keysTaken:
    "Otro programa ya usa esa combinación, así que el panel no se abre con ella. Elige otra cuando puedas cambiarla",
  keysFree: "Estas están libres ahora mismo:",
  bandAnywhere: "EN CUALQUIER PARTE",
  keysAsCopied: "Pegar como se copió",
  keysAsCopiedWhy: "El de siempre: pega lo último tal cual lo copiaste",
  keysPlain: "Pegar en texto plano",
  keysPlainWhy: "Pega lo último solo como texto, sin formato y sin abrir el panel",
  keysForms: "Pegar como…",
  keysFormsWhy: "Muestra junto al puntero las formas de pegar lo último; eliges con un número",
  keysOff: "Sin asignar",
  keysSet: "Asignar",
  keysClear: "Quitar",
  keysTwice: "Esa combinación ya la usa otro atajo de CoPanda. Elige otra",
  keysSystem: "Esa combinación es la de copiar, cortar o pegar de todas las apps. Elige otra",
  keysTakenPaste:
    "Otro programa ya usa esa combinación, así que este atajo no responde. Elige otra cuando puedas cambiarla",
  keysTable: "Lo que responde el panel",
  keysTableWhy: "Estas teclas funcionan mientras el panel está abierto",
  hides: "Ocultar al hacer clic fuera",
  hidesWhy: "El panel se va solo en cuanto haces clic en otra ventana",
  pasteWith: "Pegar con",
  pasteWithWhy:
    "Con un clic, la tarjeta se pega al pulsarla y Mayús + clic la pega en texto plano; la flecha derecha la abre",
  pasteWithDouble: "Doble clic",
  pasteWithSingle: "Un clic",

  bandKeeps: "Qué se guarda",
  keeps: "Conservar",
  keepsWhy: "Lo más antiguo se borra solo. Lo anclado nunca caduca",
  keepsDays: "{one} días",
  keepsForever: "Siempre",
  quota: "Espacio del historial",
  quotaWhy: "Al llegar al tope se borra lo más antiguo, sea lo que sea; lo anclado se queda",
  quotaNone: "Sin límite",
  quotaUsed: "El historial ocupa {one} de {two}",
  quotaNear:
    "Al llegar al límite se quitan los elementos más antiguos sin anclar. Si quieres, sube el límite o ancla lo que te importa",
  bandWhere: "Tus datos",
  where: "Carpeta de datos",
  whereUnknown: "No se pudo averiguar",
  whereOpen: "Abrir carpeta",
  whereMove: "Mover…",
  whereUsual: "Volver a la de siempre",
  whereEmptyOnly:
    "Elige una carpeta vacía: el historial, las imágenes y los ajustes se mudan allí, y lo de CopyPaste 2 se queda donde está. Una carpeta que ya tiene un historial de CoPanda se vuelve a usar tal cual",
  whereMoving: "Mudando los datos…",
  whereMoved: "Listo, tus datos viven ahora en {one}",
  whereAdopted:
    "Listo, se usa el historial que ya estaba en {one}; el anterior se quedó donde estaba",
  whereLeftBehind: "{one} cosas no se pudieron borrar de la carpeta anterior",
  whereUnreachable:
    "{one} no está disponible, así que no se guarda nada nuevo hasta que vuelva. Puedes volver a la de siempre o elegir otra",
  empty: "Vaciar el historial",
  emptyWhy: "Borra todo lo copiado y conserva lo que hayas anclado. No se puede deshacer",
  emptyDo: "Vaciar",
  emptySure: "¿Seguro?",
  emptyGone: "Listo, el historial quedó vacío",

  bandCopies: "Exportar e importar",
  out: "Exportar",
  outWhy: "Un archivo .cpbackup con todo: textos, imágenes y lo anclado",
  outDo: "Exportar…",
  in: "Importar",
  inWhy: "Agrega lo que haya en el archivo. Nada de lo que ya tienes se pierde",
  inDo: "Elegir archivo…",
  bandFormer: "La versión anterior",
  former: "Datos de CopyPaste 2",
  formerNone: "No quedan en este equipo",
  formerHas: "{one} guardados en CopyPaste 2",
  formerKeepsStyles: "{one} conservan sus estilos, los que la 2 alcanzó a guardar",
  formerLosesPlain:
    "El resto llega en plano: de esos la 2 guardó solo el texto, así que lo que pegaba con estilos ya no los tiene",
  formerLosesPictures: "{one} imágenes ya no están en el disco y llegarán sin su contenido",
  formerLosesKept:
    "{one} son más antiguos que el tiempo que guardas: los que cruces se irán al llegar. Sube el límite en Ajustes si quieres conservarlos",
  formerKeepsSecrets:
    "La 2 guardó cosas que hoy no se capturarían, como lo que un gestor de contraseñas marca en privado. Lo que ya guardó, cruza igual",
  formerPanelRests: "El panel se detiene mientras cruza el historial y vuelve solo al terminar",
  formerKeeps:
    "Cruzan las fechas, lo anclado, las etiquetas, el color, de qué aplicación vino cada cosa y cuántas veces la pegaste",
  formerDo: "Traer el historial",
  formerBringing: "Trayéndolo…",
  formerCrossing: "Trayendo {one}…",
  failedLook: "No se pudo leer lo que dejó CopyPaste 2",
  failedOut: "No se pudo escribir la copia",
  failedIn: "No se pudo traer lo que había en el archivo",
  failedCross: "No se pudo traer el historial de CopyPaste 2",
  failedDrop: "No se pudieron borrar los datos de CopyPaste 2",
  failedEmpty: "No se pudo vaciar el historial",
  failedMove: "No se pudieron mover tus datos",
  inTheLog: "el registro dice por qué",
  formerCame: "Llegaron {one}",
  formerCameOn: "Ya lo trajiste el {one}",
  formerStillHere: "{one} de CopyPaste 2 siguen aquí",
  formerGoneStays: "Lo que borraste desde entonces no vuelve",
  formerAgainWhy:
    "Volver a revisar solo trae algo si subes el tiempo que guardas o el espacio que diste a las imágenes",
  formerAgain: "Volver a revisar",
  formerCameAlready: "{one} ya estaban",
  formerCameRefused: "{one} no se pudieron traer",
  formerCameFlat: "{one} sin su imagen",
  formerCameSwept: "{one} se fueron por el tiempo que guardas",
  formerCameCrowded: "{one} se fueron por el espacio que reservaste para las imágenes",
  formerUnreadable: "No se pudo leer: {one}",
  formerStays: "Nada de CopyPaste 2 se toca ni se borra: se lee y se queda donde está",
  formerDrop: "Borrar los datos de CopyPaste 2",
  formerDropSure: "Sí, borrarlos",
  formerDropWhy:
    "Se borran su historial, sus imágenes y sus ajustes. Los archivos que copiaste no se tocan: esos son tuyos",
  formerDropGone: "Borrado: {one}",
  formerDropFiles: "{one} archivos",

  aboutIs: "Qué es",
  aboutWhat: "Un gestor de portapapeles moderno, nativo en Windows y macOS.",
  aboutPrivacy:
    "Tu historial se queda en este equipo, siempre a mano. Sin cuentas, sin telemetría, sin suscripciones.",
  badgeLocal: "Todo local",
  badgeOpen: "Código abierto",
  badgeFree: "Gratis",
  badgeQuiet: "Sin nube",
  updateLook: "Buscar ahora",
  betaTake: "Recibir versiones de prueba",
  betaWarns: "Llegan antes que a nadie y pueden fallar. Puedes salir cuando quieras.",
  supportTitle: "Apoyar",
  supportWhy:
    "CoPanda es gratis y lo seguirá siendo. Si te sirve, esto ayuda a que siga creciendo.",
  supportStar: "Dale una estrella",
  supportRate: "Valórala en la Store",
  supportSponsor: "Patrocina el proyecto",
  supportCoffee: "Invítame un café",
  otherTools: "Otras herramientas",
  toolTisty: "Notas, documentos y tareas, todo local y en archivos que puedes leer sin él",
  toolLinkUnbound: "Elige con qué navegador se abre cada enlace, en el momento de abrirlo",
  toolLinkUnboundHere: "Instalado · tus enlaces salen por él",
  troubleTitle: "Si algo va mal",
  troubleWhat:
    "El informe junta en un archivo el registro de CoPanda, su versión y qué Windows o macOS usas, con tu nombre de usuario y tu carpeta personal tapados.",
  troubleNeverSent: "No se envía a ninguna parte",
  troubleYours: ". Se guarda donde tú elijas y solo lo adjuntas si quieres.",
  troubleReport: "Guardar informe…",
  troubleLog: "Abrir el registro",
  reportSaved: "Informe guardado.",
  reportShow: "Mostrar en la carpeta",
  reportRefused: "No se pudo guardar el informe",
  reportShowRefused: "No se encontró el informe donde se guardó",
  logRefused: "No se pudo abrir la carpeta del registro",
  aboutRepo: "Repositorio",
  aboutAlternative: "AlternativeTo",
  aboutNotices: "Avisos de terceros",
  noticesRefused: "No se pudieron leer los avisos de terceros",
  aboutLicences: "Textos de las licencias",
  licencesRefused: "No se pudieron leer los textos de las licencias",
  linkRefused: "No se pudo abrir {one}",
  tryAgain: "Reintentar",
  updateNone: "Estás en la última versión",
  updateWhen: "Se mira una vez al día, y cuando tú lo pidas",
  updateThere: "La versión {one} ya está disponible",
  updateTake: "Se descarga, se instala y CoPanda se reinicia solo",
  updateMove: "Para instalarla, arrastra CoPanda a Aplicaciones y ábrelo desde ahí",
  updateDo: "Actualizar",
  updateGetting: "Descargando…",
  updateStore: "La Microsoft Store se encarga",
  updateStoreWhy: "Se le pregunta al abrir esta ventana, como mucho cada media hora",
  updateOffline: "No se pudo comprobar ahora. Revisa tu conexión y vuelve a intentarlo.",
  updateUnreadable: "La información de versiones no se pudo leer. Vuelve a intentarlo más tarde.",
  updatePublishing: "Esta versión se está publicando. Vuelve a intentarlo en unos minutos.",
  updateGone: "Esa versión ya no está disponible. Busca de nuevo.",
  updateFailed:
    "No se pudo actualizar. Vuelve a intentarlo; si sigue fallando, descárgala desde la web.",
  updateBusy: "Ya hay una actualización en marcha.",
  updateStoreHas: "La Microsoft Store tiene una versión nueva",
  updateStoreBrings: "La Microsoft Store está trayendo una versión nueva",
  updateNoneStore: "La Microsoft Store no tiene nada más nuevo para esta copia ahora mismo",
  updateStoreTakes: "La instala la Microsoft Store, sin salir de aquí",
  updateComingWhy:
    "La Microsoft Store la trae por su cuenta. Se instala sola cuando llegue y CoPanda no esté abierto.",
  updatePausedWhy: "La Microsoft Store la tiene en pausa. Ábrela para reanudarla.",
  updateNotYetWhy:
    "La Microsoft Store todavía no se la ofrece a este equipo. Suele tardar unas horas; puedes revisarlo en la Store.",
  updateLanded: "Ya está en este equipo y entra cuando CoPanda se cierre",
  updateStoreNotHere: "La Microsoft Store no actualiza esta copia",
  updateNotSold:
    "Esta copia no vino de la Microsoft Store, así que la Store no la actualiza y ella no puede hacerlo sola",
  updateInstallingStore: "La Microsoft Store está instalando la actualización…",
  updateInstalling: "Instalando…",
  updateGettingFar: "Descargando… {one}",
  updateStarting: "Preparando la actualización…",
  updateOpenShop: "Abrir Microsoft Store",
  updateStopped: "La actualización se detuvo.",
  updateUnanswered: "La Microsoft Store no respondió. Vuelve a intentarlo en un rato.",
  itself: "Actualizar automáticamente",
  itselfWhy:
    "La versión nueva se descarga sola y se instala la próxima vez que CoPanda arranca, nunca mientras la usas",
  itselfAsk: "¿Quieres que CoPanda se actualice sola de ahora en adelante?",
  itselfYes: "Sí",
  itselfLater: "Ahora no",
  itselfNever: "No volver a preguntar",
  updateFromWeb: "Descargar desde la web",
  aboutPrivacyLink: "Privacidad",
  keysFormer: "En CopyPaste 2 era Ctrl + Alt + C",
  wakeTheirsMac: "Aprueba CoPanda en Ajustes del Sistema › General › Ítems de inicio",
  trust: "Permiso para pegar",
  trustWhy: "macOS pide tu permiso para que CoPanda escriba en la ventana donde estabas",
  trustGranted: "Concedido: lo que elijas se pega solo",
  trustMissing: "Sin él, lo elegido queda en el portapapeles y lo pegas tú",
  trustAsk: "Conceder",
  trustOpen: "Abrir Ajustes del Sistema",
  clipboardDenied:
    "macOS no deja que CoPanda lea el portapapeles: actívalo en Ajustes del Sistema › Privacidad y seguridad › Pegar desde otras apps",
  clipboardAsks:
    "macOS puede preguntarte si CoPanda puede leer el portapapeles: responde «Permitir» para que guarde tus copias",
  trustSecure: "Hay un campo de contraseña abierto: mientras dure, nadie puede pegar por ti",
  outDone: "Guardado: {one}",
  outMissing: "faltaron {one} sin su contenido",
  outPlain:
    "El archivo lleva tu historial sin cifrar: guárdalo donde guardarías el historial mismo",
  inRefused: "{one} no se pudieron traer",
  inElsewhere: "viene del otro sistema: puede que algo no se pegue igual",
  inDone: "Llegaron {one}",
  inAlready: "{one} ya estaban y no se duplicaron",
  inNothing: "Todo lo del archivo ya estaba aquí",
  busy: "Un momento…",
  itemOne: "1 elemento",
  itemMany: "{one} elementos",

  welcomeHello: "Tu portapapeles, con memoria",
  welcomeHelloWhy:
    "CoPanda guarda lo que copias (textos, imágenes, enlaces y archivos) para que lo tengas a mano cuando lo necesites. Te mostramos lo básico en un minuto.",
  welcomeLocal: "Todo queda en tu equipo",
  welcomeNoAccount: "Sin cuenta",
  welcomeNoTracking: "Sin rastreo",
  welcomeSkip: "Omitir",
  welcomeStart: "Comenzar",
  welcomeNext: "Siguiente",
  welcomeSkipStep: "Omitir este paso",
  welcomeTryAgain: "Probar de nuevo",
  welcomeStep: "Paso {one}",
  welcomeKeysOver: "1 · El atajo",
  welcomeKeysAloneOver: "El atajo",
  welcomeKeysTitle: "Pruébalo ahora",
  welcomeKeysWhy: "Desde cualquier app, esta combinación abre tu historial.",
  welcomeKeysWaiting: "Esperando que lo pruebes…",
  welcomeKeysWaitingWhy:
    "Cuando se abra el panel, seguimos. Para cerrarlo, presiona Esc o haz clic afuera.",
  welcomeKeysDone: "¡Listo! Así se abre",
  welcomeKeysDoneWhy: "Puedes cambiarlo cuando quieras en Ajustes › Atajos de teclado.",
  welcomeKeysTaken: "Ese atajo ya está en uso",
  welcomeKeysTakenWhy:
    "Otra app usa {one} en este equipo. Elige uno de estos, que están libres, y lo probamos.",
  welcomeKeysTakenAlone:
    "Otra app usa {one} en este equipo. Elige otro en Ajustes › Atajos de teclado.",
  welcomeKeysOwn: "También puedes definir el tuyo en Ajustes › Atajos de teclado.",
  welcomeWhereOver: "2 · Dónde encontrarlo",
  welcomeWhereTitle: "Junto al reloj",
  welcomeWhereWhy:
    "CoPanda vive en la bandeja del sistema, abajo a la derecha. Si no lo ves, revisa la flecha de íconos ocultos; puedes arrastrarlo a la barra para tenerlo siempre visible.",
  welcomeWhereTitleMac: "En la barra de menús",
  welcomeWhereWhyMac:
    "CoPanda vive en la barra de menús, arriba a la derecha. Si tienes muchos íconos, puede quedar oculto detrás de la muesca de la pantalla.",
  welcomeClick: "Clic",
  welcomeClickDoes: "abre el panel",
  welcomeRightClick: "Clic derecho",
  welcomeRightClickDoes: "Ajustes y salir",
  welcomeUseOver: "3 · Cómo usarlo",
  welcomeUseTitle: "Lo esencial",
  welcomeUseWhy: "Con esto tienes casi todo. El resto está en Ajustes.",
  welcomeUseType: "Escribe",
  welcomeUseTypeDoes: "busca en tu historial al instante",
  welcomeUseEnterDoes: "pega lo que elegiste",
  welcomeUsePlainDoes: "pega solo el texto, sin formato",
  welcomeUseSettingsDoes: "abre Ajustes",
  welcomeAllKeys: "Ver todos los atajos",
  welcomeOpenSettings: "Abrir Ajustes",
  welcomeDone: "Listo",
  welcomeFormerOver: "Ya estás en la 3.0",
  welcomeFormerTitle: "Tu historial anterior te espera",
  welcomeFormerWhy:
    "Encontramos lo que guardaste en la versión 2. Lo importamos una sola vez y la versión anterior queda intacta.",
  welcomeFormerItems: "elementos",
  welcomeFormerLabelled: "con nombre o color",
  welcomeFormerPictures: "imágenes",
  welcomeFormerLater:
    "Si prefieres empezar de cero, puedes importarlo después desde Ajustes › Copia de seguridad.",
  welcomeFormerNotNow: "Ahora no",
  welcomeFormerBring: "Importar historial",
  welcomeFormerBringing: "Importando…",
  welcomeFormerCame: "Listo: {one} ya están en tu historial.",
  welcomeFormerFailed: "No se pudo importar. Puedes intentarlo desde Ajustes › Copia de seguridad.",
  welcomeTrustOver: "Antes de comenzar",
  welcomeTrustTitle: "Un permiso para poder pegar",
  welcomeTrustWhy:
    "Para pegar en la app donde estabas, macOS necesita que autorices a CoPanda. No lee lo que escribes: solo envía ⌘V cuando eliges algo.",
  welcomeTrustStepOne:
    "1 · Abrimos Configuración del Sistema › Privacidad y seguridad › Accesibilidad",
  welcomeTrustStepTwo: "2 · Activa CoPanda en la lista",
  welcomeTrustStepThree: "3 · Vuelve aquí: seguimos automáticamente",
  welcomeTrustWaiting: "Esperando el permiso…",
  welcomeTrustWaitingWhy:
    "Activa CoPanda en Accesibilidad. Si ya aparecía activado y no responde, quítalo con − y agrégalo de nuevo.",
  welcomeTrustDone: "Listo, ya puede pegar",
  welcomeTrustAsk: "Dar permiso",
  welcomeTrustLater: "Ahora no",
  welcomeNewsOver: "Novedades",
  welcomeNewsTitle: "Hay novedades en CoPanda",
  welcomeNewsLine: "Un pulgar extra para tu portapapeles",
  welcomeNewsAll: "Ver todas las versiones",
  welcomeNewsOk: "Entendido",
  welcomeShowAgain: "Ver la bienvenida de nuevo",
} as const;

export type Said = keyof typeof ES;

const EN: Record<Said, string> = {
  railGeneral: "General",
  railHistory: "History",
  railKeys: "Keyboard shortcuts",
  railBackup: "Backup",
  railAbout: "About",
  railSections: "Sections",
  updateGoTo: "See {one}, available now",
  updateWaiting: "a new version is waiting",
  railLook: "Appearance",
  bandTheme: "Theme and colour",
  bandText: "Text",
  bandPanel: "Panel",
  accent: "Accent colour",
  accentWhy: "Marks the chosen card and what a search finds",
  contrast: "High contrast",
  contrastWhy: "Stronger text, outlined cards and slightly bolder type",
  accentIndigo: "Indigo",
  accentBlue: "Blue",
  accentTeal: "Teal",
  accentGreen: "Green",
  accentAmber: "Amber",
  accentRose: "Rose",
  byDefault: "default",
  size: "Text size",
  sizeWhy: "Makes the text, and with it the whole panel, larger or smaller",
  sizeSmall: "Small",
  sizeNormal: "Normal",
  sizeLarge: "Large",
  sizeLarger: "Larger",
  font: "Font",
  fontWhy: "The one for the text in the panel and in these settings",
  fontSystem: "System",
  fontSearch: "Search fonts",
  fontNone: "No font goes by that name",
  codeFont: "Code font",
  codeFontWhy: "The one for code and JSON snippets",
  density: "Density",
  densityWhy: "How many lines a closed card shows; List shows one row per item",
  densityCompact: "Compact",
  densityNormal: "Normal",
  densityComfortable: "Roomy",
  densityList: "List",
  panelSize: "Panel size",
  panelSizeWhy:
    "Normal 480 × 620, Large 560 × 800 and Tall, the full height of the screen; it always fits the screen it opens on",
  panelNormal: "Normal",
  panelLarge: "Large",
  panelTall: "Tall",
  preview: "Preview",
  previewKind: "Text",
  previewCode: "Code",
  previewAge: "2 min ago",
  previewSearch: "Search or filter with #",
  previewToday: "Today",
  previewText:
    "Thursday's release is at 10:00. Check the list before the meeting and tell me if anything is missing. Once it is out, watch the logs for the first hour and leave a note in the channel with what you see, even if everything goes well.",
  lookReset: "Reset the appearance",

  chromeMinimise: "Minimise",
  chromeClose: "Close",

  readyTitle: "CoPanda is ready",
  readyWatching: "Looking after your clipboard",
  readySaved: "saved",
  readyToday: "today",
  readyPinned: "pinned",
  readyOnDisk: "on disk",
  readyEmpty: "Nothing saved yet. Copy something and it will show up here.",
  readyOpenWith: "Open it with",
  readyShow: "Show history",
  readySettings: "Settings",

  bandTongue: "Language",
  bandDoes: "Behaviour",
  tongue: "Language",
  tongueWhy: "Follows your computer, unless you pick one",
  tongueTheirs: "System",
  look: "Theme",
  lookWhy: "Light, dark, or whichever your computer uses",
  lookTheirs: "System",
  lookLight: "Light",
  lookDark: "Dark",
  wake: "Start at login",
  wakeWhy: "CoPanda opens when you log in and waits in the tray",
  wakeTheirs: "Windows has CoPanda's startup turned off. Turn it on in Settings › Apps › Startup.",
  wakeManaged: "Windows manages the startup of CoPanda. Change it in Settings › Apps › Startup.",
  keys: "Panel shortcut",
  keysWhy: "Press it anywhere: what you pick is pasted where you were typing",
  keysChange: "Change",
  keysAsk: "Press the combination you want",
  keysStop: "Leave it as it is",
  panelTrouble:
    "The panel is not working: {one}. Nothing you copy is being kept until this is fixed",
  panelNotice: "A note from the panel: {one}. What you copy is still being kept",
  panelUnstarted: "it could not start",
  panelHistoryReplaced: "the history was damaged and a new one was started",
  panelHistoryUnopened: "the history could not be opened",
  panelUndrawn: "it could not be drawn",
  panelUnwatched: "nothing is watching the clipboard",
  panelUnemptied: "the history could not be emptied",
  panelClipboardDenied: "the system does not let CoPanda read the clipboard",
  panelStopped: "it stopped watching the clipboard",
  panelUnsteady: "it will not stay up; restart CoPanda",
  panelUnanswering: "it is not answering",
  panelUnreachable:
    "it cannot reach the folder the history lives in; it comes back by itself once the folder is there again",
  panelUnknown: "something went wrong",
  keysTaken:
    "Another program already uses that combination, so the panel will not open with it. Pick another one when you can change it",
  keysFree: "These are free right now:",
  bandAnywhere: "ANYWHERE",
  keysAsCopied: "Paste as copied",
  keysAsCopiedWhy: "The usual one: pastes the last thing just as you copied it",
  keysPlain: "Paste as plain text",
  keysPlainWhy: "Pastes the last thing as text alone, no formatting, without opening the panel",
  keysForms: "Paste as…",
  keysFormsWhy:
    "Shows the ways to paste the last thing next to the pointer; pick one with a number",
  keysOff: "Not set",
  keysSet: "Set",
  keysClear: "Remove",
  keysTwice: "Another CoPanda shortcut already uses that combination. Pick another",
  keysSystem: "That combination copies, cuts or pastes in every app. Pick another",
  keysTakenPaste:
    "Another program already uses that combination, so this shortcut does not answer. Pick another when you can change it",
  keysTable: "What the panel answers to",
  keysTableWhy: "These keys work while the panel is open",
  hides: "Hide when you click elsewhere",
  hidesWhy: "The panel goes away on its own as soon as you click another window",
  pasteWith: "Paste with",
  pasteWithWhy:
    "With a single click, a card pastes when you click it and Shift + click pastes it as plain text; the right arrow opens it",
  pasteWithDouble: "Double click",
  pasteWithSingle: "Single click",

  bandKeeps: "What is kept",
  keeps: "Keep",
  keepsWhy: "Older items are deleted automatically. Pinned items never expire",
  keepsDays: "{one} days",
  keepsForever: "Forever",
  quota: "History size",
  quotaWhy: "When the limit is reached the oldest goes, whatever it is; pinned items stay",
  quotaNone: "No limit",
  quotaUsed: "The history takes up {one} of {two}",
  quotaNear:
    "When the limit is reached the oldest unpinned items are removed. If you like, raise the limit or pin what matters to you",
  bandWhere: "Your data",
  where: "Data folder",
  whereUnknown: "Could not be found",
  whereOpen: "Open folder",
  whereMove: "Move…",
  whereUsual: "Back to the usual one",
  whereEmptyOnly:
    "Choose an empty folder: the history, pictures and settings move there, and what belongs to CopyPaste 2 stays where it is. A folder that already holds a CoPanda history is used as it is",
  whereMoving: "Moving your data…",
  whereMoved: "Done, your data now lives in {one}",
  whereAdopted:
    "Done, the history already in {one} is used now; the previous one stayed where it was",
  whereLeftBehind: "{one} things could not be removed from the old folder",
  whereUnreachable:
    "{one} is not reachable, so nothing new is saved until it is back. You can go back to the usual one or choose another",
  empty: "Empty the history",
  emptyWhy: "Deletes everything you copied and keeps whatever you pinned. It cannot be undone",
  emptyDo: "Empty",
  emptySure: "Sure?",
  emptyGone: "Done, the history is empty",

  bandCopies: "Export and import",
  out: "Export",
  outWhy: "A .cpbackup file with everything: text, images and what you pinned",
  outDo: "Export…",
  in: "Import",
  inWhy: "Adds whatever the file holds. Nothing you already have is lost",
  inDo: "Choose a file…",
  bandFormer: "The previous version",
  former: "CopyPaste 2 data",
  formerNone: "None left on this computer",
  formerHas: "{one} kept in CopyPaste 2",
  formerKeepsStyles: "{one} keep their styling, the ones the 2 did store",
  formerLosesPlain:
    "The rest arrive plain: for those the 2 kept the text alone, so what used to paste with styling no longer has it",
  formerLosesPictures: "{one} pictures are no longer on disk and will arrive without their content",
  formerLosesKept:
    "{one} are older than the time you keep: whichever cross will go as they land. Raise the limit in Settings if you want to keep them",
  formerKeepsSecrets:
    "The 2 stored things that would not be captured today, such as what a password manager marks as private. What it already stored comes over all the same",
  formerPanelRests:
    "The panel rests while the history crosses and comes back on its own when it is done",
  formerKeeps:
    "Dates, what was pinned, labels, colour, which app each one came from and how many times you pasted it all cross over",
  formerDo: "Bring the history over",
  formerBringing: "Bringing it over…",
  formerCrossing: "Bringing {one} over…",
  failedLook: "What CopyPaste 2 left behind could not be read",
  failedOut: "The copy could not be written",
  failedIn: "What was in the file could not be brought in",
  failedCross: "The CopyPaste 2 history could not be brought over",
  failedDrop: "The CopyPaste 2 data could not be deleted",
  failedEmpty: "The history could not be emptied",
  failedMove: "Your data could not be moved",
  inTheLog: "the log says why",
  formerCame: "{one} came over",
  formerCameOn: "You brought it over on {one}",
  formerStillHere: "{one} from CopyPaste 2 are still here",
  formerGoneStays: "What you deleted since does not come back",
  formerAgainWhy:
    "Looking again only brings something if you raise the time you keep or the space you set aside for pictures",
  formerAgain: "Look again",
  formerCameAlready: "{one} were already here",
  formerCameRefused: "{one} could not be brought",
  formerCameFlat: "{one} without their picture",
  formerCameSwept: "{one} went by the time you keep",
  formerCameCrowded: "{one} went by the space you set aside for pictures",
  formerUnreadable: "It could not be read: {one}",
  formerStays: "Nothing of CopyPaste 2 is touched or deleted: it is read and left where it is",
  formerDrop: "Delete CopyPaste 2's data",
  formerDropSure: "Yes, delete it",
  formerDropWhy:
    "Its history, its pictures and its settings go. The files you copied are untouched: those are yours",
  formerDropGone: "Deleted: {one}",
  formerDropFiles: "{one} files",

  aboutIs: "What it is",
  aboutWhat: "A modern clipboard manager, native on Windows and macOS.",
  aboutPrivacy:
    "Your history stays on this computer, always within reach. No accounts, no telemetry, no subscriptions.",
  badgeLocal: "All local",
  badgeOpen: "Open source",
  badgeFree: "Free",
  badgeQuiet: "No cloud",
  updateLook: "Check now",
  betaTake: "Get test versions",
  betaWarns:
    "They arrive before anyone else's and they can break. You can leave whenever you like.",
  supportTitle: "Support",
  supportWhy: "CoPanda is free and will stay free. If it helps you, this helps it keep growing.",
  supportStar: "Give it a star",
  supportRate: "Rate it on the Store",
  supportSponsor: "Sponsor the project",
  supportCoffee: "Buy me a coffee",
  otherTools: "Other tools",
  toolTisty: "Notes, documents and tasks, all local and in files you can read without it",
  toolLinkUnbound: "Choose which browser opens each link, at the moment you open it",
  toolLinkUnboundHere: "Installed · your links open through it",
  troubleTitle: "If something goes wrong",
  troubleWhat:
    "The report puts CoPanda's log, its version and which Windows or macOS you use into one file, with your user name and home folder blanked out.",
  troubleNeverSent: "It is never sent anywhere",
  troubleYours: ". It is saved where you choose, and you attach it only if you want to.",
  troubleReport: "Save a report…",
  troubleLog: "Open the log",
  reportSaved: "Report saved.",
  reportShow: "Show in folder",
  reportRefused: "The report could not be saved",
  reportShowRefused: "The report is no longer where it was saved",
  logRefused: "The log folder could not be opened",
  aboutRepo: "Repository",
  aboutAlternative: "AlternativeTo",
  aboutNotices: "Third-party notices",
  noticesRefused: "The third-party notices could not be read",
  aboutLicences: "Licence texts",
  licencesRefused: "The licence texts could not be read",
  linkRefused: "{one} could not be opened",
  tryAgain: "Try again",
  updateNone: "You are on the latest version",
  updateWhen: "Looked up once a day, and whenever you ask",
  updateThere: "Version {one} is out",
  updateTake: "It downloads, installs and CoPanda restarts on its own",
  updateMove: "To install it, drag CoPanda to Applications and open it from there",
  updateDo: "Update",
  updateGetting: "Downloading…",
  updateStore: "The Microsoft Store takes care of it",
  updateStoreWhy: "It is asked when this window opens, at most every half hour",
  updateOffline: "Could not check right now. Check your connection and try again.",
  updateUnreadable: "The version information could not be read. Try again later.",
  updatePublishing: "This version is still being published. Try again in a few minutes.",
  updateGone: "That version is no longer available. Check again.",
  updateFailed:
    "The update did not go through. Try again; if it keeps failing, download it from the website.",
  updateBusy: "An update is already on its way.",
  updateStoreHas: "Microsoft Store has a new version",
  updateStoreBrings: "Microsoft Store is bringing a new version",
  updateNoneStore: "Microsoft Store has nothing newer for this copy right now",
  updateStoreTakes: "Microsoft Store installs it, without leaving this window",
  updateComingWhy:
    "Microsoft Store brings it on its own. It installs itself once it lands and CoPanda is not running.",
  updatePausedWhy: "Microsoft Store has it paused. Open it to resume.",
  updateNotYetWhy:
    "Microsoft Store has not offered it to this computer yet. That usually takes a few hours; you can check in the Store.",
  updateLanded: "It is already on this computer and takes over once CoPanda closes",
  updateStoreNotHere: "Microsoft Store does not update this copy",
  updateNotSold:
    "This copy did not come from Microsoft Store, so the Store does not update it and it cannot update itself",
  updateInstallingStore: "Microsoft Store is installing the update…",
  updateInstalling: "Installing…",
  updateGettingFar: "Downloading… {one}",
  updateStarting: "Getting the update ready…",
  updateOpenShop: "Open Microsoft Store",
  updateStopped: "The update was stopped.",
  updateUnanswered: "Microsoft Store did not answer. Try again in a while.",
  itself: "Update automatically",
  itselfWhy:
    "The new version downloads on its own and installs the next time CoPanda starts, never while you use it",
  itselfAsk: "Do you want CoPanda to update itself from now on?",
  itselfYes: "Yes",
  itselfLater: "Not now",
  itselfNever: "Don't ask again",
  updateFromWeb: "Download from the website",
  aboutPrivacyLink: "Privacy",
  keysFormer: "In CopyPaste 2 it was Ctrl + Alt + C",
  wakeTheirsMac: "Allow CoPanda in System Settings › General › Login Items",
  trust: "Permission to paste",
  trustWhy: "macOS asks for your permission before CoPanda types into the window you were in",
  trustGranted: "Granted: what you pick is pasted for you",
  trustMissing: "Without it, what you pick stays on the clipboard for you to paste",
  trustAsk: "Grant",
  trustOpen: "Open System Settings",
  clipboardDenied:
    "macOS does not let CoPanda read the clipboard: allow it in System Settings › Privacy & Security › Paste from Other Apps",
  clipboardAsks:
    "macOS may ask whether CoPanda can read the clipboard: answer “Allow” so it can keep your copies",
  trustSecure: "A password field is open: for as long as it is, nobody can paste for you",
  outDone: "Saved: {one}",
  outMissing: "{one} travelled without their contents",
  outPlain:
    "The file holds your history unencrypted: keep it where you would keep the history itself",
  inRefused: "{one} could not be brought in",
  inElsewhere: "it comes from the other system: some of it may not paste the same",
  inDone: "Brought in: {one}",
  inAlready: "{one} were already here and were not duplicated",
  inNothing: "Everything in the file was already here",
  busy: "One moment…",
  itemOne: "1 item",
  itemMany: "{one} items",

  welcomeHello: "Your clipboard, with a memory",
  welcomeHelloWhy:
    "CoPanda keeps what you copy (text, images, links and files) so it is within reach when you need it. Here are the basics in a minute.",
  welcomeLocal: "Stays on your computer",
  welcomeNoAccount: "No account",
  welcomeNoTracking: "No tracking",
  welcomeSkip: "Skip",
  welcomeStart: "Get started",
  welcomeNext: "Next",
  welcomeSkipStep: "Skip this step",
  welcomeTryAgain: "Try again",
  welcomeStep: "Step {one}",
  welcomeKeysOver: "1 · The shortcut",
  welcomeKeysAloneOver: "The shortcut",
  welcomeKeysTitle: "Try it now",
  welcomeKeysWhy: "From any app, this combination opens your history.",
  welcomeKeysWaiting: "Waiting for you to try it…",
  welcomeKeysWaitingWhy:
    "Once the panel opens, we move on. To close it, press Esc or click outside.",
  welcomeKeysDone: "That is how it opens",
  welcomeKeysDoneWhy: "You can change it any time in Settings › Keyboard shortcuts.",
  welcomeKeysTaken: "That shortcut is taken",
  welcomeKeysTakenWhy:
    "Another app uses {one} on this computer. Pick one of these, which are free, and we will try it.",
  welcomeKeysTakenAlone:
    "Another app uses {one} on this computer. Pick another one in Settings › Keyboard shortcuts.",
  welcomeKeysOwn: "You can also set your own in Settings › Keyboard shortcuts.",
  welcomeWhereOver: "2 · Where to find it",
  welcomeWhereTitle: "Next to the clock",
  welcomeWhereWhy:
    "CoPanda lives in the system tray, bottom right. If you do not see it, check the hidden icons arrow; drag it onto the taskbar to keep it in sight.",
  welcomeWhereTitleMac: "In the menu bar",
  welcomeWhereWhyMac:
    "CoPanda lives in the menu bar, top right. With many icons, it may hide behind the notch.",
  welcomeClick: "Click",
  welcomeClickDoes: "opens the panel",
  welcomeRightClick: "Right-click",
  welcomeRightClickDoes: "Settings and quit",
  welcomeUseOver: "3 · How to use it",
  welcomeUseTitle: "The essentials",
  welcomeUseWhy: "That covers almost everything. The rest is in Settings.",
  welcomeUseType: "Type",
  welcomeUseTypeDoes: "searches your history instantly",
  welcomeUseEnterDoes: "pastes what you picked",
  welcomeUsePlainDoes: "pastes just the text, no formatting",
  welcomeUseSettingsDoes: "opens Settings",
  welcomeAllKeys: "See all shortcuts",
  welcomeOpenSettings: "Open Settings",
  welcomeDone: "Done",
  welcomeFormerOver: "You are on 3.0",
  welcomeFormerTitle: "Your previous history is waiting",
  welcomeFormerWhy:
    "We found what you saved with version 2. We import it once, and the previous version stays untouched.",
  welcomeFormerItems: "items",
  welcomeFormerLabelled: "with a name or colour",
  welcomeFormerPictures: "images",
  welcomeFormerLater:
    "If you would rather start fresh, you can import it later from Settings › Backup.",
  welcomeFormerNotNow: "Not now",
  welcomeFormerBring: "Import history",
  welcomeFormerBringing: "Importing…",
  welcomeFormerCame: "Done: {one} are now in your history.",
  welcomeFormerFailed: "It could not be imported. You can try again from Settings › Backup.",
  welcomeTrustOver: "Before you start",
  welcomeTrustTitle: "One permission, so it can paste",
  welcomeTrustWhy:
    "To paste into the app you were using, macOS needs you to allow CoPanda. It does not read what you type: it only sends ⌘V when you pick something.",
  welcomeTrustStepOne: "1 · We open System Settings › Privacy & Security › Accessibility",
  welcomeTrustStepTwo: "2 · Turn on CoPanda in the list",
  welcomeTrustStepThree: "3 · Come back here: we carry on by ourselves",
  welcomeTrustWaiting: "Waiting for the permission…",
  welcomeTrustWaitingWhy:
    "Turn on CoPanda in Accessibility. If it was already on and does not respond, remove it with − and add it again.",
  welcomeTrustDone: "All set, it can paste now",
  welcomeTrustAsk: "Allow",
  welcomeTrustLater: "Not now",
  welcomeNewsOver: "What is new",
  welcomeNewsTitle: "CoPanda has been updated",
  welcomeNewsLine: "An extra thumb for your clipboard",
  welcomeNewsAll: "See all versions",
  welcomeNewsOk: "Got it",
  welcomeShowAgain: "Show the welcome again",
};

export type Binding = { id: string; keys: string; said: string; does: string };

type Row = {
  id: string;
  keys: string;
  keysEn?: string;
  mac?: string;
  es: string;
  en: string;
  zh: string;
  zhHant: string;
  keysZh?: string;
  keysZhHant?: string;
};

const PANEL_ROWS = [
  {
    id: "paste",
    keys: "Enter",
    mac: "⏎",
    es: "pegar lo seleccionado",
    en: "paste what is selected",
    zh: "粘贴选中的内容",
    zhHant: "貼上選取的內容",
  },
  {
    id: "plain",
    keys: "Shift + Enter",
    mac: "⇧⏎",
    es: "pegar en plano",
    en: "paste as plain text",
    zh: "粘贴为纯文本",
    zhHant: "貼上為純文字",
  },
  {
    id: "forms",
    keys: "Alt + Enter  ·  Ctrl + Enter",
    mac: "⌥⏎  ·  ⌘⏎",
    es: "pegar como…",
    en: "paste as…",
    zh: "选择粘贴格式…",
    zhHant: "選擇貼上格式…",
  },
  {
    id: "move",
    keys: "Flechas",
    keysEn: "Arrows",
    keysZh: "方向键",
    keysZhHant: "方向鍵",
    es: "moverse por la lista",
    en: "move through the list",
    zh: "在列表中移动",
    zhHant: "在列表中移動",
  },
  {
    id: "open-card",
    keys: "Clic",
    keysEn: "Click",
    keysZh: "单击",
    keysZhHant: "按一下",
    es: "abrir la tarjeta; otro clic la cierra",
    en: "open the card; another click closes it",
    zh: "展开卡片，再次点击可收起",
    zhHant: "展開卡片，再次點選可收起",
  },
  {
    id: "paste-card",
    keys: "Doble clic",
    keysEn: "Double click",
    keysZh: "双击",
    keysZhHant: "按兩下",
    es: "pegar esa tarjeta",
    en: "paste that card",
    zh: "粘贴此卡片",
    zhHant: "貼上此卡片",
  },
  {
    id: "cycle",
    keys: "Tab  ·  Shift + Tab",
    mac: "⇥  ·  ⇧⇥",
    es: "recorrer los filtros",
    en: "step through the filters",
    zh: "切换筛选器",
    zhHant: "切換篩選器",
  },
  {
    id: "layers",
    keys: "Varios",
    keysEn: "Many",
    keysZh: "多类型",
    keysZhHant: "多類型",
    es: "el botón de capas: los clics suman tipos en vez de cambiarlos",
    en: "the layers button: clicks add kinds instead of swapping them",
    zh: "多类型按钮：点击类型时叠加筛选，而非替换",
    zhHant: "多類型按鈕：點選類型時疊加篩選，而非替換",
  },
  {
    id: "tags",
    keys: "#imagen  ·  #carpeta",
    keysEn: "#image  ·  #folder",
    keysZh: "#图片  ·  #文件夹",
    keysZhHant: "#圖片  ·  #資料夾",
    es: "filtrar por tipo desde el buscador",
    en: "filter by kind from the search box",
    zh: "在搜索框中按类型筛选",
    zhHant: "在搜尋框中按類型篩選",
  },
  {
    id: "drop-tag",
    keys: "Retroceso",
    keysEn: "Backspace",
    keysZh: "退格",
    keysZhHant: "退格",
    mac: "⌫",
    es: "quitar la última etiqueta",
    en: "drop the last tag",
    zh: "移除最后一个标签",
    zhHant: "移除最後一個標籤",
  },
  {
    id: "remove",
    keys: "Supr",
    keysEn: "Delete",
    keysZh: "删除",
    keysZhHant: "刪除",
    mac: "⌘⌫",
    es: "borrar la seleccionada",
    en: "delete the selected one",
    zh: "删除选中的记录",
    zhHant: "刪除選取的紀錄",
  },
  {
    id: "pin",
    keys: "Ctrl + P",
    mac: "⌘P",
    es: "anclar o desanclar",
    en: "pin or unpin",
    zh: "固定或取消固定",
    zhHant: "固定或取消固定",
  },
  {
    id: "name",
    keys: "F2  ·  Ctrl + E",
    mac: "⌘E",
    es: "ponerle nombre a la seleccionada",
    en: "give the selected one a name",
    zh: "为选中的记录命名",
    zhHant: "為選取的紀錄命名",
  },
  {
    id: "open-out",
    keys: "Ctrl + O",
    mac: "⌘O",
    es: "abrir la seleccionada fuera",
    en: "open the selected one outside",
    zh: "用外部应用打开选中的内容",
    zhHant: "用外部應用程式打開選取的內容",
  },
  {
    id: "unfold",
    keys: "Flecha derecha",
    keysEn: "Right arrow",
    keysZh: "右方向键",
    keysZhHant: "右方向鍵",
    mac: "→",
    es: "abrir o cerrar la tarjeta",
    en: "open or close the card",
    zh: "展开或收起卡片",
    zhHant: "展開或收起卡片",
  },
  {
    id: "views",
    keys: "Ctrl + 1  ·  Ctrl + 2",
    mac: "⌘1  ·  ⌘2",
    es: "todo  ·  solo lo anclado",
    en: "everything  ·  only what is pinned",
    zh: "全部内容  ·  仅固定内容",
    zhHant: "全部內容  ·  僅固定內容",
  },
  {
    id: "kinds",
    keys: "Alt + G  ·  Alt + T",
    mac: "⌘G  ·  ⌘T",
    es: "elegir el tipo",
    en: "choose the kind",
    zh: "选择类型",
    zhHant: "選擇類型",
  },
  {
    id: "settings",
    keys: "F1",
    mac: "⌘,",
    es: "abrir Ajustes",
    en: "open Settings",
    zh: "打开设置",
    zhHant: "打開設定",
  },
  {
    id: "dismiss",
    keys: "Esc",
    es: "cerrar el panel",
    en: "close the panel",
    zh: "关闭面板",
    zhHant: "關閉面板",
  },
] as const satisfies readonly Row[];

const ONE_CLICK_ROWS: Record<string, Row> = {
  "open-card": {
    id: "open-card",
    keys: "Clic",
    keysEn: "Click",
    keysZh: "单击",
    keysZhHant: "按一下",
    es: "pegar esa tarjeta",
    en: "paste that card",
    zh: "粘贴此卡片",
    zhHant: "貼上此卡片",
  },
  "paste-card": {
    id: "paste-card",
    keys: "Mayús + clic",
    keysEn: "Shift + click",
    keysZh: "Shift + 单击",
    keysZhHant: "Shift + 按一下",
    es: "pegarla en texto plano",
    en: "paste it as plain text",
    zh: "粘贴为纯文本",
    zhHant: "貼上為純文字",
  },
};

type Which = (typeof PANEL_ROWS)[number]["id"];

export type Language = "es" | "en" | "zh-CN" | "zh-TW";

let now: Record<Said, string> = ES;

export function currentLanguage(): Language {
  if (now === ZH_HANT) return "zh-TW";
  if (now === ZH) return "zh-CN";
  return now === EN ? "en" : "es";
}

export function isChinese() {
  return now === ZH || now === ZH_HANT;
}

export function adopt(locale: string | null) {
  const asked = locale ?? navigator.language;
  const [language, scriptOrRegion] = asked.toLowerCase().replaceAll("_", "-").split("-");
  if (language === "zh") {
    const traditional =
      scriptOrRegion === "hant" ||
      (scriptOrRegion !== "hans" && ["tw", "hk", "mo"].includes(scriptOrRegion));
    now = traditional ? ZH_HANT : ZH;
  } else {
    now = language === "es" ? ES : EN;
  }
  document.documentElement.lang = currentLanguage();
}

export function inEnglish() {
  return now === EN;
}

export function t(key: Said) {
  return now[key];
}

export function fill(key: Said, one: string, two = "") {
  return now[key].replace("{one}", one).replace("{two}", two);
}

export function sized(bytes: number) {
  const gigabytes = bytes / 1024 ** 3;
  const [count, unit] = gigabytes >= 1 ? [gigabytes, "GB"] : [bytes / 1024 ** 2, "MB"];
  const said = count.toLocaleString(currentLanguage(), { maximumFractionDigits: 1 });
  return `${said} ${unit}`;
}

const PANEL_TROUBLE: Record<string, Said> = {
  unstarted: "panelUnstarted",
  "history-replaced": "panelHistoryReplaced",
  "history-unopened": "panelHistoryUnopened",
  undrawn: "panelUndrawn",
  unwatched: "panelUnwatched",
  unemptied: "panelUnemptied",
  "clipboard-denied": "panelClipboardDenied",
  stopped: "panelStopped",
  unsteady: "panelUnsteady",
  unanswering: "panelUnanswering",
  unreachable: "panelUnreachable",
};

const STILL_KEEPING = new Set(["history-replaced", "unemptied"]);

export function panelTroubleSaid(key: string) {
  const known = Object.hasOwn(PANEL_TROUBLE, key) ? PANEL_TROUBLE[key] : "panelUnknown";
  return fill(STILL_KEEPING.has(key) ? "panelNotice" : "panelTrouble", t(known));
}

export function items(count: number) {
  return count === 1 ? t("itemOne") : fill("itemMany", String(count));
}

const SPOKEN_ES: Record<string, string> = {
  "⌘": "Comando",
  "⌥": "Opción",
  "⇧": "Mayúsculas",
  "⌃": "Control",
  "⏎": "Enter",
  "⌫": "Retroceso",
  "⇥": "Tabulador",
  "→": "Flecha derecha",
};

const SPOKEN_EN: Record<string, string> = {
  "⌘": "Command",
  "⌥": "Option",
  "⇧": "Shift",
  "⌃": "Control",
  "⏎": "Enter",
  "⌫": "Backspace",
  "⇥": "Tab",
  "→": "Right arrow",
};

const SPOKEN_ZH: Record<string, string> = {
  "⌘": "Command",
  "⌥": "Option",
  "⇧": "Shift",
  "⌃": "Control",
  "⏎": "回车",
  "⌫": "退格",
  "⇥": "Tab",
  "→": "右方向键",
};

const SPOKEN_ZH_HANT: Record<string, string> = {
  "⌘": "Command",
  "⌥": "Option",
  "⇧": "Shift",
  "⌃": "Control",
  "⏎": "Enter",
  "⌫": "退格",
  "⇥": "Tab",
  "→": "右方向鍵",
};

// a screen reader says nothing at all for a cell that holds only glyphs
export function spoken(keys: string): string {
  const words =
    now === ZH_HANT ? SPOKEN_ZH_HANT : now === ZH ? SPOKEN_ZH : now === EN ? SPOKEN_EN : SPOKEN_ES;
  return [...keys]
    .map((one) => (words[one] ? ` ${words[one]} ` : one))
    .join("")
    .replace(/\s+/g, " ")
    .trim();
}

function spelling(row: Row, mac: boolean): string {
  if (mac && row.mac) {
    return row.mac;
  }
  if (now === ZH_HANT) return row.keysZhHant ?? row.keysEn ?? row.keys;
  return now === ZH
    ? (row.keysZh ?? row.keysEn ?? row.keys)
    : now === EN && row.keysEn
      ? row.keysEn
      : row.keys;
}

export function panelKeys(mac: boolean, oneClick = false): Binding[] {
  return PANEL_ROWS.map((listed) => {
    const row: Row = (oneClick && ONE_CLICK_ROWS[listed.id]) || listed;
    const keys = spelling(row, mac);
    return {
      id: row.id,
      keys,
      said: spoken(keys),
      does: now === ZH_HANT ? row.zhHant : now === ZH ? row.zh : now === EN ? row.en : row.es,
    };
  });
}

export function panelKey(id: Which, mac: boolean): string {
  const [row] = PANEL_ROWS.filter((one) => one.id === id);
  return spelling(row, mac);
}

// prose needs one way to do it, not the two the table offers
export function oneKey(id: Which, mac: boolean): string {
  return panelKey(id, mac).split("·")[0].trim();
}
