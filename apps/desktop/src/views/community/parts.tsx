import { Star } from "lucide-react";
import { useId, useState, type ReactNode } from "react";
import {
  changeCommunity,
  type Change,
  type Item,
  type PackMod,
  type PersonLine,
} from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import type { Failure } from "../../ipc";
import { Blank } from "../../ui/Cover";
import { useSharedPicture } from "../../ui/picture";
import { FailureText } from "../FailureText";
import { fileSize } from "../format";
import { InstallItem } from "./InstallItem";

/** Sends something to the community and shows again what there is. */
export function useSend() {
  const { network, community, say } = useHub();
  return async (change: Change, notice?: string) => {
    const done = await network.ask(() => changeCommunity(change));
    if (done) {
      community.changed();
      if (notice !== undefined) say(notice);
    } else {
      // It may have been because the session ended.
      void community.reload();
    }
    return done;
  };
}

/** Until there is an answer, or why there is none. */
export function Pending({ failure }: { failure: Failure | null }) {
  const { t } = useText();
  const { community } = useHub();
  if (!failure) return <p role="status">{t.connecting}</p>;
  return (
    <section className="notice" role="alert">
      <FailureText failure={failure} />
      <button type="button" onClick={community.changed}>
        {t.retry}
      </button>
    </section>
  );
}

/** What someone wrote, with its lines and nothing that can be pressed. */
export function Written({ text }: { text: string }) {
  return text === "" ? null : <p className="written">{text}</p>;
}

export function PersonLink({ person }: { person: PersonLine }) {
  const { show } = useHub();
  return (
    <button
      type="button"
      className="link"
      onClick={() => {
        show({ kind: "person", handle: person.handle });
      }}
    >
      {person.name} <span className="aside">@{person.handle}</span>
    </button>
  );
}

export function Shot({ image, alt }: { image: number | null; alt: string }) {
  const url = useSharedPicture(image);
  return url ? <img className="cover" src={url} alt={alt} /> : <Blank />;
}

export function Picture({ image, alt }: { image: number; alt: string }) {
  const { t } = useText();
  const url = useSharedPicture(image);
  if (url === undefined) return <p className="aside">{t.connecting}</p>;
  return url === null ? (
    <p className="aside">{t.net.pictureGone}</p>
  ) : (
    <img className="shot" src={url} alt={alt} />
  );
}

export function Rating({ item }: { item: Item }) {
  const { t, language } = useText();
  if (item.rating === null) return null;
  const mean = item.rating.toLocaleString(language, { maximumFractionDigits: 1 });
  return (
    <span className="rating">
      <Star aria-hidden="true" />
      <span aria-hidden="true">
        {mean} ({item.ratings})
      </span>
      <span className="visually-hidden">{t.net.ratingOf(mean, item.ratings)}</span>
    </span>
  );
}

/** Always as high as the others, whatever its author wrote. */
export function ItemCard({ item }: { item: Item }) {
  const { t, language } = useText();
  const { show } = useHub();
  return (
    <li className="card item">
      <Shot image={item.image} alt="" />
      <div className="card-text">
        <h2 title={item.title}>
          <button
            type="button"
            className="card-open"
            onClick={() => {
              show({ kind: "publication", code: item.code });
            }}
          >
            {item.title}
          </button>
        </h2>
        <p className="aside one-line">{t.by(item.author.name)}</p>
        <p className="aside summary">{item.summary}</p>
      </div>
      <p className="aside facts-line">
        {item.kind === "pack" && <span>{t.modCount(item.mods)}</span>}
        {item.label !== null && <span className="one-line">{item.label}</span>}
        {item.size !== null && <span>{fileSize(item.size, language)}</span>}
        {item.users > 0 && <span>{t.net.usersOf(item.users)}</span>}
        <Rating item={item} />
      </p>
      {item.kind === "mod" && (
        <div className="card-actions">
          <InstallItem item={item} />
        </div>
      )}
    </li>
  );
}

/** The addresses are only shown: whoever published them wrote them. */
export function ModList({ mods }: { mods: PackMod[] }) {
  const { t, language } = useText();
  return (
    <ul className="rows">
      {mods.map((mod, index) => (
        <li key={index} className="path">
          <p>
            <strong>{mod.name}</strong>{" "}
            <span className="aside">
              {mod.file}, {fileSize(mod.size, language)}
            </span>
          </p>
          {mod.code !== null ? (
            <InNetwork code={mod.code} name={mod.name} />
          ) : (
            <p className="aside">
              {mod.page === null ? t.net.noOrigin : mod.page}
              {mod.page !== null && !mod.downloadable && `. ${t.net.byHand}`}
            </p>
          )}
        </li>
      ))}
    </ul>
  );
}

function InNetwork({ code, name }: { code: string; name: string }) {
  const { t } = useText();
  const { show } = useHub();
  return (
    <p className="aside">
      {t.net.inNetwork}{" "}
      <button
        type="button"
        className="link"
        aria-label={t.actionOn(t.seeSheet, name)}
        onClick={() => {
          show({ kind: "publication", code });
        }}
      >
        {t.seeSheet}
      </button>
    </p>
  );
}

interface ExplainProps {
  /** What the button that opens it says. */
  label: string;
  /** What happens, before writing anything. */
  note?: string;
  optional?: boolean;
  danger?: boolean;
  icon?: ReactNode;
  onSubmit: (reason: string) => Promise<boolean>;
}

/** An action that needs a reason, or at least a second look. */
export function Explain({ label, note, optional, danger, icon, onSubmit }: ExplainProps) {
  const { t } = useText();
  const { network } = useHub();
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState("");
  const id = useId();
  if (!open) {
    return (
      <button
        type="button"
        onClick={() => {
          setOpen(true);
        }}
      >
        {icon}
        {label}
      </button>
    );
  }
  return (
    <form
      className="explain"
      onSubmit={(event) => {
        event.preventDefault();
        void onSubmit(reason).then((done) => {
          if (!done) return;
          setOpen(false);
          setReason("");
        });
      }}
    >
      {note !== undefined && <p id={id}>{note}</p>}
      <label className="field">
        <span>{optional ? t.net.noteOptional : t.net.reasonShown}</span>
        <textarea
          autoFocus
          rows={2}
          maxLength={500}
          required={!optional}
          aria-describedby={note === undefined ? undefined : id}
          value={reason}
          onChange={(event) => {
            setReason(event.target.value);
          }}
        />
      </label>
      <div className="actions">
        <button
          type="submit"
          className={danger ? "danger" : "primary"}
          aria-disabled={network.asking}
        >
          {label}
        </button>
        <button
          type="button"
          onClick={() => {
            setOpen(false);
          }}
        >
          {t.cancel}
        </button>
      </div>
    </form>
  );
}
