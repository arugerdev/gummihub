import { useRef, useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import { removeRestorePoint, restoreProfile, type Profile } from "../ipc";
import { Dialog } from "../ui/Dialog";
import { LoadedDifferences } from "./Differences";
import { list } from "./format";

/** What the profile was like before, and going back to it. */
export function RestorePoints({ profile }: { profile: Profile }) {
  const { t, language } = useText();
  const hub = useHub();
  const [chosen, setChosen] = useState<number | null>(null);
  const start = useRef<HTMLParagraphElement>(null);
  const when = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" });
  const point = profile.restorePoints.find(({ id }) => id === chosen);
  const close = () => {
    setChosen(null);
  };
  return (
    <>
      <p ref={start} tabIndex={-1} className="aside">
        {t.restorePointsBody}
      </p>
      {profile.restorePoints.length === 0 && <p className="empty">{t.noRestorePoints}</p>}
      {profile.restorePoints.length > 0 && (
        <ul className="rows">
          {profile.restorePoints.map((item) => {
            const date = when.format(item.savedAt * 1000);
            return (
              <li key={item.id} className="row">
                <div className="row-main">
                  <h3>{item.applied ? t.pointApplied(date) : t.pointReplaced(date)}</h3>
                  <p className="aside">{list(item.mods, language) || t.profileEmpty}</p>
                </div>
                <div className="actions">
                  <button
                    type="button"
                    className="small accent"
                    aria-label={t.actionOn(t.restore, date)}
                    onClick={() => {
                      setChosen(item.id);
                    }}
                  >
                    {t.restore}
                  </button>
                  <button
                    type="button"
                    className="small"
                    aria-label={t.actionOn(t.forgetPoint, date)}
                    aria-disabled={hub.busy}
                    onClick={() => {
                      void hub
                        .change(() => removeRestorePoint(item.id))
                        .then((done) => {
                          // The button that was pressed is gone.
                          if (done) start.current?.focus();
                        });
                    }}
                  >
                    {t.forgetPoint}
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {point && (
        <Dialog title={t.restoreTitle(when.format(point.savedAt * 1000))} onClose={close}>
          <LoadedDifferences
            profile={profile.id}
            kind="restorePoint"
            id={point.id}
            sides={{
              onlyBefore: t.turnedOff,
              onlyAfter: t.turnedOn,
              before: t.now,
              after: t.afterwards,
            }}
          />
          <p>{t.restoreBody}</p>
          <div className="actions">
            <button
              type="button"
              className="primary"
              aria-disabled={hub.busy}
              onClick={() => {
                void hub
                  .change(() => restoreProfile(profile.id, point.id))
                  .then((done) => {
                    if (done) close();
                  });
              }}
            >
              {t.restoreConfirm}
            </button>
            <button type="button" onClick={close}>
              {t.cancel}
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
