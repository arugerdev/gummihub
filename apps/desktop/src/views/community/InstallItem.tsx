import { Check, Download, Plus, RefreshCw } from "lucide-react";
import { useState } from "react";
import type { Item } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { createProfile, installMod, type Library, type Profile } from "../../ipc";
import { Cover } from "../../ui/Cover";
import { Dialog } from "../../ui/Dialog";
import { NameForm } from "../NameForm";
import { fileSize, list } from "../format";

/** What each profile has of a mod of the network, and how to bring it. */
function useInstall({ code, number }: Item) {
  const { t, language } = useText();
  const { network, say } = useHub();
  return {
    standing: (profile: number) => {
      const queued = network.downloads?.find(
        ({ stage, origin, profile: other }) =>
          stage !== "failed" &&
          origin.provider === "gumminet" &&
          origin.project === code &&
          other === profile,
      );
      const installed = network.explore?.installed.find(
        (known) => known.code === code && known.profile === profile,
      );
      return { queued, installed, outdated: installed && installed.number < number };
    },
    install: (profile: number) =>
      network.ask(async () => {
        const { byHand, off } = await installMod(profile, code);
        network.refresh();
        const notes = [
          ...(byHand.length > 0 ? [t.net.needsByHand(list(byHand, language))] : []),
          ...(off.length > 0 ? [t.net.needsOn(list(off, language))] : []),
        ];
        if (notes.length > 0) say(notes.join(" "));
      }),
  };
}

/** Brings a mod to the profile that is being filled, or asks for which one it is. */
export function InstallItem({ item }: { item: Item }) {
  const { t } = useText();
  const { library, into, show } = useHub();
  const { standing } = useInstall(item);
  const profiles = library.content?.profiles ?? [];
  if (item.size === null) {
    return (
      <button
        type="button"
        aria-label={t.actionOn(t.seeSheet, item.title)}
        onClick={() => {
          show({ kind: "publication", code: item.code });
        }}
      >
        {t.seeSheet}
      </button>
    );
  }
  if (into) return <InstallHere item={item} profile={into} />;
  const having = profiles.filter(({ id }) => standing(id).installed).length;
  const label = having > 0 ? t.net.inProfiles(having) : t.install;
  return (
    <button
      type="button"
      className={having > 0 ? undefined : "accent"}
      aria-label={t.actionOn(label, item.title)}
      aria-haspopup="dialog"
      aria-disabled={profiles.length === 0}
      onClick={() => {
        if (profiles.length > 0) show({ kind: "install", item });
      }}
    >
      {having > 0 ? <Check aria-hidden="true" /> : <Download aria-hidden="true" />}
      {label}
    </button>
  );
}

function InstallHere({ item, profile }: { item: Item; profile: Profile }) {
  const { t, language } = useText();
  const { network, go } = useHub();
  const { standing, install } = useInstall(item);
  const { queued, installed, outdated } = standing(profile.id);
  if (queued) {
    return (
      <button
        type="button"
        onClick={() => {
          go("downloads");
        }}
      >
        {t.downloadStage[queued.stage]}
      </button>
    );
  }
  if (installed && !outdated) {
    return (
      <span className="state-label">
        <Check aria-hidden="true" />
        {t.net.installed}
      </span>
    );
  }
  const label = outdated ? t.net.update : t.install;
  return (
    <button
      type="button"
      className="accent"
      aria-label={t.actionOn(label, `${item.title}, ${profile.name}`)}
      title={item.size === null ? undefined : fileSize(item.size, language)}
      aria-disabled={network.asking}
      onClick={() => {
        if (!network.asking) void install(profile.id);
      }}
    >
      {outdated ? <RefreshCw aria-hidden="true" /> : <Download aria-hidden="true" />}
      {label}
    </button>
  );
}

/** Every profile, with what it has of the mod. */
export function InstallInto({ item, onClose }: { item: Item; onClose: () => void }) {
  const { t } = useText();
  const hub = useHub();
  const { install } = useInstall(item);
  const [naming, setNaming] = useState(false);
  const library = hub.library.content;
  const create = (name: string) => {
    let created: Library | null = null;
    void hub
      .change(async () => (created = await createProfile(name, null)))
      .then((done) => {
        if (!done || !created) return;
        setNaming(false);
        void install(created.activeProfile);
      });
  };
  return (
    <Dialog title={t.actionOn(t.install, item.title)} onClose={onClose}>
      <p className="aside">{t.net.installNote}</p>
      <ul className="rows choices">
        {library?.profiles.map((profile) => (
          <li key={profile.id} className="row">
            <Cover cover={profile.cover} />
            <div className="row-main">
              <h3>{profile.name}</h3>
              <p className="aside">{t.modsOf(profile.total, profile.mods.length)}</p>
            </div>
            <InstallHere item={item} profile={profile} />
          </li>
        ))}
      </ul>
      {naming ? (
        <NameForm
          label={t.profileName}
          initial=""
          submit={t.net.createAndInstall}
          busy={hub.busy}
          onSubmit={create}
          onCancel={() => {
            setNaming(false);
          }}
        />
      ) : (
        <div className="actions">
          <button
            type="button"
            onClick={() => {
              setNaming(true);
            }}
          >
            <Plus aria-hidden="true" />
            {t.createProfile}
          </button>
        </div>
      )}
    </Dialog>
  );
}
