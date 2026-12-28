import { invoke } from "@tauri-apps/api/core";

// Mirrors view.rs, appearance.rs, mods.rs, packs.rs, saves.rs, forge.rs, explore.rs,
// downloads.rs and community.rs in src-tauri/src.

export type LanguageCode = "es" | "en";

export type InstallState =
  | { kind: "notFound" | "folderMissing" | "unknownToPlatform" }
  | { kind: "notTheGame" | "damaged"; missing: string[] }
  | { kind: "downloading"; progress: { downloaded: number | null; total: number } | null }
  | {
      kind: "updatePending";
      installed: string | null;
      target: string | null;
      inProgress: boolean;
    }
  | { kind: "accessDenied"; path: string }
  | { kind: "unreadable"; path: string; detail: string }
  | { kind: "unverifiedVersion"; build: string | null }
  | { kind: "ready"; build: string };

export type SteamStatus =
  | { kind: "notFound" }
  | {
      kind: "found";
      root: string;
      libraries: { path: string; available: boolean }[];
      libraryListProblem: string | null;
    };

export type Session = "idle" | "starting" | "running" | "unknown";

export type Play =
  | { kind: "available" | "notPlayable" | "outsideSteam" | "busy" | "interrupted" }
  | { kind: "unreadable"; detail: string };

export type Blocker = "gameActive" | "sessionUnknown" | "filesChanging";

export interface ConflictAnswer {
  path: string;
  keep: boolean;
}

export interface PlayRequest {
  withMods: boolean;
  /** False only changes the installation. */
  launch: boolean;
  acceptUnverified: boolean;
  acceptExternal: boolean;
  acceptNoCopy: boolean;
  /** Answers to the conflicts already seen, including those of previous rounds. */
  conflicts: ConflictAnswer[];
  /** The user says that Steam is no longer opening the game. */
  launchCancelled: boolean;
}

export type PlayOutcome =
  | { kind: "started" | "notSeen" | "applied" | "busy" | "refused" | "unverifiedVersion" }
  | { kind: "blocked"; reason: Blocker | "launchPending" }
  | { kind: "externalFiles"; files: string[] }
  | {
      kind: "conflicts";
      files: { path: string; kind: "changed" | "obstructed" | "backupMissing" | "unknown" }[];
    }
  | { kind: "modDamaged"; name: string }
  | { kind: "cannotMix"; name: string; detail: string }
  | { kind: "profileIncomplete"; mods: string[] }
  | { kind: "consentRequired"; mods: string[] }
  | { kind: "incompatible"; problems: Problem[] }
  | { kind: "savesNotCopied"; failure: Failure }
  | { kind: "noSpace"; required: number }
  | { kind: "libraryUnavailable"; failure: Failure };

export type RecoveryOutcome =
  | { kind: "restored"; overview: Overview }
  | { kind: "conflicts"; files: string[] }
  | { kind: "blocked"; reason: Blocker };

export type Game =
  | "kh3-steam"
  | "kh1-steam"
  | "recom-steam"
  | "kh2-steam"
  | "bbs-steam"
  | "kh3d-steam"
  | "kh02-steam";

export interface Overview {
  language: LanguageCode;
  /** Which game all of it is about. */
  game: Game;
  preferences: Preferences;
  settingsPath: string;
  settingsProblem: { detail: string; needsNewFile: boolean } | null;
  steam: SteamStatus;
  location: { manual: boolean; folder: string | null };
  state: InstallState;
  play: Play;
  session: Session;
  installedMods: number;
  unrecognisedFiles: string[] | null;
}

export interface Failure {
  reason:
    | "notAPak"
    | "newerPak"
    | "encryptedPak"
    | "damagedPak"
    | "blueprint"
    | "otherArchive"
    | "encryptedArchive"
    | "damagedArchive"
    | "unsafeArchive"
    | "sourceUnreadable"
    | "nothingInside"
    | "oldLoader"
    | "ambiguous"
    | "newerManifest"
    | "badManifest"
    | "severalInside"
    | "noSaves"
    | "savesChanged"
    | "copyDamaged"
    | "copyGone"
    | "halfRestored"
    | "gameOpen"
    | "savesUnreadable"
    | "accountMissing"
    | "belongsToAnother"
    | "noSpace"
    | "libraryBusy"
    | "launchPending"
    | "insideGame"
    | "notALibrary"
    | "catalogMissing"
    | "libraryForgotten"
    | "overlappingFolder"
    | "folderNotEmpty"
    | "modDamaged"
    | "incomplete"
    | "notMissing"
    | "sameMod"
    | "otherVersionOn"
    | "notAPack"
    | "newerPack"
    | "packForAnotherGame"
    | "invalidPack"
    | "packUnreadable"
    | "exportFailed"
    | "invalidName"
    | "nameTaken"
    | "versionInUse"
    | "outdated"
    | "settings"
    | "libraryMissing"
    | "libraryUnreadable"
    | "installationUnavailable"
    | "projectHasErrors"
    | "manifestUnreadable"
    | "insideProject"
    | "notRestored"
    | "projectUnreadable"
    | "anotherMod"
    | "pictureUnreadable"
    | "pictureTooBig"
    | "folderGone"
    | "downloadsUnreadable"
    | "downloadsBusy"
    | "unknownLink"
    | "notACatalog"
    | "newerCatalog"
    | "catalogForAnotherGame"
    | "badCatalog"
    | "pageNotOpened"
    | "altered"
    | "notAFile"
    | "disk"
    | "lost"
    | "offline"
    | "timedOut"
    | "gone"
    | "refused"
    | "serverProblem"
    | "limited"
    | "forbiddenAddress"
    | "unexpectedAnswer"
    | "stopped"
    | "community"
    | "networkOff"
    | "networkClosed"
    | "onlyTheTeam"
    | "badCode"
    | "onlyALink"
    | "credentials"
    | "other";
  subject: string | null;
  detail: string;
}

export interface Library {
  folder: string;
  profiles: Profile[];
  activeProfile: number;
  /** Those of the active profile. */
  mods: Mod[];
  /** Those that any profile has, by their number. */
  known: number[];
  installed:
    | { kind: "unknown" | "same" }
    | {
        kind: "different";
        added: string[];
        removed: string[];
        otherGames: Game[];
        rearranged: boolean;
        bytes: number;
      };
  /** Settings in the game that someone edited, so the ones of the mods are not used. */
  keptSettings: string[];
  external: string[];
  problems: Problem[];
  /** A mod needs a program to work in the game, and it is not in the library. */
  lacksLoader: boolean;
}

export interface Profile {
  id: number;
  /** How its GummiPacks are known. */
  packId: string;
  name: string;
  /** Names of the mods that are on, from highest to lowest priority. */
  mods: string[];
  /** How many it has, with those that are off. */
  total: number;
  /** Those of them that cannot be installed because their file is not in the library. */
  missing: MissingMod[];
  /** Newest first. */
  restorePoints: RestorePoint[];
  /** A picture, or "art:" and the name of an official one. `null` for the one of the game. */
  cover: string | null;
  /** The last time the game was opened with it. */
  playedAt: number | null;
}

export type Provider = "gumminet" | "github" | "catalog" | "nexusmods" | "gamebanana";

/** Where a mod is published. */
export interface Origin {
  provider: Provider;
  project: string;
  release: string | null;
  page: string;
  /** Whoever shared a profile says it. GummiHub did not see it there. */
  claimed: boolean;
  /** GummiHub can download that exact file. */
  downloadable: boolean;
}

export interface MissingMod {
  id: string;
  origin: Origin | null;
  name: string;
  fileName: string;
  size: number;
}

export interface RestorePoint {
  id: number;
  savedAt: number;
  /** It was installed in the game. Otherwise something was about to replace it. */
  applied: boolean;
  mods: string[];
}

export interface Comparison {
  onlyBefore: string[];
  onlyAfter: string[];
  changed: { name: string; before: string; after: string }[];
  order: { before: string[]; after: string[] } | null;
}

export interface Pack {
  text: string;
  name: string;
  mods: (Omit<MissingMod, "id"> & { available: boolean })[];
  otherBuild: boolean;
  existing: { id: number; name: string; comparison: Comparison } | null;
}

export type PackTarget = { kind: "new"; name: string } | { kind: "existing"; profile: number };
export type CompareWith = { kind: "profile" | "restorePoint"; id: number };

export interface Mod {
  id: number;
  name: string;
  /** Newest first. Only those that the active profile brought. */
  versions: ModVersion[];
  /** The one that the active profile uses, or would use. */
  version: number;
  enabled: boolean;
  /** Place among the mods that are on, from 1. */
  priority: number | null;
  overlaps: {
    other: string;
    wins: boolean;
    /** The one with priority only changes parts of the files. */
    combined: boolean;
    count: number;
    files: string[];
  }[];
  /** Previous states of the profile use it. */
  saved: boolean;
}

export interface ModVersion {
  id: number;
  origin: Origin | null;
  fileName: string;
  importedAt: number;
  size: number;
  fileCount: number;
  forThisGame: boolean;
  kind: "content" | "code" | "loader" | "loaderSettings" | "scriptLoader";
  /** The number its author gives it. */
  number: string | null;
  /** Scripts and libraries that would run. */
  code: string[];
  codeCount: number;
  /** It is given the friends of the user when they play. */
  receivesFriends: boolean;
  hasLibraries: boolean;
  /** The user accepts running its code. */
  allowed: boolean;
  /** It came with a UE4SS that is not the one in use. */
  otherLoader: boolean;
  available: boolean;
  removable: boolean;
}

/** Why the mods that are on cannot work together. */
export type Problem =
  | { kind: "needsLoader"; name: string }
  | { kind: "requires"; name: string; other: string; range: string; found: string | null }
  | { kind: "incompatible" | "samePlace"; name: string; other: string }
  | { kind: "cycle"; names: string[] };

export interface Saves {
  folder: string;
  accounts: string[];
  /** Newest first. */
  copies: SaveCopy[];
}

export interface SaveCopy {
  id: string;
  account: string;
  reason: "manual" | "beforePlaying" | "beforeRestoring";
  createdAt: number;
  files: number;
  size: number;
  restorable: boolean;
}

export interface SavePreview {
  effects: { file: string; saved: number | null; current: number | null; same: boolean }[];
  state: string;
}

/** What the author says about a mod. */
export interface Description {
  id: string;
  name: string;
  version: string;
  requires: { id: string; range: string }[];
  incompatible: string[];
}

export interface Project {
  folder: string;
  description: Description;
  /** Whether the package can be created. */
  ready: boolean;
  /** Errors first. The texts are already in the language that was asked for. */
  diagnostics: (Explained & {
    severity: "error" | "warning" | "note";
    paths: string[];
    count: number;
  })[];
  contents: { path: string; size: number; packed: number | null }[];
  contentCount: number;
}

export interface Explained {
  message: string;
  solution: string;
}

export type Described =
  { kind: "done"; project: Project } | { kind: "invalid"; problems: Explained[] };

export interface Clashes {
  overlaps: { other: string; count: number; files: string[] }[];
  problems: Problem[];
}

export interface Rehearsal {
  /** Where each file goes in the game. */
  files: { path: string; size: number }[];
  problems: Problem[];
}

export interface BuiltPackage {
  file: string;
  size: number;
  sha256: string;
}

export type MoveResult = "moved" | "adopted" | "started";

export interface ImportReport {
  imported: {
    name: string;
    file: string;
    result: "new" | "known" | "update" | "spareLoader" | "located";
    enabled: boolean;
    waitsForConsent: boolean;
  }[];
  failures: { file: string; failure: Failure }[];
  library: Library;
}

export interface Explore {
  /** The version of the game that is installed. */
  build: string | null;
  sources: {
    id: number;
    provider: Provider;
    project: string;
    name: string;
    checkedAt: number;
  }[];
  entries: Entry[];
  updates: Update[];
  /** The mods of the network that each profile has, with the highest version that is in it. */
  installed: { code: string; profile: number; modId: number; number: number }[];
}

/** A mod that a source offers. */
export interface Entry {
  source: number;
  provider: Provider;
  project: string;
  name: string;
  author: string;
  summary: string;
  category: string | null;
  /** Newest first. Without any, it can only be downloaded from its page. */
  releases: Release[];
  /** Times that its files were downloaded, if its source says it. */
  downloads: number | null;
}

export interface Release {
  tag: string;
  date: string | null;
  preview: boolean;
  testedOn: string[];
  files: {
    name: string;
    size: number;
    /** Its author published a hash to check it with. */
    verifiable: boolean;
    present: boolean;
    /** The mods in the library that it has another version of. */
    versionOf: { id: number; name: string }[];
  }[];
}

/** A mod in the library with a later version in a source. */
export interface Update {
  modId: number;
  provider: Provider;
  project: string;
  tag: string;
  /** How its author calls that version. */
  label: string;
  /** The one that takes the place of the current one, if there is no doubt. */
  file: string | null;
  files: string[];
}

export interface SourcesReport {
  /** The ones that did not answer. */
  failures: { name: string; failure: Failure }[];
  explore: Explore;
}

export interface FoundProject {
  project: string;
  name: string;
  author: string;
  summary: string;
}

export interface Wanted {
  provider: Provider;
  project: string;
  tag: string;
  file: string;
  versionOf: number | null;
}

export interface Download {
  id: number;
  /** The one whose library it is for. */
  game: Game;
  name: string;
  file: string;
  origin: Origin;
  size: number | null;
  received: number;
  verifiable: boolean;
  purpose: "import" | "update" | "complete";
  /** The profile that it is for. */
  profile: number;
  stage: "waiting" | "downloading" | "checking" | "paused" | "failed" | "ready";
  failure: Failure | null;
}

export const loadOverview = () => invoke<Overview>("load_overview");
export const selectGame = (id: Game) => invoke<Overview>("select_game", { id });
export const chooseGameFolder = (title: string) =>
  invoke<Overview | null>("choose_game_folder", { title });
export const returnToAutomaticDetection = () => invoke<Overview>("use_automatic_detection");
export const saveLanguage = (language: LanguageCode) => invoke<null>("set_language", { language });
export const replaceSettingsFile = () => invoke<Overview>("replace_settings_file");
export const gameSession = () => invoke<Session>("game_session");
export const play = (request: PlayRequest) => invoke<PlayOutcome>("play", { request });
export const recoverInstallation = (keepExternal: boolean) =>
  invoke<RecoveryOutcome>("recover_installation", { keepExternal });

export const loadLibrary = () => invoke<Library>("load_library");
export const importMods = (title: string, folder: boolean) =>
  invoke<ImportReport | null>("import_mods", { title, folder });
export const adoptExternalMods = () => invoke<ImportReport>("adopt_external_mods");
export const updateMod = (profile: number, modId: number, title: string) =>
  invoke<Library | null>("update_mod", { profile, modId, title });
export const allowMod = (profile: number, modId: number, version: number) =>
  invoke<Library>("allow_mod", { profile, modId, version });
export const renameMod = (modId: number, name: string) =>
  invoke<Library>("rename_mod", { modId, name });
export const uninstallMod = (profile: number, modId: number) =>
  invoke<Library>("uninstall_mod", { profile, modId });
/** From every profile. */
export const removeMod = (modId: number) => invoke<Library>("remove_mod", { modId });
export const removeVersion = (profile: number, version: number) =>
  invoke<Library>("remove_version", { profile, version });
export const setModEnabled = (profile: number, modId: number, enabled: boolean) =>
  invoke<Library>("set_mod_enabled", { profile, modId, enabled });
export const chooseModVersion = (profile: number, modId: number, version: number) =>
  invoke<Library>("use_mod_version", { profile, modId, version });
export const setModPriority = (profile: number, modId: number, priority: number) =>
  invoke<Library>("set_mod_priority", { profile, modId, priority });
export const activateProfile = (profile: number) =>
  invoke<Library>("activate_profile", { profile });
export const createProfile = (name: string, copyOf: number | null) =>
  invoke<Library>("create_profile", { name, copyOf });
export const renameProfile = (profile: number, name: string) =>
  invoke<Library>("rename_profile", { profile, name });
export const removeProfile = (profile: number) => invoke<Library>("remove_profile", { profile });
export const exportProfile = (profile: number, title: string) =>
  invoke<string | null>("export_profile", { profile, title });
export const openPack = (title: string) => invoke<Pack | null>("open_pack", { title });
export const importPack = (text: string, target: PackTarget) =>
  invoke<Library>("import_pack", { text, target });
export const locateMods = (profile: number, title: string, folder: boolean) =>
  invoke<{ failures: ImportReport["failures"]; library: Library } | null>("locate_mods", {
    profile,
    title,
    folder,
  });
export const forgetMissingMods = (profile: number) =>
  invoke<Library>("forget_missing_mods", { profile });
export const checkProfile = (profile: number) => invoke<Library>("check_profile", { profile });
export const compareProfiles = (profile: number, other: CompareWith) =>
  invoke<Comparison>("compare_profiles", { profile, with: other });
export const restoreProfile = (profile: number, point: number) =>
  invoke<Library>("restore_profile", { profile, point });
export const removeRestorePoint = (point: number) =>
  invoke<Library>("remove_restore_point", { point });
export const moveLibrary = (title: string, startEmpty: boolean) =>
  invoke<{ result: MoveResult; library: Library } | null>("move_library", { title, startEmpty });

export const loadSaves = () => invoke<Saves>("load_saves");
export const copySaves = () => invoke<[boolean, Saves]>("copy_saves");
export const previewSaveCopy = (id: string) => invoke<SavePreview>("preview_save_copy", { id });
export const restoreSaveCopy = (id: string, seen: string) =>
  invoke<Saves>("restore_save_copy", { id, seen });
export const removeSaveCopy = (id: string) => invoke<Saves>("remove_save_copy", { id });

export const loadProject = (code: LanguageCode) => invoke<Project | null>("load_project", { code });
export const openProject = (code: LanguageCode, title: string) =>
  invoke<Project | null>("open_project", { code, title });
export const createProject = (
  code: LanguageCode,
  title: string,
  template: string,
  description: Description,
) => invoke<Described | null>("create_project", { code, title, template, description });
export const describeProject = (code: LanguageCode, description: Description) =>
  invoke<Described>("describe_project", { code, description });
export const projectConflicts = () => invoke<Clashes>("project_conflicts");
export const rehearseProject = () => invoke<Rehearsal>("rehearse_project");
export const buildProject = (title: string) =>
  invoke<BuiltPackage | null>("build_project", { title });
export const addProject = () => invoke<ImportReport>("add_project");
export const showProject = () => invoke<null>("show_project");

export const loadExplore = () => invoke<Explore>("load_explore");
export const followLink = (text: string) =>
  invoke<{ kind: "source"; explore: Explore; name: string } | { kind: "page"; origin: Origin }>(
    "follow_link",
    { text },
  );
export const refreshSources = () => invoke<SourcesReport>("refresh_sources");
export const removeSource = (id: number) => invoke<Explore>("remove_source", { id });
export const searchGithub = (words: string) => invoke<FoundProject[]>("search_github", { words });
/** Without a project, the page of the game. */
export const openPage = (provider: Provider, project: string | null) =>
  invoke<null>("open_page", { provider, project });
export const importFromPage = (provider: Provider, project: string, title: string) =>
  invoke<ImportReport | null>("import_from_page", { provider, project, title });

export const loadDownloads = () => invoke<Download[]>("load_downloads");
export const downloadFile = (profile: number, wanted: Wanted) =>
  invoke<Download[]>("download_file", { profile, wanted });
export const downloadMissing = (profile: number, id: string) =>
  invoke<Download[]>("download_missing", { profile, id });
/** Brings a mod of the network, with the others that it needs. */
export const installMod = (profile: number, code: string) =>
  invoke<{
    downloads: Download[];
    /** What it needs and is not in the network. */
    byHand: string[];
    /** What it needs that is in the library but not on. */
    off: string[];
  }>("install_mod", { profile, code });
/** Downloads the programs that the mods of the profile need and the library does not have. */
export const bringLoader = (profile: number) => invoke<Download[]>("bring_loader", { profile });
/** Downloads all that a profile lacks and the network has. */
export const completeProfile = (profile: number) =>
  invoke<{ downloads: Download[]; failures: ImportReport["failures"] }>("complete_profile", {
    profile,
  });
export const pauseDownload = (id: number) => invoke<Download[]>("pause_download", { id });
export const resumeDownload = (id: number) => invoke<Download[]>("resume_download", { id });
export const removeDownload = (id: number) => invoke<Download[]>("remove_download", { id });
export const addDownload = (id: number, profile: number) =>
  invoke<ImportReport>("add_download", { id, profile });

/** Commands about mods, saves and projects reject with a `Failure`; anything else is unexpected. */
export function asFailure(error: unknown): Failure {
  if (typeof error === "object" && error !== null && "reason" in error) return error as Failure;
  return { reason: "other", subject: null, detail: String(error) };
}

/** How the interface looks and behaves. */
export interface Preferences {
  theme: "dark" | "light" | "system";
  contrast: boolean;
  textSize: "normal" | "large" | "larger";
  lessMotion: boolean;
  startView: "home" | "profiles" | "explore";
  minimizeOnPlay: boolean;
  checkOnStart: boolean;
  /** What is behind the start page: the artwork that Steam has, a drawing, or a picture. */
  backdrop: "steam" | "plain" | "picture";
  /** Shows GummiForge. */
  createMods: boolean;
}

export const savePreferences = (preferences: Preferences) =>
  invoke<null>("save_preferences", { preferences });
export type Artwork = "hero" | "logo" | "cover";
/** Empty if Steam does not have it. */
/** `name` is a game, or one of the covers. Empty if this computer does not have it. */
export const loadArtwork = (kind: Artwork, name: string) =>
  invoke<ArrayBuffer>("load_artwork", { kind, name });
/** The bytes of a picture that the user chooses. Empty if they choose none. */
export const choosePicture = (title: string) => invoke<ArrayBuffer>("choose_picture", { title });
export const loadBackdrop = () => invoke<string | null>("load_backdrop");
export const saveBackdrop = (picture: string) => invoke<null>("save_backdrop", { picture });
export const setCover = (profile: number, cover: string | null) =>
  invoke<Library>("set_cover", { profile, cover });
export const openFolder = (place: "game" | "library" | "saves") =>
  invoke<null>("open_folder", { place });
