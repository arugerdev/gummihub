import { TechnicalDetail } from "../TechnicalDetail";
import { useHub } from "../hub";
import { useText } from "../i18n";

/** Offered when a previous run was cut short while it was changing game files. */
export function Recovery() {
  const { t } = useText();
  const { busy, recover, recovering, recoveryObstacle: obstacle } = useHub();

  return (
    <section className="notice" aria-labelledby="recovery-title">
      <h2 id="recovery-title">{t.recoveryTitle}</h2>
      <p>{t.recoveryBody}</p>
      <div role="status">
        {obstacle?.kind === "blocked" && <p>{t.recoveryBlocked[obstacle.reason]}</p>}
        {obstacle?.kind === "failed" && (
          <>
            <p>{t.recoveryFailed}</p>
            <TechnicalDetail label={t.technicalDetail} text={obstacle.detail} />
          </>
        )}
        {obstacle?.kind === "conflicts" && (
          <>
            <p>{t.recoveryConflicts}</p>
            <ul>
              {obstacle.files.map((file) => (
                <li key={file} className="path">
                  {file}
                </li>
              ))}
            </ul>
          </>
        )}
      </div>
      <button
        type="button"
        className="primary"
        aria-disabled={busy}
        onClick={() => {
          recover(obstacle?.kind === "conflicts");
        }}
      >
        {recovering ? t.recovering : obstacle?.kind === "conflicts" ? t.recoverKeeping : t.recover}
      </button>
    </section>
  );
}
