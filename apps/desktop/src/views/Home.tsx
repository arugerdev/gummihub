import {
  EllipsisVertical,
  FolderOpen,
  Gamepad2,
  PackageMinus,
  Play,
  RefreshCw,
} from "lucide-react";
import { canPlay, useHub } from "../hub";
import { useText } from "../i18n";
import {
  activateProfile,
  openFolder,
  type InstallState,
  type Library,
  type Overview,
} from "../ipc";
import { Landscape } from "../ui/Cover";
import { Menu } from "../ui/Menu";
import { useArtwork, useOwnBackdrop } from "../ui/picture";
import { TechnicalDetail } from "../TechnicalDetail";
import { Alerts } from "./Alerts";
import { Recovery } from "./Recovery";
import { dayAndTime, fileSize, list } from "./format";
import { playRequest } from "./playRequest";
import { canRemoveMods, needsFolder, stateText, toneOf } from "./stateText";

export function Home({ overview }: { overview: Overview }) {
  const { t, language } = useText();
  const hub = useHub();
  const { state, play, session, location } = overview;
  const logo = useArtwork("logo");
  const text = stateText(overview, t);
  const tone = toneOf(state);
  const library = hub.library.content;
  const ready = canPlay(overview);
  const played = Math.max(0, ...(library?.profiles.map(({ playedAt }) => playedAt ?? 0) ?? []));

  return (
    <>
      <Backdrop />
      <div className="home-body">
        <Alerts />
        {play.kind === "interrupted" && <Recovery />}
        <h1>{logo ? <img src={logo} alt={t.games[overview.game]} /> : t.games[overview.game]}</h1>
        {played > 0 && <p>{t.lastPlayed(dayAndTime(played, language))}</p>}
        {tone === "good" ? (
          <details>
            <summary className="state" data-tone={tone}>
              {text.title}
            </summary>
            <p>{text.body}</p>
          </details>
        ) : (
          <section className="panel">
            <h2 className="state" data-tone={tone}>
              {text.title}
            </h2>
            <p>{text.body}</p>
            <StateDetail state={state} />
            <div className="actions">
              {needsFolder(state) && (
                <button
                  type="button"
                  className="primary"
                  aria-disabled={hub.busy}
                  onClick={hub.chooseFolder}
                >
                  {t.chooseFolder}
                </button>
              )}
              <button
                type="button"
                className={needsFolder(state) ? undefined : "primary"}
                aria-disabled={hub.busy}
                onClick={hub.check}
              >
                {hub.busy && !hub.recovering ? t.checking : t.checkAgain}
              </button>
              {location.manual && (
                <button type="button" aria-disabled={hub.busy} onClick={hub.useAutomatic}>
                  {t.useAutomatic}
                </button>
              )}
            </div>
          </section>
        )}
        <Obstacle overview={overview} />
        {ready && library && (
          <>
            <ProfileChoice library={library} />
            <PendingChanges library={library} />
            <KeptSettings files={library.keptSettings} />
          </>
        )}
        {(ready || session === "running" || session === "starting") && (
          <div className="play-row">
            <button
              type="button"
              className="primary play"
              aria-disabled={hub.busy || !ready || !library}
              onClick={() => {
                if (ready && library) hub.play(playRequest(true, true));
              }}
            >
              <Play aria-hidden="true" fill="currentcolor" />
              {hub.launching
                ? t.launching
                : session === "running"
                  ? t.playing
                  : session === "starting"
                    ? t.opening
                    : t.play}
            </button>
            <Menu
              label={t.playOptions}
              items={[
                {
                  label: t.playWithoutMods,
                  icon: Gamepad2,
                  disabled: hub.busy || !ready,
                  onSelect: () => {
                    hub.play(playRequest(false, true));
                  },
                },
                {
                  label: t.removeFromGame,
                  icon: PackageMinus,
                  disabled: hub.busy || !canRemoveMods(overview),
                  onSelect: () => {
                    hub.play(playRequest(false, false));
                  },
                },
                null,
                {
                  label: t.checkAgain,
                  icon: RefreshCw,
                  disabled: hub.busy,
                  onSelect: hub.check,
                },
                {
                  label: t.openGameFolder,
                  icon: FolderOpen,
                  onSelect: () => void hub.network.ask(() => openFolder("game")),
                },
              ]}
            >
              <EllipsisVertical aria-hidden="true" />
            </Menu>
          </div>
        )}
      </div>
    </>
  );
}

function Backdrop() {
  const { preferences } = useHub();
  const wanted = preferences.backdrop;
  const hero = useArtwork(wanted === "steam" ? "hero" : null);
  const own = useOwnBackdrop(wanted === "picture");
  const url = wanted === "steam" ? hero : wanted === "picture" ? own : null;
  return (
    <div className="backdrop" aria-hidden="true">
      {url ? <img src={url} alt="" /> : url === null && <Landscape scene="night" />}
    </div>
  );
}

/** Why the game cannot be opened although its files are right. */
function Obstacle({ overview }: { overview: Overview }) {
  const { t } = useText();
  const { play, session, steam } = overview;
  return (
    <div role="status">
      {play.kind === "available" && session === "unknown" && <p>{t.sessionUnknown}</p>}
      {play.kind === "outsideSteam" && (
        <p>{steam.kind === "found" ? t.playOutsideSteam : t.playWithoutSteam}</p>
      )}
      {play.kind === "busy" && <p>{t.playBusy}</p>}
      {play.kind === "unreadable" && (
        <>
          <p>{t.playUnreadable}</p>
          <TechnicalDetail label={t.technicalDetail} text={play.detail} />
        </>
      )}
    </div>
  );
}

/** Choosing a profile changes nothing in the game until it is played. */
function ProfileChoice({ library }: { library: Library }) {
  const { t } = useText();
  const hub = useHub();
  const missing = library.profiles.find(({ id }) => id === library.activeProfile)?.missing ?? [];
  return (
    <>
      <label className="field">
        <span>{t.activeProfile}</span>
        <select
          value={library.activeProfile}
          disabled={hub.launching}
          onChange={(event) => {
            const profile = Number(event.target.value);
            void hub.change(() => activateProfile(profile));
          }}
        >
          {library.profiles.map((profile) => (
            <option key={profile.id} value={profile.id}>
              {profile.name} ({t.modCount(profile.mods.length)})
            </option>
          ))}
        </select>
      </label>
      {missing.length > 0 && (
        <p className="warning">
          {t.profileIncomplete(missing.length)}{" "}
          <button
            type="button"
            className="link"
            onClick={() => {
              hub.go("profile");
            }}
          >
            {t.solveIt}
          </button>
        </p>
      )}
    </>
  );
}

/** What playing with the active profile will change in the game folder. */
function PendingChanges({ library }: { library: Library }) {
  const { t, language } = useText();
  const { go } = useHub();
  const { installed } = library;
  if (library.mods.length === 0) {
    return (
      <p>
        {t.noModsYet}{" "}
        <button
          type="button"
          className="link"
          onClick={() => {
            go("profile");
          }}
        >
          {t.addMods}
        </button>
      </p>
    );
  }
  if (installed.kind !== "different") return null;
  const { added, removed, otherGames, rearranged, bytes } = installed;
  const games = otherGames.map((game) => t.games[game]);
  return (
    <details>
      <summary>{t.pendingChanges(games.length > 0 ? 0 : added.length + removed.length)}</summary>
      <ul>
        {added.length > 0 && (
          <li>{t.pendingAdded(list(added, language), fileSize(bytes, language))}</li>
        )}
        {removed.length > 0 && <li>{t.pendingRemoved(list(removed, language))}</li>}
        {games.length > 0 && <li>{t.pendingOtherGames(list(games, language))}</li>}
        {rearranged && <li>{t.pendingRearranged}</li>}
      </ul>
    </details>
  );
}

/** Settings of UE4SS or its mods that someone edited. */
function KeptSettings({ files }: { files: string[] }) {
  const { t } = useText();
  const hub = useHub();
  if (files.length === 0) return null;
  return (
    <details>
      <summary>{t.keptSettings(files.length)}</summary>
      <div className="stack">
        <p>{t.keptSettingsBody}</p>
        <ul>
          {files.map((file) => (
            <li key={file} className="path">
              {file}
            </li>
          ))}
        </ul>
        <div className="actions">
          <button
            type="button"
            aria-disabled={hub.busy}
            onClick={() => {
              const conflicts = files.map((path) => ({ path, keep: false }));
              hub.play({ ...playRequest(true, false), conflicts });
            }}
          >
            {t.keptSettingsReplace}
          </button>
        </div>
      </div>
    </details>
  );
}

function StateDetail({ state }: { state: InstallState }) {
  const { t, language } = useText();
  switch (state.kind) {
    case "downloading": {
      if (!state.progress) return null;
      const { downloaded, total } = state.progress;
      if (downloaded === null) return <p>{t.downloadSize(fileSize(total, language))}</p>;
      const label = t.downloadProgress(fileSize(downloaded, language), fileSize(total, language));
      return (
        <div>
          <progress value={downloaded} max={total} aria-label={label} />
          <p>{label}</p>
          <p className="aside">{t.downloadNote}</p>
        </div>
      );
    }
    case "notTheGame":
    case "damaged":
      return state.missing.length === 0 ? null : (
        <div>
          <p>{t.missingFiles}</p>
          <ul>
            {state.missing.map((file) => (
              <li key={file} className="path">
                {file}
              </li>
            ))}
          </ul>
        </div>
      );
    case "accessDenied":
    case "unreadable":
      return (
        <div>
          <p>{t.affectedPath}</p>
          <p className="path">{state.path}</p>
          {state.kind === "unreadable" && <p className="aside">{state.detail}</p>}
        </div>
      );
    default:
      return null;
  }
}
