import { useHub } from "../hub";
import { useText } from "../i18n";
import { createProfile, removeMod } from "../ipc";
import { Dialog } from "../ui/Dialog";
import { InstallInto } from "./community/InstallItem";
import { PersonDetail } from "./community/PersonDetail";
import { PublicationDetail } from "./community/PublicationDetail";
import { OpenCode } from "./community/OpenCode";
import { ReportForm } from "./community/ReportForm";
import { SendMod } from "./community/SendMod";
import { ShareCapture, ShareProfile } from "./community/Share";
import { Consent } from "./Consent";
import { EntryDetail } from "./EntryDetail";
import { ModDetail, RemoveMod } from "./ModDetail";
import { NameForm } from "./NameForm";

/** What is being looked at over the view. */
export function Details() {
  const { t } = useText();
  const hub = useHub();
  const { detail, show, library, network } = hub;
  const close = () => {
    show(null);
  };
  if (!detail) return null;
  if (detail.kind === "newProfile") {
    return (
      <Dialog title={t.newProfile} onClose={close}>
        <p className="aside">{t.profilesBody}</p>
        <NameForm
          label={t.profileName}
          initial=""
          submit={t.create}
          busy={hub.busy}
          onSubmit={(name) => {
            void hub
              .change(() => createProfile(name, null))
              .then((done) => {
                if (done) close();
              });
          }}
          onCancel={close}
        />
      </Dialog>
    );
  }
  if (detail.kind === "entry") {
    const entry = network.explore?.entries.find(
      ({ provider, project }) => provider === detail.provider && project === detail.project,
    );
    return entry ? <EntryDetail entry={entry} onClose={close} /> : null;
  }
  if (detail.kind === "publication") {
    return <PublicationDetail key={detail.code} code={detail.code} onClose={close} />;
  }
  if (detail.kind === "person") {
    return <PersonDetail key={detail.handle} handle={detail.handle} onClose={close} />;
  }
  if (detail.kind === "install") return <InstallInto item={detail.item} onClose={close} />;
  if (detail.kind === "code") return <OpenCode onClose={close} />;
  if (detail.kind === "removeRecalled") {
    return (
      <Dialog title={t.actionOn(t.recalled.remove, detail.name)} onClose={close}>
        <p>{t.recalled.removeBody}</p>
        <div className="actions">
          <button
            type="button"
            className="danger"
            aria-disabled={hub.busy}
            onClick={() => {
              void hub
                .change(() => removeMod(detail.id))
                .then((done) => {
                  if (done) close();
                });
            }}
          >
            {t.recalled.remove}
          </button>
          <button type="button" data-start onClick={close}>
            {t.cancel}
          </button>
        </div>
      </Dialog>
    );
  }
  if (detail.kind === "report") return <ReportForm {...detail} onClose={close} />;
  if (detail.kind === "capture") {
    return <ShareCapture challenge={detail.challenge} onClose={close} />;
  }
  if (detail.kind === "sendMod") return <SendMod code={detail.code} onClose={close} />;
  if (detail.kind === "share") {
    const profile = library.content?.profiles.find(({ id }) => id === detail.profile);
    return profile ? <ShareProfile profile={profile} onClose={close} /> : null;
  }
  const mod = library.content?.mods.find(({ id }) => id === detail.id);
  if (!mod || !library.content) return null;
  const profile = library.content.activeProfile;
  switch (detail.kind) {
    case "mod":
      return <ModDetail key={mod.id} mod={mod} profile={profile} onClose={close} />;
    case "removeMod":
      return <RemoveMod mod={mod} profile={profile} onClose={close} />;
    case "consent":
      return <Consent mod={mod} profile={profile} onClose={close} />;
  }
}
