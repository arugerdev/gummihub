import {
  Copy,
  EllipsisVertical,
  Eye,
  FileOutput,
  GitCompare,
  History,
  Image,
  Pencil,
  ShieldCheck,
  Trash2,
  Users,
} from "lucide-react";
import { useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  checkProfile,
  createProfile,
  exportProfile,
  loadLibrary,
  removeProfile,
  renameProfile,
  setCover,
  type Library,
  type Profile,
} from "../ipc";
import { ARTS, artOf, type Art } from "../ui/Cover";
import { Dialog } from "../ui/Dialog";
import { Menu } from "../ui/Menu";
import { choosePictureOf, useArtwork } from "../ui/picture";
import { NameForm } from "./NameForm";

/** Everything that can be done with a profile, the same in its card and in its page. */
export function ProfileMenu({ profile }: { profile: Profile }) {
  const { t } = useText();
  const hub = useHub();
  const { busy, say } = hub;
  const [open, setOpen] = useState<"rename" | "duplicate" | "cover" | "remove" | null>(null);
  const others = (hub.library.content?.profiles.length ?? 0) > 1;
  const inPage = hub.route.view === "profile";

  const close = () => {
    setOpen(null);
  };
  const finish = (request: () => Promise<Library>, then?: () => void) => {
    void hub.change(request).then((done) => {
      if (!done) return;
      close();
      then?.();
    });
  };
  const share = () => {
    void hub.change(async () => {
      const file = await exportProfile(profile.id, t.exportTitle);
      if (file === null) return null;
      say(t.exported(file));
      return loadLibrary();
    });
  };
  const check = () => {
    void hub.readFiles(async () => {
      const library = await checkProfile(profile.id);
      const checked = library.profiles.find((other) => other.id === profile.id);
      const missing = checked?.missing.length ?? 0;
      say(missing === 0 ? t.filesIntact : t.profileIncomplete(missing));
      return library;
    });
  };
  const visit = (tab?: string) => () => {
    hub.openProfile(profile.id, tab);
  };

  return (
    <>
      <Menu
        label={t.actionOn(t.moreOptions, profile.name)}
        items={[
          ...(inPage ? [] : [{ label: t.open, icon: Eye, onSelect: visit() }]),
          {
            label: t.rename,
            icon: Pencil,
            onSelect: () => {
              setOpen("rename");
            },
          },
          {
            label: t.changeCover,
            icon: Image,
            onSelect: () => {
              setOpen("cover");
            },
          },
          {
            label: t.duplicate,
            icon: Copy,
            onSelect: () => {
              setOpen("duplicate");
            },
          },
          null,
          {
            label: t.exportProfile,
            icon: FileOutput,
            disabled: busy || profile.mods.length === 0,
            onSelect: share,
          },
          ...(hub.hasNetwork
            ? [
                {
                  label: t.net.shareProfile,
                  icon: Users,
                  disabled: profile.mods.length === 0,
                  onSelect: () => {
                    hub.show({ kind: "share", profile: profile.id });
                  },
                },
              ]
            : []),
          {
            label: t.checkFiles,
            icon: ShieldCheck,
            disabled: busy || profile.mods.length === 0,
            onSelect: check,
          },
          ...(others ? [{ label: t.compare, icon: GitCompare, onSelect: visit("compare") }] : []),
          { label: t.restorePointsTitle, icon: History, onSelect: visit("history") },
          ...(others
            ? [
                null,
                {
                  label: t.remove,
                  icon: Trash2,
                  danger: true,
                  onSelect: () => {
                    setOpen("remove");
                  },
                },
              ]
            : []),
        ]}
      >
        <EllipsisVertical aria-hidden="true" />
      </Menu>
      {open === "rename" && (
        <Dialog title={t.actionOn(t.rename, profile.name)} onClose={close}>
          <NameForm
            label={t.profileName}
            initial={profile.name}
            submit={t.save}
            busy={busy}
            onSubmit={(name) => {
              finish(() => renameProfile(profile.id, name));
            }}
            onCancel={close}
          />
        </Dialog>
      )}
      {open === "duplicate" && (
        <Dialog title={t.actionOn(t.duplicate, profile.name)} onClose={close}>
          <NameForm
            label={t.profileName}
            initial={t.copyName(profile.name)}
            submit={t.duplicate}
            busy={busy}
            onSubmit={(name) => {
              finish(() => createProfile(name, profile.id));
            }}
            onCancel={close}
          />
        </Dialog>
      )}
      {open === "cover" && (
        <Dialog title={t.actionOn(t.changeCover, profile.name)} wide onClose={close}>
          <ul className="cover-choices">
            {ARTS.map((art) => (
              <CoverChoice
                key={art}
                art={art}
                current={
                  !profile.cover?.startsWith("data:") && artOf(profile.cover, hub.game) === art
                }
                onChoose={() => {
                  finish(() => setCover(profile.id, `art:${art}`));
                }}
              />
            ))}
          </ul>
          <p className="aside">{t.coversNote}</p>
          <div className="actions">
            <button
              type="button"
              className="primary"
              aria-disabled={busy}
              onClick={() => {
                void hub
                  .change(async () => {
                    const picture = await choosePictureOf(t.choosePictureTitle, 640, 360);
                    return picture === null ? null : setCover(profile.id, picture);
                  })
                  .then((done) => {
                    if (done) close();
                  });
              }}
            >
              <Image aria-hidden="true" />
              {t.choosePicture}
            </button>
          </div>
        </Dialog>
      )}
      {open === "remove" && (
        <Dialog title={t.actionOn(t.removeProfile, profile.name)} onClose={close}>
          <p>{t.removeProfileBody}</p>
          <div className="actions">
            <button
              type="button"
              className="danger"
              aria-disabled={busy}
              onClick={() => {
                finish(
                  () => removeProfile(profile.id),
                  () => {
                    if (inPage) hub.go("profiles");
                  },
                );
              }}
            >
              {t.removeProfile}
            </button>
            <button type="button" data-start onClick={close}>
              {t.cancel}
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}

interface ChoiceProps {
  art: Art;
  current: boolean;
  onChoose: () => void;
}

/** Only the ones that this computer has. */
function CoverChoice({ art, current, onChoose }: ChoiceProps) {
  const { t } = useText();
  const { busy } = useHub();
  const url = useArtwork("cover", art);
  if (url === null) return null;
  return (
    <li>
      <button
        type="button"
        aria-label={t.arts[art]}
        title={t.arts[art]}
        aria-pressed={current}
        aria-disabled={busy}
        onClick={onChoose}
      >
        {url ? <img className="cover" src={url} alt="" /> : <div className="cover blank" />}
      </button>
    </li>
  );
}
