import { FlaskConical, FolderOpen, ShieldCheck } from "lucide-react";
import { useState } from "react";
import {
  discardReview,
  fetchForReview,
  importReview,
  showReview,
  type ReportLine,
  type ReviewedFile,
  type Waiting,
} from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { useAnswer } from "../../useCommunity";
import { dayAndTime } from "../format";
import { SheetView } from "./SheetView";
import { Explain, ModList, Pending, PersonLink, Picture, Written, useSend } from "./parts";

export function Review() {
  const { t } = useText();
  const { me } = useHub().community;
  return me?.locked ? <p className="warning">{t.net.lockedNote}</p> : <Waitings />;
}

function Waitings() {
  const { t } = useText();
  const { me } = useHub().community;
  const queue = useAnswer("queue", { do: "queue" });
  const reports = useAnswer("reports", { do: "reports" });
  return (
    <>
      <p className="aside">{t.net.reviewNote}</p>
      <h2>{t.net.waiting}</h2>
      {!queue.value ? (
        <Pending failure={queue.failure} />
      ) : queue.value.length === 0 ? (
        <p className="aside">{t.net.nothingWaiting}</p>
      ) : (
        queue.value.map((item) => <OneWaiting key={item.version} item={item} />)
      )}
      <h2>{t.net.reports}</h2>
      {!reports.value ? (
        <Pending failure={reports.failure} />
      ) : reports.value.length === 0 ? (
        <p className="aside">{t.net.noReports}</p>
      ) : (
        reports.value.map((item) => <OneReport key={item.id} item={item} />)
      )}
      <Recalls />
      {me?.role === "admin" && <Record />}
    </>
  );
}

function OneWaiting({ item }: { item: Waiting }) {
  const { t, language } = useText();
  const { network, community } = useHub();
  const send = useSend();
  const { version, sheet } = item;
  const [checked, setChecked] = useState(sheet === null);
  const [threat, setThreat] = useState(false);
  const mayDecide = !item.mine || community.me?.role === "admin";
  const decide = async (approve: boolean, reason: string) => {
    const done = await send(
      { do: "decide", version, approve, reason, checked: approve && checked },
      approve ? t.net.approvedDone : t.net.rejectedDone,
    );
    // If it stays, it goes with the next one that is downloaded.
    if (done && sheet?.file) discardReview(version).catch(() => undefined);
    return done;
  };
  const canApprove = checked && !threat && !network.asking;
  return (
    <section className="panel">
      <h3>{item.title}</h3>
      <p className="aside">
        {t.net[item.kind]}. {t.net.version(item.number)}. {dayAndTime(item.at, language)}.{" "}
        {item.listed ? "" : `${t.net.onlyWithCode}.`}
      </p>
      <p>
        <PersonLink person={item.author} />
      </p>
      {item.challenge && <p className="aside">{t.net.forChallenge(item.challenge[1])}</p>}
      <Written text={item.summary} />
      {item.notes !== "" && <Written text={t.net.changes(item.notes)} />}
      {item.images.map((image, index) => (
        <Picture key={image} image={image} alt={t.net.pictureOf(index + 1, item.title)} />
      ))}
      {item.mods.length > 0 && <ModList mods={item.mods} />}
      {sheet && (
        <>
          <SheetView sheet={sheet} />
          {item.refusedBefore && <p className="warning">{t.net.refusedBefore}</p>}
          {sheet.file && <Quarantine version={version} onThreat={setThreat} />}
          {mayDecide && <Checks isLink={sheet.file === null} onChange={setChecked} />}
        </>
      )}
      {item.mine && <p className="warning">{mayDecide ? t.net.ownWarning : t.net.notYourOwn}</p>}
      {mayDecide && (
        <div className="actions">
          <button
            type="button"
            className="primary"
            aria-disabled={!canApprove}
            onClick={() => {
              if (canApprove) void decide(true, "");
            }}
          >
            {t.net.approve}
          </button>
          <Explain label={t.net.reject} danger onSubmit={(reason) => decide(false, reason)} />
        </div>
      )}
    </section>
  );
}

/** The file, in a folder of this computer that nothing else uses. */
function Quarantine({
  version,
  onThreat,
}: {
  version: number;
  onThreat: (threat: boolean) => void;
}) {
  const { t } = useText();
  const { network, bringIn, library, busy } = useHub();
  const [found, setFound] = useState<ReviewedFile | null>(null);
  const [fetching, setFetching] = useState(false);
  const fetch = () => {
    if (network.asking) return;
    setFetching(true);
    void network
      .ask(async () => {
        const next = await fetchForReview(version);
        setFound(next);
        onThreat(next.scan === "threat");
      })
      .then(() => {
        setFetching(false);
      });
  };
  return (
    <div className="stack">
      {found && (
        <div role="status">
          <p className={found.scan === "nothingFound" ? undefined : "warning"}>
            {t.net.scan[found.scan]}
          </p>
          {found.scan !== "threat" && !found.sameReport && (
            <p className="warning">{t.net.differs}</p>
          )}
        </div>
      )}
      <div className="actions">
        <button type="button" aria-disabled={network.asking} onClick={fetch}>
          <ShieldCheck aria-hidden="true" />
          {fetching ? t.net.fetching : t.net.fetchFile}
        </button>
        {found && found.scan !== "threat" && (
          <>
            <button type="button" onClick={() => void network.ask(() => showReview(version))}>
              <FolderOpen aria-hidden="true" />
              {t.openFolder}
            </button>
            <button
              type="button"
              aria-disabled={busy || !library.content}
              onClick={() => {
                bringIn(() => importReview(version));
              }}
            >
              <FlaskConical aria-hidden="true" />
              {t.net.addToTry}
            </button>
          </>
        )}
      </div>
      <p className="aside">{t.net.fetchNote}</p>
    </div>
  );
}

/** What only a person can say. */
function Checks({ isLink, onChange }: { isLink: boolean; onChange: (all: boolean) => void }) {
  const { t } = useText();
  const wanted = isLink
    ? (["page", "permission"] as const)
    : (["scanned", "tried", "permission"] as const);
  const [done, setDone] = useState<string[]>([]);
  return (
    <fieldset>
      <legend>{t.net.checksTitle}</legend>
      {wanted.map((check) => (
        <label key={check} className="choice">
          <input
            type="checkbox"
            checked={done.includes(check)}
            onChange={(event) => {
              const others = done.filter((other) => other !== check);
              const next = event.target.checked ? [...others, check] : others;
              setDone(next);
              onChange(next.length === wanted.length);
            }}
          />
          {t.net.checks[check]}
        </label>
      ))}
    </fieldset>
  );
}

function Recalls() {
  const { t, language } = useText();
  const { network } = useHub();
  const send = useSend();
  const { value, failure } = useAnswer("recalls", { do: "recalls" });
  // A mod can have several files.
  const known = new Set<string>();
  const shown = value?.filter(({ code }) => !known.has(code) && known.add(code));
  return (
    <>
      <h2>{t.net.recalls}</h2>
      {!shown ? (
        <Pending failure={failure} />
      ) : shown.length === 0 ? (
        <p className="aside">{t.net.noRecalls}</p>
      ) : (
        <>
          <p className="aside">{t.net.recallsNote}</p>
          <ul className="rows">
            {shown.map(({ code, title, reason, at }) => (
              <li key={code} className="row">
                <div className="row-main">
                  <p>
                    <strong>{title}</strong>{" "}
                    <span className="aside">
                      {code}. {dayAndTime(at, language)}
                    </span>
                  </p>
                  <Written text={reason} />
                </div>
                <button
                  type="button"
                  className="small"
                  aria-label={t.actionOn(t.net.endRecall, title)}
                  aria-disabled={network.asking}
                  onClick={() => void send({ do: "endRecall", code }, t.net.endedRecall)}
                >
                  {t.net.endRecall}
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </>
  );
}

function OneReport({ item }: { item: ReportLine }) {
  const { t, language } = useText();
  const { show } = useHub();
  const send = useSend();
  const { id, code, subject } = item;
  const resolve = (upheld: boolean) => (note: string) =>
    send({ do: "resolve", id, upheld, note }, t.net.resolved);
  return (
    <section className="panel">
      <h3>{t.net.reportOf[subject.kind]}</h3>
      <p>
        {t.net.reasons[item.reason]} <span className="aside">{dayAndTime(item.at, language)}</span>
      </p>
      <blockquote>
        <Written text={item.about} />
      </blockquote>
      <p>
        {t.net.writtenBy} <PersonLink person={item.author} />
      </p>
      <p>
        {t.net.reportedBy} <PersonLink person={item.reporter} />
      </p>
      <Written text={item.body} />
      <p className="aside">{t.net.reportHelp}</p>
      <div className="actions">
        {code !== null && (
          <button
            type="button"
            onClick={() => {
              show({ kind: "publication", code });
            }}
          >
            {t.net.openPublication}
          </button>
        )}
        <Explain label={t.net.uphold} optional onSubmit={resolve(true)} />
        <Explain label={t.net.dismissReport} optional onSubmit={resolve(false)} />
      </div>
    </section>
  );
}

function Record() {
  const { t, language } = useText();
  const { value, failure } = useAnswer("record", { do: "record" });
  const actions: Record<string, string> = t.net.actions;
  return (
    <>
      <h2>{t.net.record}</h2>
      {!value ? (
        <Pending failure={failure} />
      ) : (
        <div className="table-box">
          <table>
            <thead>
              <tr>
                <th scope="col">{t.net.when}</th>
                <th scope="col">{t.net.who}</th>
                <th scope="col">{t.net.what}</th>
                <th scope="col">{t.net.why}</th>
              </tr>
            </thead>
            <tbody>
              {value.map((line) => (
                <tr key={line.id}>
                  <td>{dayAndTime(line.at, language)}</td>
                  <td>{line.actor}</td>
                  <td>
                    {actions[line.action] ?? line.action}: {line.subject}
                  </td>
                  <td>{line.note}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </>
  );
}
