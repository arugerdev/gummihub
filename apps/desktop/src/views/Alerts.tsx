import { TechnicalDetail } from "../TechnicalDetail";
import { openAbout } from "../community";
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

/** Mods of the library that the community withdrew for being harmful. */
function Recalled() {
  const { t } = useText();
  const { community, library, show } = useHub();
  // One that was removed a moment ago is no longer a problem.
  const found = community.notices.recalled.filter(({ id }) => library.content?.known.includes(id));
  const here = (id: number) => library.content?.mods.some((mod) => mod.id === id);
  if (found.length === 0) return null;
  return (
    <section className="notice" role="alert">
      <h2>{found.length === 1 ? t.recalled.title : t.recalled.severalTitle}</h2>
      <p>{t.recalled.body}</p>
      <ul className="rows">
        {found.map(({ id, name, reason }) => (
          <li key={id} className="row">
            <p className="row-main">{t.recalled.reason(name, reason)}</p>
            <div className="actions">
              {here(id) && (
                <button
                  type="button"
                  className="small"
                  aria-label={t.actionOn(t.recalled.see, name)}
                  onClick={() => {
                    show({ kind: "mod", id });
                  }}
                >
                  {t.recalled.see}
                </button>
              )}
              <button
                type="button"
                className="small danger"
                aria-label={t.actionOn(t.recalled.remove, name)}
                onClick={() => {
                  show({ kind: "removeRecalled", id, name });
                }}
              >
                {t.recalled.remove}
              </button>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Only at the start, not to get in the way. */
function NewVersion() {
  const { t, language } = useText();
  const { community, network } = useHub();
  const { newVersion } = community.notices;
  if (newVersion === null) return null;
  return (
    <section className="panel" role="status">
      <h2>{t.about.newVersion(newVersion)}</h2>
      <p>{t.about.newVersionNote}</p>
      <button
        type="button"
        onClick={() => void network.ask(() => openAbout("download", language === "en"))}
      >
        {t.about.pages.download}
      </button>
    </section>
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
      <Recalled />
      {route.view === "home" && <NewVersion />}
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
