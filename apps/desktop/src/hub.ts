import { getCurrentWindow } from "@tauri-apps/api/window";
import { createContext, use, useCallback, useEffect, useRef, useState } from "react";
import { messages } from "./i18n";
import {
  activateProfile,
  addDownload,
  asFailure,
  bringLoader,
  chooseGameFolder,
  completeProfile,
  gameSession,
  type Game,
  loadLibrary,
  loadOverview,
  play as requestPlay,
  recoverInstallation,
  replaceSettingsFile,
  returnToAutomaticDetection,
  saveLanguage,
  savePreferences,
  selectGame,
  type Failure,
  type ImportReport,
  type LanguageCode,
  type Library,
  type Overview,
  type Pack,
  type PlayOutcome,
  type PlayRequest,
  type Preferences,
  type Profile,
  type Provider,
  type RecoveryOutcome,
} from "./ipc";
import type { Item, Subject } from "./community";
import { useCloud, type CloudState } from "./useCloud";
import { useCommunityState, type CommunityState } from "./useCommunity";
import { useNetwork, type Network } from "./useNetwork";

export type View =
  "home" | "profiles" | "profile" | "explore" | "community" | "downloads" | "create" | "settings";

/** Where the user is. "profile" is always the page of the chosen one. */
export interface Route {
  view: View;
  /** The part of it that is open. */
  tab?: string;
  /** In Explore, the profile that mods are being added to. */
  into?: number;
}

/** Something that is looked at over whatever view is open. */
export type Detail =
  | { kind: "mod"; id: number }
  | { kind: "consent"; id: number }
  | { kind: "removeMod"; id: number }
  | { kind: "removeRecalled"; id: number; name: string }
  | { kind: "install"; item: Item }
  | { kind: "code" }
  | { kind: "entry"; provider: Provider; project: string }
  | { kind: "newProfile" }
  | { kind: "publication"; code: string }
  | { kind: "person"; handle: string }
  | { kind: "report"; subject: Subject; name: string }
  | { kind: "share"; profile: number }
  /** Of nothing yet, or of one of their own. */
  | { kind: "sendMod"; code: string | null }
  | { kind: "capture"; challenge: { id: number; title: string } | null };

/** What a download gave, while GummiHub is open. */
export interface Added {
  id: number;
  name: string;
  file: string;
  size: number;
  at: Date;
}

export interface Hub {
  overview: Overview | null;
  checkedAt: Date | null;
  /** Why the last check or change of settings failed. */
  failure: string | null;
  language: LanguageCode;
  route: Route;
  go: (view: View, tab?: string, into?: number) => void;
  /** The profile that mods are being added to, if it still exists. */
  into: Profile | null;
  /** `null` when there is nowhere to go. */
  goBack: (() => void) | null;
  goForward: (() => void) | null;
  preferences: Preferences;
  prefer: (change: Partial<Preferences>) => void;
  /** Something short that needs no answer. */
  toast: string | null;
  say: (text: string | null) => void;
  detail: Detail | null;
  show: (detail: Detail | null) => void;
  /** Forgets why the last requests failed. */
  forgetProblems: () => void;
  /** Chooses the profile and opens its page. */
  openProfile: (profile: number, tab?: string) => void;
  busy: boolean;
  check: () => void;
  chooseFolder: () => void;
  useAutomatic: () => void;
  changeLanguage: (language: LanguageCode) => void;
  replaceSettings: () => void;
  /** With another profile, chooses it first. */
  play: (request: PlayRequest, profile?: number) => void;
  launching: boolean;
  /** Set when the last attempt to play did not end with the game open. */
  playResult: PlayResult | null;
  dismissPlayResult: () => void;
  library: LibraryState;
  /** What happened to each file of the last import. Survives changing view. */
  importReport: ImportResult | null;
  dismissImportReport: () => void;
  bringIn: (request: () => Promise<ImportReport | null>) => void;
  network: Network;
  community: CommunityState;
  cloud: CloudState;
  /** Brings a complete download into the library. */
  addReady: (id: number, profile: number) => void;
  /** Downloads what a profile lacks and the network has, and shows how it goes. */
  completeFromNetwork: (profile: number) => void;
  game: Game;
  /** What the network and the tools do not have yet for the other games. */
  hasNetwork: boolean;
  selectGame: (game: Game) => void;
  /** Downloads what the mods of the active profile need to work. It enters by itself. */
  bringLoader: () => void;
  /** Oldest first. */
  added: Added[];
  /** Like `change`, for what may read many files. */
  readFiles: (request: () => Promise<Library | null>) => Promise<boolean>;
  reading: boolean;
  /** The shared profile that is about to be imported. */
  pack: Pack | null;
  setPack: (pack: Pack | null) => void;
  /** Files that could not be used, to show them like those of an import. */
  report: (failures: ImportReport["failures"]) => void;
  /** Runs a change on the library. Resolves to whether it was done. */
  change: (request: () => Promise<Library | null>) => Promise<boolean>;
  /** What the last operation with saved games ended in. Survives changing view. */
  savesResult: SavesResult | null;
  /** Like `change`, for the saved games. Playing waits until it ends. */
  changeSaves: (request: () => Promise<string | null>) => void;
  recover: (keepExternal: boolean) => void;
  recovering: boolean;
  /** Why the last attempt to recover did not restore everything. */
  recoveryObstacle: RecoveryObstacle | null;
}

export interface SavesResult {
  notice?: string | null;
  failure?: Failure;
}

export interface ImportResult extends Omit<ImportReport, "library"> {
  /** The person brought them, so nobody has reviewed them. */
  own?: boolean;
}

export interface PlayResult {
  request: PlayRequest;
  outcome: PlayOutcome | { kind: "failed"; detail: string };
}

/** The last known library stays on screen when a change fails. */
export interface LibraryState {
  content: Library | null;
  failure: Failure | null;
}

export type RecoveryObstacle =
  Exclude<RecoveryOutcome, { kind: "restored" }> | { kind: "failed"; detail: string };

/** With these, what is on screen can no longer be trusted or changed. */
const LIBRARY_GONE: Failure["reason"][] = [
  "libraryMissing",
  "libraryUnreadable",
  "libraryForgotten",
  "catalogMissing",
];

/** They only know Kingdom Hearts III. */
export const NETWORK_VIEWS: View[] = ["explore", "community", "create"];

const SESSION_POLL_MS = 3000;
const TOAST_MS = 7000;

const DEFAULT_PREFERENCES: Preferences = {
  theme: "dark",
  contrast: false,
  textSize: "normal",
  lessMotion: false,
  startView: "home",
  minimizeOnPlay: false,
  checkOnStart: false,
  backdrop: "steam",
  createMods: false,
};

const HubContext = createContext<Hub | null>(null);
export const HubProvider = HubContext;

export function useHub() {
  const hub = use(HubContext);
  if (!hub) throw new Error("There is no hub");
  return hub;
}

/** Whether the game can be opened right now. */
export const canPlay = (overview: Overview | null) =>
  overview?.play.kind === "available" &&
  (overview.session === "idle" || overview.session === "unknown");

/** Everything the views share: what is known of the game and the library, and how to change it. */
export function useHubState(): Hub {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [checkedAt, setCheckedAt] = useState<Date | null>(null);
  const [busy, setBusy] = useState(true);
  const [failure, setFailure] = useState<string | null>(null);
  const [launching, setLaunching] = useState(false);
  const [playResult, setPlayResult] = useState<PlayResult | null>(null);
  const [library, setLibrary] = useState<LibraryState>({ content: null, failure: null });
  const [importReport, setImportReport] = useState<ImportResult | null>(null);
  const [pack, setPack] = useState<Pack | null>(null);
  const [detail, setDetail] = useState<Detail | null>(null);
  const [added, setAdded] = useState<Added[]>([]);
  const [reading, setReading] = useState(false);
  const [savesResult, setSavesResult] = useState<SavesResult | null>(null);
  const [changing, setChanging] = useState(false);
  const [recovering, setRecovering] = useState(false);
  const [recoveryObstacle, setRecoveryObstacle] = useState<RecoveryObstacle | null>(null);
  const occupied = busy || launching || recovering || changing;
  const community = useCommunityState(library.content);
  const queue = useNetwork(library.content, community.server);
  const game = overview?.game ?? "kh3-steam";
  const hasNetwork = game === "kh3-steam";
  // Those of another game wait until it is chosen again.
  const network = {
    ...queue,
    downloads: queue.downloads?.filter((item) => item.game === game) ?? null,
  };

  const [toast, setToast] = useState<string | null>(null);
  const [chosen, setChosen] = useState<Preferences | null>(null);
  const preferences = chosen ?? overview?.preferences ?? DEFAULT_PREFERENCES;

  // A choice made now wins over checks that started before it was saved.
  const [chosenLanguage, setChosenLanguage] = useState<LanguageCode | null>(null);
  const language = chosenLanguage ?? overview?.language ?? "es";
  const t = messages[language];

  const refreshLibrary = useCallback(
    () =>
      loadLibrary().then(
        (content) => {
          setLibrary({ content, failure: null });
        },
        (error: unknown) => {
          setLibrary({ content: null, failure: asFailure(error) });
        },
      ),
    [],
  );

  const run = useCallback(
    async (request: () => Promise<Overview | null>) => {
      setBusy(true);
      setFailure(null);
      try {
        const result = await request();
        if (result) {
          setOverview(result);
          setCheckedAt(new Date());
          await refreshLibrary();
        }
      } catch (error) {
        setFailure(String(error));
      } finally {
        setBusy(false);
      }
    },
    [refreshLibrary],
  );

  useEffect(() => {
    let current = true;
    loadOverview()
      .then(
        (result) => {
          if (!current) return;
          setOverview(result);
          setCheckedAt(new Date());
          return refreshLibrary();
        },
        (error: unknown) => {
          if (current) setFailure(String(error));
        },
      )
      .finally(() => {
        if (current) setBusy(false);
      });
    return () => {
      current = false;
    };
  }, [refreshLibrary]);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
  const { theme, contrast, textSize, lessMotion } = preferences;
  useEffect(() => {
    Object.assign(document.documentElement.dataset, {
      theme,
      contrast: contrast ? "more" : "normal",
      text: textSize,
      motion: lessMotion ? "less" : "normal",
    });
  }, [theme, contrast, textSize, lessMotion]);

  useEffect(() => {
    if (toast === null) return;
    const timer = setTimeout(() => {
      setToast(null);
    }, TOAST_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [toast]);

  const watchesSession = overview?.play.kind === "available";
  useEffect(() => {
    if (!watchesSession) return;
    let current = true;
    const timer = setInterval(() => {
      if (document.hidden) return;
      gameSession().then(
        (session) => {
          if (!current) return;
          setOverview((known) => known && { ...known, session });
          if (session === "starting" || session === "running") {
            // It opened after all.
            setPlayResult((last) => (last?.outcome.kind === "notSeen" ? null : last));
          }
        },
        // The next tick tries again.
        () => undefined,
      );
    }, SESSION_POLL_MS);
    return () => {
      current = false;
      clearInterval(timer);
    };
  }, [watchesSession]);

  const cloud = useCloud({
    signedIn: community.server?.signedIn === true,
    idle: !occupied && library.content !== null,
    // Whatever changes may have to be sent.
    watched: [library.content, preferences, language],
    onView: async (view, asked) => {
      if (!asked && (view?.libraryChanged || view?.settingsChanged)) setToast(t.net.received);
      if (view?.failure?.subject === "signInNeeded") void community.reload();
      if (view?.settingsChanged) {
        setChosen(null);
        setChosenLanguage(null);
        await run(loadOverview);
      } else if (view?.libraryChanged) await refreshLibrary();
    },
  });

  const play = async (request: PlayRequest, profile?: number) => {
    setLaunching(true);
    setPlayResult(null);
    try {
      if (profile !== undefined && profile !== library.content?.activeProfile) {
        setLibrary({ content: await activateProfile(profile), failure: null });
      }
      const outcome = await requestPlay(request);
      if (outcome.kind === "applied") {
        const kept = request.conflicts.some((answer) => answer.keep);
        setToast(request.withMods ? t.applied : kept ? t.appliedKeeping : t.appliedWithoutMods);
      } else if (outcome.kind !== "started") setPlayResult({ request, outcome });
      else if (preferences.minimizeOnPlay) void getCurrentWindow().minimize();
      await run(loadOverview);
    } catch (error) {
      setPlayResult({ request, outcome: { kind: "failed", detail: String(error) } });
      await run(loadOverview);
    } finally {
      setLaunching(false);
    }
  };

  const askForLoader = (profile: number) => {
    const before = network.downloads?.length ?? 0;
    let after = before;
    void network
      .queue(async () => {
        const downloads = await bringLoader(profile);
        after = downloads.filter((item) => item.game === game).length;
        return downloads;
      })
      .then((done) => {
        if (done && after > before) setToast(t.ofGame[game].loaderComing);
        // Another profile may have had it already.
        else if (done) void refreshLibrary();
      });
  };

  const change = async (request: () => Promise<Library | null>, keepsReport = false) => {
    if (occupied) return false;
    setChanging(true);
    // What was turned on may no longer be. Failures stay until the user has seen them.
    if (!keepsReport) {
      setImportReport((last) =>
        last && last.failures.length > 0 ? { ...last, imported: [] } : null,
      );
      // Its question may no longer be about this profile.
      setPlayResult(null);
    }
    try {
      const content = await request();
      if (content) {
        setLibrary((last) => ({ content, failure: keepsReport ? last.failure : null }));
        // Only after something that the user did: GummiHub does not connect by itself.
        // In the other games, nobody has been told yet what would be downloaded.
        if (hasNetwork && content.lacksLoader && !library.content?.lacksLoader) {
          askForLoader(content.activeProfile);
        }
        // Home lists the files that GummiHub does not manage.
        if (content.external.length !== library.content?.external.length) {
          setOverview(await loadOverview());
        }
      }
      return content !== null;
    } catch (error) {
      const failure = asFailure(error);
      setLibrary((last) => ({
        content: LIBRARY_GONE.includes(failure.reason) ? null : last.content,
        failure,
      }));
      return false;
    } finally {
      setChanging(false);
    }
  };

  const addReady = (id: number, profile: number) => {
    const item = network.downloads?.find((known) => known.id === id);
    void change(async () => {
      const { library, imported, failures } = await addDownload(id, profile).catch(
        (error: unknown) => {
          // Its file may be gone.
          network.refresh();
          throw error;
        },
      );
      if (item && failures.length === 0) {
        const { name, file, received } = item;
        setAdded((last) => [...last, { id, name, file, size: received, at: new Date() }]);
      }
      // Several can end one after another.
      setImportReport((last) => ({
        imported: [...(last?.imported ?? []), ...imported],
        failures: [
          ...(last?.failures.filter((old) => !failures.some((item) => item.file === old.file)) ??
            []),
          ...failures,
        ],
      }));
      return library;
    }, true);
  };

  const [trail, setTrail] = useState<{ past: Route[]; now: Route | null; next: Route[] }>({
    past: [],
    now: null,
    next: [],
  });
  const chosenRoute = trail.now ?? { view: preferences.startView };
  const route: Route =
    hasNetwork || !NETWORK_VIEWS.includes(chosenRoute.view) ? chosenRoute : { view: "home" };
  const go = (view: View, tab?: string, into?: number) => {
    network.forgetFailure();
    setDetail(null);
    if (route.view === view && route.tab === tab && route.into === into) return;
    setTrail(({ past }) => ({
      past: [...past, route].slice(-50),
      now: { view, ...(tab !== undefined && { tab }), ...(into !== undefined && { into }) },
      next: [],
    }));
  };
  const back = () => {
    network.forgetFailure();
    setTrail((trail) => {
      const now = trail.past.at(-1);
      return now ? { past: trail.past.slice(0, -1), now, next: [route, ...trail.next] } : trail;
    });
  };
  const forward = () => {
    network.forgetFailure();
    setTrail((trail) => {
      const [now, ...next] = trail.next;
      return now ? { past: [...trail.past, route], now, next } : trail;
    });
  };

  const openProfile = async (profile: number, tab?: string) => {
    if (profile !== library.content?.activeProfile) {
      if (occupied || !(await change(() => activateProfile(profile), true))) return;
    }
    go("profile", tab);
  };

  const completeFromNetwork = async (profile: number) => {
    let failures: ImportReport["failures"] = [];
    const done = await network.queue(async () => {
      const result = await completeProfile(profile);
      failures = result.failures;
      return result.downloads;
    });
    if (failures.length > 0) setImportReport({ imported: [], failures });
    if (done) go("downloads");
  };

  // Each one is only tried once by itself. If it is refused, the user decides.
  const tried = useRef(new Set<number>());
  const active = library.content?.activeProfile;
  useEffect(() => {
    if (occupied || active === undefined) return;
    for (const id of tried.current) {
      // It is being downloaded again.
      if (network.downloads?.some((item) => item.id === id && item.stage !== "ready")) {
        tried.current.delete(id);
      }
    }
    // Whoever is reading a question answers it first.
    if (playResult) return;
    const next = network.downloads?.find(
      (item) =>
        item.stage === "ready" &&
        library.content?.profiles.some(({ id }) => id === item.profile) &&
        !tried.current.has(item.id),
    );
    if (!next) return;
    tried.current.add(next.id);
    queueMicrotask(() => {
      addReady(next.id, next.profile);
    });
  });

  // Only if the user asked for it in the settings.
  const askedAtStart = useRef(false);
  const mayAsk = overview !== null && network.explore !== null && community.server;
  useEffect(() => {
    if (!mayAsk || askedAtStart.current) return;
    askedAtStart.current = true;
    if (preferences.checkOnStart) void network.checkSources();
  });

  const changeSaves = async (request: () => Promise<string | null>) => {
    setChanging(true);
    setSavesResult(null);
    try {
      setSavesResult({ notice: await request() });
    } catch (error) {
      setSavesResult({ failure: asFailure(error) });
    } finally {
      setChanging(false);
    }
  };

  const recover = async (keepExternal: boolean) => {
    setRecovering(true);
    try {
      const outcome = await recoverInstallation(keepExternal);
      if (outcome.kind === "restored") {
        setOverview(outcome.overview);
        setCheckedAt(new Date());
        setRecoveryObstacle(null);
        await refreshLibrary();
      } else {
        setRecoveryObstacle(outcome);
      }
    } catch (error) {
      setRecoveryObstacle({ kind: "failed", detail: String(error) });
    } finally {
      setRecovering(false);
    }
  };

  const start = (request: () => Promise<Overview | null>) => () => {
    if (occupied) return;
    setPlayResult(null);
    setRecoveryObstacle(null);
    void run(request);
  };
  return {
    overview,
    checkedAt,
    failure,
    language,
    route,
    go,
    into: library.content?.profiles.find(({ id }) => id === route.into) ?? null,
    goBack: trail.past.length > 0 ? back : null,
    goForward: trail.next.length > 0 ? forward : null,
    preferences,
    prefer: (change) => {
      const next = { ...preferences, ...change };
      setChosen(next);
      setFailure(null);
      savePreferences(next).catch((error: unknown) => {
        setFailure(String(error));
      });
    },
    toast,
    say: setToast,
    detail,
    show: setDetail,
    forgetProblems: () => {
      setFailure(null);
      setLibrary((last) => (last.content ? { ...last, failure: null } : last));
      network.forgetFailure();
    },
    openProfile: (profile, tab) => void openProfile(profile, tab),
    busy: occupied,
    launching,
    playResult,
    dismissPlayResult: () => {
      setPlayResult(null);
    },
    library,
    importReport,
    dismissImportReport: () => {
      setImportReport(null);
    },
    bringIn: (request) => {
      if (occupied) return;
      setImportReport(null);
      void change(async () => {
        const report = await request();
        setImportReport(report && { ...report, own: true });
        return report && report.library;
      });
    },
    change,
    readFiles: async (request) => {
      if (occupied) return false;
      setReading(true);
      try {
        return await change(request);
      } finally {
        setReading(false);
      }
    },
    reading,
    pack,
    setPack,
    report: (failures) => {
      if (failures.length > 0) setImportReport({ imported: [], failures });
    },
    added,
    savesResult,
    network,
    community,
    cloud,
    addReady: (id, profile) => {
      if (!occupied) addReady(id, profile);
    },
    completeFromNetwork: (profile) => void completeFromNetwork(profile),
    game,
    hasNetwork,
    selectGame: (next) => {
      if (occupied || next === game) return;
      setPlayResult(null);
      setRecoveryObstacle(null);
      setImportReport(null);
      setSavesResult(null);
      setPack(null);
      setDetail(null);
      setAdded([]);
      setTrail({ past: [], now: { view: "home" }, next: [] });
      network.forgetFailure();
      void run(() => selectGame(next));
    },
    bringLoader: () => {
      if (active !== undefined) askForLoader(active);
    },
    changeSaves: (request) => {
      if (!occupied) void changeSaves(request);
    },
    recover: (keepExternal) => {
      if (!occupied) void recover(keepExternal);
    },
    recovering,
    recoveryObstacle,
    play: (request, profile) => {
      if (!occupied) void play(request, profile);
    },
    check: start(loadOverview),
    chooseFolder: start(() => chooseGameFolder(t.chooseFolderTitle(t.games[game]))),
    useAutomatic: start(returnToAutomaticDetection),
    replaceSettings: start(async () => {
      const result = await replaceSettingsFile();
      setChosenLanguage(null);
      return result;
    }),
    // Independent of checks, which can stall on a disconnected drive.
    changeLanguage: (next) => {
      setFailure(null);
      saveLanguage(next).then(
        () => {
          setChosenLanguage(next);
        },
        (error: unknown) => {
          setFailure(String(error));
        },
      );
    },
  };
}
