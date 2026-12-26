import { TechnicalDetail } from "../TechnicalDetail";
import { useHub, type View } from "../hub";
import { useText } from "../i18n";
import { FailureText, Notice } from "./FailureText";
import { ImportReport } from "./ImportReport";

const SHOWS_IMPORTS: View[] = ["profiles", "profile", "explore", "downloads"];
const USES_NETWORK: View[] = ["explore", "downloads", "community"];

/** Why the last requests were not done. Also inside dialogs, which cover the page. */
export function Problems() {
  const { t } = useText();
  const { failure, library, network, forgetProblems } = useHub();
  const close = (
    <button type="button" className="small" onClick={forgetProblems}>
      {t.dismiss}
    </button>
  );
  return (
    <>
      {failure !== null && (
        <Notice about={failure}>
          <p>{t.actionFailed}</p>
          <TechnicalDetail label={t.technicalDetail} text={failure} />
          {close}
        </Notice>
      )}
      {library.failure && (
        <Notice about={library.failure}>
          <FailureText failure={library.failure} />
          {library.content && close}
        </Notice>
      )}
      {network.failure && (
        <Notice about={network.failure}>
          <FailureText failure={network.failure} />
          {close}
        </Notice>
      )}
    </>
  );
}

/** What the user has to know wherever they are. */
export function Alerts() {
  const { t } = useText();
  const hub = useHub();
  const { overview, network, importReport, route } = hub;
  const problem = overview?.settingsProblem;
  return (
    <>
      {problem && (
        <section className="notice" role="alert">
          <h2>{t.settingsProblemTitle}</h2>
          <p>{problem.needsNewFile ? t.settingsProblemReplace : t.settingsProblemRetry}</p>
          <p className="path aside">{overview.settingsPath}</p>
          <TechnicalDetail label={t.technicalDetail} text={problem.detail} />
          {problem.needsNewFile && (
            <button type="button" aria-disabled={hub.busy} onClick={hub.replaceSettings}>
              {t.replaceSettings}
            </button>
          )}
        </section>
      )}
      <Problems />
      {network.unavailable && USES_NETWORK.includes(route.view) && (
        <section className="notice" role="alert">
          <FailureText failure={network.unavailable} />
          <p className="aside">{t.triesAgain}</p>
        </section>
      )}
      {route.view === "explore" && network.silent.length > 0 && (
        <section className="notice warn" role="alert">
          {network.silent.map((item) => (
            <div key={item.name}>
              <h2>{t.sourceFailed(item.name)}</h2>
              <FailureText failure={item.failure} />
            </div>
          ))}
          <button type="button" className="small" onClick={network.forgetSilent}>
            {t.dismiss}
          </button>
        </section>
      )}
      <div role="status">
        {hub.reading && <p className="aside">{t.readingFiles}</p>}
        {importReport && SHOWS_IMPORTS.includes(route.view) && (
          <ImportReport report={importReport} dismiss={hub.dismissImportReport} />
        )}
      </div>
    </>
  );
}
