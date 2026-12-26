import { useCallback, useEffect, useRef, useState } from "react";
import type { CommunityServer } from "./community";
import {
  asFailure,
  loadDownloads,
  loadExplore,
  openPage,
  refreshSources,
  type Download,
  type Explore,
  type Failure,
  type Library,
  type Provider,
  type SourcesReport,
} from "./ipc";

export interface Network {
  explore: Explore | null;
  setExplore: (explore: Explore) => void;
  /** Oldest first. `null` until they are read. */
  downloads: Download[] | null;
  /** Why the last request was not done. */
  failure: Failure | null;
  forgetFailure: () => void;
  /** Why the sources or the queue cannot be used. */
  unavailable: Failure | null;
  /** Something is waiting for an answer from the internet. */
  asking: boolean;
  /** Runs a request that can wait for the internet. Resolves to whether it was done. */
  ask: (request: () => Promise<unknown>) => Promise<boolean>;
  /** The same for one that answers with the queue. */
  queue: (request: () => Promise<Download[]>) => Promise<boolean>;
  open: (provider: Provider, project: string | null) => void;
  /** Asks all the sources what they have now. */
  checkSources: () => Promise<boolean>;
  /** Those that did not answer the last time. */
  silent: SourcesReport["failures"];
  forgetSilent: () => void;
  /** Reads the queue again. */
  refresh: () => void;
  /** Bytes per second of each download that is on its way. */
  pace: Record<number, number>;
}

const POLL_MS = 700;
const RETRY_MS = 4000;
/** Weight of the last measure: the speed that is shown should not jump. */
const FRESH = 0.3;
const MOVING: Download["stage"][] = ["waiting", "downloading", "checking"];

export function useNetwork(
  library: Library | null,
  server: CommunityServer | null | undefined,
): Network {
  const [explore, setExplore] = useState<Explore | null>(null);
  const [downloads, setDownloads] = useState<Download[] | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);
  const [unavailable, setUnavailable] = useState<Failure | null>(null);
  const [asking, setAsking] = useState(false);
  const [silent, setSilent] = useState<SourcesReport["failures"]>([]);
  const [pace, setPace] = useState<Record<number, number>>({});
  const measured = useRef(new Map<number, { at: number; received: number; pace: number }>());
  // An answer about how the queue was before the last request arrives late.
  const turn = useRef(0);

  const refreshDownloads = useCallback(() => {
    const mine = ++turn.current;
    return loadDownloads().then(
      (list) => {
        if (mine !== turn.current) return;
        const at = performance.now();
        const next: typeof measured.current = new Map();
        for (const { id, stage, received } of list) {
          if (stage !== "downloading") continue;
          const last = measured.current.get(id);
          if (!last || received < last.received) {
            next.set(id, { at, received, pace: 0 });
          } else {
            const now = ((received - last.received) * 1000) / Math.max(at - last.at, 1);
            const pace = last.pace === 0 ? now : last.pace + (now - last.pace) * FRESH;
            next.set(id, { at, received, pace });
          }
        }
        measured.current = next;
        setPace(Object.fromEntries([...next].map(([id, item]) => [id, item.pace])));
        setDownloads(list);
        setUnavailable(null);
      },
      (error: unknown) => {
        setUnavailable(asFailure(error));
      },
    );
  }, []);

  // It depends on what is in the library and on who has signed in.
  const [turns, setTurns] = useState(0);
  useEffect(() => {
    let current = true;
    loadExplore().then(
      (result) => {
        if (current) setExplore(result);
      },
      (error: unknown) => {
        if (current) setUnavailable(asFailure(error));
      },
    );
    void refreshDownloads();
    return () => {
      current = false;
    };
  }, [library, server, turns, refreshDownloads]);

  // Another window may have the queue, and it can be closed at any time.
  const blocked = unavailable !== null;
  useEffect(() => {
    if (!blocked) return;
    const timer = setInterval(() => {
      setTurns((last) => last + 1);
    }, RETRY_MS);
    return () => {
      clearInterval(timer);
    };
  }, [blocked]);

  const moving = downloads?.some((item) => MOVING.includes(item.stage)) ?? false;
  useEffect(() => {
    if (!moving) return;
    const timer = setInterval(() => void refreshDownloads(), POLL_MS);
    return () => {
      clearInterval(timer);
    };
  }, [moving, refreshDownloads]);

  const attempt = async (request: () => Promise<unknown>) => {
    setFailure(null);
    try {
      await request();
      return true;
    } catch (error) {
      setFailure(asFailure(error));
      return false;
    }
  };

  const ask = async (request: () => Promise<unknown>) => {
    if (asking) return false;
    setAsking(true);
    const done = await attempt(request);
    setAsking(false);
    return done;
  };

  return {
    explore,
    setExplore,
    downloads,
    failure,
    forgetFailure: () => {
      setFailure(null);
    },
    unavailable,
    asking,
    ask,
    checkSources: () =>
      ask(async () => {
        setSilent([]);
        const { explore, failures } = await refreshSources();
        setExplore(explore);
        setSilent(failures);
      }),
    silent,
    forgetSilent: () => {
      setSilent([]);
    },
    refresh: () => void refreshDownloads(),
    pace,
    queue: (request) =>
      attempt(async () => {
        const list = await request();
        turn.current++;
        setDownloads(list);
      }),
    open: (provider, project) => {
      void attempt(() => openPage(provider, project));
    },
  };
}
