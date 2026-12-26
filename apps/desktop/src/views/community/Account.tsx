import { Copy, FolderDown, LogOut, PackagePlus } from "lucide-react";
import { useState } from "react";
import {
  openAbout,
  communityAccess,
  exportAccount,
  type Access,
  type Me,
  type PersonLine,
  type Shown,
} from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { asFailure } from "../../ipc";
import { useMe } from "../../useCommunity";
import { Pending, PersonLink, useSend } from "./parts";

/** A session starts or ends, and there may be something that is only shown once. */
function useAccess(onShown: (shown: Shown) => void, onRefused?: (refusal: string | null) => void) {
  const { network, community } = useHub();
  return async (access: Access) => {
    const done = await network.ask(async () => {
      try {
        onShown(await communityAccess(access));
      } catch (error) {
        onRefused?.(asFailure(error).subject);
        throw error;
      }
    });
    await community.reload();
    return done;
  };
}

export function Account() {
  const { community } = useHub();
  const { me, failure } = useMe();
  const [key, setKey] = useState<string | null>(null);
  const [authenticator, setAuthenticator] = useState<Shown["authenticator"]>(null);
  const onShown = (shown: Shown) => {
    if (shown.recoveryKey !== null) setKey(shown.recoveryKey);
    setAuthenticator(shown.authenticator);
  };
  return (
    <>
      {key !== null && (
        <RecoveryKey
          value={key}
          onDone={() => {
            setKey(null);
          }}
        />
      )}
      {!community.server?.signedIn ? (
        <Enter onShown={onShown} />
      ) : me ? (
        <Mine me={me} authenticator={authenticator} onShown={onShown} />
      ) : (
        <Pending failure={failure} />
      )}
    </>
  );
}

function RecoveryKey({ value, onDone }: { value: string; onDone: () => void }) {
  const { t } = useText();
  const { say } = useHub();
  return (
    <section className="notice warn" role="alert">
      <h2>{t.net.keyTitle}</h2>
      <p>{t.net.keyBody}</p>
      <p className="key">{value.match(/.{1,5}/g)?.join(" ")}</p>
      <div className="actions">
        <button
          type="button"
          className="primary"
          onClick={() => {
            void navigator.clipboard.writeText(value).then(() => {
              say(t.net.keyCopied);
            });
          }}
        >
          <Copy aria-hidden="true" />
          {t.net.copyKey}
        </button>
        <button type="button" onClick={onDone}>
          {t.net.keySaved}
        </button>
      </div>
    </section>
  );
}

type Way = "signIn" | "register" | "recover";

function Enter({ onShown }: { onShown: (shown: Shown) => void }) {
  const { t, language } = useText();
  const { network } = useHub();
  const [needsCode, setNeedsCode] = useState(false);
  const [code, setCode] = useState("");
  const access = useAccess(onShown, (refusal) => {
    if (refusal === "codeNeeded") setNeedsCode(true);
  });
  const [way, setWay] = useState<Way>("signIn");
  const [handle, setHandle] = useState("");
  const [password, setPassword] = useState("");
  const [key, setKey] = useState("");
  const send = () => {
    if (network.asking) return;
    const who = { handle: handle.trim().toLowerCase(), password };
    void access(
      way === "recover"
        ? { do: "recover", ...who, key: key.replace(/\s/g, "") }
        : way === "register"
          ? { do: way, ...who }
          : { do: way, ...who, code: needsCode ? code : null },
    );
  };
  return (
    <section className="panel">
      <h2>{t.net.ways[way]}</h2>
      <p>{t.net.accountNote}</p>
      <form
        className="stack narrow"
        onSubmit={(event) => {
          event.preventDefault();
          send();
        }}
      >
        <label className="field">
          <span>{t.net.handle}</span>
          <input
            required
            autoComplete="username"
            spellCheck={false}
            maxLength={20}
            value={handle}
            onChange={(event) => {
              setHandle(event.target.value);
            }}
          />
        </label>
        {way === "register" && <p className="aside">{t.net.handleNote}</p>}
        {way === "recover" && (
          <label className="field">
            <span>{t.net.recoveryKey}</span>
            <input
              required
              autoComplete="off"
              spellCheck={false}
              maxLength={60}
              value={key}
              onChange={(event) => {
                setKey(event.target.value);
              }}
            />
          </label>
        )}
        <label className="field">
          <span>{way === "recover" ? t.net.newPassword : t.net.password}</span>
          <input
            type="password"
            required
            minLength={way === "signIn" ? undefined : 10}
            maxLength={200}
            autoComplete={way === "signIn" ? "current-password" : "new-password"}
            value={password}
            onChange={(event) => {
              setPassword(event.target.value);
            }}
          />
        </label>
        {way === "signIn" && needsCode && <SixDigits value={code} onChange={setCode} />}
        {way !== "signIn" && <p className="aside">{t.net.passwordNote}</p>}
        {way === "register" && (
          <>
            <p className="aside">{t.net.acceptsRules}</p>
            <div className="actions">
              {(["rules", "privacy"] as const).map((page) => (
                <button
                  key={page}
                  type="button"
                  className="link"
                  onClick={() => void network.ask(() => openAbout(page, language === "en"))}
                >
                  {t.about.pages[page]}
                </button>
              ))}
            </div>
          </>
        )}
        <div className="actions">
          <button type="submit" className="primary" aria-disabled={network.asking}>
            {network.asking ? t.connecting : t.net.ways[way]}
          </button>
        </div>
      </form>
      <div className="actions">
        {(["signIn", "register", "recover"] as const)
          .filter((other) => other !== way)
          .map((other) => (
            <button
              key={other}
              type="button"
              className="link"
              onClick={() => {
                network.forgetFailure();
                setWay(other);
              }}
            >
              {t.net.goTo[other]}
            </button>
          ))}
      </div>
    </section>
  );
}

function SixDigits({ value, onChange }: { value: string; onChange: (code: string) => void }) {
  const { t } = useText();
  return (
    <label className="field">
      <span>{t.net.sixDigits}</span>
      <input
        required
        autoFocus
        inputMode="numeric"
        autoComplete="one-time-code"
        pattern="[0-9]{6}"
        maxLength={6}
        value={value}
        onChange={(event) => {
          onChange(event.target.value.replace(/\D/g, ""));
        }}
      />
    </label>
  );
}

interface MineProps {
  me: Me;
  authenticator: Shown["authenticator"];
  onShown: (shown: Shown) => void;
}

function Mine({ me, authenticator, onShown }: MineProps) {
  const { t } = useText();
  const { show } = useHub();
  const access = useAccess(onShown);
  const send = useSend();
  return (
    <>
      {me.locked && <p className="warning">{t.net.lockedNote}</p>}
      <div className="columns">
        <EditProfile key={me.handle} me={me} />
        <section className="panel">
          <h2>{t.net.myPublications}</h2>
          {me.publications.length === 0 ? (
            <p className="aside">{t.net.howToPublish}</p>
          ) : (
            <ul className="rows">
              {me.publications.map((item) => (
                <li key={item.code}>
                  <div className="row">
                    <div className="row-main">
                      <p>
                        {item.visible ? (
                          <button
                            type="button"
                            className="link"
                            onClick={() => {
                              show({ kind: "publication", code: item.code });
                            }}
                          >
                            {item.title}
                          </button>
                        ) : (
                          <strong>{item.title}</strong>
                        )}
                      </p>
                      <p className="aside">
                        {t.net[item.kind]}. {t.net.version(item.number)}. {item.code}
                        {!item.listed && `. ${t.net.onlyWithCode}`}
                      </p>
                      {item.reason !== null && (
                        <p className="warning">{t.net.reasonWas(item.reason)}</p>
                      )}
                    </div>
                    <span
                      className={
                        item.state === "approved"
                          ? "badge good"
                          : item.state === "pending"
                            ? "badge"
                            : "badge warn"
                      }
                    >
                      {t.net.state[item.state]}
                    </span>
                  </div>
                  {item.kind === "mod" && item.state !== "pending" && (
                    <div className="actions">
                      <button
                        type="button"
                        className="small"
                        aria-label={t.actionOn(t.net.newVersion, item.title)}
                        onClick={() => {
                          show({ kind: "sendMod", code: item.code });
                        }}
                      >
                        <PackagePlus aria-hidden="true" />
                        {t.net.newVersion}
                      </button>
                    </div>
                  )}
                  {(item.state === "pending" || item.state === "uploading") && (
                    <div className="actions">
                      <button
                        type="button"
                        className="small"
                        onClick={() =>
                          void send({
                            do: "withdraw",
                            code: item.code,
                            version: item.version,
                            reason: "",
                            urgent: false,
                          })
                        }
                      >
                        {t.net.cancelSending}
                      </button>
                    </div>
                  )}
                </li>
              ))}
            </ul>
          )}
        </section>
        <Friends me={me} />
        <SecondFactor me={me} authenticator={authenticator} onAccess={access} />
        <Security onAccess={access} />
        <MyData onAccess={access} />
      </div>
    </>
  );
}

function EditProfile({ me }: { me: Me }) {
  const { t } = useText();
  const { network, show } = useHub();
  const send = useSend();
  const [name, setName] = useState(me.name);
  const [bio, setBio] = useState(me.bio);
  const [isPublic, setIsPublic] = useState(me.isPublic);
  return (
    <section className="panel">
      <h2>@{me.handle}</h2>
      <form
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          void send({ do: "editProfile", name, bio, isPublic }, t.net.profileSaved);
        }}
      >
        <label className="field">
          <span>{t.net.visibleName}</span>
          <input
            required
            maxLength={40}
            value={name}
            onChange={(event) => {
              setName(event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span>{t.net.bio}</span>
          <textarea
            rows={3}
            maxLength={500}
            value={bio}
            onChange={(event) => {
              setBio(event.target.value);
            }}
          />
        </label>
        <label className="choice">
          <input
            type="checkbox"
            checked={isPublic}
            onChange={(event) => {
              setIsPublic(event.target.checked);
            }}
          />
          {t.net.makePublic}
        </label>
        <p className="aside">{t.net.publicNote}</p>
        <div className="actions">
          <button type="submit" className="primary" aria-disabled={network.asking}>
            {t.save}
          </button>
          <button
            type="button"
            onClick={() => {
              show({ kind: "person", handle: me.handle });
            }}
          >
            {t.net.seeMyPage}
          </button>
        </div>
      </form>
    </section>
  );
}

function Friends({ me }: { me: Me }) {
  const { t } = useText();
  const send = useSend();
  const group = (title: string, people: PersonLine[], accepts = false) =>
    people.length > 0 && (
      <>
        <h3>{title}</h3>
        <ul className="rows">
          {people.map((person) => (
            <li key={person.handle} className="row">
              <span className="row-main">
                <PersonLink person={person} />
              </span>
              {accepts && (
                <button
                  type="button"
                  className="small accent"
                  aria-label={t.actionOn(t.net.acceptFriend, person.name)}
                  onClick={() => void send({ do: "befriend", handle: person.handle, on: true })}
                >
                  {t.net.acceptFriend}
                </button>
              )}
            </li>
          ))}
        </ul>
      </>
    );
  const none = [me.friends, me.asking, me.asked, me.following, me.blocked].every(
    (people) => people.length === 0,
  );
  return (
    <section className="panel">
      <h2>{t.net.tabs.people}</h2>
      {none && <p className="aside">{t.net.nobodyYet}</p>}
      {group(t.net.asking, me.asking, true)}
      {group(t.net.friends, me.friends)}
      {group(t.net.asked, me.asked)}
      {group(t.net.followingList, me.following)}
      {group(t.net.blockedList, me.blocked)}
    </section>
  );
}

interface SecondFactorProps {
  me: Me;
  authenticator: Shown["authenticator"];
  onAccess: (access: Access) => Promise<boolean>;
}

function SecondFactor({ me, authenticator, onAccess }: SecondFactorProps) {
  const { t } = useText();
  const { network, say } = useHub();
  const [password, setPassword] = useState("");
  const [code, setCode] = useState("");
  const send = (access: Access, notice?: string) => {
    if (network.asking) return;
    void onAccess(access).then((done) => {
      setCode("");
      if (!done) return;
      setPassword("");
      if (notice !== undefined) say(notice);
    });
  };
  return (
    <section className="panel">
      <h2>
        {t.net.second} {me.secondFactor && <span className="badge good">{t.net.secondIsOn}</span>}
      </h2>
      <p>{t.net.secondNote}</p>
      {authenticator ? (
        <form
          className="stack"
          onSubmit={(event) => {
            event.preventDefault();
            send({ do: "confirmSecondFactor", code }, t.net.secondDone);
          }}
        >
          <p>{t.net.scanCode}</p>
          <p className="key">{authenticator.key.match(/.{1,4}/g)?.join(" ")}</p>
          <svg
            className="qr"
            role="img"
            aria-label={t.net.qrCode}
            viewBox={`-4 -4 ${String(authenticator.side + 8)} ${String(authenticator.side + 8)}`}
            shapeRendering="crispEdges"
          >
            <path d={authenticator.drawing} />
          </svg>
          <SixDigits value={code} onChange={setCode} />
          <div className="actions">
            <button type="submit" className="primary" aria-disabled={network.asking}>
              {t.net.confirmSecond}
            </button>
          </div>
        </form>
      ) : (
        <details>
          <summary>{me.secondFactor ? t.net.endSecond : t.net.beginSecond}</summary>
          <form
            className="stack"
            onSubmit={(event) => {
              event.preventDefault();
              if (me.secondFactor) {
                send({ do: "endSecondFactor", password, code }, t.net.secondEnded);
              } else send({ do: "beginSecondFactor", password });
            }}
          >
            <label className="field">
              <span>{t.net.currentPassword}</span>
              <input
                type="password"
                required
                autoComplete="current-password"
                value={password}
                onChange={(event) => {
                  setPassword(event.target.value);
                }}
              />
            </label>
            {me.secondFactor && <SixDigits value={code} onChange={setCode} />}
            <div className="actions">
              <button type="submit" aria-disabled={network.asking}>
                {me.secondFactor ? t.net.endSecond : t.net.beginSecond}
              </button>
            </div>
          </form>
        </details>
      )}
    </section>
  );
}

function Security({ onAccess }: { onAccess: (access: Access) => Promise<boolean> }) {
  const { t } = useText();
  const { network, say } = useHub();
  const [current, setCurrent] = useState("");
  const [password, setPassword] = useState("");
  return (
    <section className="panel">
      <h2>{t.net.session}</h2>
      <details>
        <summary>{t.net.changePassword}</summary>
        <form
          className="stack"
          onSubmit={(event) => {
            event.preventDefault();
            void onAccess({ do: "changePassword", current, password }).then((done) => {
              if (!done) return;
              setCurrent("");
              setPassword("");
              say(t.net.passwordChanged);
            });
          }}
        >
          <label className="field">
            <span>{t.net.currentPassword}</span>
            <input
              type="password"
              required
              autoComplete="current-password"
              value={current}
              onChange={(event) => {
                setCurrent(event.target.value);
              }}
            />
          </label>
          <label className="field">
            <span>{t.net.newPassword}</span>
            <input
              type="password"
              required
              minLength={10}
              maxLength={200}
              autoComplete="new-password"
              value={password}
              onChange={(event) => {
                setPassword(event.target.value);
              }}
            />
          </label>
          <p className="aside">{t.net.changeNote}</p>
          <div className="actions">
            <button type="submit" aria-disabled={network.asking}>
              {t.net.changePassword}
            </button>
          </div>
        </form>
      </details>
      <p className="aside">{t.net.sessionNote}</p>
      <div className="actions">
        <button type="button" onClick={() => void onAccess({ do: "signOut" })}>
          <LogOut aria-hidden="true" />
          {t.net.signOut}
        </button>
      </div>
    </section>
  );
}

function MyData({ onAccess }: { onAccess: (access: Access) => Promise<boolean> }) {
  const { t } = useText();
  const { network, say } = useHub();
  const [password, setPassword] = useState("");
  return (
    <section className="panel">
      <h2>{t.net.myData}</h2>
      <p>{t.net.exportNote}</p>
      <div className="actions">
        <button
          type="button"
          aria-disabled={network.asking}
          onClick={() => {
            if (network.asking) return;
            void network.ask(async () => {
              const folder = await exportAccount(t.net.exportTitle);
              if (folder !== null) say(t.net.accountExported(folder));
            });
          }}
        >
          <FolderDown aria-hidden="true" />
          {t.net.exportAccount}
        </button>
      </div>
      <details>
        <summary>{t.net.eraseAccount}</summary>
        <form
          className="stack"
          onSubmit={(event) => {
            event.preventDefault();
            if (network.asking) return;
            void onAccess({ do: "erase", password }).then((done) => {
              if (done) say(t.net.accountErased);
            });
          }}
        >
          <p>{t.net.eraseNote}</p>
          <p className="aside">{t.net.keptNote}</p>
          <label className="field">
            <span>{t.net.currentPassword}</span>
            <input
              type="password"
              required
              autoComplete="current-password"
              value={password}
              onChange={(event) => {
                setPassword(event.target.value);
              }}
            />
          </label>
          <div className="actions">
            <button type="submit" className="danger" aria-disabled={network.asking}>
              {t.net.eraseForever}
            </button>
          </div>
        </form>
      </details>
    </section>
  );
}
