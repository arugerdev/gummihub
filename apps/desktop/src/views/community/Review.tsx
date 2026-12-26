import type { ReportLine, Waiting } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { useAnswer } from "../../useCommunity";
import { dayAndTime } from "../format";
import { Explain, ModList, Pending, PersonLink, Picture, Written, useSend } from "./parts";

export function Review() {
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
      {me?.role === "admin" && <Record />}
    </>
  );
}

function OneWaiting({ item }: { item: Waiting }) {
  const { t, language } = useText();
  const { network } = useHub();
  const send = useSend();
  const { version } = item;
  return (
    <section className="panel">
      <h3>{item.title}</h3>
      <p className="aside">
        {item.kind === "pack" ? t.net.pack : t.net.capture}. {t.net.version(item.number)}.{" "}
        {dayAndTime(item.at, language)}. {item.listed ? "" : `${t.net.onlyWithCode}.`}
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
      {item.mine ? (
        <p className="warning">{t.net.notYourOwn}</p>
      ) : (
        <div className="actions">
          <button
            type="button"
            className="primary"
            aria-disabled={network.asking}
            onClick={() =>
              void send({ do: "decide", version, approve: true, reason: "" }, t.net.approvedDone)
            }
          >
            {t.net.approve}
          </button>
          <Explain
            label={t.net.reject}
            danger
            onSubmit={(reason) =>
              send({ do: "decide", version, approve: false, reason }, t.net.rejectedDone)
            }
          />
        </div>
      )}
    </section>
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
