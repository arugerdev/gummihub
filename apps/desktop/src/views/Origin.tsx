import { useHub } from "../hub";
import { useText } from "../i18n";
import type { Origin } from "../ipc";

/** Where a mod is from, with a way to see it there. */
export function OriginLine({ origin, opens = true }: { origin: Origin; opens?: boolean }) {
  const { t } = useText();
  const { network, show } = useHub();
  const inNetwork = origin.provider === "gumminet";
  const name = projectName(origin);
  return (
    <p className="aside path">
      {t.from(t.provider[origin.provider], name, origin.release)}
      {/* If it is from the network, its server has to confirm it. */}
      {origin.claimed && !inNetwork && ` ${t.claimed}`}{" "}
      {opens ? (
        <button
          type="button"
          className="link"
          aria-label={t.actionOn(inNetwork ? t.seeSheet : t.openPage, name)}
          onClick={() => {
            if (inNetwork) show({ kind: "publication", code: origin.project });
            else network.open(origin.provider, origin.project);
          }}
        >
          {inNetwork ? t.seeSheet : t.openPage}
        </button>
      ) : (
        !inNetwork && origin.page
      )}
    </p>
  );
}

/** What a person recognises of what identifies a project. */
export function projectName({ provider, project }: Pick<Origin, "provider" | "project">) {
  return provider === "catalog" ? project.replace(/^https?:\/\//, "") : project;
}

/** GummiHub can download it from the network. */
export const isInNetwork = (origin: Origin | null) =>
  origin?.provider === "gumminet" && origin.downloadable;
