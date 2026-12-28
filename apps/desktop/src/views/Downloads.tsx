import { CircleCheck, FolderOpen, Pause, Play, Plus, RotateCcw, X } from "lucide-react";
import { useRef } from "react";
import { useHub, type Added } from "../hub";
import { useText } from "../i18n";
import { openFolder, pauseDownload, removeDownload, resumeDownload, type Download } from "../ipc";
import { Cover } from "../ui/Cover";
import { FailureText } from "./FailureText";
import { OriginLine } from "./Origin";
import { duration, fileSize } from "./format";

const canPause = ({ stage }: Download) => stage === "waiting" || stage === "downloading";

export function Downloads() {
  const { t, language } = useText();
  const { network, added, go, hasNetwork } = useHub();
  const heading = useRef<HTMLHeadingElement>(null);
  const all = network.downloads ?? [];
  const going = all.filter((item) => item.stage !== "ready");
  const ready = all.filter((item) => item.stage === "ready");
  const moving = all.filter(canPause);
  const paused = all.filter((item) => item.stage === "paused");
  const forAll = (items: Download[], request: (id: number) => Promise<Download[]>) => () => {
    void network.queue(async () => {
      let list = all;
      for (const { id } of items) list = await request(id);
      return list;
    });
  };
  // The row that had the focus is gone.
  const onGone = () => {
    heading.current?.focus();
  };

  return (
    <>
      <header className="heading">
        <h1 ref={heading} tabIndex={-1}>
          {t.views.downloads}
        </h1>
        {moving.length + paused.length > 0 && (
          <button
            type="button"
            onClick={
              moving.length > 0 ? forAll(moving, pauseDownload) : forAll(paused, resumeDownload)
            }
          >
            {moving.length > 0 ? <Pause aria-hidden="true" /> : <Play aria-hidden="true" />}
            {moving.length > 0 ? t.pauseAll : t.resumeAll}
          </button>
        )}
      </header>
      {network.downloads && all.length + added.length === 0 && (
        <div className="empty">
          <p>{t.downloadsEmpty}</p>
          {hasNetwork && (
            <button
              type="button"
              className="primary"
              onClick={() => {
                go("explore");
              }}
            >
              {t.goToExplore}
            </button>
          )}
        </div>
      )}
      {going.length > 0 && (
        <section className="stack">
          <h2>{t.inProgress(going.length)}</h2>
          <ul className="rows">
            {going.map((item) => (
              <li key={item.id}>
                <Going item={item} onGone={onGone} />
              </li>
            ))}
          </ul>
        </section>
      )}
      {ready.length > 0 && (
        <section className="stack">
          <h2>{t.waitingForYou(ready.length)}</h2>
          <ul className="rows">
            {ready.map((item) => (
              <li key={item.id}>
                <Ready item={item} onGone={onGone} />
              </li>
            ))}
          </ul>
        </section>
      )}
      {added.length > 0 && (
        <section className="stack">
          <div className="heading">
            <h2>{t.completed}</h2>
            <button
              type="button"
              className="small"
              onClick={() => void network.ask(() => openFolder("library"))}
            >
              <FolderOpen aria-hidden="true" />
              {t.openLibraryFolder}
            </button>
          </div>
          <ul className="rows">
            {[...added].reverse().map((item: Added) => (
              <li key={item.id} className="row">
                <CircleCheck aria-hidden="true" />
                <div className="row-main">
                  <h3>{item.name}</h3>
                  <p className="aside path">{item.file}</p>
                </div>
                <p className="aside">
                  {t.addedAt(
                    fileSize(item.size, language),
                    item.at.toLocaleTimeString(language, { timeStyle: "short" }),
                  )}
                </p>
              </li>
            ))}
          </ul>
        </section>
      )}
      <p className="aside">{t.downloadsBody}</p>
    </>
  );
}

function Going({ item, onGone }: { item: Download; onGone: () => void }) {
  const { t, language } = useText();
  const { network } = useHub();
  const { stage, size, received } = item;
  const pace = network.pace[item.id] ?? 0;
  const left = size === null ? null : size - received;
  const [label, Icon] =
    stage === "failed"
      ? [t.retry, RotateCcw]
      : stage === "paused"
        ? [t.resume, Play]
        : [t.pause, Pause];
  return (
    <>
      <div className="download">
        <Cover seed={item.id} />
        <div>
          <h3>{item.name}</h3>
          <p className="aside path">{item.file}</p>
          {size !== null && (
            <progress
              value={stage === "checking" ? size : received}
              max={size}
              aria-label={item.name}
            />
          )}
          <p className="spread aside">
            <span>
              {t.downloadStage[stage]}. {fileSize(received, language)}
              {size !== null && ` / ${fileSize(size, language)}`}
            </span>
            {stage === "downloading" && pace > 0 && (
              <span>
                {t.pace(fileSize(pace, language))}
                {left !== null && `. ${t.timeLeft(duration(left / pace, language))}`}
              </span>
            )}
          </p>
        </div>
        <div className="actions">
          {/* One button that changes, so whoever uses the keyboard stays on it. */}
          <button
            type="button"
            className="icon-button"
            aria-label={t.actionOn(label, item.name)}
            title={label}
            aria-disabled={stage === "checking"}
            onClick={() => {
              if (stage === "checking") return;
              void network.queue(() =>
                canPause(item) ? pauseDownload(item.id) : resumeDownload(item.id),
              );
            }}
          >
            <Icon aria-hidden="true" />
          </button>
          <Discard item={item} label={t.cancel} onGone={onGone} />
        </div>
      </div>
      {stage === "failed" && item.failure && (
        <div role="alert">
          <FailureText failure={item.failure} />
          {received > 0 && <p>{t.receivedKept}</p>}
        </div>
      )}
      <details>
        <summary>{t.moreAbout}</summary>
        <OriginLine origin={item.origin} />
        <p className="aside">{item.verifiable ? t.hashWillBeChecked : t.hashMissing}</p>
      </details>
    </>
  );
}

function Ready({ item, onGone }: { item: Download; onGone: () => void }) {
  const { t } = useText();
  const { library, busy, addReady } = useHub();
  const profiles = library.content?.profiles ?? [];
  const active = profiles.find((profile) => profile.id === library.content?.activeProfile);
  const wanted = profiles.find((profile) => profile.id === item.profile);
  const add = item.purpose === "complete" ? t.complete : t.addTo(active?.name ?? "");
  return (
    <>
      <div className="row">
        <div className="row-main">
          <h3>{item.name}</h3>
          <p className="aside path">{item.file}</p>
        </div>
        {active && (
          <button
            type="button"
            className="small accent"
            aria-label={t.actionOn(add, item.name)}
            aria-disabled={busy}
            onClick={() => {
              if (busy) return;
              onGone();
              addReady(item.id, active.id);
            }}
          >
            <Plus aria-hidden="true" />
            {add}
          </button>
        )}
        <Discard item={item} label={t.discard} onGone={onGone} />
      </div>
      {item.purpose !== "complete" && wanted && wanted !== active && (
        <p>{t.askedForProfile(wanted.name)}</p>
      )}
      <OriginLine origin={item.origin} />
      <p className="aside">{item.verifiable ? t.hashMatched : t.hashMissing}</p>
    </>
  );
}

function Discard({ item, label, onGone }: { item: Download; label: string; onGone: () => void }) {
  const { t } = useText();
  const { network } = useHub();
  return (
    <button
      type="button"
      className="icon-button"
      aria-label={t.actionOn(label, item.name)}
      title={label}
      onClick={() => {
        void network
          .queue(() => removeDownload(item.id))
          .then((done) => {
            if (done) onGone();
          });
      }}
    >
      <X aria-hidden="true" />
    </button>
  );
}
