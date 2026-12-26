import { FileInput, LayoutGrid, List, Play, Plus, Search } from "lucide-react";
import { useState } from "react";
import { canPlay, useHub } from "../hub";
import { useText } from "../i18n";
import { loadLibrary, openPack, type Profile } from "../ipc";
import { Cover } from "../ui/Cover";
import { PackImport } from "./PackImport";
import { ProfileMenu } from "./ProfileMenu";
import { dayAndTime } from "./format";
import { playRequest } from "./playRequest";

const LAYOUT_KEY = "profiles-as-list";

export function Profiles() {
  const { t, language } = useText();
  const hub = useHub();
  const [search, setSearch] = useState("");
  const [order, setOrder] = useState<"recent" | "name">("recent");
  const [asList, setAsList] = useState(() => localStorage.getItem(LAYOUT_KEY) === "true");
  const library = hub.library.content;
  const arrange = (list: boolean) => {
    setAsList(list);
    localStorage.setItem(LAYOUT_KEY, String(list));
  };
  if (!library) return <h1>{t.views.profiles}</h1>;

  const wanted = search.trim().toLocaleLowerCase(language);
  const shown = library.profiles
    .filter((profile) => profile.name.toLocaleLowerCase(language).includes(wanted))
    .sort(
      (a, b) =>
        (order === "recent" ? (b.playedAt ?? 0) - (a.playedAt ?? 0) : 0) ||
        a.name.localeCompare(b.name, language, { numeric: true }),
    );
  const importPack = () => {
    void hub.readFiles(async () => {
      const pack = await openPack(t.importProfileTitle);
      if (!pack) return null;
      hub.setPack(pack);
      // Checking its files may have found that some were altered.
      return loadLibrary();
    });
  };

  return (
    <>
      <header className="heading">
        <h1>
          {t.views.profiles} <span className="count">{library.profiles.length}</span>
        </h1>
        <div className="actions">
          <button type="button" aria-disabled={hub.busy} onClick={importPack}>
            <FileInput aria-hidden="true" />
            {t.importProfile}
          </button>
          <button
            type="button"
            className="primary"
            onClick={() => {
              hub.show({ kind: "newProfile" });
            }}
          >
            <Plus aria-hidden="true" />
            {t.createProfile}
          </button>
        </div>
      </header>
      <div className="toolbar">
        <label className="grow with-icon">
          <span className="visually-hidden">{t.searchProfile}</span>
          <Search aria-hidden="true" />
          <input
            type="search"
            placeholder={t.searchProfile}
            value={search}
            onChange={(event) => {
              setSearch(event.target.value);
            }}
          />
        </label>
        <label>
          <span className="visually-hidden">{t.sortBy}</span>
          <select
            value={order}
            onChange={(event) => {
              setOrder(event.target.value === "name" ? "name" : "recent");
            }}
          >
            <option value="recent">{t.lastUsedFirst}</option>
            <option value="name">{t.byName}</option>
          </select>
        </label>
        <div className="segmented" role="group" aria-label={t.layout}>
          <button
            type="button"
            className="icon-button"
            aria-label={t.asGrid}
            title={t.asGrid}
            aria-pressed={!asList}
            onClick={() => {
              arrange(false);
            }}
          >
            <LayoutGrid aria-hidden="true" />
          </button>
          <button
            type="button"
            className="icon-button"
            aria-label={t.asList}
            title={t.asList}
            aria-pressed={asList}
            onClick={() => {
              arrange(true);
            }}
          >
            <List aria-hidden="true" />
          </button>
        </div>
      </div>
      {shown.length === 0 && <p className="empty">{t.noProfileFound}</p>}
      <ul className={asList ? "cards list" : "cards"}>
        {shown.map((profile) => (
          <ProfileCard
            key={profile.id}
            profile={profile}
            active={profile.id === library.activeProfile}
          />
        ))}
      </ul>
      {hub.pack && <PackImport pack={hub.pack} profiles={library.profiles} />}
    </>
  );
}

function ProfileCard({ profile, active }: { profile: Profile; active: boolean }) {
  const { t, language } = useText();
  const hub = useHub();
  const ready = canPlay(hub.overview);
  return (
    <li className={active ? "card chosen" : "card"}>
      <Cover cover={profile.cover} seed={profile.id} />
      <div className="card-text">
        <h2>
          <button
            type="button"
            className="card-open"
            onClick={() => {
              hub.openProfile(profile.id);
            }}
          >
            {profile.name}
          </button>
        </h2>
        <p className="aside">
          {t.modCount(profile.mods.length)}
          {profile.playedAt !== null && `. ${t.lastPlayed(dayAndTime(profile.playedAt, language))}`}
        </p>
        {active && (
          <p>
            <span className="badge good">{t.active}</span>
          </p>
        )}
        {profile.missing.length > 0 && (
          <p className="warning">{t.missingCount(profile.missing.length)}</p>
        )}
      </div>
      <div className="card-actions">
        <button
          type="button"
          className={active ? "primary" : "accent"}
          aria-label={t.actionOn(t.play, profile.name)}
          aria-disabled={hub.busy}
          onClick={() => {
            if (ready) hub.play(playRequest(true, true), profile.id);
            // There it says why it cannot be opened.
            else if (!hub.busy) hub.go("home");
          }}
        >
          <Play aria-hidden="true" />
          {t.play}
        </button>
        <ProfileMenu profile={profile} />
      </div>
    </li>
  );
}
