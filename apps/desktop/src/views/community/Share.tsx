import { ImagePlus, X } from "lucide-react";
import { useEffect, useState } from "react";
import { communityImage, publish, type Me, type Submission } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import type { Profile } from "../../ipc";
import { Dialog } from "../../ui/Dialog";
import { choosePictureToShare, toDataUrl } from "../../ui/picture";
import { useMe } from "../../useCommunity";
import { Pending } from "./parts";

const MAX_IMAGES = 4;

/** Whoever has no account goes to have one, and what they were going to share waits there. */
function Outside({ onClose }: { onClose: () => void }) {
  const { t } = useText();
  const { go, community } = useHub();
  return (
    <>
      <p>{community.server ? t.net.needsAccount : t.net.needsServer}</p>
      <div className="actions">
        <button
          type="button"
          className="primary"
          data-start
          onClick={() => {
            go("community", "account");
          }}
        >
          {t.net.goThere}
        </button>
        <button type="button" onClick={onClose}>
          {t.cancel}
        </button>
      </div>
    </>
  );
}

export function ShareProfile({ profile, onClose }: { profile: Profile; onClose: () => void }) {
  const { t } = useText();
  const { community } = useHub();
  return (
    <Dialog title={t.actionOn(t.net.shareProfile, profile.name)} wide onClose={onClose}>
      {community.server?.signedIn ? (
        <ShareAgain profile={profile} onClose={onClose} />
      ) : (
        <Outside onClose={onClose} />
      )}
    </Dialog>
  );
}

/** Another version starts from the last one. */
function ShareAgain({ profile, onClose }: { profile: Profile; onClose: () => void }) {
  const { me, failure } = useMe();
  if (!me) return <Pending failure={failure} />;
  const before = me.publications.find(({ packId }) => packId === profile.packId);
  return (
    <ShareForm key={before?.code} profile={profile} before={before ?? null} onClose={onClose} />
  );
}

export function ShareCapture({
  challenge,
  onClose,
}: {
  challenge: { id: number; title: string } | null;
  onClose: () => void;
}) {
  const { t } = useText();
  return (
    <Dialog
      title={challenge ? t.actionOn(t.net.takePart, challenge.title) : t.net.shareCapture}
      wide
      onClose={onClose}
    >
      <ShareForm challenge={challenge?.id ?? null} onClose={onClose} />
    </Dialog>
  );
}

interface Props {
  profile?: Profile;
  challenge?: number | null;
  before?: Me["publications"][number] | null;
  onClose: () => void;
}

function ShareForm({ profile, challenge = null, before = null, onClose }: Props) {
  const { t } = useText();
  const { library, network, community, say, go } = useHub();
  const [form, setForm] = useState<Submission>({
    title: before?.title ?? profile?.name ?? "",
    summary: before?.summary ?? "",
    notes: "",
    listed: before?.listed ?? true,
    challenge,
    images: [],
  });
  const set = (change: Partial<Submission>) => {
    setForm((last) => ({ ...last, ...change }));
  };
  const homeless = (library.content?.mods ?? []).filter(
    ({ name, versions }) =>
      profile?.mods.includes(name) && versions.every(({ origin }) => origin === null),
  );
  const [loading, setLoading] = useState((before?.images.length ?? 0) > 0);
  useEffect(() => {
    if (!before || before.images.length === 0) return;
    let current = true;
    const loaded = before.images.map((id) => communityImage(id).then(toDataUrl));
    void Promise.allSettled(loaded).then((results) => {
      if (!current) return;
      const images = results.flatMap((one) => (one.status === "fulfilled" ? [one.value] : []));
      setForm((last) => ({ ...last, images }));
      setLoading(false);
    });
    return () => {
      current = false;
    };
    // Only when it opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const isCapture = profile === undefined;
  const ready = !network.asking && !loading && (!isCapture || form.images.length > 0);
  const send = () => {
    if (!ready) return;
    const images = form.images.map((url) => url.slice(url.indexOf(",") + 1));
    void network
      .ask(() => publish(profile?.id ?? null, { ...form, images }))
      .then((done) => {
        if (!done) {
          void community.reload();
          return;
        }
        community.changed();
        say(t.net.sent);
        onClose();
        go("community", "account");
      });
  };
  return (
    <form
      className="stack"
      onSubmit={(event) => {
        event.preventDefault();
        send();
      }}
    >
      {before && <p>{t.net.nextVersion(before.title)}</p>}
      <label className="field">
        <span>{t.net.title}</span>
        <input
          data-start
          required
          maxLength={60}
          value={form.title}
          onChange={(event) => {
            set({ title: event.target.value });
          }}
        />
      </label>
      <label className="field">
        <span>{t.net.summary}</span>
        <textarea
          rows={3}
          maxLength={1000}
          value={form.summary}
          onChange={(event) => {
            set({ summary: event.target.value });
          }}
        />
      </label>
      {before && (
        <label className="field">
          <span>{t.net.whatChanges}</span>
          <textarea
            rows={2}
            maxLength={1000}
            value={form.notes}
            onChange={(event) => {
              set({ notes: event.target.value });
            }}
          />
        </label>
      )}
      <fieldset>
        <legend>{isCapture ? t.net.pictures : t.net.picturesOptional}</legend>
        <ul className="cards small">
          {form.images.map((url, index) => (
            <li key={url} className="card">
              <img className="cover" src={url} alt={t.net.pictureOf(index + 1, form.title)} />
              <button
                type="button"
                className="icon-button"
                aria-label={t.net.removePicture(index + 1)}
                onClick={() => {
                  set({ images: form.images.filter((other) => other !== url) });
                }}
              >
                <X aria-hidden="true" />
              </button>
            </li>
          ))}
        </ul>
        {loading && <p role="status">{t.connecting}</p>}
        {!loading && form.images.length < MAX_IMAGES && (
          <button
            type="button"
            aria-disabled={network.asking}
            onClick={() =>
              void network.ask(async () => {
                const url = await choosePictureToShare(t.choosePictureTitle);
                if (url !== null && !form.images.includes(url)) {
                  set({ images: [...form.images, url] });
                }
              })
            }
          >
            <ImagePlus aria-hidden="true" />
            {t.net.addPicture}
          </button>
        )}
        <p className="aside">{t.net.picturesNote}</p>
      </fieldset>
      <label className="choice">
        <input
          type="checkbox"
          checked={!form.listed}
          onChange={(event) => {
            set({ listed: !event.target.checked });
          }}
        />
        {t.net.unlist}
      </label>
      {homeless.length > 0 && (
        <p className="warning">{t.net.homeless(homeless.map(({ name }) => name).join(", "))}</p>
      )}
      {profile && (
        <details>
          <summary>{t.net.whatIsSent}</summary>
          <p>{t.net.whatIsSentBody}</p>
          <ul>
            {profile.mods.map((name) => (
              <li key={name}>{name}</li>
            ))}
          </ul>
        </details>
      )}
      <p className="aside">{t.net.reviewFirst}</p>
      <div className="actions">
        <button type="submit" className="primary" aria-disabled={!ready}>
          {network.asking ? t.net.sending : t.net.sendToReview}
        </button>
        <button type="button" onClick={onClose}>
          {t.cancel}
        </button>
      </div>
    </form>
  );
}
