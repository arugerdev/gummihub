import { Check, Copy, Download, Flag, Heart, Star, Trash2, Undo2 } from "lucide-react";
import { useState } from "react";
import { canReview, openShared, type Publication } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Dialog } from "../../ui/Dialog";
import { useAnswer } from "../../useCommunity";
import { dayAndTime } from "../format";
import { InstallItem } from "./InstallItem";
import { SheetView } from "./SheetView";
import { Explain, ModList, Pending, PersonLink, Picture, Rating, Written, useSend } from "./parts";

export function PublicationDetail({ code, onClose }: { code: string; onClose: () => void }) {
  const { t } = useText();
  const { value, failure } = useAnswer("publication", { do: "publication", code });
  return (
    <Dialog title={value?.item.title ?? t.net.publication} wide onClose={onClose}>
      {value ? <Content found={value} onClose={onClose} /> : <Pending failure={failure} />}
    </Dialog>
  );
}

function Content({ found, onClose }: { found: Publication; onClose: () => void }) {
  const { t, language } = useText();
  const hub = useHub();
  const { network, community, say } = hub;
  const send = useSend();
  const { item } = found;
  const { code } = item;
  const signedIn = community.server?.signedIn ?? false;
  const reviews = canReview(community.me);
  const isPack = item.kind === "pack";
  const current = found.versions.find(({ state }) => state === "approved");

  const bringIn = () => {
    void network
      .ask(async () => {
        hub.setPack(await openShared(code));
      })
      .then((done) => {
        if (done) hub.go("profiles");
      });
  };

  return (
    <>
      <p className="spread">
        <PersonLink person={item.author} />
        <Rating item={item} />
      </p>
      {!found.listed && <p className="badge">{t.net.onlyWithCode}</p>}
      {found.images.map((image, index) => (
        <Picture key={image} image={image} alt={t.net.pictureOf(index + 1, item.title)} />
      ))}
      <Written text={item.summary} />
      {found.challenge && <p className="aside">{t.net.forChallenge(found.challenge[1])}</p>}
      <div className="actions">
        {isPack && (
          <button
            type="button"
            className="primary"
            aria-disabled={network.asking}
            onClick={bringIn}
          >
            <Download aria-hidden="true" />
            {t.net.bringIn}
          </button>
        )}
        {item.size !== null && <InstallItem item={item} />}
        <button
          type="button"
          onClick={() => {
            void navigator.clipboard.writeText(code).then(() => {
              say(t.net.codeCopied(code));
            });
          }}
        >
          <Copy aria-hidden="true" />
          {t.net.copyCode(code)}
        </button>
        {signedIn && (
          <button
            type="button"
            aria-pressed={found.favourite}
            onClick={() => void send({ do: "favourite", code, on: !found.favourite })}
          >
            <Heart aria-hidden="true" fill={found.favourite ? "currentColor" : "none"} />
            {found.favourite ? t.net.isFavourite : t.net.addFavourite}
          </button>
        )}
        {signedIn && !found.mine && isPack && (
          <button
            type="button"
            aria-pressed={found.uses}
            title={t.net.useNote}
            onClick={() => void send({ do: "use", code, on: !found.uses })}
          >
            {found.uses && <Check aria-hidden="true" />}
            {t.net.iUseIt}
          </button>
        )}
      </div>
      {found.sheet && (
        <>
          <SheetView sheet={found.sheet} />
          <p className="aside">
            {found.sheet.permission === "linkOnly" ? t.net.linkNote : t.net.modsNote}
          </p>
        </>
      )}
      {signedIn && !found.mine && <Stars found={found} />}
      {isPack && (
        <>
          <h3>{t.modCount(found.mods.length)}</h3>
          <ModList mods={found.mods} />
          <p className="aside">
            {item.build !== null && `${t.net.madeWith(item.build)} `}
            {t.net.packsNote}
          </p>
        </>
      )}
      {(found.versions.length > 1 || current?.notes !== "" || found.mine) && (
        <details>
          <summary>{t.net.versions(found.versions.length)}</summary>
          <ul className="rows">
            {found.versions.map((version) => (
              <li key={version.id}>
                <p>
                  <strong>
                    {t.net.version(version.number)}
                    {version.label !== null && ` (${version.label})`}
                  </strong>{" "}
                  <span className="aside">{dayAndTime(version.at, language)}</span>{" "}
                  {version.state !== "approved" && (
                    <span className="badge">{t.net.state[version.state]}</span>
                  )}
                </p>
                <Written text={version.notes} />
                {version.reason !== null && (
                  <p className="warning">{t.net.reasonWas(version.reason)}</p>
                )}
                {(found.mine || reviews) &&
                  (version.state === "approved" || version.state === "pending") && (
                    <div className="actions">
                      <Withdraw found={found} version={version.id} />
                    </div>
                  )}
              </li>
            ))}
          </ul>
        </details>
      )}
      <Comments found={found} signedIn={signedIn} reviews={reviews} />
      <div className="actions">
        {signedIn && !found.mine && (
          <button
            type="button"
            onClick={() => {
              hub.show({
                kind: "report",
                subject: { kind: "publication", code },
                name: item.title,
              });
            }}
          >
            <Flag aria-hidden="true" />
            {t.net.report}
          </button>
        )}
        {(found.mine || reviews) && <Withdraw found={found} version={null} onDone={onClose} />}
        {reviews && found.sheet && (
          <Withdraw found={found} version={null} urgent onDone={onClose} />
        )}
      </div>
    </>
  );
}

function Withdraw({
  found,
  version,
  urgent = false,
  onDone,
}: {
  found: Publication;
  version: number | null;
  urgent?: boolean;
  onDone?: () => void;
}) {
  const { t } = useText();
  const send = useSend();
  return (
    <Explain
      label={urgent ? t.net.urgent : version === null ? t.net.withdrawAll : t.net.withdrawVersion}
      note={urgent ? t.net.urgentNote : t.net.withdrawNote}
      optional={found.mine && !urgent}
      danger
      icon={<Undo2 aria-hidden="true" />}
      onSubmit={(reason) =>
        send(
          { do: "withdraw", code: found.item.code, version, reason, urgent },
          urgent ? t.net.urgentDone : t.net.withdrawn,
        ).then((done) => {
          if (done) onDone?.();
          return done;
        })
      }
    />
  );
}

function Stars({ found }: { found: Publication }) {
  const { t } = useText();
  const send = useSend();
  const { code } = found.item;
  return (
    <div className="stars" role="group" aria-label={t.net.yourRating}>
      <span>{t.net.yourRating}</span>
      {[1, 2, 3, 4, 5].map((stars) => (
        <button
          key={stars}
          type="button"
          className="icon-button plain"
          aria-label={t.net.stars(stars)}
          title={found.stars === stars ? t.net.takeBack : t.net.stars(stars)}
          aria-pressed={found.stars === stars}
          onClick={() =>
            void send({ do: "rate", code, stars: found.stars === stars ? null : stars })
          }
        >
          <Star aria-hidden="true" fill={stars <= (found.stars ?? 0) ? "currentColor" : "none"} />
        </button>
      ))}
    </div>
  );
}

interface CommentsProps {
  found: Publication;
  signedIn: boolean;
  reviews: boolean;
}

function Comments({ found, signedIn, reviews }: CommentsProps) {
  const { t, language } = useText();
  const { show, network } = useHub();
  const send = useSend();
  const [body, setBody] = useState("");
  const { code } = found.item;
  return (
    <section className="stack" aria-label={t.net.comments}>
      <h3>{t.net.comments}</h3>
      {signedIn ? (
        <form
          className="stack"
          onSubmit={(event) => {
            event.preventDefault();
            void send({ do: "comment", code, body }).then((done) => {
              if (done) setBody("");
            });
          }}
        >
          <label className="field">
            <span>{t.net.yourComment}</span>
            <textarea
              required
              rows={2}
              maxLength={1000}
              value={body}
              onChange={(event) => {
                setBody(event.target.value);
              }}
            />
          </label>
          <div className="actions">
            <button type="submit" aria-disabled={network.asking}>
              {t.net.comment}
            </button>
          </div>
        </form>
      ) : (
        <p className="aside">{t.net.signInToTakePart}</p>
      )}
      {found.comments.length === 0 && <p className="aside">{t.net.noComments}</p>}
      {found.comments.length > 0 && (
        <ul className="rows">
          {found.comments.map((comment) => (
            <li key={comment.id}>
              <p className="spread">
                <PersonLink person={comment.author} />
                <span className="aside">{dayAndTime(comment.at, language)}</span>
              </p>
              <Written text={comment.body} />
              {signedIn && (
                <div className="actions">
                  {comment.mine ? (
                    <button
                      type="button"
                      className="small"
                      onClick={() => void send({ do: "removeComment", id: comment.id, reason: "" })}
                    >
                      <Trash2 aria-hidden="true" />
                      {t.remove}
                    </button>
                  ) : (
                    <button
                      type="button"
                      className="small"
                      onClick={() => {
                        show({
                          kind: "report",
                          subject: { kind: "comment", id: comment.id },
                          name: t.net.commentOf(comment.author.name),
                        });
                      }}
                    >
                      <Flag aria-hidden="true" />
                      {t.net.report}
                    </button>
                  )}
                  {reviews && !comment.mine && (
                    <Explain
                      label={t.net.removeComment}
                      danger
                      onSubmit={(reason) => send({ do: "removeComment", id: comment.id, reason })}
                    />
                  )}
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
