import { useCallback, useEffect, useRef, useState } from "react";
import { syncCloud, type CloudDecision, type CloudView } from "./community";
import { asFailure, type Failure } from "./ipc";

export interface CloudState {
  /** `null` until it is known, or if nothing is kept there. */
  view: CloudView | null;
  /** Why the last attempt did nothing. */
  failure: Failure | null;
  syncing: boolean;
  /** When the server last answered. */
  at: Date | null;
  /** Resolves to whether it was done. */
  sync: (decision?: CloudDecision) => Promise<boolean>;
}

interface Surroundings {
  signedIn: boolean;
  /** Nothing else is changing what is kept. */
  idle: boolean;
  watched: unknown[];
  /** `asked` is false when the change comes from another computer. */
  onView: (view: CloudView | null, asked: boolean) => Promise<void>;
}

/** Several changes in a row go together. */
const PAUSE_MS = 3000;

/** Keeps equal what the user has turned on. With nothing on, it does not connect by itself. */
export function useCloud({ signedIn, idle, watched, onView }: Surroundings): CloudState {
  const [view, setView] = useState<CloudView | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);
  const [syncing, setSyncing] = useState(false);
  const [at, setAt] = useState<Date | null>(null);
  const running = useRef(0);
  const latest = useRef(onView);
  useEffect(() => {
    latest.current = onView;
  });

  const request = useCallback(async (decision: CloudDecision | null, byItself: boolean) => {
    running.current += 1;
    setSyncing(true);
    try {
      const next = await syncCloud(decision, byItself);
      setFailure(null);
      // It had nothing to do, so it did not ask.
      if (next === null && byItself) return true;
      setView(next);
      if (next && !next.failure) setAt(new Date());
      await latest.current(next, decision !== null);
      return true;
    } catch (error) {
      setFailure(asFailure(error));
      return false;
    } finally {
      running.current -= 1;
      setSyncing(running.current > 0);
    }
  }, []);

  useEffect(() => {
    if (!signedIn || !idle) return;
    const timer = setTimeout(() => {
      void request(null, true);
    }, PAUSE_MS);
    return () => {
      clearTimeout(timer);
    };
    // The list always has the same length.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [signedIn, idle, request, ...watched]);

  return {
    view: signedIn ? view : null,
    failure,
    syncing,
    at,
    sync: useCallback((decision) => request(decision ?? null, false), [request]),
  };
}
