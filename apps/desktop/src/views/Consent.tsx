import { useHub } from "../hub";
import { useText } from "../i18n";
import { allowMod, setModEnabled, type Library, type Mod } from "../ipc";
import { Dialog } from "../ui/Dialog";
import { OriginLine } from "./Origin";

const hasLoader = ({ mods }: Library, needed: string[]) =>
  needed.every((wanted) =>
    mods.some(({ versions }) => versions.some(({ kind }) => kind === wanted)),
  );

interface Props {
  mod: Mod;
  profile: number;
  onClose: () => void;
}

/** What is going to run and where it came from, before the user lets it. */
export function Consent({ mod, profile, onClose }: Props) {
  const { t, language } = useText();
  const hub = useHub();
  const version = mod.versions.find(({ id }) => id === mod.version);
  if (!version) return null;
  const { origin } = version;
  const { game } = hub;
  const needed = game === "kh3-steam" ? ["loader"] : ["loader", "scriptLoader"];
  return (
    <Dialog title={t.actionOn(t.modState.review, mod.name)} onClose={onClose}>
      <h3>{t.consentTitle}</h3>
      <p>{t.consentBody}</p>
      {version.kind === "code" &&
        hub.library.content &&
        !hasLoader(hub.library.content, needed) && <p>{t.ofGame[game].consentLoader}</p>}
      {version.receivesFriends && <p>{t.consentFriends}</p>}
      <p className="path">
        {t.consentOrigin(
          version.fileName,
          new Date(version.importedAt * 1000).toLocaleDateString(language),
        )}
      </p>
      {origin && <OriginLine origin={origin} />}
      <details>
        <summary>{t.consentFiles(version.codeCount)}</summary>
        <ul>
          {version.code.map((file) => (
            <li key={file} className="path">
              {file}
            </li>
          ))}
          {version.codeCount > version.code.length && (
            <li>{t.andMore(version.codeCount - version.code.length)}</li>
          )}
        </ul>
      </details>
      <div className="actions">
        <button
          type="button"
          aria-disabled={hub.busy}
          onClick={() => {
            void hub
              .change(() => allowMod(profile, mod.id, version.id))
              .then((done) => {
                if (done) onClose();
              });
          }}
        >
          {t.consentAccept}
        </button>
        <button
          type="button"
          className="primary"
          data-start
          aria-disabled={hub.busy}
          onClick={() => {
            if (hub.busy) return;
            onClose();
            if (mod.enabled) void hub.change(() => setModEnabled(profile, mod.id, false));
          }}
        >
          {t.consentRefuse}
        </button>
      </div>
    </Dialog>
  );
}
