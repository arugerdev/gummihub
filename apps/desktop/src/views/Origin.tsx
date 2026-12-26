import { useHub } from "../hub";
import { useText } from "../i18n";
import type { Origin } from "../ipc";

/** Where a mod is from, with a way to see it there. */
export function OriginLine({ origin, opens = true }: { origin: Origin; opens?: boolean }) {
  const { t } = useText();
  const { network } = useHub();
  const name = projectName(origin);
  return (
    <p className="aside path">
      {t.from(t.provider[origin.provider], name, origin.release)}
      {origin.claimed && ` ${t.claimed}`}{" "}
      {opens ? (
        <button
          type="button"
          className="link"
          aria-label={t.actionOn(t.openPage, name)}
          onClick={() => {
            network.open(origin.provider, origin.project);
          }}
        >
          {t.openPage}
        </button>
      ) : (
        origin.page
      )}
    </p>
  );
}

/** What a person recognises of what identifies a project. */
export function projectName({ provider, project }: Pick<Origin, "provider" | "project">) {
  return provider === "catalog" ? project.replace(/^https?:\/\//, "") : project;
}
