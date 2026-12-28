import type { es } from "./es";

const REMIX = "Kingdom Hearts HD 1.5+2.5 ReMIX";
const PROLOGUE = "Kingdom Hearts HD 2.8 Final Chapter Prologue";

/** The games that OpenKH loads only change their name and their collection. */
const inCollection = (game: string, collection = REMIX) => ({
  files: "ZIP or Lua",
  consentLoader:
    "To work in the game it needs two programs: Panacea, from OpenKH, and LuaBackend. If you do not have them, you can download them from the page of the profile.",
  loaderComing: "What is missing is being downloaded. It will turn on by itself.",
  bringLoader: "Download what is missing",
  bringLoaderNote:
    "They are programs by other people that run inside the game: Panacea, from OpenKH (81 MB), which loads the mods, and LuaBackend (0.4 MB), only if you use scripts. GummiHub downloads them from their official GitHub pages and checks that they are the exact files.",
  loaderNote: `GummiHub has not been tested yet with the current version of ${game} on Steam. If the game closes when it opens, turn it off.`,
  needsLoader: (name: string) =>
    `${name} needs a program that loads the mods in the game, and it is not turned on.`,
  launchNote: `Steam sells this game inside "${collection}". GummiHub opens ${game} directly, without going through the menu of the collection. The games of the collection share a folder, so playing one takes out the mods of the others. Your libraries do not change.`,
});

export const en: typeof es = {
  views: {
    home: "Home",
    profiles: "My profiles",
    profile: "Profile",
    explore: "Explore",
    community: "Community",
    downloads: "Downloads",
    create: "Make mods",
    settings: "Settings",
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
  importMods: (files) => `From ${files} files…`,
  importTitle: (files) => `Choose one or more mods in ${files}`,
  modsEmpty: (files) =>
    `Import a mod in ${files}, or the folder of one already extracted. GummiHub keeps its own copy and does not touch the game until you press "Play".`,
  ofGame: {
    "kh3-steam": {
      files: "PAK or ZIP",
      consentLoader:
        "UE4SS, the program that starts these mods in the game, will be downloaded too. It comes from its official GitHub page and GummiHub checks that it is the exact file.",
      loaderComing: "UE4SS is being downloaded. It will turn on by itself.",
      bringLoader: "Download UE4SS",
      bringLoaderNote: "",
      loaderNote:
        "Nobody has confirmed that UE4SS works with the current version of Kingdom Hearts III on Steam. If the game closes when it opens or when loading a saved game, turn it off.",
      needsLoader: (name) =>
        `${name} needs UE4SS, the program that starts the mods with code, and it is not turned on.`,
      launchNote: "",
    },
    "kh1-steam": inCollection("Kingdom Hearts"),
    "recom-steam": inCollection("Re:Chain of Memories"),
    "kh2-steam": inCollection("Kingdom Hearts II"),
    "bbs-steam": inCollection("Birth by Sleep"),
    "kh3d-steam": inCollection("Dream Drop Distance", PROLOGUE),
    "kh02-steam": {
      files: "PAK or ZIP",
      consentLoader: "",
      loaderComing: "",
      bringLoader: "",
      bringLoaderNote: "",
      loaderNote: "",
      needsLoader: (name) => `${name} has code, and this game does not support it.`,
      launchNote: `Steam sells this game inside "${PROLOGUE}". GummiHub opens it directly, without going through the menu of the collection. It shares a folder with Dream Drop Distance, so playing one takes out the mods of the other. Your libraries do not change.`,
    },
  },
  mods: "Mods",
  gameSettings: "Game settings",
  openGameFolder: "Open the game folder",
  openFolder: "Open the folder",
  goBack: "Back",
  goForward: "Forward",
  window: {
    minimize: "Minimise",
    maximize: "Maximise",
    restore: "Restore size",
    close: "Close GummiHub",
  },
  searchAll: "Search mods, profiles and sections",
  yourMods: "Your mods",
  on: "On",
  off: "Off",
  noResults: "There is nothing with those words.",
  resultCount: (count) => (count === 1 ? "1 result" : `${String(count)} results`),
  noticesCount: (count) => (count === 0 ? "Notices: none" : `Notices: ${String(count)}`),
  noNotices: "Nothing is pending",
  notice: {
    consent: (name) => `Review the code of ${name}`,
    missing: (profile, count) =>
      count === 1 ? `"${profile}" lacks a file` : `"${profile}" lacks ${String(count)} files`,
    conflict: (name) => `Choose which version of "${name}" to keep`,
    updates: (count) =>
      count === 1 ? "One mod has a new version" : `${String(count)} mods have a new version`,
    failed: (count) => (count === 1 ? "One download failed" : `${String(count)} downloads failed`),
    ready: (count) =>
      count === 1
        ? "One download is waiting for you to add it"
        : `${String(count)} downloads are waiting for you to add them`,
  },
  moreOptions: "More options",
  open: "Open",
  sortBy: "Sort by",
  byName: "By name",
  triesAgain: "It will try again by itself every few seconds.",

  playing: "Playing",
  opening: "Opening…",
  playOptions: "More ways to play",
  lastPlayed: (when) => `Last played: ${when}`,
  solveIt: "Fix it",
  addMods: "Add mods",
  pendingChanges: (count) =>
    count === 0
      ? "Playing will adjust the mods in the game"
      : `Playing will change ${count === 1 ? "one mod" : `${String(count)} mods`} in the game`,
  notStarted: "The game was not opened",
  notChanged: "The mods in the game were not changed",
  launchNotSeenTitle: "The game has not appeared yet",

  modCount: (count) => (count === 0 ? "No mods" : count === 1 ? "1 mod" : `${String(count)} mods`),
  modsOf: (total, on) => {
    const all = total === 0 ? "No mods" : total === 1 ? "1 mod" : `${String(total)} mods`;
    if (on === total) return all;
    if (on === 0) return `${all}, ${total === 1 ? "off" : "none on"}`;
    return `${all}, ${String(on)} on`;
  },
  modsOnCount: (count) =>
    count === 0 ? "No mods on" : count === 1 ? "1 mod on" : `${String(count)} mods on`,
  searchProfile: "Search profile",
  noProfileFound: "No profile has that name.",
  lastUsedFirst: "Last used",
  layout: "How to show them",
  asGrid: "As a grid",
  asList: "As a list",
  missingCount: (count) =>
    count === 1 ? "A file is missing" : `${String(count)} files are missing`,
  newProfile: "New profile",
  importProfile: "Import",
  exportProfile: "Share…",
  changeCover: "Change cover",
  choosePicture: "Use a picture of mine…",
  choosePictureTitle: "Choose a picture",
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
    "khfm-pattern": "Kingdom Hearts pattern",
    "recom-pattern": "Re:Chain of Memories pattern",
    "days-pattern": "358/2 Days pattern",
    "kh2-pattern": "Kingdom Hearts II pattern",
    "bbs-pattern": "Birth by Sleep pattern",
    "recoded-pattern": "Re:coded pattern",
  },
  coversNote:
    "These are the official illustrations on this computer: the ones from Steam and the ones in the menu of the games that you have installed.",
  whereYouAre: "Where you are",
  compare: "Compare",
  noRestorePoints: "There are none yet. The first one is saved when you play with this profile.",
  restoreTitle: (date) => `Go back to ${date}`,

  importFolder: "From a folder…",
  searchInExplore: "Look in Explore",
  searchHere: "Search in this profile",
  updateAll: (count) => `Update all (${String(count)})`,
  columns: {
    active: "On",
    name: "Name",
    version: "Version",
    status: "Status",
    priority: "Priority",
  },
  noVersion: "Not stated",
  modState: {
    current: "Up to date",
    update: "Update",
    review: "Review code",
    fileMissing: "File missing",
    otherGame: "For another game?",
    local: "Imported by you",
  },
  manage: "Details and versions",
  versionsTitle: "Versions you have",
  stillOff: "still off, as it was",
  claimed: "Whoever shared the profile says so.",

  sources: "Sources",
  addSource: "Add a link",
  noSources: "You have not added any yet.",
  otherSites: "Other mod sites",
  otherSitesBody:
    "GummiHub does not download from them. Get the file with your browser and paste the link of the mod above, to import it knowing where it is from.",
  mostDownloaded: "Most downloaded",
  newestFirst: "Newest",
  githubHint: "Name or kind of mod",
  githubResults: (words, count) => {
    const projects = count === 1 ? "1 project" : `${String(count)} projects`;
    return words === "" ? projects : `${projects} with "${words}"`;
  },
  install: "Install",
  seeOptions: "See options",
  downloadsOf: (count) => (count === 1 ? "1 download" : `${count.toLocaleString("en")} downloads`),
  downloadAgain: "Download again",
  notReviewed:
    "GummiHub does not review what other people publish. If a mod has code, it will ask you before using it.",

  pauseAll: "Pause all",
  resumeAll: "Resume all",
  inProgress: (count) => `In progress (${String(count)})`,
  waitingForYou: (count) => `Waiting for you (${String(count)})`,
  completed: "Completed",
  openLibraryFolder: "Open the library",
  addedAt: (size, time) => `${size}, added at ${time}`,
  pace: (size) => `${size} per second`,
  timeLeft: (time) => `${time} left`,
  moreAbout: "Origin and checks",
  goToExplore: "Go to Explore",

  tabs: {
    general: "General",
    game: "Game",
    library: "Library",
    access: "Accessibility",
  },
  look: "Appearance",
  theme: "Theme",
  themes: { dark: "Dark", light: "Light", system: "Same as Windows" },
  startPage: "Start page",
  backdrop: "Background of Home",
  backdrops: {
    steam: "The artwork from Steam",
    plain: "Plain",
    picture: "A picture of mine",
  },
  otherPicture: "Choose another picture…",
  behaviour: "Behaviour",
  minimizeOnPlay: "Minimise when playing",
  checkOnStart: "Look for news when opening",
  checkOnStartNote: "Asks the network whether there are new versions. It downloads nothing.",
  createMods: "Make mods",
  createModsNote: "Shows the tools to make your own mods.",
  networkHeading: "GummiHub network",
  useNetwork: "Use the network",
  networkPrivacy:
    "It brings the reviewed mods, the shared profiles and the community. It is optional and needs no account. When it opens, GummiHub asks for the list of mods withdrawn as harmful, and never says which ones you have. Whoever runs the network sees your internet address, your username and what you publish or keep in the cloud.",
  textSize: "Text size",
  textSizes: { normal: "Normal", large: "Large", larger: "Very large" },
  contrast: "More contrast",
  contrastNote: "Plain backgrounds and stronger borders.",
  lessMotion: "Less motion",
  lessMotionNote: "Removes transitions. Not needed if Windows already has them off.",
  keyboardNote:
    "Everything works with the keyboard: Tab to move on, arrows inside menus and tabs, and Ctrl K to search.",

  navigation: "Sections",

  loading: "Checking the installation…",
  checking: "Checking…",
  checkAgain: "Check again",
  checkedAt: (time) => `Last checked: ${time}`,
  chooseFolder: "Choose folder…",
  chooseFolderTitle: (game) => `Choose the ${game} folder`,
  useAutomatic: "Use automatic detection",
  retry: "Try again",

  fatalTitle: "GummiHub could not finish checking",
  fatalBody: "Checking changes nothing. Try again and, if it keeps happening, restart the app.",
  actionFailed: "The change could not be saved. Your previous settings are untouched.",
  technicalDetail: "Technical detail",

  settingsProblemTitle: "Your settings cannot be read",
  settingsProblemRetry:
    "Default values are in use and changes will not be saved. Another program may have the file open: close it and check again.",
  settingsProblemReplace:
    "Default values are in use and changes will not be saved. You can create a new file. The current one stays in the same folder under another name. If you had moved the mod library, you will have to choose its folder again in Settings.",
  replaceSettings: "Create new settings",

  play: "Play",
  playWithoutMods: "Play without mods",
  launching: "Preparing the game…",
  sessionUnknown: "It is not possible to tell whether the game is already open.",
  launchNotSeen:
    "Steam received the order, but the game has not appeared yet. The first time can take several minutes. Look in Steam: it may be updating or asking something.",
  launchRefused: "The situation changed and the game was not started. This is the current state.",
  playFailed:
    "It could not be completed. If the change to the game files did not finish, GummiHub has undone it or will offer to restore it here.",
  playOutsideSteam:
    "Steam can only open games from its own libraries, and this folder is not in any it knows. Add it in Steam, under Settings > Storage, and check again.",
  playWithoutSteam: "Playing requires Steam, and it was not found on this computer.",
  playBusy: "Another GummiHub window is using this installation. Try again when it finishes.",
  playUnreadable:
    "GummiHub's record of changes in this installation cannot be read. Nothing will be touched and the game will not be started until it can.",

  recoveryTitle: "A change was left halfway",
  recoveryBody:
    "GummiHub closed while it was changing game files. You can go back to how everything was before that change.",
  recover: "Restore",
  recovering: "Restoring…",
  recoveryFailed: "It could not be restored yet. You can try again.",
  recoveryConflicts:
    "Another program changed these files after the interruption. GummiHub has not touched them.",
  recoverKeeping: "Keep them and restore the rest",
  recoveryBlocked: {
    gameActive: "Close the game before restoring.",
    sessionUnknown: "It is not possible to tell whether the game is open. Close it and try again.",
    filesChanging: "Steam is changing game files. Wait until it finishes.",
  },

  state: {
    ready: {
      title: "Ready",
      body: "The game is complete and GummiHub knows this version.",
    },
    unverifiedVersion: {
      title: "Installed, version not verified",
      body: "The main files are in place. GummiHub has not been tested with this version yet, so it will warn you before installing mods.",
    },
    downloading: {
      title: "Steam is still downloading the game",
      body: "The folder already exists, but the game is not complete. Check again when Steam finishes.",
    },
    updatePending: {
      title: "Update pending in Steam",
      body: "The game is installed, but its files are about to change. Start or resume the update in Steam, under Downloads, and check again when it finishes.",
    },
    updateRunning: {
      title: "Steam is updating the game",
      body: "Its files are changing. Wait until it finishes and check again. If it has stopped, resume it in Steam, under Downloads.",
    },
    notFound: {
      title: "The game was not found",
      body: "No available Steam library has it installed. If it is somewhere else, choose its folder.",
    },
    notFoundWithoutSteam: {
      title: "Steam was not found",
      body: "Without Steam the game cannot be located automatically. If it is already on this PC, choose its folder.",
    },
    folderMissing: {
      title: "The chosen folder is not available",
      body: "It may have been moved, or its drive may be disconnected. Connect it and check again, or choose another folder.",
    },
    notTheGame: {
      title: "That folder does not contain the game",
      body: "Choose the game's main folder. In Steam: right-click the game, Manage, Browse local files.",
    },
    unknownToPlatform: {
      title: "Files found, but Steam does not recognise them",
      body: "The game looks complete, but Steam has no record of it there. If the folder is in a Steam library, start the installation there and Steam will reuse the existing files.",
    },
    damaged: {
      title: "The installation is incomplete",
      body: "Steam lists it as installed, but files are missing or damaged. In Steam: Properties, Installed Files, Verify integrity.",
    },
    accessDenied: {
      title: "Windows does not allow reading the installation",
      body: "Your user has no read permission. Review the permissions of this location and check again.",
    },
    unreadable: {
      title: "The installation could not be checked",
      body: "A required file cannot be read or has an unexpected format. Open Steam so it can regenerate it, then check again.",
    },
  },

  downloadSize: (total) => `Total download: ${total}`,
  downloadProgress: (done, total) => `${done} of ${total}`,
  downloadNote: "Steam updates this figure with a delay. The exact progress is in Steam.",
  missingFiles: "Missing or empty files",
  affectedPath: "Affected location",

  details: "What was checked",
  steamClient: "Steam",
  steamMissing: "Not found",
  libraries: "Libraries",
  libraryUnavailable: "not available",
  libraryListProblem: "The library list is damaged. Only the main library was checked.",
  folderNone: "Not located",
  version: "Build",
  versionTarget: (installed, target) => `${installed}, will update to ${target}`,
  versionUnknown: "Unknown",

  unrecognised: "Unrecognised files",
  unrecognisedNone: "None",
  unrecognisedNote:
    "They do not come with the game. They may be mods or loaders installed by other means, and they will work when you play.",
  andMore: (count) => `and ${String(count)} more`,

  locationAutomatic: "GummiHub looks for the game in your Steam libraries.",
  locationManual: "The folder you chose is always used.",
  languageHeading: "Language",
  dataHeading: "Your data",
  dataBody:
    'Everything is kept on this computer, except what you publish or sync on the GummiHub network. In the game folder it creates ".gummihub", to be able to undo its changes, and "~GummiHub", with the PAK mods. If you use UE4SS, also "ue4ss" and "dwmapi.dll", next to the executable. In the games of 1.5+2.5 and in Dream Drop Distance it creates "GummiHub" and, next to the executable, the programs that load the mods. Saved games only change when you restore a copy.',

  activeProfile: "Profile",
  noModsYet: "This profile has no mods yet.",
  addingTo: "Adding mods to",
  backToProfile: "Back to the profile",
  stopAdding: "Stop adding to this profile",
  pendingAdded: (names, size) => `Going into the game: ${names} (${size}).`,
  pendingOtherGames: (games) =>
    `The mods of ${games}, which uses the same folder, will leave the game. They stay in their library.`,
  pendingRemoved: (names) =>
    `Coming out of the game: ${names}. Nothing is deleted from your library.`,
  pendingRearranged: "The order will be adjusted, or a file from your mods put back.",
  installedMods: "Mod files",
  installedModsCount: (count) =>
    count === 0
      ? "None put there by GummiHub"
      : `${String(count)} in the game, put there by GummiHub`,
  removeFromGame: "Take them out of the game",
  applied: "This profile's mods are now in the game.",
  appliedWithoutMods:
    "GummiHub's mods are no longer in the game. Those in your library are still there.",
  cancel: "Cancel",
  appliedKeeping:
    "GummiHub took its mods out, except for the files you chose to leave. Those are still in the game and may load.",
  changeRefused:
    "The mods in the game cannot be changed now. Check again and look in Home to see why.",
  launchPendingTitle: "Steam may still be opening the game",
  launchPendingBody:
    "GummiHub does not change mods while it waits for the game to appear, for up to 15 minutes. If you cancelled it in Steam, you can go on now.",
  launchPendingAccept: "I cancelled it, go on",
  conflictsObstructed:
    "A folder or a link is in the place of a file, and GummiHub will not remove it for you. You can take it away by hand and try again.",
  changeBlocked: {
    gameActive: "The game is open or Steam is opening it. Close it to change mods.",
    sessionUnknown:
      "It is not possible to tell whether the game is open, so the mods were not changed. Close it and try again.",
    filesChanging: "Steam is changing game files. Wait until it finishes.",
  },
  noSpaceInGame: (size) =>
    `There is not enough space on the game's drive. ${size} must be free. Nothing was changed.`,

  unverifiedTitle: "Mods on a version that is not verified",
  unverifiedBody:
    "GummiHub has not been tested with mods on this version of the game yet. Some may not work or may close it, and a mod can affect your saved game. GummiHub copies it before playing with mods. You can go back to the game without mods at any time. You will not be asked again for this version.",
  unverifiedAccept: "Install the mods and continue",
  externalTitle: "There are files GummiHub did not install",
  externalBody:
    "They do not come with the game and will still work even if you play without mods. GummiHub does not touch them. If they are PAK mods, you can bring them into your library from the page of the profile.",
  externalCodeBody:
    "They are files that are not in your profile, and the program that loads the mods may use them when you play. GummiHub does not touch them. If you do not recognise them, delete them from that folder before playing.",
  keptSettings: (count) =>
    count === 1
      ? "A settings file you changed is kept"
      : `${String(count)} settings files you changed are kept`,
  keptSettingsBody:
    'UE4SS and its mods use yours and not the ones in the profile. If you replace them, yours are kept in ".gummihub".',
  keptSettingsReplace: "Use the ones in the profile",
  externalAccept: "Play with them",
  conflictsTitle: "Another program changed files from your mods",
  conflictsBody:
    'Nothing has been touched yet. If you continue with the change, GummiHub will first keep a copy in ".gummihub".',
  conflictsKeepWithMods:
    "If you leave them as they are, they stay in the game and those mods are turned off in this profile.",
  conflictsKeepWithoutMods: "If you leave them as they are, they stay in the game and may load.",
  dismiss: "Got it",
  conflictsKeep: "Leave them as they are",
  conflictsReplace: "Keep a copy and continue",
  conflictKind: {
    changed: "modified",
    obstructed: "replaced by a folder or a link",
    backupMissing: "the copy of the original is missing",
    unknown: "not put there by GummiHub",
  },

  importFolderTitle: "Choose the folder of the extracted mod",
  importResult: {
    new: "added",
    known: "you already had it",
    update: "updated to this version",
    spareLoader: "kept as another version, not used",
    located: "it was the missing one",
  },
  importWaiting: (count) =>
    count === 1
      ? "One has code: you will have to review and accept it before using it."
      : `${String(count)} have code: you will have to review and accept them before using them.`,
  importVariants: (count) =>
    `${String(count)} ${count === 1 ? "stays" : "stay"} off because they change the same files as others in the same download. Turn on the one you prefer.`,
  importUnreviewed:
    "You brought them in and nobody from the network has reviewed them. Use them only if you trust where they come from.",
  modUnreviewed: "Nobody from the network has reviewed this version.",
  importSpareLoader:
    "One of the mods brought its own UE4SS. The one you had is still in use. If the mod does not work, you can choose the other in the versions of UE4SS.",
  modKind: {
    code: "Has code",
    loader: "Loader",
    loaderSettings: "Loader settings",
    scriptLoader: "Script loader",
  },
  consentTitle: "This mod runs code on your PC",
  consentBody:
    "It can do the same as any program you open: read or delete your files and connect to the internet. GummiHub cannot know whether it is safe. Turn it on only if you trust who made it and the page you downloaded it from.",
  consentFriends:
    "When you play with it, GummiHub tells your GummiNet friends which Steam account is yours, so that you can invite each other, and gives the mod their names and accounts. It does not give it your session.",
  consentOrigin: (file, date) => `From ${file}, imported on ${date}`,
  consentFiles: (count) =>
    `See the ${count === 1 ? "file that runs" : `${String(count)} files that run`}`,
  consentAccept: "I trust it, turn it on",
  consentRefuse: "Leave it off",
  consentRequired: (mods) =>
    `Before playing you have to review the code of ${mods} in your profile. Nothing was changed.`,
  librariesNote:
    "It has a DLL made for a specific version of UE4SS. GummiHub cannot check whether it is the one you use.",
  otherLoader:
    "It has a DLL and came with a UE4SS that is not the one you use. If it fails, choose that version in UE4SS.",
  problemsTitle: "These mods cannot work together",
  loaderMissingTitle: "Something is missing for these mods to work",
  problem: {
    requires: (name, other, range) =>
      `${name} needs ${other} (version ${range}), which is not turned on.`,
    requiresOther: (name, other, range, found) =>
      `${name} needs ${other} in version ${range}, and you use ${found}.`,
    incompatible: (name, other) =>
      `According to its author, ${name} is not compatible with ${other}. Turn one of them off.`,
    samePlace: (name, other) =>
      `${name} and ${other} have a different code file in the same place. Turn one of them off.`,
    cycle: (names) =>
      `They need each other and none can start first: ${names}. It is a mistake by their authors.`,
  },
  savesNotCopiedTitle: "Your saved games could not be copied",
  savesNotCopiedBody:
    "GummiHub copies them before playing with mods, in case one breaks them. If you go on, there will be no copy of their current state.",
  savesNotCopiedAccept: "Play without a copy",

  savesHeading: "Saved games",
  savesBody:
    "GummiHub copies your saved games before playing with mods, if they have changed, and keeps the last 10 automatic copies. The ones you make are never deleted on their own. A mod can leave a saved game that does not open without it.",
  savesNone: "There are no saved games of the Steam version on this PC yet.",
  savesLoading: "Looking for saved games…",
  copyNow: "Copy now",
  copyDone: "Copy made and checked.",
  copySame: "Not needed: the last copy already has these same saved games.",
  copyReason: {
    manual: "Made by you",
    beforePlaying: "Before playing with mods",
    beforeRestoring: "Before restoring another",
  },
  copyAccount: (account) => `Steam account ${account}`,
  copyOtherAccount: "It belongs to a Steam account that has not played on this PC.",
  restoreCopy: "Restore…",
  restoreCopyTitle: "What would change",
  restoreNothing: "Your current saved games are already the same as in this copy.",
  restoreOlder: "You are about to replace a more recent saved game.",
  effect: {
    replace: (file, saved, current) =>
      `${file}: the one from ${saved} comes back in place of the one from ${current}`,
    bring: (file, saved) => `${file}: the one from ${saved} comes back`,
    stay: (file) => `${file}: stays as it is, it is not in the copy`,
  },
  restoreCopyBody:
    "The current ones are copied first. Close the game. If Steam later asks which saved game to use, choose the one on this PC.",
  restoreCopyConfirm: "Restore this copy",
  restored: "Saved games restored. The previous ones are in the most recent copy.",
  removeCopy: "Delete",
  removeCopyBody: "This cannot be undone. Your current saved games do not change.",
  removeCopyConfirm: "Delete the copy",
  importFailed: (file) => `${file} was not imported`,
  adoptTitle: "Mods installed by hand",
  adoptBody:
    "These files are in the game, but GummiHub did not put them there. You can copy them to your library to turn them on and off from here. From then on they will depend on the profile you use.",
  adopt: "Bring into the library",
  search: "Search",
  show: "Show",
  filters: { all: "All mods", on: "On", off: "Off", overlapping: "With files in common" },
  nothingFound: "No mod matches the search.",
  orderNote:
    "If two mods change the same file, the one higher up gets priority. Those with code start in that order, unless one needs another, and those with DLLs always before the rest. There are incompatibilities GummiHub cannot detect.",
  modSummary: (files, size) => `${String(files)} ${files === 1 ? "file" : "files"}, ${size}`,
  moveUp: (name) => `Give ${name} more priority`,
  moveDown: (name) => `Give ${name} less priority`,
  overlapWins: (count, other) =>
    `Has priority over ${other} in ${String(count)} ${count === 1 ? "file" : "files"}`,
  overlapCombined: (count, other) =>
    `Combined with ${other} in ${String(count)} ${count === 1 ? "file" : "files"}. If both change the same thing, the one higher up counts`,
  cannotMix: (name) =>
    `The changes of ${name} could not be combined with the files of the game. Nothing was changed. Turn it off to play.`,
  overlapLoses: (count, other) =>
    `${other} has priority in ${String(count)} ${count === 1 ? "file" : "files"}`,
  versionMissing:
    "Its file is missing from the library. Import it again, choose another version or turn it off to be able to play.",
  otherGame: "It has nothing in the folder of this game. It may be for a different one.",
  importedOn: (date) => `imported on ${date}`,
  removeVersion: "Delete version",
  updateMod: "Update…",
  updateTitle: (name) => `Choose the new file for ${name}`,
  rename: "Rename",
  modName: "Mod name",
  uninstall: "Uninstall",
  uninstallBody:
    "It will only be taken out of this profile, with the versions that it has here. The other profiles keep theirs. It will leave the game the next time you play.",
  save: "Save",
  actionOn: (action, name) => `${action}: ${name}`,

  profilesBody:
    'Each profile has its own mods, with their order and their exact version. What you install in one does not appear in the others. Switching profile does not touch the game until you press "Play".',
  profileName: "Profile name",
  create: "Create",
  active: "In use",
  profileEmpty: "No mods turned on",
  duplicate: "Duplicate",
  copyName: (name) => `${name.slice(0, 50)} (copy)`,
  remove: "Delete",
  removeProfile: "Delete profile",
  removeProfileBody: "Its mods will be deleted too. The other profiles keep theirs.",

  profileIncomplete: (count) =>
    count === 1
      ? "This profile lacks the file of one mod, so it cannot be played yet."
      : `This profile lacks the files of ${String(count)} mods, so it cannot be played yet.`,
  exportTitle: "Save the profile to share it",
  exported: (file) =>
    `Saved to ${file}. It has the exact list of mods and their order, not the mods: whoever gets it needs the same files.`,
  importProfileTitle: "Choose a shared profile",
  packTitle: (name) => `Import "${name}"`,
  packEmpty: "It has no mods.",
  packMissing: "Missing",
  packAvailable: "You have it",
  packMissingNote:
    "You can create the profile now and add the missing files later. GummiHub will only accept exactly those.",
  packFromNetwork: (count, size) =>
    count === 1
      ? `1 is missing and is in the network (${size}): GummiHub will download it when the profile is created.`
      : `${String(count)} are missing and are in the network (${size}): GummiHub will download them when the profile is created.`,
  downloadFromNetwork: (count, size) =>
    count === 1
      ? `Download the one in the network (${size})`
      : `Download the ${String(count)} in the network (${size})`,
  packOtherBuild:
    "It was exported from another version of the game. Some mods may not work the same in yours.",
  packExisting: (name) => `Your profile "${name}" comes from here`,
  packUpdateBody: "Its current state is saved when you update it, so you can go back.",
  packUpdate: (name) => `Update "${name}"`,
  packCreateApart: "Or create a separate one",
  createProfile: "Create profile",
  missingTitle: "Files are missing from your library",
  missingBody:
    "Get them where they were published and select them here. They must be exactly the same: another version will not do.",
  locate: "Select files…",
  locateTitle: "Select the missing files",
  locateFolder: "Select folder…",
  goOnWithout: "Go on without them",
  checkFiles: "Check files",
  filesIntact: "All its files are in the library and have not changed.",
  compareWith: "Compare with",
  choose: "Choose a profile",
  comparing: "Comparing…",
  noDifferences: "They are the same: the same files in the same order.",
  onlyIn: (name) => `Only in "${name}"`,
  turnedOff: "Will be turned off",
  turnedOn: "Will be turned on",
  changedFile: "With another version",
  sameNameOtherContent: (file) => `${file} (same name, different content)`,
  fileChange: (before, after) => `from ${before} to ${after}`,
  otherOrder: "The priority changes",
  orderIn: (name, mods) => `${name}: ${mods}`,
  now: "Now",
  afterwards: "Afterwards",
  restorePointsBody:
    "One is saved each time you play with the profile and before it is replaced. The last 10 are kept.",
  pointApplied: (date) => `Installed in the game on ${date}`,
  pointReplaced: (date) => `Before changing it on ${date}`,
  restore: "Go back to this state",
  forgetPoint: "Forget",
  restoreBody:
    'It does not touch the game until you press "Play". The current state is also saved.',
  restoreConfirm: "Restore",
  close: "Close",
  readingFiles: "Opening and checking files…",
  restorePointsTitle: "Previous states",
  uninstallSaved:
    "A restore point of this profile uses it. If you go back to it, you will have to download it again.",

  exploreBody:
    "Kingdom Hearts III mods in the sources you add. GummiHub only connects when you ask it to here, and it does not review whether what others publish is safe.",
  exploreEmpty:
    "You have not added any source yet. Search GitHub, paste the link of a project or a catalogue, or open one of the mod sites.",
  pasteLink: "Link to GitHub, to a catalogue or to the page of a mod",
  addLink: "Add",
  connecting: "Connecting…",
  checkSources: "Check for news",
  sourcesChecked:
    "Checked. If one of your mods has a new version, you will see it in your profile.",
  sourceAdded: (name) => `${name} is now one of your sources.`,
  sourceFailed: (name) => `${name} could not be checked`,
  pageTitle: (provider) => `It is a page of ${provider}`,
  pageBody:
    "GummiHub does not download from there for you. Open the page, download the file with your browser and then import it here: where it came from will be noted.",
  openPage: "Open page",
  seeSheet: "See its sheet",
  theNetwork: "The network",
  fromSources: "From your sources",
  networkOff:
    "The GummiHub network is turned off on this computer. Your mods and profiles work the same without it.",
  turnNetworkOn: "Turn the network on",
  onlyTheTeam:
    "Only the review team sees this, to bring mods to the network. Nobody has reviewed what is here.",
  importDownloaded: "Import what you downloaded…",
  browse: (provider) => `See mods on ${provider}`,
  provider: {
    gumminet: "GummiHub network",
    github: "GitHub",
    catalog: "Catalogue",
    nexusmods: "Nexus Mods",
    gamebanana: "GameBanana",
  },
  from: (provider, project, release) =>
    `${provider}: ${project}${release === null ? "" : `, version ${release}`}.`,
  searchMods: "Search by name, author or version",
  searchGithub: "Search GitHub",
  githubResultsBody:
    "These projects mention Kingdom Hearts III. Not all of them are mods or have downloads.",
  githubNothing: "None mentions Kingdom Hearts III with those words.",
  seeDownloads: "See its downloads",
  category: "Category",
  anyCategory: "All categories",
  source: "Source",
  anySource: "All sources",
  onlyTested: "Only those tested on my version of the game, according to their authors",
  by: (author) => `By ${author}`,
  preview: "Preview",
  testedOnYours: "Its author has tested it on your version of the game.",
  testedOnOthers: (build) => `Its author has tested it on another build of the game (${build}).`,
  versionOf: (name) => `It will be added as another version of ${name}`,
  download: "Download",
  otherReleases: (count) => (count === 1 ? "Another version" : `Another ${String(count)} versions`),
  onlyOnItsPage: "It can only be downloaded from its page.",
  showMore: "Show more",
  removeSource: "Remove",
  checkedOn: (date) => `Checked on ${date}`,

  downloadsBody:
    'What is downloaded is checked and enters your library. The game does not change until you press "Play", and if something fails, your profile stays as it was.',
  downloadsEmpty: "There are no downloads. Look for mods in Explore.",
  downloadStage: {
    waiting: "Waiting",
    downloading: "Downloading",
    checking: "Checking",
    paused: "Paused",
    failed: "It could not be downloaded",
    ready: "Downloaded",
  },
  receivedKept: "What arrived is kept to go on from there, if the server allows it.",
  pause: "Pause",
  resume: "Go on",
  addTo: (profile) => `Add to "${profile}"`,
  complete: "Add",
  discard: "Discard",
  profileGone: "The profile that you asked for it for no longer exists.",
  hashMatched:
    "It is exactly the published file: its SHA-256 matches. That does not say if it is safe.",
  hashWillBeChecked: "At the end it will be checked with the published SHA-256.",
  hashMissing: "There is no published SHA-256 to check it with. Only its size is checked.",
  newVersion: (tag) => `There is a new version: ${tag}`,
  chooseFile: "Choose the file",
  downloadUpdate: "Download and update",
  goToDownloads: "See in Downloads",
  missingOriginNote:
    "Where they are is according to whoever shared the profile. What is downloaded will only be used if it is exactly the missing file.",

  libraryHeading: "Mod library",
  libraryBody:
    "Your mods are kept here, outside the game. You can move it to another drive or use one you already have.",
  moveLibrary: "Change folder…",
  moveLibraryTitle: "Choose where to keep your mods",
  findLibrary: "Find my library…",
  startLibrary: "Start an empty one…",
  startLibraryNote:
    'If you start an empty library, the mods GummiHub has in the game now will be taken out the next time you press "Play".',
  libraryMoved: {
    moved: "Your library is now in this folder.",
    adopted:
      "That folder already had a library, which is the one in use now. If there was another, it is still in its place.",
    started: "You started an empty library. The previous one was not deleted.",
  },

  forge: {
    steps: {
      label: "Steps",
      description: "Information",
      files: "Files",
      package: "Package",
    },
    filesBody:
      "Put the files of the mod in the project folder and check again. GummiForge looks for errors and tells you how to solve them.",
    noContents: "There is nothing to pack yet.",
    conflictsNote: "Compares the mod with those that are on in your profile.",
    rehearseNote: "Installs and removes it in a temporary folder, without touching the game.",
    addNote: "Imports it into your library to try it in the game.",
    buildNote: "Creates the ZIP that other people can import.",
    intro:
      'For people who make mods. A project is a folder with your files and the description of the mod. GummiForge finds errors and creates the package that others can import. You can also use it from the terminal with "gummiforge", and the result is the same.',
    newProject: "New project",
    openProject: "Open project…",
    openTitle: "Choose the folder of the project",
    createTitle: "Choose where to create the folder of the project",
    template: "What you want to do",
    templates: {
      content: {
        title: "Change files of the game",
        body: "Models, textures, sounds or texts already prepared with Unreal. GummiForge makes the PAK.",
      },
      lua: { title: "A Lua script", body: "It runs with UE4SS. Comes with a working example." },
      cpp: {
        title: "A C++ library",
        body: "It runs with UE4SS. You compile it with its tools.",
      },
    },
    create: "Choose where to create it…",
    createNote: "A new folder is created with the id of the mod. Nothing else is touched.",
    working: "Working…",
    unnamed: "Mod without a name",
    showFolder: "Open the folder",
    review: "Review",
    noErrors:
      "There are no errors. GummiForge cannot know whether it works in the game: try it before publishing it.",
    hasErrors: "There are errors to solve before creating the package.",
    severity: { error: "Error", warning: "Warning", note: "Note" },
    unsaved:
      "The description has unsaved changes. Save or discard them before opening another project.",
    saveFirst: "Save the changes to the description first.",
    solveFirst: "Available when there are no errors.",
    build: "Create package…",
    buildTitle: "Save the package to publish it",
    rehearse: "Simulate installation",
    conflicts: "Look for conflicts",
    add: "Add to my library",
    built: "Package created",
    builtNote:
      "The same files always give the same package. With this code others can check that they have yours. It does not prove who made it or that it is safe.",
    rehearsed: "The simulation went well",
    rehearsedNote:
      "It was installed in a temporary folder and removed without leaving anything. The game was not touched. This is where it would go:",
    noConflicts:
      "It shares no files with the mods that are on in your profile and is not incompatible with any. They may still affect the same things in the game.",
    conflictsTitle: "With the mods that are on in your profile",
    overlap: (count: number, other: string) =>
      count === 1
        ? `It changes a file that ${other} also changes:`
        : `It changes ${String(count)} files that ${other} also changes:`,
    overlapNote:
      "They can be used together, but the game will only use the ones of whichever is higher in your profile.",
    contents: "Contents of the package",
    packed: (count: number, size: string) =>
      `made with ${String(count)} ${count === 1 ? "file" : "files"}, ${size}`,
    description: "Description",
    id: "Id",
    idExample: "author.golden-sword",
    idNote:
      "The id tells your mod apart from the others: do not change it after publishing it. Raise the version each time you publish.",
    version: "Version",
    requires: "Mods it needs",
    range: "Versions",
    addRequired: "Add mod",
    incompatible: "Mods it does not work with (ids separated by commas)",
    discard: "Discard changes",
    saveDescription: "Save description",
  },

  recalled: {
    removeBody:
      "It will be taken out of all your profiles and its file will be deleted. It will leave the game the next time you play.",
    title: "A mod in your library was withdrawn for being harmful",
    severalTitle: "Several mods in your library were withdrawn for being harmful",
    body: "The community recommends not using it any more. GummiHub does not remove anything by itself.",
    reason: (name, reason) => `${name}: ${reason}`,
    see: "See the mod",
    remove: "Uninstall it",
  },
  about: {
    title: "About GummiHub",
    version: (version) => `Version ${version}, in testing.`,
    fanMade: "A fan project, not related to Square Enix or Disney. GPL-3.0 licence.",
    newVersion: (version) => `There is a new version of GummiHub: ${version}`,
    newVersionNote: "It is installed over this one. Your mods, profiles and settings are kept.",
    pages: {
      download: "See the download",
      rules: "Rules of the network",
      privacy: "Privacy",
      source: "Source code",
      licences: "Third-party licences",
    },
  },
  net: {
    signIn: "Sign in",
    tabs: {
      packs: "Discover",
      captures: "Captures",
      challenges: "Challenges",
      people: "People",
      account: "My account",
      cloud: "Cloud",
      news: "Notifications",
      review: "Review",
    },

    search: "Search by title, author or mod",
    whose: "From whom",
    everyone: "From everyone",
    ofFollowed: "From people I follow",
    myFavourites: "My favourites",
    bestRated: "Best rated",
    mostUsed: "Most used",
    onlyMyVersion: "Only those made with my version of the game",
    nothingFound: "Nothing matches.",
    noPacks:
      'No profiles have been published yet. To share one of yours, open its menu in My profiles and choose "Publish to the community".',
    noMods: "No mods have been published yet.",
    modsNote:
      "Each file is published with the permission of its author and after the review team has scanned and tried it. That lowers the risk, but does not guarantee that it is safe.",
    linkNote:
      "The review team has checked the link, not the file. It is downloaded from its page, outside GummiHub.",
    update: "Update",
    inNetwork: "It is in the network, so it is downloaded by itself.",
    needsByHand: (names) =>
      `It also needs ${names}, which is not downloaded from the network. See its sheet.`,
    needsOn: (names) => `It needs ${names}. You have it, but it is not on in this profile.`,
    noCaptures: "There are no captures yet.",
    packsNote:
      "A shared profile only says which mods it has and in which order. Being approved does not guarantee that its mods are safe or that they work.",
    haveCode: "Open with a code",
    codeNote: "Write the code that you were given",
    inProfiles: (count) => (count === 1 ? "In 1 profile" : `In ${String(count)} profiles`),
    installed: "Installed",
    installNote: "It will only be installed in the profile that you choose.",
    createAndInstall: "Create and install",
    openCode: "Open",

    publication: "Publication",
    pack: "Profile",
    capture: "Capture",
    mod: "Mod",
    modVersion: "Version of the mod",
    authors: "Authors",
    permission: "Permission",
    permissions: {
      own: "Whoever publishes it made it",
      granted: "Its author allows sharing it",
      linkOnly: "Only its page is linked, without copying the file",
    },
    page: "Page",
    openPage: "Open page",
    needs: "Needs",
    file: "File",
    contains: "Contains",
    notForThisGame: "Nothing in it seems to change this game.",
    codeInside: (count) =>
      count === 1
        ? "It has 1 file with code, which the game would run with your permissions."
        : `It has ${String(count)} files with code, which the game would run with your permissions.`,
    noCode: "It has no code.",
    signs: "Worth reading",
    signsNote:
      "What its scripts use to reach outside the game, such as opening files. Many good mods use it: see what for.",
    sign: (path, line, text) => `${path}, line ${String(line)}: ${text}`,
    compiled: "compiled code, which cannot be read",
    ignored: "Not installed",
    pictureGone: "This picture could not be loaded.",
    pictureOf: (number, title) => `Picture ${String(number)} of ${title}`,
    ratingOf: (mean, count) =>
      `${mean} out of 5 stars, from ${String(count)} ${count === 1 ? "rating" : "ratings"}`,
    usersOf: (count) => (count === 1 ? "Used by 1 person" : `Used by ${String(count)} people`),
    noOrigin:
      "Where it is downloaded from is not known. Whoever does not have it will have to find it.",
    byHand: "It is downloaded by hand from that page",
    onlyWithCode: "Only found with its code",
    forChallenge: (title) => `For the challenge "${title}"`,
    bringIn: "See and import",
    copyCode: (code) => `Copy code ${code}`,
    codeCopied: (code) => `Code ${code} copied`,
    addFavourite: "Add to favourites",
    isFavourite: "In favourites",
    iUseIt: "I use it",
    useNote: "Counts towards the number of people who use it. It is only known if you say so.",
    yourRating: "Your rating",
    stars: (count) => (count === 1 ? "1 star" : `${String(count)} stars`),
    takeBack: "Remove my rating",
    madeWith: (build) => `Made with version ${build} of the game.`,
    versions: (count) => (count === 1 ? "1 version" : `${String(count)} versions`),
    version: (number) => `Version ${String(number)}`,
    state: {
      uploading: "Not fully sent",
      pending: "Under review",
      approved: "Published",
      rejected: "Rejected",
      withdrawn: "Withdrawn",
    },
    reasonWas: (reason) => `Reason: ${reason}`,
    changes: (notes) => `Changes: ${notes}`,
    withdrawAll: "Withdraw publication",
    withdrawVersion: "Withdraw this version",
    withdrawNote:
      "It will no longer be seen or imported. Whoever already imported it keeps their profile. It cannot be undone.",
    withdrawn: "Withdrawn",
    noteOptional: "Note (optional)",
    reasonShown: "Reason, which the other person will see",

    urgent: "Withdraw as harmful",
    urgentNote:
      "It is withdrawn and GummiHub will also warn whoever has it in their library. Everyone will see the reason.",
    urgentDone: "Withdrawn. Whoever has it will be warned.",

    comments: "Comments",
    yourComment: "Your comment",
    comment: "Comment",
    noComments: "There are no comments yet.",
    signInToTakePart: "Sign in to comment, rate or keep favourites.",
    commentOf: (name) => `comment by ${name}`,
    removeComment: "Remove comment",

    report: "Report",
    whatHappens: "What is wrong?",
    reasons: {
      rights: "It uses someone else's work without permission",
      harmful: "It can harm the PC or deceive",
      abuse: "Harassment, hate or unsuitable content",
      personal: "It shows personal data",
      other: "Something else",
    },
    moreDetail: "Tell more about it (optional)",
    reportNote:
      "The review team of this community will read it. The person reported will not know who sent it.",
    sendReport: "Send report",
    reported: "Report sent",

    peopleNote: "Only those who chose to have a public profile appear.",
    searchPeople: "Search by name or username",
    searchAction: "Search",
    nobody: "Nobody was found.",
    roles: { member: "Member", reviewer: "Review", admin: "Administration" },
    role: "Role",
    suspendedFor: (reason) => `Suspended account. Reason: ${reason}`,
    memberSince: (date) => `Since ${date}`,
    followers: (count) => (count === 1 ? "1 follower" : `${String(count)} followers`),
    challengesDone: (count) => (count === 1 ? "1 challenge" : `${String(count)} challenges`),
    privatePage: "Their profile is private. Only what they published is seen.",
    published: "Publications",
    nothingPublished: "Nothing published yet.",
    favourites: "Favourites",
    follow: "Follow",
    unfollow: "Unfollow",
    acceptFriend: "Accept friendship",
    friendship: {
      none: "Ask for friendship",
      asked: "Cancel request",
      asking: "Decline friendship",
      friends: "End friendship",
    },
    block: "Block",
    unblock: "Unblock",
    blockNote: "They can no longer follow you, comment on yours or ask for friendship.",
    suspend: "Suspend account",
    suspendNote: "They will not be able to sign in and all of theirs is hidden. It can be undone.",
    suspendedDone: "Account suspended",
    restore: "Lift suspension",

    trust: "Allow sending mods with code",
    distrust: "Stop allowing mods with code",
    trustNote: "Their mods with code will also always be reviewed.",

    noNews: "There are no notifications.",
    isNew: "New",
    news: {
      approved: (_who, title) => `"${title}" has been approved.`,
      rejected: (_who, title, text) => `"${title}" was not approved. Reason: ${text}`,
      withdrawn: (_who, title, text) => `"${title}" has been withdrawn. Reason: ${text}`,
      noLongerAvailable: (_who, title) =>
        `"${title}", which you use or have in favourites, is no longer available.`,
      published: (who, title) => `${who} published "${title}".`,
      commented: (who, title) => `${who} commented on "${title}".`,
      commentRemoved: (_who, title, text) =>
        `A comment of yours on "${title}" was removed. Reason: ${text}`,
      followed: (who) => `${who} follows you.`,
      friendAsked: (who) => `${who} asks for your friendship.`,
      friendAccepted: (who) => `${who} accepted your friendship.`,
      reportUpheld: (_who, _title, text) =>
        `Your report was right and has been acted on. ${text}`.trim(),
      reportDismissed: (_who, _title, text) =>
        `Your report was reviewed and no problem was found. ${text}`.trim(),
    },

    challengesNote:
      "Dares that the community proposes and that are shown with a capture. GummiHub does not look inside the game or check the result.",
    noChallenges: "There are no challenges now.",
    openUntil: (date) => `Open until ${date}`,
    endedOn: (date) => `Ended on ${date}`,
    takenPart: "You took part",
    takePart: "Take part",
    seeCaptures: (count) => (count === 1 ? "See 1 capture" : `See ${String(count)} captures`),
    closeChallenge: "End now",
    newChallenge: "Propose a challenge",
    title: "Title",
    whatToDo: "What it is about",
    days: "Days it will be open",

    reviewNote:
      "What is seen in this community is decided here. Only administrators can approve something of their own, and every decision is recorded.",
    waiting: "Waiting for review",
    lockedNote:
      "Your account can review, but first it needs two-step verification. Turn it on in My account or, if you already have it, sign out and back in.",
    fileOnServer: "What the server saw",
    fetchFile: "Download and scan",
    fetching: "Downloading and scanning…",
    fetchNote:
      "It is kept in a separate folder, without touching your library or the game, and the antivirus of Windows scans it.",
    scan: {
      nothingFound: "The antivirus of Windows found nothing. That does not prove that it is safe.",
      threat: "The antivirus of Windows found a threat. Do not open it, and reject it.",
      unavailable:
        "The antivirus of Windows could not scan it: you may use another one. Open the folder and scan it with yours.",
    },
    differs:
      "This computer does not see the same inside as the server. Do not approve it without knowing why.",
    addToTry: "Add to this profile to try it",
    addedToTry: "Added to the profile in use.",
    refusedBefore: "This same file was already rejected or withdrawn before.",
    ownWarning:
      "It is yours. You can approve it because you run the community, and it will be recorded.",
    checks: {
      scanned: "I have scanned it with an antivirus",
      tried: "I have tried it in the game",
      permission: "I have checked the authors and the permission",
      page: "I have opened the page and it is the one of that mod",
    },
    checksTitle: "Before approving",
    recalls: "Withdrawn as harmful",
    noRecalls: "There are none.",
    recallsNote:
      "GummiHub warns whoever has them. Only remove the warning if it turned out not to be harmful.",
    endRecall: "Remove the warning",
    endedRecall: "Warning removed",
    nothingWaiting: "Nothing is waiting.",
    notYourOwn: "It is yours, so someone else has to review it.",
    approve: "Approve",
    approvedDone: "Approved",
    reject: "Reject",
    rejectedDone: "Rejected",
    reports: "Reports",
    noReports: "There are no reports.",
    reportOf: {
      publication: "About a publication",
      comment: "About a comment",
      person: "About a person",
    },
    writtenBy: "Content of",
    reportedBy: "Reported by",
    reportHelp:
      "This only closes the report. If something has to be withdrawn or someone suspended, do it first from their page.",
    openPublication: "Open publication",
    uphold: "Agree",
    dismissReport: "Dismiss",
    resolved: "Report closed",
    record: "Record",
    when: "When",
    who: "Who",
    what: "What",
    why: "Note",
    actions: {
      approve: "Approved",
      approveOwn: "Approved something of their own",
      recall: "Withdrew as harmful",
      endRecall: "Removed the warning about",
      trust: "Allowed mods with code from",
      distrust: "No longer allows code from",
      addSecond: "Turned on two-step verification of",
      removeSecond: "Removed two-step verification of",
      reject: "Rejected",
      withdraw: "Withdrew",
      removeComment: "Removed the comment",
      suspend: "Suspended",
      restore: "Lifted the suspension of",
      setRole: "Changed the role of",
      createChallenge: "Proposed the challenge",
      closeChallenge: "Ended the challenge",
      upholdReport: "Agreed with the report",
      dismissReport: "Dismissed the report",
    },

    sendMod: "Send a mod",
    newVersion: "Send another version",
    sendModNote:
      "Only send mods that are yours or whose author allows sharing them. A file goes through an automatic check and then a person reviews it. Until then nobody else can see it or download it.",
    nextModVersion: (title) =>
      `It will be another version of "${title}", and it goes through the same review.`,
    canShare: "Can you share the file?",
    permissionChoice: {
      own: "Yes, the mod is mine",
      granted: "Yes, its author allows it",
      linkOnly: "No, or I do not know: only publish the link to its page",
    },
    whereAllowed: "Where is it allowed?",
    whereAllowedNote: "Copy the licence or the address where it says so.",
    chooseFile: "Choose file",
    chooseAnother: "Choose another file",
    chooseFileTitle: "Choose the PAK or ZIP of the mod",
    looking: "Looking inside…",
    fileNote:
      "A PAK or a ZIP of up to 200 MB, without programs or installers. Until one of your mods is approved, up to 50 MB.",
    codeNotTrusted:
      "It has code, and your account cannot send mods with code yet. Ask whoever runs the community.",
    modName: "Name of the mod",
    authorsNote: "Who made it and what it is based on.",
    pageOptional: "Page of the mod (optional)",
    pageNeeded: "Page of the mod",
    needsLabel: "What it needs (optional)",
    needsNote:
      "One per line: the code of a mod of this community, or the name of something else, such as UE4SS.",
    sendingFile:
      "Sending and checking the file. It can take several minutes: do not close GummiHub.",

    shareProfile: "Publish to the community",
    shareCapture: "Share a capture",
    needsAccount: "To publish you need an account in the community.",
    goThere: "Go to Community",
    nextVersion: (title) =>
      `You already published this profile. It will be another version of "${title}".`,
    summary: "Description",
    whatChanges: "What changes in this version",
    pictures: "Pictures",
    picturesOptional: "Pictures (optional)",
    picturesNote:
      "Up to 4. The hidden information of the file, such as the place or the date, is removed. Only use pictures that are yours or that you have permission for.",
    addPicture: "Add picture",
    removePicture: (number) => `Remove picture ${String(number)}`,
    unlist: "Only whoever has the code can find it",
    whatIsSent: "What is sent of this profile",
    whatIsSentBody:
      "The names, files, versions and download addresses of these mods, their order and the version of the game. The files are not sent, nor anything of your PC.",
    homeless: (names) =>
      `Where ${names} is downloaded from is not known. Whoever imports the profile will have to find it.`,
    reviewFirst: "Before it is seen, the review team of the community has to approve it.",
    sendToReview: "Send for review",
    sending: "Sending…",
    sent: "Sent for review",

    ways: { signIn: "Sign in", register: "Create account", recover: "Recover account" },
    goTo: {
      signIn: "I already have an account",
      register: "Create an account",
      recover: "I forgot my password",
    },
    accountNote:
      "It is only needed to publish or take part. No e-mail or any other personal data is asked for.",
    handle: "Username",
    acceptsRules:
      "By creating the account you confirm that you are 14 or older and accept the rules.",
    handleNote:
      "From 3 to 20 letters without accents, numbers or hyphens. Everyone sees it and it cannot be changed.",
    password: "Password",
    newPassword: "New password",
    currentPassword: "Current password",
    passwordNote: "At least 10 characters. Do not use one from another site.",
    recoveryKey: "Recovery key",
    keyTitle: "Keep your recovery key",
    keyBody:
      "It is the only way to recover the account if you forget the password. It will not be shown again, and nobody can give it to you.",
    copyKey: "Copy key",
    keyCopied: "Key copied",
    keySaved: "I have kept it",
    second: "Two-step verification",
    secondNote:
      "Besides the password, it asks for a code that changes every 30 seconds and that an app on your phone gives. Whoever reviews or administers needs it.",
    secondIsOn: "On",
    beginSecond: "Turn on",
    scanCode:
      "Read it with an app of codes, such as Google Authenticator, Microsoft Authenticator or Aegis. If you cannot, type this key in it:",
    qrCode: "QR code for the app of codes",
    confirmSecond: "Confirm",
    secondDone: "Two-step verification is on",
    endSecond: "Turn off",
    secondEnded: "Two-step verification is off",
    sixDigits: "6-digit code",
    myPublications: "My publications",
    howToPublish:
      'To share a profile, open its menu in My profiles and choose "Publish to the community".',
    cancelSending: "Cancel",
    visibleName: "Visible name",
    bio: "About you",
    makePublic: "Public profile",
    publicNote:
      "If it is public, anyone can find you and see your description, your favourites and your numbers. If not, only your friends and the review team. What you publish always carries your name.",
    profileSaved: "Profile saved",
    seeMyPage: "See my page",
    nobodyYet: "You do not follow anyone or have friends yet.",
    asking: "They ask for your friendship",
    friends: "Friends",
    asked: "Requests sent",
    followingList: "You follow",
    blockedList: "Blocked",
    session: "Session",
    changePassword: "Change password",
    changeNote: "The sessions on your other PCs will end and your recovery key will stay the same.",
    passwordChanged: "Password changed",
    sessionNote: "The session is kept in the credentials of Windows, not in the files of GummiHub.",
    signOut: "Sign out",

    cloudIntro:
      "Have the same profiles on all your computers. Turn on the ones you want and GummiHub will keep them equal wherever you sign in with your account.",
    cloudPrivacy:
      "What is sent of each profile is its name, the exact list of mods that are on and their order. The files of the mods, your saved games, your covers and anything from the game are not sent. In the app only you see it, but whoever runs the server could read it. Each computer can call the profile whatever it likes.",
    syncNow: "Sync now",
    syncing: "Syncing…",
    syncedAt: (when) => `Last time: ${when}`,
    cloudOffline:
      "Your profiles work the same on this computer. What you change will be sent when possible.",
    onThisComputer: "On this computer",
    onlyInCloud: "Only in the cloud",
    onlyInCloudNote: "They are from another computer, or you deleted them from this one.",
    cloudSettings: "GummiHub settings",
    cloudSettingsNote: "Language, appearance and behaviour.",
    keepInCloud: "Sync",
    inCloudSince: (mods, when) =>
      mods === null ? `In the cloud since: ${when}.` : `In the cloud (${mods}) since: ${when}.`,
    standing: {
      same: "Up to date",
      waiting: "Not sent yet",
      conflict: "You have to choose",
      gone: "No longer in the cloud",
    },
    bringHere: "Bring to this computer",
    broughtHere: (name) => `"${name}" is now on this computer`,
    removeFromCloud: "Delete from the cloud",
    removeFromCloudNote:
      "It will no longer be synced. The computers that already have it keep it. This cannot be undone.",
    removedFromCloud: "Deleted from the cloud",
    goneNote:
      "It was deleted from another computer, or the server went back to an earlier copy. Nothing has changed here.",
    sendAgain: "Send again",
    conflictNote:
      "This profile is different here and in the cloud, and GummiHub cannot know which one you prefer. Until you choose, neither changes.",
    settingsConflictNote:
      "The settings of this computer and those in the cloud are different. Until you choose, neither changes.",
    onlyHere: "Only on this computer",
    onlyThere: "Only in the cloud",
    here: "On this computer",
    there: "In the cloud",
    received: "Changes have arrived from another of your computers",
    keepBoth: "Keep both",
    mineName: (name) => `${name.slice(0, 40)} (this computer)`,
    keptBoth: (name) => `What you had here is now in "${name}"`,
    useMine: "Use this computer's",
    useCloud: "Use the cloud's",

    myData: "Your data",
    exportNote:
      "You can take with you all that this server keeps about you: your account, your publications with their pictures, your comments and your cloud.",
    exportTitle: "Choose where to save your data",
    exportAccount: "Export my data",
    accountExported: (folder) => `Saved in the folder ${folder}`,
    eraseAccount: "Delete the account",
    eraseNote:
      "Your account, publications, comments, ratings, friendships and everything in your cloud are deleted. This cannot be undone, not even with the recovery key. What you have on this computer does not change.",
    keptNote:
      "Your username may stay for a year in the review team's record of decisions, and nobody will be able to use it for 90 days. Whoever runs the server may have backups of up to 30 days.",
    eraseForever: "Delete forever",
    accountErased: "Account deleted",
  },

  refusal: {
    signInNeeded: "Your session has ended. Sign in again.",
    wrongPassword: "The username or the password is not right.",
    wrongKey: "The username or the recovery key is not right.",
    handleTaken: "That username already exists. Choose another.",
    badHandle:
      "That username is not valid. Use from 3 to 20 letters without accents, numbers or hyphens.",
    weakPassword: "The password must have between 10 and 200 characters.",
    suspended: "This account is suspended.",
    notAllowed: "You do not have permission to do that.",
    notFound: "It does not exist, or it is no longer available.",
    badText: "Some text is empty, too long or has characters that are not accepted.",
    badPack: "The server does not accept this profile.",
    codeNeeded: "Also type the code from your app of codes.",
    wrongCode: "That code is not right or has already been used. Wait for the next one.",
    fileUnreadable:
      "The server cannot read that file. It may be damaged, have a password or not be a PAK or a ZIP.",
    fileHasPrograms:
      "It has programs, installers or other archives, which are not accepted. Remove them and send it again.",
    fileNotInstallable: "There is nothing inside that GummiHub can install.",
    fileTooLarge: "That file is too large for the community.",
    fileKnown: "That file is already in the community, in another sheet.",
    fileRecalled: "That content was withdrawn for being harmful and is not accepted.",
    fileDiffers: "What arrived is not the file that you chose. Send it again.",
    anotherMod:
      "According to its description, that file is of another mod. A new version must carry the same identifier.",
    codeNotAllowed:
      "It has code, and your account cannot send mods with code. Ask whoever runs the community.",
    notYet: "Until your first mod is approved, you can only have one in review, of up to 50 MB.",
    needUnknown: "One of the codes in “What it needs” is not of a mod published here.",
    badAddress: "The page has to be a whole address that begins with https.",
    notChecked: "Before approving a mod it has to be scanned and tried.",
    badImage: "The server does not accept one of the pictures.",
    empty: "There is nothing to publish: a mod that is on or a picture is needed.",
    publishedByAnother:
      "Someone else already published this profile. To share your variation, duplicate it and publish the copy.",
    alreadyWaiting: "The last version is still under review. Wait for a decision or cancel it.",
    tooManyWaiting: "You have too many publications under review. Wait for a decision on one.",
    ownContent: "That cannot be done with something of yours.",
    alreadyDecided: "Someone else has already decided.",
    challengeClosed: "That challenge has already ended.",
    reasonNeeded: "A reason is needed.",
    blocked: "You cannot do it because one of you has blocked the other.",
    changed: "It has changed from another computer. Sync again.",
    noRoom: "The community does not take more pictures for now. Try without captures, or later.",
    cloudFull: "Your cloud is full. Delete from it a profile that you do not need.",
    tooFast: "You have done too many things in a short time. Wait a while and try again.",
    badRequest:
      "The server does not understand the request. It may use another version than GummiHub.",
    broken: "The server had a problem. Try later.",
  },

  failure: {
    community: (name) => en.refusal[name] ?? "The community does not allow it.",
    hasPrograms: (name) =>
      `It has programs, installers or other archives, such as ${name}. The community does not accept them.`,
    tooLargeToShare: () => "It is too large for the community. The limit is 200 MB.",
    noFileChosen: () => "Choose the file of the mod first.",
    notReceived: () => "The file did not reach the server. Send it again.",
    onlyALink: () =>
      "The network does not have its file, only the link to its page. See its sheet.",
    networkOff: () =>
      "The GummiHub network is turned off on this computer. Your mods and profiles work the same without it.",
    networkClosed: () =>
      "The GummiHub network is not available right now. Try later. Your mods and profiles still work.",
    onlyTheTeam: () => "Only the review team can bring mods from other places.",
    badCode: () => "That code is not valid. It has 8 letters or numbers, such as ABCD-2345.",
    credentials: () => "Windows did not let the session be kept in or read from its credentials.",
    anotherMod: (name) =>
      `That file is not a version of ${name}, but another mod. Import it with "Add mods".`,
    pictureUnreadable: () => "That picture cannot be read. Try a PNG, JPG or WebP.",
    pictureTooBig: () => "That picture is too big. Choose one under 40 MB.",
    folderGone: () => "That folder is no longer there.",
    notAPak: () => "It is not an Unreal PAK file, or it is incomplete.",
    newerPak: () =>
      "It was made for a newer Unreal version than this game's, which could not open it.",
    encryptedPak: () => "Its index is encrypted, so what it changes cannot be checked.",
    damagedPak: () => "It is damaged or incomplete. Try downloading it again.",
    blueprint: () =>
      "It is a Blueprint mod. It needs a UE4SS feature that nobody has checked in this game, so GummiHub does not install it.",
    otherArchive: () =>
      'It is a RAR or 7z, and GummiHub only opens ZIP. Extract it and use "Add mods, From a folder".',
    encryptedArchive: () => 'It has a password. Extract it and use "Add mods, From a folder".',
    damagedArchive: () =>
      'It is not a ZIP that can be read, or it is damaged. Try downloading it again, or extract it and use "Add mods, From a folder".',
    unsafeArchive: () =>
      "It has names, links or paths that could write outside their place, or too many files. Nothing was extracted.",
    sourceUnreadable: () =>
      "It could not be read, or the drive is full. Check that it is still there and that no other program is using it.",
    nothingInside: () =>
      "There is no PAK, Lua or C++ mod, or UE4SS inside. If it has an installer or more archives, GummiHub does not open them.",
    oldLoader: () =>
      "It has a UE4SS with the old layout, which can replace an original file of the game. Get UE4SS 4 or later.",
    ambiguous: () =>
      "It is not clear what to install: it has more than one UE4SS, or files that overwrite each other.",
    noGameFiles: () =>
      "There are no files or scripts of this game inside that GummiHub recognises. If it has an installer or more archives, GummiHub does not open them.",
    needsMixing: () =>
      "It changes parts of files of the game in a way that GummiHub does not know. It can combine texts, tables of data and whole pieces of a file, but not everything that OpenKH supports.",
    missingPart: () =>
      'It lacks a file that its "mod.yml" needs to change those of the game. Download it again or tell its author.',
    anotherGame: () => "Its description says that it is for another game.",
    hasLibrary: () =>
      "It has a DLL or a program that would run inside the game. GummiHub does not support them in this game.",
    hasCode: () =>
      "It has code or UE4SS. In 0.2 Birth by Sleep, GummiHub only supports mods in PAK.",
    badSheet: () => 'Its "mod.yml" file has an error or a path that is not safe. Tell its author.',
    newerManifest: () =>
      "Its description was made for a newer version of GummiHub. Update it to import this.",
    badManifest: () => 'Its "gummihub.json" file has a mistake. Tell its author.',
    severalInside: () =>
      'There are several mods inside and none has the name of this one. Use "Add mods" to add them.',
    noSaves: () => "There are no saved games to copy yet.",
    savesChanged: () =>
      "The saved games changed while they were being read. Nothing was touched. Close the game and try again.",
    copyDamaged: () => "That copy lacks a file or was altered, so it is not used.",
    copyGone: () => "That copy no longer exists or cannot be read.",
    halfRestored: () =>
      "Only some saved games were restored. The most recent copy has the previous ones: you can go back to it.",
    gameOpen: () => "The game may be open. Close it and try again.",
    savesUnreadable: () => "The saved games could not be read or written.",
    accountMissing: () =>
      "That copy is from another Steam account. The game cannot open its saved games in a different one and would delete them.",
    belongsToAnother: (name) => `That file is already in your library as another mod: ${name}.`,
    noSpace: () => "There is not enough space on the library's drive.",
    libraryBusy: () => "Another GummiHub window is using the library. Try again when it finishes.",
    overlappingFolder: () =>
      "That folder is inside the current one or contains it. Choose another.",
    folderNotEmpty: () => "That folder already has other files. Choose an empty one.",
    modDamaged: (name) =>
      `The file of ${name} is missing or damaged in the library. Nothing was changed in the game. Import it again or turn it off.`,
    incomplete: (name) => `The file of ${name} is missing.`,
    notMissing: () => "It is none of the missing files. It may be another version of the same mod.",
    sameMod: (name) =>
      `This needs two versions of ${name} at once, and a profile can only use one of each mod. Uninstall that mod, try again and then add the files it asks for.`,
    otherVersionOn: (name) =>
      `It is another version of ${name}, which this profile already has on, and it can only use one. With the profile in use, choose the version in its page, or go on without the missing files.`,
    notAPack: () => "That file is not a GummiHub profile, or it is incomplete.",
    newerPack: () =>
      "That profile was made with a newer version of GummiHub. Update it to be able to use it.",
    packForAnotherGame: () => "That profile is for another game.",
    invalidPack: () => "That profile has data that is not valid. Ask for it to be exported again.",
    packUnreadable: () => "That file could not be read.",
    exportFailed: () => "The file could not be saved. Try another folder.",
    invalidName: () => "Write a name of up to 60 characters.",
    nameTaken: () => "There is already a profile with that name.",
    versionInUse: () =>
      "A profile or previous state uses that version, or it is the only one left.",
    outdated: () => "That no longer exists. Check again in Home.",
    launchPending: () =>
      "Steam may still be opening the game. Wait for it to open and close it, or restart GummiHub if you cancelled it.",
    insideGame: () =>
      "That folder is inside the game, which would load every mod even if you turned it off. Choose another.",
    notALibrary: () => "There is no GummiHub library in that folder.",
    catalogMissing: () =>
      'The library folder has mods, but "library.db", the file that describes them, is missing. Nothing was deleted. If you moved it, put it back. Otherwise choose or start another library in Settings.',
    libraryForgotten: () =>
      "GummiHub has mods in the game, but does not know where your library is. Choose its folder in Settings. Meanwhile you can play without mods.",
    settings: () => "Your settings cannot be read, so the library's location is unknown.",
    libraryMissing: (folder) =>
      `Your library was not found in ${folder}. If it is on an external drive, connect it and check again in Home. You can also choose another folder in Settings. Meanwhile you can play without mods.`,
    libraryUnreadable: (folder) =>
      `The library in ${folder} cannot be opened. Another program may be using it, or it may be damaged. Nothing was deleted.`,
    installationUnavailable: () =>
      "The installation's record could not be changed. Close the game and other GummiHub windows and try again.",
    projectHasErrors: () => "The project has errors. Check it again to see them.",
    manifestUnreadable: () =>
      '"gummihub.json" cannot be read, so it was not changed. Correct it, or delete it and fill in the description again.',
    insideProject: () =>
      "The package cannot be saved inside the project, because it would be part of the next one. Choose another folder.",
    projectUnreadable: () =>
      "The project could not be read or the result could not be saved. Check that the folder is still there, that there is space and that no other program is using the files.",
    notRestored: (left: string) =>
      `Something was left in the test folder after removing the mod: ${left}. It is a bug of GummiForge: tell its authors.`,
    downloadsUnreadable: () =>
      "The list of downloads cannot be read. Another program may be using it. Your mods are not affected.",
    downloadsBusy: () =>
      "Another GummiHub window is already using the downloads. Close one of them.",
    unknownLink: () =>
      'GummiHub does not know that link. It accepts a GitHub project, a ".json" catalogue with https, and a mod on Nexus Mods or GameBanana.',
    notACatalog: () => "There is no GummiHub catalogue at that address.",
    newerCatalog: () => "That catalogue is from a newer version of GummiHub. Update it.",
    catalogForAnotherGame: () => "That catalogue is for another game.",
    badCatalog: () => "That catalogue has a mistake and was not used. Tell whoever publishes it.",
    pageNotOpened: () => "The browser could not be opened.",
    altered: () =>
      "What arrived is not the published file, so it was deleted. It may have been replaced: check for news and download it again.",
    notAFile: () => "A web page arrived instead of the file. Download it from its page.",
    disk: () => "The disk of the library could not be written to.",
    lost: () => "The downloaded file is no longer in its place. Download it again.",
    offline: () => "There is no connection with the server. Check yours and try again.",
    timedOut: () => "The server does not answer. Try later.",
    gone: () => "It is no longer published there.",
    refused: () => "The server does not allow downloading it. Try from its page.",
    serverProblem: () => "The server has a problem. Try later.",
    limited: () =>
      "The server has received too many requests from your connection. On GitHub it is 60 per hour: try later.",
    forbiddenAddress: () =>
      "That link leads to an unsafe address or to your own network, and GummiHub does not open it.",
    unexpectedAnswer: () => "The server answered something that cannot be understood.",
    stopped: () => "It was stopped.",
    other: () => "The change could not be completed.",
  },
};
