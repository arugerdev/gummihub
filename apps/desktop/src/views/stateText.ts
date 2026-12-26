import type { Messages } from "../i18n";
import type { InstallState, Overview } from "../ipc";

/** Title and explanation of an installation state. */
export function stateText({ state, steam }: Overview, t: Messages) {
  if (state.kind === "notFound" && steam.kind === "notFound") return t.state.notFoundWithoutSteam;
  if (state.kind === "updatePending" && state.inProgress) return t.state.updateRunning;
  return t.state[state.kind];
}

export function toneOf({ kind }: InstallState) {
  if (kind === "ready" || kind === "unverifiedVersion") return "good";
  return kind === "downloading" || kind === "updatePending" ? "waiting" : "problem";
}

export const needsFolder = ({ kind }: InstallState) =>
  kind === "notFound" || kind === "folderMissing" || kind === "notTheGame";

/** Whether what GummiHub put in the game can be taken out now. */
export const canRemoveMods = ({ installedMods, state, play, session }: Overview) =>
  installedMods > 0 &&
  state.kind !== "accessDenied" &&
  ["available", "notPlayable", "outsideSteam"].includes(play.kind) &&
  session !== "running" &&
  session !== "starting";
