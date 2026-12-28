import { FolderOpen, FolderSearch, PackageMinus, RefreshCw } from "lucide-react";
import type { ReactNode } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import { openFolder, type InstallState, type Overview, type SteamStatus } from "../ipc";
import { playRequest } from "./playRequest";
import { canRemoveMods, stateText, toneOf } from "./stateText";

/** A mod folder can hold hundreds of files; the first ones are enough to recognise it. */
const MAX_LISTED_FILES = 8;

export function GameSettings({ overview }: { overview: Overview }) {
  const { t, language } = useText();
  const hub = useHub();
  const { busy, checkedAt } = hub;
  const { state, steam, location } = overview;
  const text = stateText(overview, t);
  return (
    <div className="columns">
      <section className="panel">
        <h2>{t.games[overview.game]}</h2>
        <p className="state" data-tone={toneOf(state)}>
          {text.title}
        </p>
        <p>{text.body}</p>
        {t.ofGame[overview.game].launchNote && <p>{t.ofGame[overview.game].launchNote}</p>}
        <p className="aside">{location.manual ? t.locationManual : t.locationAutomatic}</p>
        <p className="path aside">{location.folder ?? t.folderNone}</p>
        <div className="actions">
          <button type="button" aria-disabled={busy} onClick={hub.chooseFolder}>
            <FolderSearch aria-hidden="true" />
            {t.chooseFolder}
          </button>
          {location.manual && (
            <button type="button" aria-disabled={busy} onClick={hub.useAutomatic}>
              {t.useAutomatic}
            </button>
          )}
          {location.folder !== null && (
            <button type="button" onClick={() => void hub.network.ask(() => openFolder("game"))}>
              <FolderOpen aria-hidden="true" />
              {t.openFolder}
            </button>
          )}
          <button type="button" aria-disabled={busy} onClick={hub.check}>
            <RefreshCw aria-hidden="true" />
            {busy ? t.checking : t.checkAgain}
          </button>
        </div>
        <p role="status" className="aside">
          {checkedAt && !busy && t.checkedAt(checkedAt.toLocaleTimeString(language))}
        </p>
      </section>
      <section className="panel">
        <h2>{t.details}</h2>
        <dl className="facts">
          <Fact label={t.steamClient}>{steam.kind === "found" ? steam.root : t.steamMissing}</Fact>
          {steam.kind === "found" && (
            <Fact label={t.libraries}>
              <Libraries steam={steam} />
            </Fact>
          )}
          <Version state={state} />
          <Fact label={t.installedMods}>
            <p>{t.installedModsCount(overview.installedMods)}</p>
            {canRemoveMods(overview) && (
              <button
                type="button"
                className="small"
                aria-disabled={busy}
                onClick={() => {
                  hub.play(playRequest(false, false));
                }}
              >
                <PackageMinus aria-hidden="true" />
                {t.removeFromGame}
              </button>
            )}
          </Fact>
          {overview.unrecognisedFiles && (
            <Fact label={t.unrecognised}>
              <UnrecognisedFiles files={overview.unrecognisedFiles} />
            </Fact>
          )}
        </dl>
      </section>
    </div>
  );
}

function Libraries({ steam }: { steam: Extract<SteamStatus, { kind: "found" }> }) {
  const { t } = useText();
  return (
    <>
      <ul>
        {steam.libraries.map((library) => (
          <li key={library.path}>
            {library.path}
            {!library.available && <span className="aside"> ({t.libraryUnavailable})</span>}
          </li>
        ))}
      </ul>
      {steam.libraryListProblem !== null && <p className="warning">{t.libraryListProblem}</p>}
    </>
  );
}

function UnrecognisedFiles({ files }: { files: string[] }) {
  const { t } = useText();
  if (files.length === 0) return t.unrecognisedNone;
  const hidden = files.length - MAX_LISTED_FILES;
  return (
    <>
      <ul>
        {files.slice(0, MAX_LISTED_FILES).map((file) => (
          <li key={file}>{file}</li>
        ))}
      </ul>
      {hidden > 0 && <p>{t.andMore(hidden)}</p>}
      <p className="aside">{t.unrecognisedNote}</p>
    </>
  );
}

function Version({ state }: { state: InstallState }) {
  const { t } = useText();
  switch (state.kind) {
    case "ready":
    case "unverifiedVersion":
      return <Fact label={t.version}>{state.build ?? t.versionUnknown}</Fact>;
    case "updatePending": {
      const installed = state.installed ?? t.versionUnknown;
      const { target } = state;
      return (
        <Fact label={t.version}>
          {target === null || target === installed ? installed : t.versionTarget(installed, target)}
        </Fact>
      );
    }
    default:
      return null;
  }
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{children}</dd>
    </div>
  );
}
