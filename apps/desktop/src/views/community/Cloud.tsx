import { CloudDownload, EllipsisVertical, RefreshCw, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import type { CloudDecision, CloudItem } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Dialog } from "../../ui/Dialog";
import { Menu } from "../../ui/Menu";
import { Differences } from "../Differences";
import { FailureText } from "../FailureText";
import { freeName } from "../PackImport";
import { dayAndTime } from "../format";

/** What of this computer is also in the others of the same person. */
export function Cloud() {
  const { t, language } = useText();
  const { cloud } = useHub();
  const { view, failure, syncing, at, sync } = cloud;
  useEffect(() => {
    void sync();
  }, [sync]);
  const items = view?.items ?? [];
  const problem = failure ?? view?.failure ?? null;
  const here = items.filter(({ standing }) => standing !== "onlyInCloud");
  const elsewhere = items.filter(({ standing }) => standing === "onlyInCloud");
  return (
    <>
      <section className="panel">
        <p>{t.net.cloudIntro}</p>
        <p className="aside">{t.net.cloudPrivacy}</p>
        <div className="actions">
          <button
            type="button"
            aria-disabled={syncing}
            onClick={() => {
              if (!syncing) void sync();
            }}
          >
            <RefreshCw aria-hidden="true" />
            {syncing ? t.net.syncing : t.net.syncNow}
          </button>
          {at && (
            <span className="aside">
              {t.net.syncedAt(dayAndTime(Math.floor(at.getTime() / 1000), language))}
            </span>
          )}
        </div>
      </section>
      {problem && (
        <section className="notice" role="alert">
          <FailureText failure={problem} />
          <p>{t.net.cloudOffline}</p>
        </section>
      )}
      {here.length > 0 && (
        <section className="panel">
          <h2>{t.net.onThisComputer}</h2>
          <ul className="rows">
            {here.map((item) => (
              <Item key={item.id} item={item} />
            ))}
          </ul>
        </section>
      )}
      {elsewhere.length > 0 && (
        <section className="panel">
          <h2>{t.net.onlyInCloud}</h2>
          <p className="aside">{t.net.onlyInCloudNote}</p>
          <ul className="rows">
            {elsewhere.map((item) => (
              <Item key={item.id} item={item} />
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

const TONES = {
  off: null,
  same: "badge good",
  waiting: "badge",
  conflict: "badge warn",
  gone: "badge warn",
  onlyInCloud: null,
};

function Item({ item }: { item: CloudItem }) {
  const { t, language } = useText();
  const { cloud, library, say } = useHub();
  const [removing, setRemoving] = useState(false);
  const { id, standing } = item;
  const name = item.name || t.net.cloudSettings;
  const isSettings = item.name === "";
  const profiles = library.content?.profiles ?? [];
  const isOn = standing !== "off" && standing !== "onlyInCloud";
  const decide = (decision: CloudDecision, notice?: string) => {
    if (cloud.syncing) return;
    void cloud.sync(decision).then((done) => {
      if (done && notice !== undefined) say(notice);
    });
  };
  const tone = TONES[standing];
  const close = () => {
    setRemoving(false);
  };
  return (
    <li>
      <div className="row">
        {standing !== "onlyInCloud" && (
          <input
            type="checkbox"
            role="switch"
            className="switch"
            aria-label={t.actionOn(t.net.keepInCloud, name)}
            checked={isOn}
            aria-disabled={cloud.syncing}
            onChange={(event) => {
              decide({ do: event.target.checked ? "keep" : "stop", id });
            }}
          />
        )}
        <div className="row-main">
          <p>
            <strong>{name}</strong>
          </p>
          <p className="aside">
            {isSettings && `${t.net.cloudSettingsNote} `}
            {item.cloud &&
              t.net.inCloudSince(
                isSettings ? null : t.modCount(item.cloud.mods),
                dayAndTime(item.cloud.changedAt, language),
              )}
          </p>
          {item.failure && <FailureText failure={item.failure} />}
        </div>
        {tone !== null && (
          <span className={tone}>{t.net.standing[standing as keyof typeof t.net.standing]}</span>
        )}
        {standing === "onlyInCloud" && (
          <button
            type="button"
            className="small accent"
            aria-label={t.actionOn(t.net.bringHere, name)}
            aria-disabled={cloud.syncing}
            onClick={() => {
              const free = freeName(name, profiles);
              decide({ do: "bring", id, name: free }, t.net.broughtHere(free));
            }}
          >
            <CloudDownload aria-hidden="true" />
            {t.net.bringHere}
          </button>
        )}
        {item.cloud && (
          <Menu
            label={t.actionOn(t.moreOptions, name)}
            className="icon-button plain"
            items={[
              {
                label: t.net.removeFromCloud,
                icon: Trash2,
                danger: true,
                onSelect: () => {
                  setRemoving(true);
                },
              },
            ]}
          >
            <EllipsisVertical aria-hidden="true" />
          </Menu>
        )}
      </div>
      {standing === "conflict" && item.cloud && (
        <Conflict item={item} revision={item.cloud.revision} name={name} decide={decide} />
      )}
      {standing === "gone" && (
        <>
          <p>{t.net.goneNote}</p>
          <div className="actions">
            <button
              type="button"
              className="small"
              aria-label={t.actionOn(t.net.sendAgain, name)}
              aria-disabled={cloud.syncing}
              onClick={() => {
                decide({ do: "keep", id });
              }}
            >
              {t.net.sendAgain}
            </button>
          </div>
        </>
      )}
      {removing && (
        <Dialog title={t.actionOn(t.net.removeFromCloud, name)} onClose={close}>
          <p>{t.net.removeFromCloudNote}</p>
          <div className="actions">
            <button
              type="button"
              className="danger"
              aria-disabled={cloud.syncing}
              onClick={() => {
                decide({ do: "remove", id }, t.net.removedFromCloud);
                close();
              }}
            >
              {t.net.removeFromCloud}
            </button>
            <button type="button" data-start onClick={close}>
              {t.cancel}
            </button>
          </div>
        </Dialog>
      )}
    </li>
  );
}

interface ConflictProps {
  item: CloudItem;
  revision: number;
  name: string;
  decide: (decision: CloudDecision, notice?: string) => void;
}

function Conflict({ item, revision, name, decide }: ConflictProps) {
  const { t } = useText();
  const { cloud, library } = useHub();
  const { id, comparison } = item;
  const profiles = library.content?.profiles ?? [];
  return (
    <div className="stack">
      <p>{comparison ? t.net.conflictNote : t.net.settingsConflictNote}</p>
      {comparison && (
        <Differences
          comparison={comparison}
          sides={{
            onlyBefore: t.net.onlyHere,
            onlyAfter: t.net.onlyThere,
            before: t.net.here,
            after: t.net.there,
          }}
        />
      )}
      <div className="actions">
        {comparison && (
          <button
            type="button"
            className="small accent"
            aria-label={t.actionOn(t.net.keepBoth, name)}
            aria-disabled={cloud.syncing}
            onClick={() => {
              const mine = freeName(t.net.mineName(name), profiles);
              decide({ do: "keepBoth", id, revision, name: mine }, t.net.keptBoth(mine));
            }}
          >
            {t.net.keepBoth}
          </button>
        )}
        <button
          type="button"
          className="small"
          aria-label={t.actionOn(t.net.useMine, name)}
          aria-disabled={cloud.syncing}
          onClick={() => {
            decide({ do: "useMine", id, revision });
          }}
        >
          {t.net.useMine}
        </button>
        <button
          type="button"
          className="small"
          aria-label={t.actionOn(t.net.useCloud, name)}
          aria-disabled={cloud.syncing}
          onClick={() => {
            decide({ do: "useCloud", id, revision });
          }}
        >
          {t.net.useCloud}
        </button>
      </div>
    </div>
  );
}
