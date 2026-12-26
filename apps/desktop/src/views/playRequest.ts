import type { PlayRequest } from "../ipc";

/** A first request, before the user has answered any question. */
export function playRequest(withMods: boolean, launch: boolean): PlayRequest {
  return {
    withMods,
    launch,
    acceptUnverified: false,
    acceptExternal: false,
    acceptNoCopy: false,
    conflicts: [],
    launchCancelled: false,
  };
}
