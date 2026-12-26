import { useEffect, useRef, useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  asFailure,
  copySaves,
  loadSaves,
  openFolder,
  previewSaveCopy,
  removeSaveCopy,
  restoreSaveCopy,
  type Failure,
  type SaveCopy,
  type SavePreview,
  type Saves as SavesState,
} from "../ipc";
import { Dialog } from "../ui/Dialog";
import { FailureText } from "./FailureText";
import { fileSize } from "./format";

type Open = { id: string; preview: SavePreview | null };

/** Copies of saved games: making one, seeing what restoring it would change, and doing it. */
export function Saves() {
  const { t, language } = useText();
  const hub = useHub();
  const [saves, setSaves] = useState<SavesState | null>(null);
  /** Why they could not even be listed. */
  const [unread, setUnread] = useState<Failure | null>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const result = useRef<HTMLDivElement>(null);
  const wasOpen = useRef(false);
  /** The copy being restored, with its preview, or being deleted. */
  const [open, setOpen] = useState<Open | null>(null);
  const busy = saves === null || hub.busy;
  const failure = hub.savesResult?.failure ?? unread;

  useEffect(() => {
    loadSaves().then(setSaves, (error: unknown) => {
      setUnread(asFailure(error));
    });
  }, []);
  // The copy that was used may be far below.
  useEffect(() => {
    if (hub.savesResult) result.current?.scrollIntoView({ block: "nearest" });
  }, [hub.savesResult]);

  // The button that had the focus goes away with the panel.
  useEffect(() => {
    if (wasOpen.current && !open) heading.current?.focus();
    wasOpen.current = open !== null;
  }, [open]);

  /** `work` answers what to tell the user, if anything. */
  const run = (work: () => Promise<string | null>) => () => {
    if (busy) return;
    hub.changeSaves(async () => {
      try {
        return await work();
      } catch (error) {
        setOpen(null);
        // Restoring makes a copy before it can fail.
        await loadSaves().then(setSaves, () => undefined);
        throw error;
      }
    });
  };
  const close = () => {
    setOpen(null);
  };

  const date = (seconds: number) =>
    new Date(seconds * 1000).toLocaleString(language, { dateStyle: "medium", timeStyle: "short" });
  const several = new Set([
    ...(saves?.accounts ?? []),
    ...(saves?.copies.map((copy) => copy.account) ?? []),
  ]);

  const row = (copy: SaveCopy) => (
    <li key={copy.id}>
      <div className="row">
        <div className="row-main">
          <h3>{date(copy.createdAt)}</h3>
          <p className="aside">
            {t.copyReason[copy.reason]}, {t.modSummary(copy.files, fileSize(copy.size, language))}
            {several.size > 1 && `. ${t.copyAccount(copy.account)}`}
          </p>
          {!copy.restorable && <p className="warning">{t.copyOtherAccount}</p>}
        </div>
        <div className="actions">
          {copy.restorable && (
            <button
              type="button"
              className="small"
              aria-label={t.actionOn(t.restoreCopy, date(copy.createdAt))}
              aria-disabled={busy}
              onClick={run(async () => {
                setOpen({ id: copy.id, preview: await previewSaveCopy(copy.id) });
                return null;
              })}
            >
              {t.restoreCopy}
            </button>
          )}
          <button
            type="button"
            className="small"
            aria-label={t.actionOn(t.removeCopy, date(copy.createdAt))}
            aria-disabled={busy}
            onClick={() => {
              setOpen({ id: copy.id, preview: null });
            }}
          >
            {t.removeCopy}
          </button>
        </div>
      </div>
      {open?.id === copy.id &&
        (open.preview ? (
          <Preview
            preview={open.preview}
            date={date}
            busy={busy}
            close={close}
            restore={(seen) => {
              run(async () => {
                setSaves(await restoreSaveCopy(copy.id, seen));
                close();
                return t.restored;
              })();
            }}
          />
        ) : (
          <Dialog title={t.actionOn(t.removeCopyConfirm, date(copy.createdAt))} onClose={close}>
            <p>{t.removeCopyBody}</p>
            <div className="actions">
              <button
                type="button"
                className="danger"
                aria-disabled={busy}
                onClick={run(async () => {
                  setSaves(await removeSaveCopy(copy.id));
                  close();
                  return null;
                })}
              >
                {t.removeCopyConfirm}
              </button>
              <button type="button" data-start onClick={close}>
                {t.cancel}
              </button>
            </div>
          </Dialog>
        ))}
    </li>
  );

  return (
    <section className="stack">
      <h2 ref={heading} tabIndex={-1}>
        {t.savesHeading}
      </h2>
      <p>{t.savesBody}</p>
      {saves === null && failure === null && <p role="status">{t.savesLoading}</p>}
      {saves?.accounts.length === 0 && <p className="aside">{t.savesNone}</p>}
      <div ref={result}>
        {failure && (
          <section className="notice" role="alert">
            <FailureText failure={failure} />
          </section>
        )}
        <p role="status">{hub.savesResult?.notice}</p>
      </div>
      {saves && saves.accounts.length > 0 && (
        <div className="actions">
          <button
            type="button"
            aria-disabled={busy}
            onClick={run(async () => {
              const [copied, next] = await copySaves();
              setSaves(next);
              return copied ? t.copyDone : t.copySame;
            })}
          >
            {t.copyNow}
          </button>
          <button type="button" onClick={() => void hub.network.ask(() => openFolder("saves"))}>
            {t.openFolder}
          </button>
        </div>
      )}
      {saves && saves.copies.length > 0 && (
        <>
          <ul className="rows">{saves.copies.map(row)}</ul>
          <p className="path aside">{saves.folder}</p>
        </>
      )}
    </section>
  );
}

interface PreviewProps {
  preview: SavePreview;
  date: (seconds: number) => string;
  busy: boolean;
  restore: (seen: string) => void;
  close: () => void;
}

function Preview({ preview, date, busy, restore, close }: PreviewProps) {
  const { t } = useText();
  const changes = preview.effects.filter((effect) => !effect.same);
  const returning = changes.filter((effect) => effect.saved !== null);
  const older = returning.some(
    ({ saved, current }) => saved !== null && current !== null && current > saved,
  );
  return (
    <Dialog title={t.restoreCopyTitle} onClose={close}>
      {returning.length === 0 && <p>{t.restoreNothing}</p>}
      <ul>
        {changes.map(({ file, saved, current }) => (
          <li key={file}>
            {saved === null
              ? t.effect.stay(file)
              : current === null
                ? t.effect.bring(file, date(saved))
                : t.effect.replace(file, date(saved), date(current))}
          </li>
        ))}
      </ul>
      {returning.length > 0 && (
        <>
          {older && <p className="warning">{t.restoreOlder}</p>}
          <p>{t.restoreCopyBody}</p>
        </>
      )}
      <div className="actions">
        {returning.length > 0 && (
          <button
            type="button"
            aria-disabled={busy}
            onClick={() => {
              restore(preview.state);
            }}
          >
            {t.restoreCopyConfirm}
          </button>
        )}
        <button type="button" data-start onClick={close}>
          {returning.length > 0 ? t.cancel : t.close}
        </button>
      </div>
    </Dialog>
  );
}
