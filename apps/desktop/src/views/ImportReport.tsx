import type { ImportResult } from "../hub";
import { useText } from "../i18n";
import { FailureText } from "./FailureText";

/** What happened to each file that was brought in. */
export function ImportReport({ report, dismiss }: { report: ImportResult; dismiss: () => void }) {
  const { t } = useText();
  const { imported, failures, own } = report;
  if (imported.length + failures.length === 0) return null;
  const count = (matches: (item: (typeof imported)[number]) => boolean) =>
    imported.filter(matches).length;
  const waiting = count((item) => item.waitsForConsent);
  const spare = imported.some((item) => item.result === "spareLoader");
  const off = (item: (typeof imported)[number]) => !item.enabled && !item.waitsForConsent;
  const variants = count((item) => off(item) && item.result === "new");
  return (
    <section className={failures.length > 0 ? "notice" : "notice calm"}>
      {imported.length > 0 && (
        <ul>
          {imported.map((item, index) => (
            <li key={index}>
              <strong>{item.name}</strong>{" "}
              <span className="aside">
                {t.importResult[item.result]}
                {off(item) && item.result === "update" && `, ${t.stillOff}`}
              </span>
            </li>
          ))}
        </ul>
      )}
      {own && imported.length > 0 && <p>{t.importUnreviewed}</p>}
      {waiting > 0 && <p>{t.importWaiting(waiting)}</p>}
      {variants > 0 && <p>{t.importVariants(variants)}</p>}
      {spare && <p>{t.importSpareLoader}</p>}
      {failures.map((item) => (
        <div key={item.file}>
          <h3 className="path">{t.importFailed(item.file)}</h3>
          <FailureText failure={item.failure} />
        </div>
      ))}
      <button type="button" className="small" onClick={dismiss}>
        {t.dismiss}
      </button>
    </section>
  );
}
