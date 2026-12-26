import { useCallback, useEffect, useState } from "react";
import {
  askCommunity,
  loadCommunity,
  recalledMods,
  type Answers,
  type CommunityServer,
  type Me,
  type Question,
  type RecalledMod,
} from "./community";
import { useHub } from "./hub";
import { asFailure, type Failure, type Library } from "./ipc";

export interface CommunityState {
  /** `null` if none has been chosen, `undefined` until it is known. */
  server: CommunityServer | null | undefined;
  /** Whoever has signed in, once the server has said it. */
  me: Me | null;
  setMe: (me: Me | null) => void;
  /** Goes up when something changes, so that what is on screen is asked for again. */
  turn: number;
  changed: () => void;
  /** Reads again which server there is and whether there is a session. Does not connect. */
  reload: () => Promise<void>;
  /** What there is in the library that was withdrawn for being harmful. */
  recalled: RecalledMod[];
}

export function useCommunityState(library: Library | null): CommunityState {
  const [server, setServer] = useState<CommunityServer | null>();
  const [me, setMe] = useState<Me | null>(null);
  const [turn, setTurn] = useState(0);
  const reload = useCallback(
    () =>
      loadCommunity().then(
        (found) => {
          setServer(found);
          if (!found?.signedIn) setMe(null);
          setTurn((last) => last + 1);
        },
        () => {
          setServer(null);
        },
      ),
    [],
  );
  useEffect(() => {
    void reload();
  }, [reload]);
  const [recalled, setRecalled] = useState<RecalledMod[]>([]);
  const address = server?.address;
  useEffect(() => {
    if (!library) return;
    let current = true;
    recalledMods().then(
      (found) => {
        if (current) setRecalled(found);
      },
      // It is asked for again with the next change.
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, [library, address]);
  return {
    recalled,
    server,
    me,
    setMe,
    turn,
    changed: useCallback(() => {
      setTurn((last) => last + 1);
    }, []),
    reload,
  };
}

interface Answer<Value> {
  key: string;
  value: Value | null;
  failure: Failure | null;
}

/** What the server answers. While it is asked again, the last answer to the same stays. */
export function useAnswer<Kind extends keyof Answers>(kind: Kind, call: Question | null) {
  const { turn, reload } = useHub().community;
  const key = JSON.stringify(call);
  const [answer, setAnswer] = useState<Answer<Answers[Kind]> | null>(null);
  useEffect(() => {
    if (call === null) return;
    let current = true;
    askCommunity(kind, call).then(
      (value) => {
        if (current) setAnswer({ key, value, failure: null });
      },
      (error: unknown) => {
        if (!current) return;
        const failure = asFailure(error);
        setAnswer({ key, value: null, failure });
        // The session has ended.
        if (failure.reason === "community" && failure.subject === "signInNeeded") void reload();
      },
    );
    return () => {
      current = false;
    };
    // `key` says when it is another question.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, turn]);
  const known = answer?.key === key ? answer : null;
  return { value: known?.value ?? null, failure: known?.failure ?? null };
}

/** Who has signed in. Only asked for where it is needed. */
export function useMe() {
  const { server, me, setMe } = useHub().community;
  const { value, failure } = useAnswer("me", server?.signedIn ? { do: "me" } : null);
  useEffect(() => {
    if (value) setMe(value);
  }, [value, setMe]);
  return { me: server?.signedIn ? (value ?? me) : null, failure };
}
