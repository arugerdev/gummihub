import { useHub } from "../hub";
import { useText } from "../i18n";
import { importPack, type Pack, type PackTarget, type Profile } from "../ipc";
import { Dialog } from "../ui/Dialog";
import { Differences } from "./Differences";
import { NameForm } from "./NameForm";
import { OriginLine, isInNetwork } from "./Origin";
import { fileSize, totalSize } from "./format";

/** What a shared profile needs and what it would change, before importing it. */
export function PackImport({ pack, profiles }: { pack: Pack; profiles: Profile[] }) {
  const { t, language } = useText();
  const hub = useHub();
  const { existing } = pack;
  const close = () => {
    hub.setPack(null);
  };
  const inNetwork = hub.community.server
    ? pack.mods.filter((mod) => !mod.available && isInNetwork(mod.origin))
    : [];
  const others = pack.mods.filter((mod) => !mod.available && !inNetwork.includes(mod));
  const finish = (target: PackTarget) => {
    let profile: number | undefined;
    void hub
      .change(async () => {
        const library = await importPack(pack.text, target);
        // The new one is the last that was created.
        const newest = Math.max(...library.profiles.map(({ id }) => id));
        profile = target.kind === "existing" ? target.profile : newest;
        return library;
      })
      .then((done) => {
        if (!done) return;
        close();
        if (inNetwork.length > 0 && profile !== undefined) hub.completeFromNetwork(profile);
      });
  };
  const comparison = existing?.comparison;
  const same =
    comparison?.onlyBefore.length === 0 &&
    comparison.onlyAfter.length === 0 &&
    comparison.changed.length === 0 &&
    comparison.order === null;
  return (
    <Dialog title={t.packTitle(pack.name)} wide onClose={close}>
      {pack.otherBuild && <p className="warning">{t.packOtherBuild}</p>}
      {pack.mods.length === 0 ? (
        <p>{t.packEmpty}</p>
      ) : (
        <ul className="rows">
          {pack.mods.map((mod, index) => (
            <li key={index}>
              <div className="row">
                <div className="row-main">
                  <p>
                    <strong>{mod.name}</strong>{" "}
                    <span className="aside">
                      {mod.fileName}, {fileSize(mod.size, language)}
                    </span>
                  </p>
                  {/* Nobody has accepted that address yet, so it is only shown. */}
                  {mod.origin && (
                    <OriginLine
                      origin={mod.origin}
                      opens={!["catalog", "gumminet"].includes(mod.origin.provider)}
                    />
                  )}
                </div>
                <span className={mod.available ? "badge good" : "badge warn"}>
                  {mod.available ? t.packAvailable : t.packMissing}
                </span>
              </div>
            </li>
          ))}
        </ul>
      )}
      {inNetwork.length > 0 && (
        <p>{t.packFromNetwork(inNetwork.length, totalSize(inNetwork, language))}</p>
      )}
      {others.length > 0 && <p>{t.packMissingNote}</p>}
      {existing && (
        <>
          <h3>{t.packExisting(existing.name)}</h3>
          <Differences
            comparison={existing.comparison}
            sides={{
              onlyBefore: t.turnedOff,
              onlyAfter: t.turnedOn,
              before: t.now,
              after: t.afterwards,
            }}
          />
          {!same && (
            <>
              <p>{t.packUpdateBody}</p>
              <div className="actions">
                <button
                  type="button"
                  className="primary"
                  aria-disabled={hub.busy}
                  onClick={() => {
                    finish({ kind: "existing", profile: existing.id });
                  }}
                >
                  {t.packUpdate(existing.name)}
                </button>
              </div>
            </>
          )}
          <h3>{t.packCreateApart}</h3>
        </>
      )}
      <NameForm
        label={t.profileName}
        initial={freeName(pack.name, profiles)}
        submit={t.createProfile}
        busy={hub.busy}
        focus={false}
        onSubmit={(name) => {
          finish({ kind: "new", name });
        }}
        onCancel={close}
      />
    </Dialog>
  );
}

export function freeName(name: string, profiles: Profile[]) {
  const taken = profiles.map((profile) => profile.name.toLowerCase());
  let free = name;
  for (let count = 2; taken.includes(free.toLowerCase()); count++) {
    free = `${Array.from(name).slice(0, 54).join("").trim()} (${String(count)})`;
  }
  return free;
}
