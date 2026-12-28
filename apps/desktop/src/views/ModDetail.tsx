import { FileUp, Pencil, Trash2 } from "lucide-react";
import { useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  chooseModVersion,
  downloadFile,
  removeMod,
  removeVersion,
  renameMod,
  updateMod,
  type Mod,
  type Update,
} from "../ipc";
import { Dialog } from "../ui/Dialog";
import { queuedUpdate, wantedUpdate } from "./ModsTable";
import { NameForm } from "./NameForm";
import { OriginLine } from "./Origin";
import { fileSize, list } from "./format";

interface Props {
  mod: Mod;
  profile: number;
  onClose: () => void;
}

export function ModDetail({ mod, profile, onClose }: Props) {
  const { t, language } = useText();
  const hub = useHub();
  const { busy } = hub;
  const [renaming, setRenaming] = useState(false);
  const version = mod.versions.find(({ id }) => id === mod.version);
  const update = hub.network.explore?.updates.find((item) => item.modId === mod.id);
  return (
    <Dialog title={mod.name} wide onClose={onClose}>
      {version && (
        <p className="aside">
          {t.modSummary(version.fileCount, fileSize(version.size, language))}
          {version.kind !== "content" && `. ${t.modKind[version.kind]}`}
        </p>
      )}
      {version?.origin && <OriginLine origin={version.origin} />}
      {version && version.origin?.provider !== "gumminet" && (
        <p className="aside">{t.modUnreviewed}</p>
      )}
      {update && <UpdateOffer key={update.tag} update={update} profile={profile} />}
      {version && !version.allowed && (
        <p className="warning">
          {t.consentTitle}{" "}
          <button
            type="button"
            className="link"
            onClick={() => {
              hub.show({ kind: "consent", id: mod.id });
            }}
          >
            {t.modState.review}
          </button>
        </p>
      )}
      {version && !version.available && <p className="warning">{t.versionMissing}</p>}
      {version && !version.forThisGame && <p className="warning">{t.otherGame}</p>}
      {version?.kind === "loader" && <p className="warning">{t.ofGame[hub.game].loaderNote}</p>}
      {version?.hasLibraries && (
        <p className={version.otherLoader ? "warning" : "aside"}>
          {version.otherLoader ? t.otherLoader : t.librariesNote}
        </p>
      )}
      {mod.overlaps.map((overlap) => (
        <details key={overlap.other}>
          <summary>
            {overlap.combined
              ? t.overlapCombined(overlap.count, overlap.other)
              : overlap.wins
                ? t.overlapWins(overlap.count, overlap.other)
                : t.overlapLoses(overlap.count, overlap.other)}
          </summary>
          <ul>
            {overlap.files.map((file) => (
              <li key={file} className="path">
                {file}
              </li>
            ))}
            {overlap.count > overlap.files.length && (
              <li>{t.andMore(overlap.count - overlap.files.length)}</li>
            )}
          </ul>
        </details>
      ))}
      <fieldset>
        <legend>{t.versionsTitle}</legend>
        {mod.versions.map((item) => (
          <div key={item.id} className="row">
            <label className="choice row-main">
              <input
                type="radio"
                name="version"
                checked={item.id === mod.version}
                aria-disabled={busy}
                onChange={() => {
                  void hub.change(() => chooseModVersion(profile, mod.id, item.id));
                }}
              />
              <span className="path">
                {item.number !== null && <strong>{item.number} </strong>}
                {item.fileName}{" "}
                <span className="aside">
                  {t.importedOn(new Date(item.importedAt * 1000).toLocaleDateString(language))}
                </span>
              </span>
            </label>
            {item.removable && (
              <button
                type="button"
                className="small"
                aria-label={t.actionOn(t.removeVersion, item.fileName)}
                aria-disabled={busy}
                onClick={() => {
                  void hub.change(() => removeVersion(item.id));
                }}
              >
                {t.removeVersion}
              </button>
            )}
          </div>
        ))}
      </fieldset>
      {renaming ? (
        <NameForm
          label={t.modName}
          initial={mod.name}
          submit={t.save}
          busy={busy}
          onSubmit={(name) => {
            void hub
              .change(() => renameMod(mod.id, name))
              .then((done) => {
                if (done) setRenaming(false);
              });
          }}
          onCancel={() => {
            setRenaming(false);
          }}
        />
      ) : (
        <div className="actions">
          <button
            type="button"
            aria-disabled={busy}
            onClick={() => {
              void hub.change(() => updateMod(mod.id, t.updateTitle(mod.name)));
            }}
          >
            <FileUp aria-hidden="true" />
            {t.updateMod}
          </button>
          <button
            type="button"
            onClick={() => {
              setRenaming(true);
            }}
          >
            <Pencil aria-hidden="true" />
            {t.rename}
          </button>
          <button
            type="button"
            className="danger"
            onClick={() => {
              hub.show({ kind: "removeMod", id: mod.id });
            }}
          >
            <Trash2 aria-hidden="true" />
            {t.uninstall}
          </button>
        </div>
      )}
    </Dialog>
  );
}

export function RemoveMod({ mod, onClose }: { mod: Mod; onClose: () => void }) {
  const { t, language } = useText();
  const hub = useHub();
  return (
    <Dialog title={t.actionOn(t.uninstall, mod.name)} onClose={onClose}>
      <p>
        {mod.profiles.length === 0
          ? t.uninstallBody
          : t.uninstallUsedBody(list(mod.profiles, language))}
      </p>
      {mod.savedIn.length > 0 && <p>{t.uninstallSaved(list(mod.savedIn, language))}</p>}
      <div className="actions">
        <button
          type="button"
          className="danger"
          aria-disabled={hub.busy}
          onClick={() => {
            void hub
              .change(() => removeMod(mod.id))
              .then((done) => {
                if (done) onClose();
              });
          }}
        >
          {t.uninstall}
        </button>
        <button type="button" data-start onClick={onClose}>
          {t.cancel}
        </button>
      </div>
    </Dialog>
  );
}

/** A later version that one of the sources has. */
function UpdateOffer({ update, profile }: { update: Update; profile: number }) {
  const { t } = useText();
  const { network, go } = useHub();
  const [chosen, setChosen] = useState("");
  const file = update.file ?? chosen;
  const queued = queuedUpdate(network, update);
  return (
    <section className="notice calm">
      <h3>{t.newVersion(update.label)}</h3>
      {queued ? (
        <p>
          {t.downloadStage[queued.stage]}.{" "}
          <button
            type="button"
            className="link"
            onClick={() => {
              go("downloads");
            }}
          >
            {t.goToDownloads}
          </button>
        </p>
      ) : (
        <>
          {update.file !== null ? (
            <p className="path aside">{update.file}</p>
          ) : (
            <select
              aria-label={t.chooseFile}
              value={chosen}
              onChange={(event) => {
                setChosen(event.target.value);
              }}
            >
              <option value="">{t.chooseFile}</option>
              {update.files.map((other) => (
                <option key={other}>{other}</option>
              ))}
            </select>
          )}
          <button
            type="button"
            className="primary"
            aria-disabled={file === ""}
            onClick={() => {
              if (file === "") return;
              void network.queue(() => downloadFile(profile, wantedUpdate(update, file)));
            }}
          >
            {t.downloadUpdate}
          </button>
        </>
      )}
    </section>
  );
}
