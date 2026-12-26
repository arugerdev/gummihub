import { ExternalLink } from "lucide-react";
import { openSheetPage, type InsideReport, type Sheet } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { fileSize } from "../format";

/** What whoever sent a mod says about it. */
export function SheetView({ sheet }: { sheet: Sheet }) {
  const { t, language } = useText();
  const { network, show } = useHub();
  const { page, file, report } = sheet;
  return (
    <>
      <dl className="facts">
        <div>
          <dt>{t.net.modVersion}</dt>
          <dd>{sheet.version}</dd>
        </div>
        <div>
          <dt>{t.net.authors}</dt>
          <dd className="written">{sheet.authors}</dd>
        </div>
        <div>
          <dt>{t.net.permission}</dt>
          <dd>
            {t.net.permissions[sheet.permission]}
            {sheet.permissionNote !== "" && (
              <span className="aside written">{sheet.permissionNote}</span>
            )}
          </dd>
        </div>
        {page !== null && (
          <div>
            <dt>{t.net.page}</dt>
            <dd>
              <span className="path">{page}</span>
              <button
                type="button"
                className="small"
                onClick={() => void network.ask(() => openSheetPage(page))}
              >
                <ExternalLink aria-hidden="true" />
                {t.net.openPage}
              </button>
            </dd>
          </div>
        )}
        {sheet.needs.length > 0 && (
          <div>
            <dt>{t.net.needs}</dt>
            <dd>
              {sheet.needs.map(({ name, code }) =>
                code === null ? (
                  <span key={name}>{name}</span>
                ) : (
                  <button
                    key={code}
                    type="button"
                    className="link"
                    onClick={() => {
                      show({ kind: "publication", code });
                    }}
                  >
                    {name}
                  </button>
                ),
              )}
            </dd>
          </div>
        )}
        {file && (
          <div>
            <dt>{t.net.file}</dt>
            <dd className="path">
              {file.name}, {fileSize(file.size, language)}
            </dd>
          </div>
        )}
      </dl>
      {report && <Inside report={report} />}
    </>
  );
}

/** What there is in the file, and what the game would run. */
export function Inside({ report }: { report: InsideReport }) {
  const { t } = useText();
  const { code, signs, ignored } = report;
  return (
    <>
      <p>
        <strong>{t.net.contains}:</strong> {report.mods.join(", ")}
      </p>
      {code.length > 0 ? (
        <details>
          <summary className="warning">{t.net.codeInside(code.length)}</summary>
          <ul>
            {code.map((path) => (
              <li key={path} className="path">
                {path}
              </li>
            ))}
          </ul>
        </details>
      ) : (
        <p>{t.net.noCode}</p>
      )}
      {signs.length > 0 && (
        <details>
          <summary>
            {t.net.signs} ({signs.length})
          </summary>
          <p className="aside">{t.net.signsNote}</p>
          <ul>
            {signs.map(({ path, line, text }, index) => (
              <li key={index} className="path">
                {t.net.sign(path, line, text === "compiled" ? t.net.compiled : text)}
              </li>
            ))}
          </ul>
        </details>
      )}
      {ignored.length > 0 && (
        <details>
          <summary>
            {t.net.ignored} ({ignored.length})
          </summary>
          <ul>
            {ignored.map((path) => (
              <li key={path} className="path">
                {path}
              </li>
            ))}
          </ul>
        </details>
      )}
      {!report.forThisGame && code.length === 0 && (
        <p className="warning">{t.net.notForThisGame}</p>
      )}
    </>
  );
}
