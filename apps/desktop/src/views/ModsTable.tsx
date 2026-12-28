import {
  ArrowDown,
  ArrowUp,
  Compass,
  EllipsisVertical,
  FileArchive,
  FileUp,
  FolderInput,
  ListChecks,
  Plus,
  RefreshCw,
  Search,
  Trash2,
} from "lucide-react";
import { useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  downloadFile,
  importMods,
  setModEnabled,
  setModPriority,
  updateMod,
  type Library,
  type Mod,
  type Update,
} from "../ipc";
import { Menu } from "../ui/Menu";
import type { Network } from "../useNetwork";
import { fileSize } from "./format";

const FILTERS = ["all", "on", "off", "overlapping"] as const;
type Filter = (typeof FILTERS)[number];

const MATCHES: Record<Filter, (mod: Mod) => boolean> = {
  all: () => true,
  on: (mod) => mod.enabled,
  off: (mod) => !mod.enabled,
  overlapping: (mod) => mod.overlaps.length > 0,
};

/** The download of that later version, unless it failed and can be asked for again. */
export const queuedUpdate = (network: Network, update: Update) =>
  network.downloads?.find(
    ({ stage, origin }) =>
      stage !== "failed" &&
      origin.provider === update.provider &&
      origin.project === update.project &&
      origin.release === update.tag,
  );

export function wantedUpdate({ provider, project, tag, modId }: Update, file: string) {
  return { provider, project, tag, file, versionOf: modId };
}

export function ModsTable({ library }: { library: Library }) {
  const { t, language } = useText();
  const hub = useHub();
  const { network, busy } = hub;
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const profile = library.activeProfile;
  const wanted = search.trim().toLocaleLowerCase(language);
  const shown = library.mods
    .filter((mod) => MATCHES[filter](mod) && mod.name.toLocaleLowerCase(language).includes(wanted))
    .sort((a, b) => (a.priority ?? Infinity) - (b.priority ?? Infinity) || 0);
  const on = library.mods.filter((mod) => mod.enabled).length;
  const { files } = t.ofGame[hub.game];
  const updates = network.explore?.updates ?? [];
  const direct = updates.filter((item) => item.file !== null && !queuedUpdate(network, item));

  const add = (
    <Menu
      label={t.addMods}
      className="primary"
      items={[
        {
          label: t.importMods(files),
          icon: FileArchive,
          disabled: busy,
          onSelect: () => {
            hub.bringIn(() => importMods(t.importTitle(files), false));
          },
        },
        {
          label: t.importFolder,
          icon: FolderInput,
          disabled: busy,
          onSelect: () => {
            hub.bringIn(() => importMods(t.importFolderTitle, true));
          },
        },
        ...(hub.hasNetwork
          ? [
              {
                label: t.searchInExplore,
                icon: Compass,
                onSelect: () => {
                  hub.go("explore", undefined, profile);
                },
              },
            ]
          : []),
      ]}
    >
      <Plus aria-hidden="true" />
      {t.addMods}
    </Menu>
  );
  if (library.mods.length === 0) {
    return (
      <div className="empty">
        <p>{t.modsEmpty(files)}</p>
        {add}
      </div>
    );
  }

  return (
    <>
      <div className="toolbar">
        <label className="grow with-icon">
          <span className="visually-hidden">{t.searchHere}</span>
          <Search aria-hidden="true" />
          <input
            type="search"
            placeholder={t.searchHere}
            value={search}
            onChange={(event) => {
              setSearch(event.target.value);
            }}
          />
        </label>
        <label>
          <span className="visually-hidden">{t.show}</span>
          <select
            value={filter}
            onChange={(event) => {
              setFilter(event.target.value as Filter);
            }}
          >
            {FILTERS.map((name) => (
              <option key={name} value={name}>
                {t.filters[name]}
              </option>
            ))}
          </select>
        </label>
        {direct.length > 0 && (
          <button
            type="button"
            onClick={() => {
              void network.queue(async () => {
                let list = network.downloads ?? [];
                for (const item of direct) {
                  list = await downloadFile(profile, wantedUpdate(item, item.file ?? ""));
                }
                return list;
              });
            }}
          >
            <RefreshCw aria-hidden="true" />
            {t.updateAll(direct.length)}
          </button>
        )}
        {add}
      </div>
      {shown.length === 0 ? (
        <p className="empty">{t.nothingFound}</p>
      ) : (
        <div className="table-box">
          <table>
            <thead>
              <tr>
                <th scope="col">{t.columns.active}</th>
                <th scope="col">{t.columns.name}</th>
                <th scope="col">{t.columns.version}</th>
                <th scope="col">{t.columns.status}</th>
                {on > 1 && <th scope="col">{t.columns.priority}</th>}
                <th scope="col">
                  <span className="visually-hidden">{t.moreOptions}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {shown.map((mod) => (
                <ModRow
                  key={mod.id}
                  mod={mod}
                  profile={profile}
                  on={on}
                  update={updates.find((item) => item.modId === mod.id)}
                />
              ))}
            </tbody>
          </table>
        </div>
      )}
      {on > 1 && <p className="aside">{t.orderNote}</p>}
    </>
  );
}

interface RowProps {
  mod: Mod;
  profile: number;
  /** How many mods are on. */
  on: number;
  update: Update | undefined;
}

function ModRow({ mod, profile, on, update }: RowProps) {
  const { t, language } = useText();
  const hub = useHub();
  const { busy } = hub;
  const { priority } = mod;
  const version = mod.versions.find((candidate) => candidate.id === mod.version);
  const detail = () => {
    hub.show({ kind: "mod", id: mod.id });
  };
  const move = (place: number) => () => {
    if (place >= 1 && place <= on) void hub.change(() => setModPriority(profile, mod.id, place));
  };
  return (
    <tr className={mod.enabled ? undefined : "off"}>
      <td>
        <input
          type="checkbox"
          role="switch"
          className="switch"
          aria-label={mod.name}
          checked={mod.enabled}
          aria-disabled={busy}
          onChange={(event) => {
            const enabled = event.target.checked;
            if (enabled && version && !version.allowed) hub.show({ kind: "consent", id: mod.id });
            else void hub.change(() => setModEnabled(profile, mod.id, enabled));
          }}
        />
      </td>
      <th scope="row">
        <button type="button" className="link mod-name" onClick={detail}>
          {mod.name}
        </button>
        {version && (
          <p className="aside">
            {fileSize(version.size, language)}
            {version.kind !== "content" && `. ${t.modKind[version.kind]}`}
            {mod.overlaps.length > 0 && `. ${t.filters.overlapping}`}
          </p>
        )}
      </th>
      <td>{version?.number ?? version?.origin?.release ?? t.noVersion}</td>
      <td>
        <Status mod={mod} update={update} profile={profile} />
      </td>
      {on > 1 && (
        <td>
          {priority !== null && (
            <div className="order">
              <span>{priority}</span>
              <button
                type="button"
                className="plain"
                aria-label={t.moveUp(mod.name)}
                title={t.moveUp(mod.name)}
                aria-disabled={busy || priority === 1}
                onClick={move(priority - 1)}
              >
                <ArrowUp aria-hidden="true" />
              </button>
              <button
                type="button"
                className="plain"
                aria-label={t.moveDown(mod.name)}
                title={t.moveDown(mod.name)}
                aria-disabled={busy || priority === on}
                onClick={move(priority + 1)}
              >
                <ArrowDown aria-hidden="true" />
              </button>
            </div>
          )}
        </td>
      )}
      <td>
        <Menu
          label={t.actionOn(t.moreOptions, mod.name)}
          className="icon-button plain"
          items={[
            { label: t.manage, icon: ListChecks, onSelect: detail },
            {
              label: t.updateMod,
              icon: FileUp,
              disabled: busy,
              onSelect: () => {
                void hub.change(() => updateMod(profile, mod.id, t.updateTitle(mod.name)));
              },
            },
            null,
            {
              label: t.uninstall,
              icon: Trash2,
              danger: true,
              onSelect: () => {
                hub.show({ kind: "removeMod", id: mod.id });
              },
            },
          ]}
        >
          <EllipsisVertical aria-hidden="true" />
        </Menu>
      </td>
    </tr>
  );
}

/** The one thing that matters most about the mod now. */
function Status({
  mod,
  update,
  profile,
}: {
  mod: Mod;
  update: Update | undefined;
  profile: number;
}) {
  const { t } = useText();
  const hub = useHub();
  const { network } = hub;
  const version = mod.versions.find((candidate) => candidate.id === mod.version);
  if (!version) return null;
  if (!version.available) return <span className="badge warn">{t.modState.fileMissing}</span>;
  if (!version.forThisGame) return <span className="badge warn">{t.modState.otherGame}</span>;
  if (mod.enabled && !version.allowed) {
    return (
      <button
        type="button"
        className="small accent"
        aria-label={t.actionOn(t.modState.review, mod.name)}
        onClick={() => {
          hub.show({ kind: "consent", id: mod.id });
        }}
      >
        {t.modState.review}
      </button>
    );
  }
  if (update) {
    const queued = queuedUpdate(network, update);
    if (queued) return <span className="badge">{t.downloadStage[queued.stage]}</span>;
    return (
      <button
        type="button"
        className="small accent"
        aria-label={t.actionOn(t.newVersion(update.label), mod.name)}
        title={t.newVersion(update.label)}
        onClick={() => {
          const { file } = update;
          if (file === null) hub.show({ kind: "mod", id: mod.id });
          else void network.queue(() => downloadFile(profile, wantedUpdate(update, file)));
        }}
      >
        {t.modState.update}
      </button>
    );
  }
  const { origin } = version;
  const followed = network.explore?.sources.some(
    ({ provider, project }) => provider === origin?.provider && project === origin.project,
  );
  return followed ? (
    <span className="badge good">{t.modState.current}</span>
  ) : (
    <span className="aside">{origin ? t.provider[origin.provider] : t.modState.local}</span>
  );
}
