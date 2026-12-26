import { Camera } from "lucide-react";
import { useState } from "react";
import type { Challenge } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { useAnswer } from "../../useCommunity";
import { Browse } from "./Browse";
import { Pending, Written, useSend } from "./parts";

export function Challenges() {
  const { t } = useText();
  const { me } = useHub().community;
  const { value, failure } = useAnswer("challenges", { do: "challenges" });
  return (
    <>
      <p className="aside">{t.net.challengesNote}</p>
      {me && me.role !== "member" && <NewChallenge />}
      {!value ? (
        <Pending failure={failure} />
      ) : value.length === 0 ? (
        <p className="empty">{t.net.noChallenges}</p>
      ) : (
        value.map((challenge) => <OneChallenge key={challenge.id} challenge={challenge} />)
      )}
    </>
  );
}

function OneChallenge({ challenge }: { challenge: Challenge }) {
  const { t, language } = useText();
  const { community, show } = useHub();
  const send = useSend();
  const [looking, setLooking] = useState(false);
  const { id, title } = challenge;
  const ends = new Date(challenge.endsAt * 1000).toLocaleDateString(language, {
    dateStyle: "long",
  });
  return (
    <section className="panel">
      <h2>{title}</h2>
      <p className="aside">
        {challenge.open ? t.net.openUntil(ends) : t.net.endedOn(ends)}
        {challenge.takenPart && (
          <>
            {" "}
            <span className="badge good">{t.net.takenPart}</span>
          </>
        )}
      </p>
      <Written text={challenge.body} />
      <div className="actions">
        {challenge.open && community.server?.signedIn && (
          <button
            type="button"
            className="primary"
            onClick={() => {
              show({ kind: "capture", challenge: { id, title } });
            }}
          >
            <Camera aria-hidden="true" />
            {t.net.takePart}
          </button>
        )}
        {challenge.captures > 0 && (
          <button
            type="button"
            aria-expanded={looking}
            onClick={() => {
              setLooking(!looking);
            }}
          >
            {t.net.seeCaptures(challenge.captures)}
          </button>
        )}
        {challenge.open && community.me && community.me.role !== "member" && (
          <button type="button" onClick={() => void send({ do: "closeChallenge", id })}>
            {t.net.closeChallenge}
          </button>
        )}
      </div>
      {looking && <Browse kind="capture" challenge={id} />}
    </section>
  );
}

function NewChallenge() {
  const { t } = useText();
  const { network } = useHub();
  const send = useSend();
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [days, setDays] = useState("14");
  return (
    <details className="panel">
      <summary>{t.net.newChallenge}</summary>
      <form
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          void send({ do: "createChallenge", title, body, days: Number(days) }).then((done) => {
            if (!done) return;
            setTitle("");
            setBody("");
          });
        }}
      >
        <label className="field">
          <span>{t.net.title}</span>
          <input
            required
            maxLength={80}
            value={title}
            onChange={(event) => {
              setTitle(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span>{t.net.whatToDo}</span>
          <textarea
            required
            rows={3}
            maxLength={2000}
            value={body}
            onChange={(event) => {
              setBody(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span>{t.net.days}</span>
          <input
            type="number"
            required
            min={1}
            max={365}
            value={days}
            onChange={(event) => {
              setDays(event.target.value);
            }}
          />
        </label>
        <div className="actions">
          <button type="submit" className="primary" aria-disabled={network.asking}>
            {t.create}
          </button>
        </div>
      </form>
    </details>
  );
}
