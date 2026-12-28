import { ChevronRight, Download, GitCompare, History, Package, Play } from "lucide-react";
import { useState } from "react";
import { canPlay, useHub } from "../hub";
import { useText } from "../i18n";
import {
  adoptExternalMods,
  downloadMissing,
  forgetMissingMods,
  locateMods,
  type Library,
  type Profile,
} from "../ipc";
import { Cover } from "../ui/Cover";
import { Tabs } from "../ui/Tabs";
import { LoadedDifferences } from "./Differences";
import { ModsTable } from "./ModsTable";
import { OriginLine, isInNetwork } from "./Origin";
import { ProblemList } from "./Problems";
import { ProfileMenu } from "./ProfileMenu";
import { RestorePoints } from "./RestorePoints";
import { dayAndTime, fileSize, totalSize } from "./format";
import { playRequest } from "./playRequest";

/** The profile in use, with its mods and what it was like before. */
export function ProfilePage() {
  const { t, language } = useText();
  const hub = useHub();
  const ofGame = t.ofGame[hub.game];
  const library = hub.library.content;
  const profile = library?.profiles.find(({ id }) => id === library.activeProfile);
  const ready = canPlay(hub.overview);
  if (!library || !profile) return <h1>{t.views.profiles}</h1>;
  const others = library.profiles.filter((other) => other !== profile);
  const tabs = [
    { id: "mods", label: t.mods, icon: Package, count: library.mods.length },
    {
      id: "history",
      label: t.restorePointsTitle,
      icon: History,
      count: profile.restorePoints.length,
    },
    ...(others.length > 0 ? [{ id: "compare", label: t.compare, icon: GitCompare }] : []),
  ];
  const tab = tabs.find(({ id }) => id === hub.route.tab)?.id ?? "mods";

  return (
    <>
      <nav className="crumbs" aria-label={t.whereYouAre}>
        <button
          type="button"
          className="link"
          onClick={() => {
            hub.go("profiles");
          }}
        >
          {t.views.profiles}
        </button>
        <ChevronRight aria-hidden="true" />
        <span aria-current="page">{profile.name}</span>
      </nav>
      <header className="profile-head">
        <Cover cover={profile.cover} seed={profile.id} />
        <div>
          <h1>{profile.name}</h1>
          <p className="aside">
            {hub.overview && `${t.games[hub.overview.game]}. `}
            {t.modsOnCount(profile.mods.length)}
          </p>
          {profile.playedAt !== null && (
            <p className="aside">{t.lastPlayed(dayAndTime(profile.playedAt, language))}</p>
          )}
        </div>
        <div className="actions">
          <ProfileMenu profile={profile} />
          <button
            type="button"
            className="primary"
            aria-disabled={hub.busy}
            onClick={() => {
              if (ready) hub.play(playRequest(true, true));
              // There it says why it cannot be opened.
              else if (!hub.busy) hub.go("home");
            }}
          >
            <Play aria-hidden="true" />
            {hub.launching ? t.launching : t.play}
          </button>
        </div>
      </header>
      {profile.missing.length > 0 && <MissingFiles profile={profile} />}
      {library.problems.length > 0 && (
        <section className="notice">
          <h2>
            {library.problems.every(({ kind }) => kind === "needsLoader")
              ? t.loaderMissingTitle
              : t.problemsTitle}
          </h2>
          <ProblemList problems={library.problems} />
          {library.lacksLoader && (
            <>
              {ofGame.bringLoaderNote && <p>{ofGame.bringLoaderNote}</p>}
              <button type="button" onClick={hub.bringLoader}>
                {ofGame.bringLoader}
              </button>
            </>
          )}
        </section>
      )}
      {library.external.length > 0 && <ExternalMods library={library} />}
      <Tabs
        label={profile.name}
        tabs={tabs}
        value={tab}
        onChange={(next) => {
          hub.go("profile", next);
        }}
      >
        {tab === "mods" && <ModsTable library={library} />}
        {tab === "history" && <RestorePoints profile={profile} />}
        {tab === "compare" && <Compare key={profile.id} profile={profile} others={others} />}
      </Tabs>
    </>
  );
}

function MissingFiles({ profile }: { profile: Profile }) {
  const { t, language } = useText();
  const hub = useHub();
  const { network, busy } = hub;
  const { server } = hub.community;
  const inNetwork = server ? profile.missing.filter((mod) => isInNetwork(mod.origin)) : [];
  const locate = (folder: boolean) => () => {
    void hub.readFiles(async () => {
      const result = await locateMods(profile.id, t.locateTitle, folder);
      if (result) hub.report(result.failures);
      return result && result.library;
    });
  };
  const download = (id: string) => () => {
    void network
      .queue(() => downloadMissing(profile.id, id))
      .then((done) => {
        if (done) hub.go("downloads");
      });
  };
  return (
    <section className="notice warn">
      <h2>{t.missingTitle}</h2>
      <ul>
        {profile.missing.map((mod) => (
          <li key={mod.id} className="row">
            <div className="row-main">
              <p>
                <strong>{mod.name}</strong>{" "}
                <span className="aside">
                  {mod.fileName}, {fileSize(mod.size, language)}
                </span>
              </p>
              {mod.origin && <OriginLine origin={mod.origin} />}
            </div>
            {mod.origin?.downloadable && (isInNetwork(mod.origin) ? server : server?.team) && (
              <button
                type="button"
                className="small"
                aria-label={t.actionOn(t.download, mod.name)}
                onClick={download(mod.id)}
              >
                {t.download}
              </button>
            )}
          </li>
        ))}
      </ul>
      {inNetwork.length > 0 && (
        <div className="actions">
          <button
            type="button"
            className="primary"
            onClick={() => {
              hub.completeFromNetwork(profile.id);
            }}
          >
            <Download aria-hidden="true" />
            {t.downloadFromNetwork(inNetwork.length, totalSize(inNetwork, language))}
          </button>
        </div>
      )}
      {inNetwork.length < profile.missing.length && <p>{t.missingBody}</p>}
      {profile.missing.some((mod) => mod.origin && !isInNetwork(mod.origin)) && (
        <p className="aside">{t.missingOriginNote}</p>
      )}
      <div className="actions">
        <button type="button" aria-disabled={busy} onClick={locate(false)}>
          {t.locate}
        </button>
        <button type="button" aria-disabled={busy} onClick={locate(true)}>
          {t.locateFolder}
        </button>
        <button
          type="button"
          aria-disabled={busy}
          onClick={() => {
            void hub.change(() => forgetMissingMods(profile.id));
          }}
        >
          {t.goOnWithout}
        </button>
      </div>
    </section>
  );
}

function ExternalMods({ library }: { library: Library }) {
  const { t } = useText();
  const hub = useHub();
  return (
    <details className="notice calm">
      <summary>
        {t.adoptTitle} ({library.external.length})
      </summary>
      <p>{t.adoptBody}</p>
      <ul>
        {library.external.map((file) => (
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
            hub.bringIn(adoptExternalMods);
          }}
        >
          {t.adopt}
        </button>
      </div>
    </details>
  );
}

function Compare({ profile, others }: { profile: Profile; others: Profile[] }) {
  const { t } = useText();
  const [chosen, setChosen] = useState(others.length === 1 ? others[0]?.id : undefined);
  const other = others.find(({ id }) => id === chosen);
  return (
    <section className="panel">
      <label className="field">
        <span>{t.compareWith}</span>
        <select
          value={other?.id ?? ""}
          onChange={(event) => {
            setChosen(Number(event.target.value));
          }}
        >
          {!other && <option value="">{t.choose}</option>}
          {others.map(({ id, name }) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
      </label>
      {other && (
        <LoadedDifferences
          key={`${String(other.id)} ${profile.mods.join("\n")}`}
          profile={profile.id}
          kind="profile"
          id={other.id}
          sides={{
            onlyBefore: t.onlyIn(profile.name),
            onlyAfter: t.onlyIn(other.name),
            before: profile.name,
            after: other.name,
          }}
        />
      )}
    </section>
  );
}
