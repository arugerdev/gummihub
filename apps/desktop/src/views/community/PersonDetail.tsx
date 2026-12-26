import { Ban, Flag, UserCheck, UserMinus, UserPlus } from "lucide-react";
import { canReview, type Person, type Role } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Dialog } from "../../ui/Dialog";
import { useAnswer } from "../../useCommunity";
import { Explain, ItemCard, Pending, Written, useSend } from "./parts";

export function PersonDetail({ handle, onClose }: { handle: string; onClose: () => void }) {
  const { value, failure } = useAnswer("person", { do: "person", handle });
  return (
    <Dialog title={value?.name ?? `@${handle}`} wide onClose={onClose}>
      {value ? <Content person={value} /> : <Pending failure={failure} />}
    </Dialog>
  );
}

function Content({ person }: { person: Person }) {
  const { t, language } = useText();
  const { community } = useHub();
  const { about } = person;
  const { me } = community;
  return (
    <>
      <p className="aside">
        @{person.handle}
        {person.role !== "member" && (
          <>
            {" "}
            <span className="badge">{t.net.roles[person.role]}</span>
          </>
        )}
      </p>
      {person.suspended !== null && (
        <p className="warning">{t.net.suspendedFor(person.suspended)}</p>
      )}
      {about ? (
        <>
          <Written text={about.bio} />
          <p className="aside">
            {[
              t.net.memberSince(
                new Date(about.since * 1000).toLocaleDateString(language, {
                  month: "long",
                  year: "numeric",
                }),
              ),
              person.followers > 0 && t.net.followers(person.followers),
              about.users > 0 && t.net.usersOf(about.users),
              about.challenges > 0 && t.net.challengesDone(about.challenges),
            ]
              .filter(Boolean)
              .join(". ")}
          </p>
        </>
      ) : (
        <p className="aside">{t.net.privatePage}</p>
      )}
      {me && !person.isMe && person.suspended === null && <Relations person={person} />}
      {me && !person.isMe && canReview(me) && <Moderation person={person} role={me.role} />}
      <h3>{t.net.published}</h3>
      {person.publications.length === 0 ? (
        <p className="aside">{t.net.nothingPublished}</p>
      ) : (
        <ul className="cards">
          {person.publications.map((item) => (
            <ItemCard key={item.code} item={item} />
          ))}
        </ul>
      )}
      {about && about.favourites.length > 0 && (
        <>
          <h3>{t.net.favourites}</h3>
          <ul className="cards">
            {about.favourites.map((item) => (
              <ItemCard key={item.code} item={item} />
            ))}
          </ul>
        </>
      )}
    </>
  );
}

function Relations({ person }: { person: Person }) {
  const { t } = useText();
  const { show } = useHub();
  const send = useSend();
  const { handle, friendship, following, blocked } = person;
  const befriend = (on: boolean) => () => void send({ do: "befriend", handle, on });
  return (
    <div className="actions">
      {!blocked && (
        <>
          <button
            type="button"
            className={following ? undefined : "primary"}
            onClick={() => void send({ do: "follow", handle, on: !following })}
          >
            {following ? <UserCheck aria-hidden="true" /> : <UserPlus aria-hidden="true" />}
            {following ? t.net.unfollow : t.net.follow}
          </button>
          {friendship === "asking" && (
            <button type="button" className="accent" onClick={befriend(true)}>
              {t.net.acceptFriend}
            </button>
          )}
          <button type="button" onClick={befriend(friendship === "none")}>
            {friendship !== "none" && <UserMinus aria-hidden="true" />}
            {t.net.friendship[friendship]}
          </button>
        </>
      )}
      <button
        type="button"
        title={t.net.blockNote}
        onClick={() => void send({ do: "block", handle, on: !blocked })}
      >
        <Ban aria-hidden="true" />
        {blocked ? t.net.unblock : t.net.block}
      </button>
      <button
        type="button"
        onClick={() => {
          show({ kind: "report", subject: { kind: "person", handle }, name: person.name });
        }}
      >
        <Flag aria-hidden="true" />
        {t.net.report}
      </button>
    </div>
  );
}

const ROLES: Role[] = ["member", "reviewer", "admin"];

function Moderation({ person, role }: { person: Person; role: Role }) {
  const { t } = useText();
  const send = useSend();
  const { handle } = person;
  // The server also checks it.
  if (role !== "admin" && person.role !== "member") return null;
  return (
    <div className="actions">
      {person.suspended === null ? (
        <Explain
          label={t.net.suspend}
          note={t.net.suspendNote}
          danger
          onSubmit={(reason) => send({ do: "suspend", handle, reason }, t.net.suspendedDone)}
        />
      ) : (
        <button type="button" onClick={() => void send({ do: "suspend", handle, reason: null })}>
          {t.net.restore}
        </button>
      )}
      {role === "admin" && (
        <label>
          {t.net.role}{" "}
          <select
            value={person.role}
            onChange={(event) =>
              void send({ do: "setRole", handle, role: event.target.value as Role })
            }
          >
            {ROLES.map((option) => (
              <option key={option} value={option}>
                {t.net.roles[option]}
              </option>
            ))}
          </select>
        </label>
      )}
      {role === "admin" && (
        <button
          type="button"
          title={t.net.trustNote}
          onClick={() => void send({ do: "trust", handle, on: !person.trusted })}
        >
          {person.trusted ? t.net.distrust : t.net.trust}
        </button>
      )}
    </div>
  );
}
