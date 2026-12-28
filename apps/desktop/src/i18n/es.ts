import type { News } from "../community";

const REMIX = "Kingdom Hearts HD 1.5+2.5 ReMIX";
const PROLOGUE = "Kingdom Hearts HD 2.8 Final Chapter Prologue";

/** Los juegos que carga OpenKH solo cambian de nombre y de colección. */
const inCollection = (game: string, collection = REMIX) => ({
  files: "ZIP o Lua",
  consentLoader:
    "Para funcionar en el juego necesita dos programas: Panacea, de OpenKH, y LuaBackend. Si te faltan, podrás descargarlos desde la página del perfil.",
  loaderComing: "Se está descargando lo que falta. Se activará solo.",
  bringLoader: "Descargar lo que falta",
  bringLoaderNote:
    "Son programas de otras personas que se ejecutan dentro del juego: Panacea, de OpenKH (81 MB), que carga los mods, y LuaBackend (0,4 MB), solo si usas scripts. GummiHub los descarga de sus páginas oficiales de GitHub y comprueba que son los archivos exactos.",
  loaderNote: `GummiHub todavía no se ha probado con la versión actual de ${game} en Steam. Si el juego se cierra al abrirse, desactívalo.`,
  needsLoader: (name: string) =>
    `${name} necesita un programa que carga los mods en el juego, y no está activado.`,
  launchNote: `Steam vende este juego dentro de «${collection}». GummiHub abre ${game} directamente, sin pasar por el menú de la colección. Los juegos de la colección comparten carpeta, así que al jugar a uno salen los mods de los demás. Tus bibliotecas no cambian.`,
});

export const es = {
  views: {
    home: "Inicio",
    profiles: "Mis perfiles",
    profile: "Perfil",
    explore: "Explorar",
    community: "Comunidad",
    downloads: "Descargas",
    create: "Crear mods",
    settings: "Ajustes",
  },
  games: {
    "kh3-steam": "Kingdom Hearts III",
    "kh1-steam": "Kingdom Hearts",
    "recom-steam": "Re:Chain of Memories",
    "kh2-steam": "Kingdom Hearts II",
    "bbs-steam": "Birth by Sleep",
    "kh3d-steam": "Dream Drop Distance",
    "kh02-steam": "0.2 Birth by Sleep",
  },
  importMods: (files: string) => `Desde archivos ${files}…`,
  importTitle: (files: string) => `Elige uno o varios mods en ${files}`,
  modsEmpty: (files: string) =>
    `Importa un mod en ${files}, o la carpeta de uno ya extraído. GummiHub guarda su propia copia y no toca el juego hasta que pulses «Jugar».`,
  /** Lo que cambia de un juego a otro. */
  ofGame: {
    "kh3-steam": {
      files: "PAK o ZIP",
      consentLoader:
        "También se descargará UE4SS, el programa que inicia estos mods en el juego. Viene de su página oficial de GitHub y GummiHub comprueba que es el archivo exacto.",
      loaderComing: "UE4SS se está descargando. Se activará solo.",
      bringLoader: "Descargar UE4SS",
      bringLoaderNote: "",
      loaderNote:
        "Nadie ha confirmado que UE4SS funcione con la versión actual de Kingdom Hearts III en Steam. Si el juego se cierra al abrirse o al cargar una partida, desactívalo.",
      needsLoader: (name: string) =>
        `${name} necesita UE4SS, el programa que inicia los mods con código, y no está activado.`,
      launchNote: "",
    },
    "kh1-steam": inCollection("Kingdom Hearts"),
    "recom-steam": inCollection("Re:Chain of Memories"),
    "kh2-steam": inCollection("Kingdom Hearts II"),
    "bbs-steam": inCollection("Birth by Sleep"),
    "kh3d-steam": inCollection("Dream Drop Distance", PROLOGUE),
    "kh02-steam": {
      files: "PAK o ZIP",
      // Sus mods no llevan código, así que no necesitan ningún programa.
      consentLoader: "",
      loaderComing: "",
      bringLoader: "",
      bringLoaderNote: "",
      loaderNote: "",
      needsLoader: (name: string) => `${name} lleva código, y este juego no lo admite.`,
      launchNote: `Steam vende este juego dentro de «${PROLOGUE}». GummiHub lo abre directamente, sin pasar por el menú de la colección. Comparte carpeta con Dream Drop Distance, así que al jugar a uno salen los mods del otro. Tus bibliotecas no cambian.`,
    },
  },
  mods: "Mods",
  gameSettings: "Ajustes del juego",
  openGameFolder: "Abrir la carpeta del juego",
  openFolder: "Abrir la carpeta",
  goBack: "Atrás",
  goForward: "Adelante",
  window: {
    minimize: "Minimizar",
    maximize: "Maximizar",
    restore: "Restaurar el tamaño",
    close: "Cerrar GummiHub",
  },
  searchAll: "Buscar mods, perfiles y secciones",
  yourMods: "Tus mods",
  on: "Activado",
  off: "Desactivado",
  noResults: "No hay nada con esas palabras.",
  resultCount: (count: number) => (count === 1 ? "1 resultado" : `${String(count)} resultados`),
  noticesCount: (count: number) => (count === 0 ? "Avisos: ninguno" : `Avisos: ${String(count)}`),
  noNotices: "No hay nada pendiente",
  notice: {
    consent: (name: string) => `Revisa el código de ${name}`,
    missing: (profile: string, count: number) =>
      count === 1
        ? `A «${profile}» le falta un archivo`
        : `A «${profile}» le faltan ${String(count)} archivos`,
    conflict: (name: string) => `Elige qué versión de «${name}» conservas`,
    updates: (count: number) =>
      count === 1 ? "Un mod tiene versión nueva" : `${String(count)} mods tienen versión nueva`,
    failed: (count: number) =>
      count === 1 ? "Una descarga ha fallado" : `${String(count)} descargas han fallado`,
    ready: (count: number) =>
      count === 1
        ? "Una descarga espera a que la añadas"
        : `${String(count)} descargas esperan a que las añadas`,
  },
  moreOptions: "Más opciones",
  open: "Abrir",
  sortBy: "Ordenar por",
  byName: "Por nombre",
  triesAgain: "Se volverá a intentar solo cada pocos segundos.",

  playing: "Jugando",
  opening: "Abriendo…",
  playOptions: "Más formas de jugar",
  lastPlayed: (when: string) => `Última partida: ${when}`,
  solveIt: "Resolverlo",
  addMods: "Añadir mods",
  pendingChanges: (count: number) =>
    count === 0
      ? "Al jugar se ajustarán los mods del juego"
      : `Al jugar ${count === 1 ? "cambiará un mod" : `cambiarán ${String(count)} mods`} en el juego`,
  notStarted: "No se ha abierto el juego",
  notChanged: "No se han cambiado los mods del juego",
  launchNotSeenTitle: "El juego todavía no ha aparecido",

  modCount: (count: number) =>
    count === 0 ? "Sin mods" : count === 1 ? "1 mod" : `${String(count)} mods`,
  modsOf: (total: number, on: number) => {
    const all = total === 0 ? "Sin mods" : total === 1 ? "1 mod" : `${String(total)} mods`;
    if (on === total) return all;
    if (on === 0) return `${all}, ${total === 1 ? "desactivado" : "ninguno activado"}`;
    return `${all}, ${String(on)} ${on === 1 ? "activado" : "activados"}`;
  },
  modsOnCount: (count: number) =>
    count === 0
      ? "Ningún mod activado"
      : count === 1
        ? "1 mod activado"
        : `${String(count)} mods activados`,
  searchProfile: "Buscar perfil",
  noProfileFound: "Ningún perfil se llama así.",
  lastUsedFirst: "Últimos usados",
  layout: "Forma de verlos",
  asGrid: "En cuadrícula",
  asList: "En lista",
  missingCount: (count: number) =>
    count === 1 ? "Falta un archivo" : `Faltan ${String(count)} archivos`,
  newProfile: "Nuevo perfil",
  importProfile: "Importar",
  exportProfile: "Compartir…",
  changeCover: "Cambiar portada",
  choosePicture: "Usar una imagen mía…",
  choosePictureTitle: "Elige una imagen",
  arts: {
    kh3: "Kingdom Hearts III",
    khfm: "Kingdom Hearts",
    recom: "Re:Chain of Memories",
    days: "358/2 Days",
    kh2: "Kingdom Hearts II",
    bbs: "Birth by Sleep",
    recoded: "Re:coded",
    remix: "HD 1.5+2.5 ReMIX",
    prologue: "HD 2.8 Final Chapter Prologue",
    "khfm-pattern": "Estampado de Kingdom Hearts",
    "recom-pattern": "Estampado de Re:Chain of Memories",
    "days-pattern": "Estampado de 358/2 Days",
    "kh2-pattern": "Estampado de Kingdom Hearts II",
    "bbs-pattern": "Estampado de Birth by Sleep",
    "recoded-pattern": "Estampado de Re:coded",
  },
  coversNote:
    "Son las ilustraciones oficiales que hay en este ordenador: las de Steam y las del menú de los juegos que tienes instalados.",
  whereYouAre: "Dónde estás",
  compare: "Comparar",
  noRestorePoints: "Todavía no hay ninguno. El primero se guarda al jugar con este perfil.",
  restoreTitle: (date: string) => `Volver al ${date}`,

  importFolder: "Desde una carpeta…",
  searchInExplore: "Buscar en Explorar",
  searchHere: "Buscar en este perfil",
  updateAll: (count: number) => `Actualizar todo (${String(count)})`,
  columns: {
    active: "Activo",
    name: "Nombre",
    version: "Versión",
    status: "Estado",
    priority: "Prioridad",
  },
  noVersion: "Sin indicar",
  modState: {
    current: "Al día",
    update: "Actualizar",
    review: "Revisar código",
    fileMissing: "Falta su archivo",
    otherGame: "¿De otro juego?",
    local: "Importado por ti",
  },
  manage: "Detalles y versiones",
  versionsTitle: "Versiones que tienes",
  stillOff: "sigue desactivado, como estaba",
  claimed: "Lo dice quien compartió el perfil.",

  sources: "Orígenes",
  addSource: "Añadir un enlace",
  noSources: "Todavía no has añadido ninguno.",
  otherSites: "Otras páginas de mods",
  otherSitesBody:
    "GummiHub no descarga de ellas. Baja el archivo con tu navegador y pega arriba el enlace del mod para importarlo sabiendo de dónde viene.",
  mostDownloaded: "Más descargados",
  newestFirst: "Más recientes",
  githubHint: "Nombre o tipo de mod",
  githubResults: (words: string, count: number) => {
    const projects = count === 1 ? "1 proyecto" : `${String(count)} proyectos`;
    return words === "" ? projects : `${projects} con «${words}»`;
  },
  install: "Instalar",
  seeOptions: "Ver opciones",
  downloadsOf: (count: number) =>
    count === 1 ? "1 descarga" : `${count.toLocaleString("es")} descargas`,
  downloadAgain: "Descargar otra vez",
  notReviewed:
    "GummiHub no revisa lo que publican otras personas. Si un mod lleva código, te pedirá permiso antes de usarlo.",

  pauseAll: "Pausar todo",
  resumeAll: "Seguir con todo",
  inProgress: (count: number) => `En curso (${String(count)})`,
  waitingForYou: (count: number) => `Esperan tu decisión (${String(count)})`,
  completed: "Completadas",
  openLibraryFolder: "Abrir la biblioteca",
  addedAt: (size: string, time: string) => `${size}, añadido a las ${time}`,
  pace: (size: string) => `${size} por segundo`,
  timeLeft: (time: string) => `Quedan ${time}`,
  moreAbout: "Origen y comprobación",
  goToExplore: "Ir a Explorar",

  tabs: {
    general: "General",
    game: "Juego",
    library: "Biblioteca",
    access: "Accesibilidad",
  },
  look: "Aspecto",
  theme: "Tema",
  themes: { dark: "Oscuro", light: "Claro", system: "Como Windows" },
  startPage: "Página de inicio",
  backdrop: "Fondo de Inicio",
  backdrops: {
    steam: "La ilustración de Steam",
    plain: "Liso",
    picture: "Una imagen mía",
  },
  otherPicture: "Elegir otra imagen…",
  behaviour: "Comportamiento",
  minimizeOnPlay: "Minimizar al jugar",
  checkOnStart: "Buscar novedades al abrir",
  checkOnStartNote: "Pregunta a la red si hay versiones nuevas. No descarga nada.",
  createMods: "Crear mods",
  createModsNote: "Muestra las herramientas para hacer tus propios mods.",
  networkHeading: "Red de GummiHub",
  useNetwork: "Usar la red",
  networkPrivacy:
    "Trae los mods revisados, los perfiles compartidos y la comunidad. Es opcional y no hace falta cuenta. Al abrirse, GummiHub pide la lista de mods retirados por ser dañinos, y nunca dice cuáles tienes. Quien mantiene la red ve tu dirección de internet, tu usuario y lo que publicas o guardas en la nube.",
  textSize: "Tamaño del texto",
  textSizes: { normal: "Normal", large: "Grande", larger: "Muy grande" },
  contrast: "Más contraste",
  contrastNote: "Fondos lisos y bordes más marcados.",
  lessMotion: "Menos movimiento",
  lessMotionNote: "Quita las transiciones. Si Windows ya las tiene desactivadas, no hace falta.",
  keyboardNote:
    "Todo se puede usar con el teclado: Tab para avanzar, flechas dentro de menús y pestañas, y Ctrl K para buscar.",

  navigation: "Secciones",

  loading: "Comprobando la instalación…",
  checking: "Comprobando…",
  checkAgain: "Volver a comprobar",
  checkedAt: (time: string) => `Última comprobación: ${time}`,
  chooseFolder: "Elegir carpeta…",
  chooseFolderTitle: (game: string) => `Elige la carpeta de ${game}`,
  useAutomatic: "Usar detección automática",
  retry: "Reintentar",

  fatalTitle: "GummiHub no ha podido completar la comprobación",
  fatalBody: "Comprobar no modifica nada. Reinténtalo y, si se repite, reinicia la aplicación.",
  actionFailed: "No se ha podido guardar el cambio. Tus ajustes anteriores siguen como estaban.",
  technicalDetail: "Detalle técnico",

  settingsProblemTitle: "No se pueden leer tus ajustes",
  settingsProblemRetry:
    "Se están usando los valores iniciales y no se guardarán cambios. Puede que otro programa tenga el archivo abierto: ciérralo y vuelve a comprobar.",
  settingsProblemReplace:
    "Se están usando los valores iniciales y no se guardarán cambios. Puedes crear un archivo nuevo. El actual se conserva en la misma carpeta con otro nombre. Si habías cambiado de carpeta la biblioteca de mods, tendrás que volver a elegirla en Ajustes.",
  replaceSettings: "Crear ajustes nuevos",

  play: "Jugar",
  playWithoutMods: "Jugar sin mods",
  launching: "Preparando el juego…",
  sessionUnknown: "No se puede saber si el juego ya está abierto.",
  launchNotSeen:
    "Steam ha recibido la orden, pero el juego aún no ha aparecido. La primera vez puede tardar varios minutos. Mira en Steam si está actualizando o si te pide algo.",
  launchRefused: "La situación ha cambiado y no se ha iniciado el juego. Este es el estado actual.",
  playFailed:
    "No se ha podido completar. Si el cambio en los archivos del juego no terminó, GummiHub lo ha deshecho o te ofrecerá restaurarlo aquí.",
  playOutsideSteam:
    "Steam solo puede abrir juegos de sus bibliotecas, y esta carpeta no está en ninguna que conozca. Añádela en Steam, en Parámetros > Almacenamiento, y vuelve a comprobar.",
  playWithoutSteam: "Para jugar hace falta Steam, y no se ha encontrado en este equipo.",
  playBusy:
    "Otra ventana de GummiHub está usando esta instalación. Vuelve a intentarlo cuando termine.",
  playUnreadable:
    "No se puede leer el registro de cambios de GummiHub en esta instalación. No se tocará nada ni se iniciará el juego hasta poder leerlo.",

  recoveryTitle: "Un cambio quedó a medias",
  recoveryBody:
    "GummiHub se cerró mientras cambiaba archivos del juego. Puedes volver a como estaba todo antes de ese cambio.",
  recover: "Restaurar",
  recovering: "Restaurando…",
  recoveryFailed: "No se ha podido restaurar todavía. Puedes intentarlo de nuevo.",
  recoveryConflicts:
    "Otro programa ha cambiado estos archivos después de la interrupción. GummiHub no los ha tocado.",
  recoverKeeping: "Conservarlos y restaurar el resto",
  recoveryBlocked: {
    gameActive: "Cierra el juego antes de restaurar.",
    sessionUnknown: "No se puede saber si el juego está abierto. Ciérralo e inténtalo de nuevo.",
    filesChanging: "Steam está cambiando archivos del juego. Espera a que termine.",
  },

  state: {
    ready: {
      title: "Listo",
      body: "El juego está completo y GummiHub conoce esta versión.",
    },
    unverifiedVersion: {
      title: "Instalado, versión sin verificar",
      body: "Los archivos principales están en su sitio. GummiHub todavía no se ha probado con esta versión, así que te avisará antes de instalar mods.",
    },
    downloading: {
      title: "Steam aún está descargando el juego",
      body: "La carpeta ya existe, pero el juego no está completo. Cuando Steam termine, vuelve a comprobar.",
    },
    updatePending: {
      title: "Actualización pendiente en Steam",
      body: "El juego está instalado, pero sus archivos van a cambiar. Iníciala o reanúdala en Steam, en Descargas, y vuelve a comprobar cuando termine.",
    },
    updateRunning: {
      title: "Steam está actualizando el juego",
      body: "Sus archivos están cambiando. Espera a que termine y vuelve a comprobar. Si se ha detenido, reanúdala en Steam, en Descargas.",
    },
    notFound: {
      title: "No se ha encontrado el juego",
      body: "Ninguna biblioteca de Steam disponible lo tiene instalado. Si está en otro lugar, elige su carpeta.",
    },
    notFoundWithoutSteam: {
      title: "No se ha encontrado Steam",
      body: "Sin Steam no se puede localizar el juego automáticamente. Si ya lo tienes en este equipo, elige su carpeta.",
    },
    folderMissing: {
      title: "La carpeta elegida no está disponible",
      body: "Puede que se haya movido o que su disco esté desconectado. Conéctalo y vuelve a comprobar, o elige otra carpeta.",
    },
    notTheGame: {
      title: "Esa carpeta no contiene el juego",
      body: "Elige la carpeta principal del juego. En Steam: clic derecho en el juego, Administrar, Ver archivos locales.",
    },
    unknownToPlatform: {
      title: "Archivos encontrados, pero Steam no los reconoce",
      body: "El juego parece completo, aunque Steam no lo tiene registrado en esa ubicación. Si la carpeta está en una biblioteca de Steam, inicia allí la instalación y Steam aprovechará los archivos existentes.",
    },
    damaged: {
      title: "La instalación está incompleta",
      body: "Steam lo da por instalado, pero hay archivos ausentes o dañados. En Steam: Propiedades, Archivos instalados, Verificar integridad.",
    },
    accessDenied: {
      title: "Windows no permite leer la instalación",
      body: "Tu usuario no tiene permiso de lectura. Revisa los permisos de esta ubicación y vuelve a comprobar.",
    },
    unreadable: {
      title: "No se ha podido comprobar la instalación",
      body: "Un archivo necesario no se puede leer o no tiene el formato esperado. Abre Steam para que lo regenere y vuelve a comprobar.",
    },
  },

  downloadSize: (total: string) => `Descarga total: ${total}`,
  downloadProgress: (done: string, total: string) => `${done} de ${total}`,
  downloadNote: "Steam actualiza este dato con retraso. El progreso exacto está en Steam.",
  missingFiles: "Archivos ausentes o vacíos",
  affectedPath: "Ubicación afectada",

  details: "Qué se ha comprobado",
  steamClient: "Steam",
  steamMissing: "No encontrado",
  libraries: "Bibliotecas",
  libraryUnavailable: "no disponible",
  libraryListProblem: "La lista de bibliotecas está dañada. Solo se ha revisado la principal.",
  folderNone: "Sin localizar",
  version: "Compilación",
  versionTarget: (installed: string, target: string) => `${installed}, se actualizará a ${target}`,
  versionUnknown: "Desconocida",

  unrecognised: "Archivos no reconocidos",
  unrecognisedNone: "Ninguno",
  unrecognisedNote:
    "No vienen con el juego. Pueden ser mods o cargadores instalados por otros medios, y funcionarán al jugar.",
  andMore: (count: number) => `y ${String(count)} más`,

  locationAutomatic: "GummiHub busca el juego en tus bibliotecas de Steam.",
  locationManual: "Se usa siempre la carpeta que elegiste.",
  languageHeading: "Idioma",
  dataHeading: "Tus datos",
  dataBody:
    "Todo se guarda en este equipo, salvo lo que tú publicas o sincronizas en la red de GummiHub. En la carpeta del juego crea «.gummihub», para poder deshacer sus cambios, y «~GummiHub», con los mods PAK. Si usas UE4SS, también «ue4ss» y «dwmapi.dll», junto al ejecutable. En los juegos de 1.5+2.5 y en Dream Drop Distance crea «GummiHub» y, junto al ejecutable, los programas que cargan los mods. Las partidas solo se cambian cuando tú restauras una copia.",

  activeProfile: "Perfil",
  noModsYet: "Este perfil todavía no tiene mods.",
  addingTo: "Añadiendo mods a",
  backToProfile: "Volver al perfil",
  stopAdding: "Dejar de añadir a este perfil",
  pendingAdded: (names: string, size: string) => `Entrará en el juego: ${names} (${size}).`,
  pendingOtherGames: (games: string) =>
    `Saldrán del juego los mods de ${games}, que usa la misma carpeta. Siguen en su biblioteca.`,
  pendingRemoved: (names: string) => `Saldrá del juego: ${names}. No se borra de tu biblioteca.`,
  pendingRearranged: "Se ajustará el orden o se repondrá algún archivo de tus mods.",
  installedMods: "Archivos de mods",
  installedModsCount: (count: number) =>
    count === 0
      ? "Ninguno puesto por GummiHub"
      : `${String(count)} en el juego, puestos por GummiHub`,
  removeFromGame: "Quitarlos del juego",
  applied: "Los mods de este perfil ya están en el juego.",
  appliedWithoutMods:
    "Los mods de GummiHub ya no están en el juego. Los que tenías en la biblioteca siguen en ella.",
  cancel: "Cancelar",
  appliedKeeping:
    "GummiHub ha quitado sus mods, salvo los archivos que elegiste dejar. Esos siguen en el juego y pueden cargarse.",
  changeRefused:
    "Ahora no se pueden cambiar los mods del juego. Vuelve a comprobar y mira en Inicio qué ocurre.",
  launchPendingTitle: "Steam todavía puede estar abriendo el juego",
  launchPendingBody:
    "GummiHub no cambia los mods mientras espera a que el juego aparezca, durante un máximo de 15 minutos. Si lo has cancelado en Steam, puedes seguir ya.",
  launchPendingAccept: "Lo he cancelado, seguir",
  conflictsObstructed:
    "Una carpeta o un enlace ocupa el sitio de algún archivo y GummiHub no lo quita por ti. Puedes retirarlo a mano y volver a intentarlo.",
  changeBlocked: {
    gameActive: "El juego está abierto o Steam lo está abriendo. Ciérralo para cambiar los mods.",
    sessionUnknown:
      "No se puede saber si el juego está abierto, así que no se han cambiado los mods. Ciérralo e inténtalo de nuevo.",
    filesChanging: "Steam está cambiando archivos del juego. Espera a que termine.",
  },
  noSpaceInGame: (size: string) =>
    `No hay espacio suficiente en el disco del juego. Hacen falta ${size} libres. No se ha cambiado nada.`,

  unverifiedTitle: "Mods en una versión sin verificar",
  unverifiedBody:
    "GummiHub todavía no se ha probado con mods en esta versión del juego. Alguno puede no funcionar o cerrarlo, y un mod puede afectar a tu partida guardada. GummiHub la copia antes de jugar con mods. Puedes volver al juego sin mods cuando quieras. No se te volverá a preguntar para esta versión.",
  unverifiedAccept: "Instalar los mods y seguir",
  externalTitle: "Hay archivos que GummiHub no ha instalado",
  externalBody:
    "No vienen con el juego y seguirán funcionando aunque juegues sin mods. GummiHub no los toca. Si son mods PAK, puedes incorporarlos a tu biblioteca desde la página del perfil.",
  externalCodeBody:
    "Son archivos que no están en tu perfil, y el programa que carga los mods puede usarlos al jugar. GummiHub no los toca. Si no los reconoces, bórralos de esa carpeta antes de jugar.",
  keptSettings: (count: number) =>
    count === 1
      ? "Se conserva un archivo de ajustes que has cambiado"
      : `Se conservan ${String(count)} archivos de ajustes que has cambiado`,
  keptSettingsBody:
    "UE4SS y sus mods usan los tuyos y no los que trae el perfil. Si los sustituyes, los tuyos se guardan en «.gummihub».",
  keptSettingsReplace: "Usar los del perfil",
  externalAccept: "Jugar con ellos",
  conflictsTitle: "Otro programa ha cambiado archivos de tus mods",
  conflictsBody:
    "Todavía no se ha tocado nada. Si continúas con el cambio, GummiHub guardará antes una copia en «.gummihub».",
  conflictsKeepWithMods:
    "Si los dejas como están, seguirán en el juego y esos mods se desactivarán en este perfil.",
  conflictsKeepWithoutMods: "Si los dejas como están, seguirán en el juego y podrán cargarse.",
  dismiss: "Entendido",
  conflictsKeep: "Dejarlos como están",
  conflictsReplace: "Guardar copia y continuar",
  conflictKind: {
    changed: "modificado",
    obstructed: "ocupado por una carpeta o un enlace",
    backupMissing: "falta la copia del original",
    unknown: "no lo puso GummiHub",
  },

  importFolderTitle: "Elige la carpeta del mod ya extraído",
  importResult: {
    new: "añadido",
    known: "ya lo tenías",
    update: "actualizado a esta versión",
    spareLoader: "guardado como otra versión, sin usarla",
    located: "era el que faltaba",
  },
  importWaiting: (count: number) =>
    count === 1
      ? "Uno tiene código: antes de usarlo tendrás que revisarlo y aceptarlo."
      : `${String(count)} tienen código: antes de usarlos tendrás que revisarlos y aceptarlos.`,
  importVariants: (count: number) =>
    `${String(count)} ${count === 1 ? "queda desactivado" : "quedan desactivados"} porque cambian los mismos archivos que otros de la misma descarga. Activa el que prefieras.`,
  importUnreviewed:
    "Los has traído tú y nadie de la red los ha revisado. Úsalos solo si confías en su origen.",
  modUnreviewed: "Nadie de la red ha revisado esta versión.",
  importSpareLoader:
    "Uno de los mods traía su propio UE4SS. Se sigue usando el que ya tenías. Si el mod no funciona, puedes elegir el otro en las versiones de UE4SS.",
  modKind: {
    code: "Con código",
    loader: "Cargador",
    loaderSettings: "Ajustes del cargador",
    scriptLoader: "Cargador de scripts",
  },
  consentTitle: "Este mod ejecuta código en tu equipo",
  consentBody:
    "Puede hacer lo mismo que cualquier programa que abras: leer o borrar tus archivos y conectarse a internet. GummiHub no puede saber si es seguro. Actívalo solo si confías en quien lo hizo y en la página de la que lo descargaste.",
  consentFriends:
    "Al jugar con él, GummiHub dice a tus amigos de GummiNet cuál es tu cuenta de Steam, para que podáis invitaros, y da al mod sus nombres y sus cuentas. No le da tu sesión.",
  consentOrigin: (file: string, date: string) => `De ${file}, importado el ${date}`,
  consentFiles: (count: number) =>
    `Ver ${count === 1 ? "el archivo que se ejecuta" : `los ${String(count)} archivos que se ejecutan`}`,
  consentAccept: "Confío en él, activarlo",
  consentRefuse: "Dejarlo desactivado",
  consentRequired: (mods: string) =>
    `Antes de jugar tienes que revisar en tu perfil el código de ${mods}. No se ha cambiado nada.`,
  librariesNote:
    "Lleva una DLL hecha para una versión concreta de UE4SS. GummiHub no puede comprobar si es la que usas.",
  otherLoader:
    "Lleva una DLL y venía con otro UE4SS distinto del que usas. Si falla, elige esa versión en UE4SS.",
  problemsTitle: "Estos mods no pueden funcionar juntos",
  loaderMissingTitle: "Falta algo para que estos mods funcionen",
  problem: {
    requires: (name: string, other: string, range: string) =>
      `${name} necesita ${other} (versión ${range}), que no está activado.`,
    requiresOther: (name: string, other: string, range: string, found: string) =>
      `${name} necesita ${other} en una versión ${range}, y usas la ${found}.`,
    incompatible: (name: string, other: string) =>
      `Según su autor, ${name} no es compatible con ${other}. Desactiva uno de los dos.`,
    samePlace: (name: string, other: string) =>
      `${name} y ${other} tienen un archivo de código distinto en el mismo sitio. Desactiva uno de los dos.`,
    cycle: (names: string) =>
      `Se necesitan entre sí y ninguno puede iniciarse primero: ${names}. Es un error de sus autores.`,
  },
  savesNotCopiedTitle: "No se han podido copiar tus partidas",
  savesNotCopiedBody:
    "GummiHub las copia antes de jugar con mods, por si alguno las estropea. Si sigues, no habrá copia de su estado actual.",
  savesNotCopiedAccept: "Jugar sin copia",

  savesHeading: "Partidas guardadas",
  savesBody:
    "GummiHub copia tus partidas antes de jugar con mods, si han cambiado, y conserva las 10 últimas copias automáticas. Las que haces tú no se borran solas. Un mod puede dejar una partida que no se abra sin él.",
  savesNone: "Todavía no hay partidas de la versión de Steam en este equipo.",
  savesLoading: "Buscando partidas…",
  copyNow: "Copiar ahora",
  copyDone: "Copia hecha y comprobada.",
  copySame: "No hace falta: la última copia ya tiene estas mismas partidas.",
  copyReason: {
    manual: "Hecha por ti",
    beforePlaying: "Antes de jugar con mods",
    beforeRestoring: "Antes de restaurar otra",
  },
  copyAccount: (account: string) => `Cuenta de Steam ${account}`,
  copyOtherAccount: "Es de una cuenta de Steam que no ha jugado en este equipo.",
  restoreCopy: "Restaurar…",
  restoreCopyTitle: "Qué cambiaría",
  restoreNothing: "Tus partidas actuales ya son iguales que las de esta copia.",
  restoreOlder: "Vas a sustituir una partida más reciente.",
  effect: {
    replace: (file: string, saved: string, current: string) =>
      `${file}: vuelve la del ${saved} en lugar de la del ${current}`,
    bring: (file: string, saved: string) => `${file}: vuelve la del ${saved}`,
    stay: (file: string) => `${file}: se queda como está, no está en la copia`,
  },
  restoreCopyBody:
    "Antes se hace una copia de las actuales. Cierra el juego. Si Steam pregunta después qué partida usar, elige la de este equipo.",
  restoreCopyConfirm: "Restaurar esta copia",
  restored: "Partidas restauradas. Las que había están en la copia más reciente.",
  removeCopy: "Borrar",
  removeCopyBody: "No se puede deshacer. Tus partidas actuales no cambian.",
  removeCopyConfirm: "Borrar la copia",
  importFailed: (file: string) => `No se ha importado ${file}`,
  adoptTitle: "Mods instalados a mano",
  adoptBody:
    "Estos archivos están en el juego, pero no los puso GummiHub. Puedes copiarlos a tu biblioteca para activarlos y desactivarlos desde aquí. A partir de entonces dependerán del perfil que uses.",
  adopt: "Incorporar a la biblioteca",
  search: "Buscar",
  show: "Mostrar",
  filters: {
    all: "Todos los mods",
    on: "Activados",
    off: "Desactivados",
    overlapping: "Con archivos en común",
  },
  nothingFound: "Ningún mod coincide con la búsqueda.",
  orderNote:
    "Si dos mods cambian el mismo archivo, se da prioridad al que está más arriba. Los que tienen código se inician en ese orden, salvo que uno necesite a otro, y los que llevan DLL siempre antes que los demás. Hay incompatibilidades que GummiHub no puede detectar.",
  modSummary: (files: number, size: string) =>
    `${String(files)} ${files === 1 ? "archivo" : "archivos"}, ${size}`,
  moveUp: (name: string) => `Dar más prioridad a ${name}`,
  moveDown: (name: string) => `Dar menos prioridad a ${name}`,
  overlapWins: (count: number, other: string) =>
    `Tiene prioridad sobre ${other} en ${String(count)} ${count === 1 ? "archivo" : "archivos"}`,
  overlapCombined: (count: number, other: string) =>
    `Se combina con ${other} en ${String(count)} ${count === 1 ? "archivo" : "archivos"}. Si los dos cambian lo mismo, vale lo del que está más arriba`,
  cannotMix: (name: string) =>
    `No se han podido combinar los cambios de ${name} con los archivos del juego. No se ha cambiado nada. Desactívalo para jugar.`,
  overlapLoses: (count: number, other: string) =>
    `${other} tiene prioridad en ${String(count)} ${count === 1 ? "archivo" : "archivos"}`,
  versionMissing:
    "Falta su archivo en la biblioteca. Vuelve a importarlo, elige otra versión o desactívalo para poder jugar.",
  otherGame: "No contiene nada en la carpeta de este juego. Puede que sea de otro.",
  importedOn: (date: string) => `importado el ${date}`,
  removeVersion: "Borrar versión",
  updateMod: "Actualizar…",
  updateTitle: (name: string) => `Elige el archivo nuevo de ${name}`,
  rename: "Cambiar nombre",
  modName: "Nombre del mod",
  uninstall: "Desinstalar",
  uninstallBody:
    "Se quitará solo de este perfil, con las versiones que tiene aquí. Los demás perfiles conservan el suyo. Saldrá del juego la próxima vez que juegues.",
  save: "Guardar",
  actionOn: (action: string, name: string) => `${action}: ${name}`,

  profilesBody:
    "Cada perfil tiene sus propios mods, con su orden y su versión exacta. Lo que instales en uno no aparece en los demás. Cambiar de perfil no toca el juego hasta que pulses «Jugar».",
  profileName: "Nombre del perfil",
  create: "Crear",
  active: "En uso",
  profileEmpty: "Sin mods activados",
  duplicate: "Duplicar",
  copyName: (name: string) => `${name.slice(0, 50)} (copia)`,
  remove: "Eliminar",
  removeProfile: "Eliminar perfil",
  removeProfileBody: "Se borrarán también sus mods. Los demás perfiles conservan los suyos.",

  profileIncomplete: (count: number) =>
    count === 1
      ? "A este perfil le falta el archivo de un mod, así que no se puede jugar con él todavía."
      : `A este perfil le faltan los archivos de ${String(count)} mods, así que no se puede jugar con él todavía.`,
  exportTitle: "Guardar el perfil para compartirlo",
  exported: (file: string) =>
    `Guardado en ${file}. Contiene la lista exacta de mods y su orden, no los mods: quien lo reciba necesita los mismos archivos.`,
  importProfileTitle: "Elige un perfil compartido",
  packTitle: (name: string) => `Importar «${name}»`,
  packEmpty: "No contiene ningún mod.",
  packMissing: "Falta",
  packAvailable: "Lo tienes",
  packMissingNote:
    "Puedes crear el perfil ahora y añadir después los archivos que faltan. GummiHub solo aceptará exactamente esos.",
  packFromNetwork: (count: number, size: string) =>
    count === 1
      ? `Falta 1 que está en la red (${size}): GummiHub lo descargará al crear el perfil.`
      : `Faltan ${String(count)} que están en la red (${size}): GummiHub los descargará al crear el perfil.`,
  downloadFromNetwork: (count: number, size: string) =>
    count === 1
      ? `Descargar el que está en la red (${size})`
      : `Descargar los ${String(count)} que están en la red (${size})`,
  packOtherBuild:
    "Se exportó desde otra versión del juego. Puede que algún mod no funcione igual en la tuya.",
  packExisting: (name: string) => `Tu perfil «${name}» viene de aquí`,
  packUpdateBody: "Al actualizarlo se guarda su estado actual, para que puedas volver.",
  packUpdate: (name: string) => `Actualizar «${name}»`,
  packCreateApart: "O crea uno aparte",
  createProfile: "Crear perfil",
  missingTitle: "Faltan archivos en tu biblioteca",
  missingBody:
    "Consíguelos donde se publicaron y selecciónalos aquí. Tienen que ser exactamente los mismos: otra versión no sirve.",
  locate: "Seleccionar archivos…",
  locateTitle: "Selecciona los archivos que faltan",
  locateFolder: "Seleccionar carpeta…",
  goOnWithout: "Seguir sin ellos",
  checkFiles: "Comprobar archivos",
  filesIntact: "Todos sus archivos están en la biblioteca y no han cambiado.",
  compareWith: "Comparar con",
  choose: "Elige un perfil",
  comparing: "Comparando…",
  noDifferences: "Son iguales: los mismos archivos en el mismo orden.",
  onlyIn: (name: string) => `Solo en «${name}»`,
  turnedOff: "Se desactivarán",
  turnedOn: "Se activarán",
  changedFile: "Con otra versión",
  sameNameOtherContent: (file: string) => `${file} (mismo nombre, contenido distinto)`,
  fileChange: (before: string, after: string) => `de ${before} a ${after}`,
  otherOrder: "Cambia la prioridad",
  orderIn: (name: string, mods: string) => `${name}: ${mods}`,
  now: "Ahora",
  afterwards: "Después",
  restorePointsBody:
    "Se guarda uno cada vez que juegas con el perfil y antes de sustituirlo. Se conservan los 10 últimos.",
  pointApplied: (date: string) => `Instalado en el juego el ${date}`,
  pointReplaced: (date: string) => `Antes de cambiarlo el ${date}`,
  restore: "Volver a este estado",
  forgetPoint: "Olvidar",
  restoreBody: "No toca el juego hasta que pulses «Jugar». El estado actual también se guarda.",
  restoreConfirm: "Restaurar",
  close: "Cerrar",
  readingFiles: "Abriendo y comprobando archivos…",
  restorePointsTitle: "Estados anteriores",
  uninstallSaved:
    "Un punto de restauración de este perfil lo usa. Si vuelves a él, tendrás que descargarlo otra vez.",

  exploreBody:
    "Mods de Kingdom Hearts III en los orígenes que tú añadas. GummiHub solo se conecta cuando se lo pides aquí, y no revisa si lo que publican otros es seguro.",
  exploreEmpty:
    "Aún no has añadido ningún origen. Busca en GitHub, pega el enlace de un proyecto o de un catálogo, o abre una de las páginas de mods.",
  pasteLink: "Enlace de GitHub, de un catálogo o de la página de un mod",
  addLink: "Añadir",
  connecting: "Conectando…",
  checkSources: "Buscar novedades",
  sourcesChecked: "Comprobado. Si un mod tuyo tiene versión nueva, lo verás en tu perfil.",
  sourceAdded: (name: string) => `${name} está ahora entre tus orígenes.`,
  sourceFailed: (name: string) => `No se ha podido comprobar ${name}`,
  pageTitle: (provider: string) => `Es una página de ${provider}`,
  pageBody:
    "GummiHub no descarga de ahí por ti. Abre la página, descarga el archivo con tu navegador y después impórtalo aquí: quedará anotado de dónde viene.",
  openPage: "Abrir página",
  seeSheet: "Ver ficha",
  theNetwork: "La red",
  fromSources: "De tus orígenes",
  networkOff:
    "La red de GummiHub está apagada en este equipo. Tus mods y perfiles funcionan igual sin ella.",
  turnNetworkOn: "Encender la red",
  onlyTheTeam:
    "Solo lo ve el equipo de revisión, para traer mods a la red. Nadie ha revisado lo que hay aquí.",
  importDownloaded: "Importar lo descargado…",
  browse: (provider: string) => `Ver mods en ${provider}`,
  provider: {
    gumminet: "Red de GummiHub",
    github: "GitHub",
    catalog: "Catálogo",
    nexusmods: "Nexus Mods",
    gamebanana: "GameBanana",
  },
  from: (provider: string, project: string, release: string | null) =>
    `${provider}: ${project}${release === null ? "" : `, versión ${release}`}.`,
  searchMods: "Buscar por nombre, autor o versión",
  searchGithub: "Buscar en GitHub",
  githubResultsBody:
    "Son proyectos que mencionan Kingdom Hearts III. No todos son mods ni tienen descargas.",
  githubNothing: "Ninguno menciona Kingdom Hearts III con esas palabras.",
  seeDownloads: "Ver sus descargas",
  category: "Categoría",
  anyCategory: "Todas las categorías",
  source: "Origen",
  anySource: "Todos los orígenes",
  onlyTested: "Solo los probados con mi versión del juego, según sus autores",
  by: (author: string) => `De ${author}`,
  preview: "De prueba",
  testedOnYours: "Su autor lo ha probado con tu versión del juego.",
  testedOnOthers: (build: string) =>
    `Su autor lo ha probado con otra compilación del juego (${build}).`,
  versionOf: (name: string) => `Se añadirá como otra versión de ${name}`,
  download: "Descargar",
  otherReleases: (count: number) =>
    count === 1 ? "Otra versión" : `Otras ${String(count)} versiones`,
  onlyOnItsPage: "Solo se puede descargar desde su página.",
  showMore: "Mostrar más",
  removeSource: "Quitar",
  checkedOn: (date: string) => `Comprobado el ${date}`,

  downloadsBody:
    "Lo que se descarga se comprueba y entra en tu biblioteca. El juego no cambia hasta que pulses «Jugar», y si algo falla, tu perfil sigue como estaba.",
  downloadsEmpty: "No hay descargas. Busca mods en Explorar.",
  downloadStage: {
    waiting: "En espera",
    downloading: "Descargando",
    checking: "Comprobando",
    paused: "En pausa",
    failed: "No se ha podido descargar",
    ready: "Descargado",
  },
  receivedKept: "Lo recibido se conserva para seguir desde ahí, si el servidor lo permite.",
  pause: "Pausar",
  resume: "Seguir",
  addTo: (profile: string) => `Añadir a «${profile}»`,
  complete: "Añadir",
  discard: "Descartar",
  profileGone: "El perfil para el que lo pediste ya no existe.",
  hashMatched:
    "Es exactamente el archivo publicado: su SHA-256 coincide. Eso no dice si es seguro.",
  hashWillBeChecked: "Al terminar se comprobará con el SHA-256 publicado.",
  hashMissing: "No hay un SHA-256 publicado con el que comprobarlo. Solo se comprueba su tamaño.",
  newVersion: (tag: string) => `Hay una versión nueva: ${tag}`,
  chooseFile: "Elige el archivo",
  downloadUpdate: "Descargar y actualizar",
  goToDownloads: "Ver en Descargas",
  missingOriginNote:
    "El origen lo indica quien compartió el perfil. Lo que se descargue solo se usará si es exactamente el archivo que falta.",

  libraryHeading: "Biblioteca de mods",
  libraryBody:
    "Aquí se guardan tus mods, fuera del juego. Puedes moverla a otro disco o usar una que ya tengas.",
  moveLibrary: "Cambiar carpeta…",
  moveLibraryTitle: "Elige dónde guardar tus mods",
  findLibrary: "Buscar mi biblioteca…",
  startLibrary: "Empezar una vacía…",
  startLibraryNote:
    "Si empiezas una biblioteca vacía, los mods que GummiHub tenga ahora en el juego se quitarán la próxima vez que pulses «Jugar».",
  libraryMoved: {
    moved: "Tu biblioteca está ahora en esta carpeta.",
    adopted:
      "Esa carpeta ya tenía una biblioteca y es la que se usa ahora. Si había otra, sigue en su sitio.",
    started: "Has empezado una biblioteca vacía. La anterior no se ha borrado.",
  },

  forge: {
    steps: {
      label: "Pasos",
      description: "Información",
      files: "Archivos",
      package: "Paquete",
    },
    filesBody:
      "Guarda los archivos del mod en la carpeta del proyecto y vuelve a comprobar. GummiForge busca errores y te dice cómo resolverlos.",
    noContents: "Todavía no hay nada que empaquetar.",
    conflictsNote: "Compara el mod con los que tienes activados en tu perfil.",
    rehearseNote: "Lo instala y lo quita en una carpeta temporal, sin tocar el juego.",
    addNote: "Lo importa a tu biblioteca para probarlo en el juego.",
    buildNote: "Crea el ZIP que otras personas pueden importar.",
    intro:
      "Para quien hace mods. Un proyecto es una carpeta con tus archivos y la descripción del mod. GummiForge busca errores y crea el paquete que otros pueden importar. También puedes usarlo desde la terminal con «gummiforge» y el resultado es el mismo.",
    newProject: "Nuevo proyecto",
    openProject: "Abrir proyecto…",
    openTitle: "Elige la carpeta del proyecto",
    createTitle: "Elige dónde crear la carpeta del proyecto",
    template: "Qué quieres hacer",
    templates: {
      content: {
        title: "Cambiar archivos del juego",
        body: "Modelos, texturas, sonidos o textos ya preparados con Unreal. GummiForge crea el PAK.",
      },
      lua: {
        title: "Un script de Lua",
        body: "Se ejecuta con UE4SS. Trae un ejemplo que funciona.",
      },
      cpp: {
        title: "Una biblioteca de C++",
        body: "Se ejecuta con UE4SS. La compilas tú con sus herramientas.",
      },
    },
    create: "Elegir dónde crearlo…",
    createNote: "Se crea una carpeta nueva con el identificador del mod. No se toca nada más.",
    working: "Trabajando…",
    unnamed: "Mod sin nombre",
    showFolder: "Abrir la carpeta",
    review: "Revisión",
    noErrors:
      "No hay errores. GummiForge no puede saber si funciona dentro del juego: pruébalo antes de publicarlo.",
    hasErrors: "Hay errores que resolver antes de crear el paquete.",
    severity: { error: "Error", warning: "Aviso", note: "Nota" },
    unsaved:
      "La descripción tiene cambios sin guardar. Guárdalos o descártalos antes de abrir otro proyecto.",
    saveFirst: "Guarda antes los cambios de la descripción.",
    solveFirst: "Disponible cuando no haya errores.",
    build: "Crear paquete…",
    buildTitle: "Guardar el paquete para publicarlo",
    rehearse: "Simular instalación",
    conflicts: "Buscar conflictos",
    add: "Añadir a mi biblioteca",
    built: "Paquete creado",
    builtNote:
      "Los mismos archivos dan siempre el mismo paquete. Con este código otros pueden comprobar que tienen el tuyo. No demuestra quién lo hizo ni que sea seguro.",
    rehearsed: "Simulación correcta",
    rehearsedNote:
      "Se ha instalado y quitado en una carpeta temporal sin dejar nada. El juego no se ha tocado. En él iría aquí:",
    noConflicts:
      "No comparte archivos con los mods activados en tu perfil ni es incompatible con ninguno. Aun así pueden afectar a lo mismo dentro del juego.",
    conflictsTitle: "Con los mods activados en tu perfil",
    overlap: (count: number, other: string) =>
      count === 1
        ? `Cambia un archivo que también cambia ${other}:`
        : `Cambia ${String(count)} archivos que también cambia ${other}:`,
    overlapNote:
      "Se pueden usar juntos, pero el juego solo tendrá en cuenta los del que esté más arriba en tu perfil.",
    contents: "Contenido del paquete",
    packed: (count: number, size: string) =>
      `se crea con ${String(count)} ${count === 1 ? "archivo" : "archivos"}, ${size}`,
    description: "Descripción",
    id: "Identificador",
    idExample: "autora.espada-dorada",
    idNote:
      "El identificador distingue tu mod de los demás: no lo cambies después de publicarlo. Sube la versión cada vez que publiques.",
    version: "Versión",
    requires: "Mods que necesita",
    range: "Versiones",
    addRequired: "Añadir mod",
    incompatible: "Mods con los que no funciona (identificadores separados por comas)",
    discard: "Descartar cambios",
    saveDescription: "Guardar descripción",
  },

  recalled: {
    removeBody:
      "Se quitará de todos tus perfiles y se borrará su archivo. Saldrá del juego la próxima vez que juegues.",
    title: "Un mod de tu biblioteca se ha retirado por ser dañino",
    severalTitle: "Varios mods de tu biblioteca se han retirado por ser dañinos",
    body: "La comunidad recomienda dejar de usarlo. GummiHub no quita nada por su cuenta.",
    reason: (name: string, reason: string) => `${name}: ${reason}`,
    see: "Ver el mod",
    remove: "Desinstalarlo",
  },
  about: {
    title: "Acerca de GummiHub",
    version: (version: string) => `Versión ${version}, en pruebas.`,
    fanMade: "Proyecto de aficionados, sin relación con Square Enix ni Disney. Licencia GPL-3.0.",
    newVersion: (version: string) => `Hay una versión nueva de GummiHub: ${version}`,
    newVersionNote: "Se instala encima de esta. Tus mods, perfiles y ajustes se conservan.",
    pages: {
      download: "Ver la descarga",
      rules: "Normas de la red",
      privacy: "Privacidad",
      source: "Código fuente",
      licences: "Licencias de terceros",
    },
  },
  net: {
    signIn: "Entrar",
    tabs: {
      packs: "Descubrir",
      captures: "Capturas",
      challenges: "Desafíos",
      people: "Personas",
      account: "Mi cuenta",
      cloud: "Nube",
      news: "Avisos",
      review: "Revisión",
    },

    search: "Busca por título, autor o mod",
    whose: "De quién",
    everyone: "De todo el mundo",
    ofFollowed: "De quienes sigo",
    myFavourites: "Mis favoritos",
    bestRated: "Mejor valorados",
    mostUsed: "Más usados",
    onlyMyVersion: "Solo los hechos con mi versión del juego",
    nothingFound: "No hay nada que coincida.",
    noPacks:
      "Todavía no hay perfiles publicados. Para compartir uno tuyo, abre su menú en Mis perfiles y elige «Publicar en la comunidad».",
    noMods: "Todavía no hay mods publicados.",
    modsNote:
      "Cada archivo se publica con el permiso de su autor y después de que el equipo de revisión lo haya analizado y probado. Eso reduce el riesgo, pero no garantiza que sea seguro.",
    linkNote:
      "El equipo de revisión ha comprobado el enlace, no el archivo. Se descarga en su página, fuera de GummiHub.",
    update: "Actualizar",
    inNetwork: "Está en la red, así que se descarga solo.",
    needsByHand: (names: string) =>
      `También necesita ${names}, que no se descarga desde la red. Mira su ficha.`,
    needsOn: (names: string) => `Necesita ${names}. Lo tienes, pero no está activo en este perfil.`,
    noCaptures: "Todavía no hay capturas.",
    packsNote:
      "Un perfil compartido solo dice qué mods lleva y en qué orden. Que esté aprobado no garantiza que sus mods sean seguros ni que funcionen.",
    haveCode: "Abrir con un código",
    codeNote: "Escribe el código que te han pasado",
    inProfiles: (count: number) => (count === 1 ? "En 1 perfil" : `En ${String(count)} perfiles`),
    installed: "Instalado",
    installNote: "Se instalará solo en el perfil que elijas.",
    createAndInstall: "Crear e instalar",
    openCode: "Abrir",

    publication: "Publicación",
    pack: "Perfil",
    capture: "Captura",
    mod: "Mod",
    modVersion: "Versión del mod",
    authors: "Autoría",
    permission: "Permiso",
    permissions: {
      own: "Lo ha hecho quien lo publica",
      granted: "Su autor permite compartirlo",
      linkOnly: "Solo se enlaza su página, sin copiar el archivo",
    },
    page: "Página",
    openPage: "Abrir página",
    needs: "Necesita",
    file: "Archivo",
    contains: "Contiene",
    notForThisGame: "Nada de lo que trae parece cambiar este juego.",
    codeInside: (count: number) =>
      count === 1
        ? "Lleva 1 archivo con código, que el juego ejecutaría con tus permisos."
        : `Lleva ${String(count)} archivos con código, que el juego ejecutaría con tus permisos.`,
    noCode: "No lleva código.",
    signs: "Conviene leer",
    signsNote:
      "Lo que sus scripts usan para salir del juego, como abrir archivos. Muchos mods buenos lo usan: hay que ver para qué.",
    sign: (path: string, line: number, text: string) => `${path}, línea ${String(line)}: ${text}`,
    compiled: "código compilado, que no se puede leer",
    ignored: "No se instala",
    pictureGone: "No se ha podido cargar esta imagen.",
    pictureOf: (number: number, title: string) => `Imagen ${String(number)} de ${title}`,
    ratingOf: (mean: string, count: number) =>
      `${mean} de 5 estrellas, con ${String(count)} ${count === 1 ? "valoración" : "valoraciones"}`,
    usersOf: (count: number) =>
      count === 1 ? "Lo usa 1 persona" : `Lo usan ${String(count)} personas`,
    noOrigin:
      "No se sabe de dónde se descarga. Quien no lo tenga tendrá que conseguirlo por su cuenta.",
    byHand: "Se descarga a mano desde esa página",
    onlyWithCode: "Solo se encuentra con su código",
    forChallenge: (title: string) => `Para el desafío «${title}»`,
    bringIn: "Ver e importar",
    copyCode: (code: string) => `Copiar código ${code}`,
    codeCopied: (code: string) => `Código ${code} copiado`,
    addFavourite: "Añadir a favoritos",
    isFavourite: "En favoritos",
    iUseIt: "Lo uso",
    useNote: "Cuenta para el número de personas que lo usan. Solo se sabe si tú lo dices.",
    yourRating: "Tu valoración",
    stars: (count: number) => (count === 1 ? "1 estrella" : `${String(count)} estrellas`),
    takeBack: "Quitar mi valoración",
    madeWith: (build: string) => `Hecho con la versión ${build} del juego.`,
    versions: (count: number) => (count === 1 ? "1 versión" : `${String(count)} versiones`),
    version: (number: number) => `Versión ${String(number)}`,
    state: {
      uploading: "Sin terminar de enviar",
      pending: "En revisión",
      approved: "Publicado",
      rejected: "Rechazado",
      withdrawn: "Retirado",
    },
    reasonWas: (reason: string) => `Motivo: ${reason}`,
    changes: (notes: string) => `Cambios: ${notes}`,
    withdrawAll: "Retirar publicación",
    withdrawVersion: "Retirar esta versión",
    withdrawNote:
      "Dejará de verse y de poder importarse. Quien ya la importó conserva su perfil. No se puede deshacer.",
    withdrawn: "Retirado",
    noteOptional: "Nota (opcional)",
    reasonShown: "Motivo, que verá la otra persona",

    urgent: "Retirar por ser dañino",
    urgentNote:
      "Se retira y, además, GummiHub avisará a quien lo tenga en su biblioteca. El motivo lo verá todo el mundo.",
    urgentDone: "Retirado. Se avisará a quien lo tenga.",

    comments: "Comentarios",
    yourComment: "Tu comentario",
    comment: "Comentar",
    noComments: "Todavía no hay comentarios.",
    signInToTakePart: "Entra con tu cuenta para comentar, valorar o guardar favoritos.",
    commentOf: (name: string) => `comentario de ${name}`,
    removeComment: "Retirar comentario",

    report: "Denunciar",
    whatHappens: "¿Qué ocurre?",
    reasons: {
      rights: "Usa trabajo ajeno sin permiso",
      harmful: "Puede dañar el equipo o engañar",
      abuse: "Acoso, odio o contenido inadecuado",
      personal: "Muestra datos personales",
      other: "Otra cosa",
    },
    moreDetail: "Cuéntalo con más detalle (opcional)",
    reportNote:
      "Lo leerá el equipo de revisión de esta comunidad. La persona denunciada no sabrá quién lo ha enviado.",
    sendReport: "Enviar denuncia",
    reported: "Denuncia enviada",

    peopleNote: "Solo aparece quien ha decidido tener un perfil público.",
    searchPeople: "Busca por nombre o usuario",
    searchAction: "Buscar",
    nobody: "No se ha encontrado a nadie.",
    roles: { member: "Miembro", reviewer: "Revisión", admin: "Administración" },
    role: "Papel",
    suspendedFor: (reason: string) => `Cuenta suspendida. Motivo: ${reason}`,
    memberSince: (date: string) => `Desde ${date}`,
    followers: (count: number) =>
      count === 1 ? "1 persona le sigue" : `${String(count)} personas le siguen`,
    challengesDone: (count: number) => (count === 1 ? "1 desafío" : `${String(count)} desafíos`),
    privatePage: "Su perfil es privado. Solo se ve lo que ha publicado.",
    published: "Publicaciones",
    nothingPublished: "Todavía no ha publicado nada.",
    favourites: "Favoritos",
    follow: "Seguir",
    unfollow: "Dejar de seguir",
    acceptFriend: "Aceptar amistad",
    friendship: {
      none: "Pedir amistad",
      asked: "Cancelar petición",
      asking: "Rechazar amistad",
      friends: "Quitar amistad",
    },
    block: "Bloquear",
    unblock: "Desbloquear",
    blockNote: "Deja de poder seguirte, comentar lo tuyo o pedirte amistad.",
    suspend: "Suspender cuenta",
    suspendNote: "No podrá entrar y se ocultará todo lo suyo. Se puede deshacer.",
    suspendedDone: "Cuenta suspendida",
    restore: "Quitar suspensión",

    trust: "Autorizar a enviar mods con código",
    distrust: "Dejar de autorizar mods con código",
    trustNote: "Sus mods con código también pasarán siempre por revisión.",

    noNews: "No hay avisos.",
    isNew: "Nuevo",
    news: {
      approved: (_who, title) => `Se ha aprobado «${title}».`,
      rejected: (_who, title, text) => `No se ha aprobado «${title}». Motivo: ${text}`,
      withdrawn: (_who, title, text) => `Se ha retirado «${title}». Motivo: ${text}`,
      noLongerAvailable: (_who, title) =>
        `«${title}», que usas o tienes en favoritos, ya no está disponible.`,
      published: (who, title) => `${who} ha publicado «${title}».`,
      commented: (who, title) => `${who} ha comentado «${title}».`,
      commentRemoved: (_who, title, text) =>
        `Se ha retirado un comentario tuyo en «${title}». Motivo: ${text}`,
      followed: (who) => `${who} te sigue.`,
      friendAsked: (who) => `${who} te pide amistad.`,
      friendAccepted: (who) => `${who} ha aceptado tu amistad.`,
      reportUpheld: (_who, _title, text) =>
        `Tu denuncia tenía razón y ya se ha actuado. ${text}`.trim(),
      reportDismissed: (_who, _title, text) =>
        `Se ha revisado tu denuncia y no se ha encontrado un problema. ${text}`.trim(),
    } as Record<News, (who: string, title: string, text: string) => string>,

    challengesNote:
      "Retos que propone la comunidad y se demuestran con una captura. GummiHub no mira dentro del juego ni comprueba el resultado.",
    noChallenges: "Ahora no hay desafíos.",
    openUntil: (date: string) => `Abierto hasta el ${date}`,
    endedOn: (date: string) => `Terminó el ${date}`,
    takenPart: "Has participado",
    takePart: "Participar",
    seeCaptures: (count: number) =>
      count === 1 ? "Ver 1 captura" : `Ver ${String(count)} capturas`,
    closeChallenge: "Terminar ya",
    newChallenge: "Proponer un desafío",
    title: "Título",
    whatToDo: "En qué consiste",
    days: "Días que estará abierto",

    reviewNote:
      "Aquí se decide qué se ve en esta comunidad. Solo quien administra puede aprobar algo suyo, y cada decisión queda registrada.",
    waiting: "Pendiente de revisar",
    lockedNote:
      "Tu cuenta puede revisar, pero antes necesita la verificación en dos pasos. Actívala en Mi cuenta o, si ya la tienes, cierra la sesión y vuelve a entrar.",
    fileOnServer: "Lo que ha visto el servidor",
    fetchFile: "Descargar y analizar",
    fetching: "Descargando y analizando…",
    fetchNote:
      "Se guarda en una carpeta aparte, sin tocar tu biblioteca ni el juego, y lo analiza el antivirus de Windows.",
    scan: {
      nothingFound:
        "El antivirus de Windows no ha encontrado nada. Eso no demuestra que sea seguro.",
      threat: "El antivirus de Windows ha encontrado una amenaza. No lo abras y recházalo.",
      unavailable:
        "El antivirus de Windows no ha podido analizarlo: puede que uses otro. Abre la carpeta y analízalo con el tuyo.",
    },
    differs: "Este equipo no ve dentro lo mismo que el servidor. No lo apruebes sin saber por qué.",
    addToTry: "Añadir a este perfil para probarlo",
    addedToTry: "Añadido al perfil en uso.",
    refusedBefore: "Este mismo archivo ya se rechazó o se retiró antes.",
    ownWarning: "Es tuyo. Puedes aprobarlo porque administras la comunidad, y quedará anotado.",
    checks: {
      scanned: "Lo he analizado con un antivirus",
      tried: "Lo he probado en el juego",
      permission: "He comprobado la autoría y el permiso",
      page: "He abierto la página y es la de ese mod",
    },
    checksTitle: "Antes de aprobar",
    recalls: "Retirados por ser dañinos",
    noRecalls: "No hay ninguno.",
    recallsNote: "GummiHub avisa a quien los tenga. Quita el aviso solo si resultó no ser dañino.",
    endRecall: "Quitar el aviso",
    endedRecall: "Aviso quitado",
    nothingWaiting: "No hay nada pendiente.",
    notYourOwn: "Es tuyo, así que tiene que revisarlo otra persona.",
    approve: "Aprobar",
    approvedDone: "Aprobado",
    reject: "Rechazar",
    rejectedDone: "Rechazado",
    reports: "Denuncias",
    noReports: "No hay denuncias.",
    reportOf: {
      publication: "Sobre una publicación",
      comment: "Sobre un comentario",
      person: "Sobre una persona",
    },
    writtenBy: "Contenido de",
    reportedBy: "Denunciado por",
    reportHelp:
      "Esto solo cierra la denuncia. Si hay que retirar algo o suspender a alguien, hazlo antes desde su página.",
    openPublication: "Abrir publicación",
    uphold: "Dar la razón",
    dismissReport: "Descartar",
    resolved: "Denuncia cerrada",
    record: "Registro",
    when: "Cuándo",
    who: "Quién",
    what: "Qué",
    why: "Nota",
    actions: {
      approve: "Aprobó",
      approveOwn: "Aprobó algo suyo",
      recall: "Retiró por dañino",
      endRecall: "Quitó el aviso de",
      trust: "Autorizó mods con código a",
      distrust: "Quitó la autorización de código a",
      addSecond: "Activó la verificación en dos pasos de",
      removeSecond: "Quitó la verificación en dos pasos de",
      reject: "Rechazó",
      withdraw: "Retiró",
      removeComment: "Retiró el comentario",
      suspend: "Suspendió a",
      restore: "Quitó la suspensión a",
      setRole: "Cambió el papel de",
      createChallenge: "Propuso el desafío",
      closeChallenge: "Terminó el desafío",
      upholdReport: "Dio la razón a la denuncia",
      dismissReport: "Descartó la denuncia",
    },

    sendMod: "Enviar un mod",
    newVersion: "Enviar otra versión",
    sendModNote:
      "Envía solo mods tuyos o cuyo autor permita compartirlos. Un archivo pasa una comprobación automática y después lo revisa una persona. Hasta entonces nadie más puede verlo ni descargarlo.",
    nextModVersion: (title: string) =>
      `Será otra versión de «${title}», y pasará por la misma revisión.`,
    canShare: "¿Puedes compartir el archivo?",
    permissionChoice: {
      own: "Sí, el mod es mío",
      granted: "Sí, su autor lo permite",
      linkOnly: "No lo sé o no: publicar solo el enlace a su página",
    },
    whereAllowed: "¿Dónde lo permite?",
    whereAllowedNote: "Copia la licencia o la dirección donde lo dice.",
    chooseFile: "Elegir archivo",
    chooseAnother: "Elegir otro archivo",
    chooseFileTitle: "Elige el PAK o ZIP del mod",
    looking: "Mirando qué trae…",
    fileNote:
      "Un PAK o un ZIP de hasta 200 MB, sin programas ni instaladores. Mientras no tengas ningún mod aprobado, hasta 50 MB.",
    codeNotTrusted:
      "Lleva código, y tu cuenta todavía no puede enviar mods con código. Pídeselo a quien administra la comunidad.",
    modName: "Nombre del mod",
    authorsNote: "Quién lo ha hecho y en qué se basa.",
    pageOptional: "Página del mod (opcional)",
    pageNeeded: "Página del mod",
    needsLabel: "Qué necesita (opcional)",
    needsNote:
      "Uno por línea: el código de un mod de esta comunidad, o el nombre de otra cosa, como UE4SS.",
    sendingFile:
      "Enviando y comprobando el archivo. Puede tardar varios minutos: no cierres GummiHub.",

    shareProfile: "Publicar en la comunidad",
    shareCapture: "Compartir captura",
    needsAccount: "Para publicar necesitas una cuenta en la comunidad.",
    goThere: "Ir a Comunidad",
    nextVersion: (title: string) => `Ya publicaste este perfil. Será otra versión de «${title}».`,
    summary: "Descripción",
    whatChanges: "Qué cambia en esta versión",
    pictures: "Imágenes",
    picturesOptional: "Imágenes (opcional)",
    picturesNote:
      "Hasta 4. Se quita la información oculta del archivo, como el lugar o la fecha. Usa solo imágenes tuyas o con permiso.",
    addPicture: "Añadir imagen",
    removePicture: (number: number) => `Quitar la imagen ${String(number)}`,
    unlist: "Que solo la encuentre quien tenga el código",
    whatIsSent: "Qué se envía de este perfil",
    whatIsSentBody:
      "Los nombres, archivos, versiones y direcciones de descarga de estos mods, su orden y la versión del juego. No se envían los archivos ni nada de tu equipo.",
    homeless: (names: string) =>
      `No se sabe de dónde se descarga ${names}. Quien importe el perfil tendrá que conseguirlo por su cuenta.`,
    reviewFirst: "Antes de verse, lo tiene que aprobar el equipo de revisión de la comunidad.",
    sendToReview: "Enviar a revisión",
    sending: "Enviando…",
    sent: "Enviado a revisión",

    ways: { signIn: "Entrar", register: "Crear cuenta", recover: "Recuperar cuenta" },
    goTo: {
      signIn: "Ya tengo cuenta",
      register: "Crear una cuenta",
      recover: "He olvidado la contraseña",
    },
    accountNote:
      "Solo hace falta para publicar o participar. No se pide correo ni ningún otro dato personal.",
    handle: "Usuario",
    acceptsRules: "Al crear la cuenta confirmas que tienes 14 años o más y aceptas las normas.",
    handleNote:
      "De 3 a 20 letras sin acentos, números o guiones. Lo verá todo el mundo y no se puede cambiar.",
    password: "Contraseña",
    newPassword: "Contraseña nueva",
    currentPassword: "Contraseña actual",
    passwordNote: "Al menos 10 caracteres. No uses la de otro sitio.",
    recoveryKey: "Clave de recuperación",
    keyTitle: "Guarda tu clave de recuperación",
    keyBody:
      "Es la única forma de recuperar la cuenta si olvidas la contraseña. No se volverá a mostrar, y nadie podrá dártela.",
    copyKey: "Copiar clave",
    keyCopied: "Clave copiada",
    keySaved: "Ya la he guardado",
    second: "Verificación en dos pasos",
    secondNote:
      "Además de la contraseña, pide un código que cambia cada 30 segundos y que da una aplicación de tu móvil. Quien revisa o administra la necesita.",
    secondIsOn: "Activada",
    beginSecond: "Activar",
    scanCode:
      "Léelo con una aplicación de códigos, como Google Authenticator, Microsoft Authenticator o Aegis. Si no puedes, escribe esta clave en ella:",
    qrCode: "Código QR para la aplicación de códigos",
    confirmSecond: "Confirmar",
    secondDone: "Verificación en dos pasos activada",
    endSecond: "Desactivar",
    secondEnded: "Verificación en dos pasos desactivada",
    sixDigits: "Código de 6 cifras",
    myPublications: "Mis publicaciones",
    howToPublish:
      "Para compartir un perfil, abre su menú en Mis perfiles y elige «Publicar en la comunidad».",
    cancelSending: "Cancelar el envío",
    visibleName: "Nombre visible",
    bio: "Sobre ti",
    makePublic: "Perfil público",
    publicNote:
      "Si es público, cualquiera puede encontrarte y ver tu descripción, tus favoritos y tus números. Si no, solo tus amistades y el equipo de revisión. Lo que publiques lleva siempre tu nombre.",
    profileSaved: "Perfil guardado",
    seeMyPage: "Ver mi página",
    nobodyYet: "Aún no sigues a nadie ni tienes amistades.",
    asking: "Te piden amistad",
    friends: "Amistades",
    asked: "Peticiones enviadas",
    followingList: "Sigues a",
    blockedList: "Bloqueadas",
    session: "Sesión",
    changePassword: "Cambiar contraseña",
    changeNote:
      "Se cerrarán las sesiones de tus otros equipos y tu clave de recuperación seguirá siendo la misma.",
    passwordChanged: "Contraseña cambiada",
    sessionNote:
      "La sesión se guarda en las credenciales de Windows, no en los archivos de GummiHub.",
    signOut: "Cerrar sesión",

    cloudIntro:
      "Ten los mismos perfiles en todos tus equipos. Activa los que quieras y GummiHub los mantendrá iguales allí donde entres con tu cuenta.",
    cloudPrivacy:
      "De cada perfil se envían su nombre, la lista exacta de mods activados y su orden. No se envían los archivos de los mods, tus partidas, tus portadas ni nada del juego. En la aplicación solo lo ves tú, pero quien mantiene el servidor podría leerlo. Cada equipo puede llamar al perfil como quiera.",
    syncNow: "Sincronizar ahora",
    syncing: "Sincronizando…",
    syncedAt: (when: string) => `Última vez: ${when}`,
    cloudOffline:
      "Tus perfiles siguen funcionando igual en este equipo. Lo que cambies se enviará cuando se pueda.",
    onThisComputer: "En este equipo",
    onlyInCloud: "Solo en la nube",
    onlyInCloudNote: "Son de otro equipo, o los eliminaste de este.",
    cloudSettings: "Ajustes de GummiHub",
    cloudSettingsNote: "Idioma, aspecto y comportamiento.",
    keepInCloud: "Sincronizar",
    inCloudSince: (mods: string | null, when: string) =>
      mods === null ? `En la nube desde: ${when}.` : `En la nube (${mods}) desde: ${when}.`,
    standing: {
      same: "Al día",
      waiting: "Pendiente de enviar",
      conflict: "Hay que elegir",
      gone: "Ya no está en la nube",
    },
    bringHere: "Traer a este equipo",
    broughtHere: (name: string) => `«${name}» ya está en este equipo`,
    removeFromCloud: "Borrar de la nube",
    removeFromCloudNote:
      "Dejará de sincronizarse. Los equipos que ya lo tienen lo conservan. No se puede deshacer.",
    removedFromCloud: "Borrado de la nube",
    goneNote:
      "Se borró desde otro equipo o el servidor volvió a una copia anterior. Aquí no ha cambiado nada.",
    sendAgain: "Volver a enviar",
    conflictNote:
      "Este perfil es distinto aquí y en la nube, y GummiHub no puede saber cuál prefieres. Hasta que elijas, no cambia ninguno.",
    settingsConflictNote:
      "Los ajustes de este equipo y los de la nube son distintos. Hasta que elijas, no cambia ninguno.",
    onlyHere: "Solo en este equipo",
    onlyThere: "Solo en la nube",
    here: "En este equipo",
    there: "En la nube",
    received: "Han llegado cambios de otro de tus equipos",
    keepBoth: "Conservar los dos",
    mineName: (name: string) => `${name.slice(0, 40)} (este equipo)`,
    keptBoth: (name: string) => `Lo que tenías aquí está ahora en «${name}»`,
    useMine: "Usar el de este equipo",
    useCloud: "Usar el de la nube",

    myData: "Tus datos",
    exportNote:
      "Puedes llevarte todo lo que este servidor guarda de ti: tu cuenta, tus publicaciones con sus imágenes, tus comentarios y tu nube.",
    exportTitle: "Elige dónde guardar tus datos",
    exportAccount: "Exportar mis datos",
    accountExported: (folder: string) => `Guardado en la carpeta ${folder}`,
    eraseAccount: "Borrar la cuenta",
    eraseNote:
      "Se borran tu cuenta, tus publicaciones, comentarios, valoraciones, amistades y todo lo de tu nube. No se puede deshacer, ni siquiera con la clave de recuperación. Lo que tienes en este equipo no cambia.",
    keptNote:
      "Tu nombre de usuario puede seguir un año en el registro de decisiones del equipo de revisión, y nadie podrá usarlo durante 90 días. Quien mantiene el servidor puede tener copias de seguridad de hasta 30 días.",
    eraseForever: "Borrar para siempre",
    accountErased: "Cuenta borrada",
  },

  refusal: {
    signInNeeded: "Tu sesión ha terminado. Vuelve a entrar.",
    wrongPassword: "El usuario o la contraseña no son correctos.",
    wrongKey: "El usuario o la clave de recuperación no son correctos.",
    handleTaken: "Ese usuario ya existe. Elige otro.",
    badHandle: "Ese usuario no vale. Usa de 3 a 20 letras sin acentos, números o guiones.",
    weakPassword: "La contraseña debe tener entre 10 y 200 caracteres.",
    suspended: "Esta cuenta está suspendida.",
    notAllowed: "No tienes permiso para hacer eso.",
    notFound: "No existe, o ya no está disponible.",
    badText: "Algún texto está vacío, es demasiado largo o tiene caracteres que no se admiten.",
    badPack: "El servidor no admite este perfil.",
    codeNeeded: "Escribe también el código de tu aplicación de códigos.",
    wrongCode: "Ese código no es correcto o ya se ha usado. Espera al siguiente.",
    fileUnreadable:
      "El servidor no puede leer ese archivo. Puede que esté dañado, tenga contraseña o no sea un PAK o un ZIP.",
    fileHasPrograms:
      "Trae programas, instaladores u otros archivos comprimidos, y no se admiten. Quítalos y vuelve a enviarlo.",
    fileNotInstallable: "Dentro no hay nada que GummiHub pueda instalar.",
    fileTooLarge: "Ese archivo es demasiado grande para la comunidad.",
    fileKnown: "Ese archivo ya está en la comunidad, en otra ficha.",
    fileRecalled: "Ese contenido se retiró por ser dañino y no se admite.",
    fileDiffers: "Lo que ha llegado no es el archivo que elegiste. Vuelve a enviarlo.",
    anotherMod:
      "Según su descripción, ese archivo es de otro mod. Una versión nueva tiene que llevar el mismo identificador.",
    codeNotAllowed:
      "Lleva código, y tu cuenta no puede enviar mods con código. Pídeselo a quien administra la comunidad.",
    notYet:
      "Hasta que se apruebe tu primer mod, solo puedes tener uno en revisión y de hasta 50 MB.",
    needUnknown: "Alguno de los códigos de «Qué necesita» no es de un mod publicado aquí.",
    badAddress: "La página tiene que ser una dirección completa que empiece por https.",
    notChecked: "Antes de aprobar un mod hay que analizarlo y probarlo.",
    badImage: "El servidor no admite alguna de las imágenes.",
    empty: "No hay nada que publicar: hace falta algún mod activado o una imagen.",
    publishedByAnother:
      "Otra persona ya publicó este perfil. Para compartir tu variante, duplícalo y publica la copia.",
    alreadyWaiting:
      "La última versión sigue en revisión. Espera a que se decida o cancela el envío.",
    tooManyWaiting: "Tienes demasiadas publicaciones en revisión. Espera a que se decida alguna.",
    ownContent: "Eso no se puede hacer con algo tuyo.",
    alreadyDecided: "Otra persona ya lo ha decidido.",
    challengeClosed: "Ese desafío ya ha terminado.",
    reasonNeeded: "Hace falta un motivo.",
    blocked: "No puedes hacerlo porque una de las dos personas ha bloqueado a la otra.",
    changed: "Ha cambiado desde otro equipo. Vuelve a sincronizar.",
    noRoom: "La comunidad no admite más imágenes por ahora. Prueba sin capturas o más tarde.",
    cloudFull: "Tu nube está llena. Borra de ella algún perfil que no necesites.",
    tooFast: "Has hecho demasiadas cosas en poco tiempo. Espera un rato y prueba otra vez.",
    badRequest: "El servidor no entiende la petición. Puede que use otra versión que GummiHub.",
    broken: "El servidor ha tenido un problema. Prueba más tarde.",
  } as Record<string, string>,

  failure: {
    community: (name: string): string => es.refusal[name] ?? "La comunidad no lo permite.",
    hasPrograms: (name: string) =>
      `Trae programas, instaladores u otros archivos comprimidos, como ${name}. La comunidad no los admite.`,
    tooLargeToShare: () => "Es demasiado grande para la comunidad. El límite es de 200 MB.",
    noFileChosen: () => "Elige antes el archivo del mod.",
    notReceived: () => "El archivo no ha llegado al servidor. Vuelve a enviarlo.",
    onlyALink: () => "La red no tiene su archivo, solo el enlace a su página. Mira su ficha.",
    networkOff: () =>
      "La red de GummiHub está apagada en este equipo. Tus mods y perfiles funcionan igual sin ella.",
    networkClosed: () =>
      "La red de GummiHub no está disponible ahora mismo. Inténtalo más tarde. Tus mods y perfiles siguen funcionando.",
    onlyTheTeam: () => "Solo el equipo de revisión puede traer mods de otros sitios.",
    badCode: () => "Ese código no vale. Tiene 8 letras o números, como ABCD-2345.",
    credentials: () => "Windows no ha dejado guardar o leer la sesión en sus credenciales.",
    anotherMod: (name: string) =>
      `Ese archivo no es una versión de ${name}, sino otro mod. Impórtalo con «Añadir mods».`,
    pictureUnreadable: () => "No se puede leer esa imagen. Prueba con un PNG, JPG o WebP.",
    pictureTooBig: () => "Esa imagen es demasiado grande. Elige una de menos de 40 MB.",
    folderGone: () => "Esa carpeta ya no está en su sitio.",
    notAPak: () => "No es un archivo PAK de Unreal o está incompleto.",
    newerPak: () =>
      "Está hecho para una versión de Unreal más nueva que la de este juego, que no podría abrirlo.",
    encryptedPak: () => "Su índice está cifrado, así que no se puede comprobar qué cambia.",
    damagedPak: () => "Está dañado o incompleto. Prueba a descargarlo otra vez.",
    blueprint: () =>
      "Es un mod de tipo Blueprint. Necesita una función de UE4SS que nadie ha comprobado en este juego, así que GummiHub no lo instala.",
    otherArchive: () =>
      "Está en RAR o 7z, y GummiHub solo abre ZIP. Extráelo y usa «Añadir mods, Desde una carpeta».",
    encryptedArchive: () => "Tiene contraseña. Extráelo y usa «Añadir mods, Desde una carpeta».",
    damagedArchive: () =>
      "No es un ZIP que se pueda leer o está dañado. Prueba a descargarlo otra vez, o extráelo y usa «Añadir mods, Desde una carpeta».",
    unsafeArchive: () =>
      "Tiene nombres, enlaces o rutas que podrían escribir fuera de su sitio, o demasiados archivos. No se ha extraído nada.",
    sourceUnreadable: () =>
      "No se ha podido leer, o el disco se ha llenado. Comprueba que sigue ahí y que no lo usa otro programa.",
    nothingInside: () =>
      "Dentro no hay ningún PAK, mod de Lua o C++, ni UE4SS. Si trae un instalador o más archivos comprimidos, GummiHub no los abre.",
    oldLoader: () =>
      "Trae un UE4SS con la organización antigua, que puede sustituir un archivo original del juego. Consigue UE4SS 4 o posterior.",
    ambiguous: () =>
      "No está claro qué hay que instalar: trae más de un UE4SS o archivos que se pisan entre sí.",
    noGameFiles: () =>
      "Dentro no hay archivos ni scripts de este juego que GummiHub reconozca. Si trae un instalador o más archivos comprimidos, GummiHub no los abre.",
    needsMixing: () =>
      "Cambia partes de archivos del juego de una forma que GummiHub no conoce. Sabe combinar textos, tablas de datos y piezas enteras de un archivo, pero no todo lo que admite OpenKH.",
    missingPart: () =>
      "Le falta un archivo que su «mod.yml» necesita para cambiar los del juego. Descárgalo otra vez o avisa a su autor.",
    anotherGame: () => "Su descripción dice que es para otro juego.",
    hasLibrary: () =>
      "Trae una DLL o un programa que se ejecutaría dentro del juego. GummiHub no los admite en este juego.",
    hasCode: () => "Lleva código o UE4SS. En 0.2 Birth by Sleep, GummiHub solo admite mods en PAK.",
    badSheet: () =>
      "Su archivo «mod.yml» tiene un error o una ruta que no es segura. Avisa a su autor.",
    newerManifest: () =>
      "Su descripción se hizo para una versión más nueva de GummiHub. Actualízalo para importarlo.",
    badManifest: () => "Su archivo «gummihub.json» tiene un error. Avisa a su autor.",
    severalInside: () =>
      "Dentro hay varios mods y ninguno se llama como este. Usa «Añadir mods» para añadirlos.",
    noSaves: () => "Todavía no hay partidas que copiar.",
    savesChanged: () =>
      "Las partidas han cambiado mientras se leían. No se ha tocado nada. Cierra el juego y vuelve a intentarlo.",
    copyDamaged: () => "A esa copia le falta algún archivo o está alterada, así que no se usa.",
    copyGone: () => "Esa copia ya no existe o no se puede leer.",
    halfRestored: () =>
      "Solo se han restaurado algunas partidas. La copia más reciente tiene las que había: puedes volver a ella.",
    gameOpen: () => "El juego puede estar abierto. Ciérralo y vuelve a intentarlo.",
    savesUnreadable: () => "No se han podido leer o escribir las partidas.",
    accountMissing: () =>
      "Esa copia es de otra cuenta de Steam. El juego no puede abrir sus partidas en otra y las borraría.",
    belongsToAnother: (name: string) =>
      `Ese archivo ya está en tu biblioteca como otro mod: ${name}.`,
    noSpace: () => "No hay espacio suficiente en el disco de la biblioteca.",
    libraryBusy: () =>
      "Otra ventana de GummiHub está usando la biblioteca. Inténtalo cuando termine.",
    overlappingFolder: () => "Esa carpeta está dentro de la actual o la contiene. Elige otra.",
    folderNotEmpty: () => "Esa carpeta ya tiene otros archivos. Elige una vacía.",
    modDamaged: (name: string) =>
      `El archivo de ${name} falta o está dañado en la biblioteca. No se ha cambiado nada en el juego. Vuelve a importarlo o desactívalo.`,
    incomplete: (name: string) => `Falta el archivo de ${name}.`,
    notMissing: () =>
      "No es ninguno de los archivos que faltan. Puede ser otra versión del mismo mod.",
    sameMod: (name: string) =>
      `Aquí necesita dos versiones de ${name} a la vez, y un perfil solo puede usar una de cada mod. Desinstala ese mod, vuelve a intentarlo y añade después los archivos que pida.`,
    otherVersionOn: (name: string) =>
      `Es otra versión de ${name}, que este perfil ya tiene activado, y solo puede usar una. Con el perfil en uso, elige la versión en su página, o sigue sin los archivos que faltan.`,
    notAPack: () => "Ese archivo no es un perfil de GummiHub o está incompleto.",
    newerPack: () =>
      "Ese perfil se creó con una versión más nueva de GummiHub. Actualízalo para poder usarlo.",
    packForAnotherGame: () => "Ese perfil es para otro juego.",
    invalidPack: () =>
      "Ese perfil tiene datos que no son válidos. Pide que te lo exporten otra vez.",
    packUnreadable: () => "No se ha podido leer ese archivo.",
    exportFailed: () => "No se ha podido guardar el archivo. Prueba en otra carpeta.",
    invalidName: () => "Escribe un nombre de hasta 60 caracteres.",
    nameTaken: () => "Ya hay un perfil con ese nombre.",
    versionInUse: () => "Algún perfil o estado anterior usa esa versión, o es la única que queda.",
    outdated: () => "Eso ya no existe. Vuelve a comprobar en Inicio.",
    launchPending: () =>
      "Steam todavía puede estar abriendo el juego. Espera a que se abra y ciérralo, o reinicia GummiHub si lo has cancelado.",
    insideGame: () =>
      "Esa carpeta está dentro del juego, que cargaría todos los mods aunque los desactivaras. Elige otra.",
    notALibrary: () => "En esa carpeta no hay ninguna biblioteca de GummiHub.",
    catalogMissing: () =>
      "En la carpeta de la biblioteca hay mods, pero falta «library.db», el archivo que los describe. No se ha borrado nada. Si lo moviste, devuélvelo a su sitio. Si no, elige o empieza otra biblioteca en Ajustes.",
    libraryForgotten: () =>
      "Hay mods de GummiHub en el juego, pero no se sabe dónde está tu biblioteca. Indica su carpeta en Ajustes. Mientras tanto puedes jugar sin mods.",
    settings: () => "No se pueden leer tus ajustes, así que no se sabe dónde está la biblioteca.",
    libraryMissing: (folder: string) =>
      `No se encuentra tu biblioteca en ${folder}. Si está en un disco externo, conéctalo y vuelve a comprobar en Inicio. También puedes elegir otra carpeta en Ajustes. Mientras tanto puedes jugar sin mods.`,
    libraryUnreadable: (folder: string) =>
      `No se puede abrir la biblioteca en ${folder}. Puede que la use otro programa o que esté dañada. No se ha borrado nada.`,
    installationUnavailable: () =>
      "No se ha podido cambiar el registro de la instalación. Cierra el juego y otras ventanas de GummiHub e inténtalo de nuevo.",
    projectHasErrors: () => "El proyecto tiene errores. Vuelve a comprobarlo para verlos.",
    manifestUnreadable: () =>
      "«gummihub.json» no se puede leer, así que no se ha cambiado. Corrígelo o bórralo y rellena la descripción otra vez.",
    insideProject: () =>
      "El paquete no puede guardarse dentro del proyecto, porque formaría parte del siguiente. Elige otra carpeta.",
    projectUnreadable: () =>
      "No se ha podido leer el proyecto o guardar el resultado. Comprueba que la carpeta sigue ahí, que hay espacio y que ningún otro programa usa los archivos.",
    notRestored: (left: string) =>
      `Al quitar el mod ha quedado algo en la carpeta de pruebas: ${left}. Es un fallo de GummiForge: avisa a sus autores.`,
    downloadsUnreadable: () =>
      "No se puede leer la lista de descargas. Puede que otro programa la esté usando. Tus mods no se ven afectados.",
    downloadsBusy: () =>
      "Otra ventana de GummiHub ya está usando las descargas. Cierra una de las dos.",
    unknownLink: () =>
      "GummiHub no conoce ese enlace. Sirven los de un proyecto de GitHub, un catálogo «.json» con https y los de un mod en Nexus Mods o GameBanana.",
    notACatalog: () => "En esa dirección no hay un catálogo de GummiHub.",
    newerCatalog: () => "Ese catálogo es de una versión más nueva de GummiHub. Actualízalo.",
    catalogForAnotherGame: () => "Ese catálogo es para otro juego.",
    badCatalog: () => "Ese catálogo tiene un error y no se ha usado. Avisa a quien lo publica.",
    pageNotOpened: () => "No se ha podido abrir el navegador.",
    altered: () =>
      "Lo recibido no es el archivo publicado, así que se ha borrado. Puede que lo hayan cambiado: busca novedades y vuelve a descargarlo.",
    notAFile: () => "En lugar del archivo ha llegado una página web. Descárgalo desde su página.",
    disk: () => "No se ha podido escribir en el disco de la biblioteca.",
    lost: () => "El archivo descargado ya no está en su sitio. Descárgalo otra vez.",
    offline: () => "No hay conexión con el servidor. Comprueba la tuya e inténtalo de nuevo.",
    timedOut: () => "El servidor no responde. Inténtalo más tarde.",
    gone: () => "Ya no está publicado ahí.",
    refused: () => "El servidor no permite descargarlo. Prueba desde su página.",
    serverProblem: () => "El servidor tiene un problema. Inténtalo más tarde.",
    limited: () =>
      "El servidor ha recibido demasiadas peticiones desde tu conexión. En GitHub son 60 por hora: inténtalo más tarde.",
    forbiddenAddress: () =>
      "Ese enlace lleva a una dirección no segura o de tu propia red, y GummiHub no la abre.",
    unexpectedAnswer: () => "El servidor ha respondido algo que no se entiende.",
    stopped: () => "Se ha detenido.",
    other: () => "No se ha podido completar el cambio.",
  },
};
