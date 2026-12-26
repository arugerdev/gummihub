import { FileArchive } from "lucide-react";
import { useState } from "react";
import {
  chooseModFile,
  publishMod,
  type InsideReport,
  type Me,
  type ModFile,
  type Permission,
} from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Dialog } from "../../ui/Dialog";
import { useMe } from "../../useCommunity";
import { fileSize } from "../format";
import { PictureField, usePictures } from "./PictureField";
import { Pending } from "./parts";
import { Outside } from "./Share";
import { Inside } from "./SheetView";

const PERMISSIONS: Permission[] = ["own", "granted", "linkOnly"];

export function SendMod({ code, onClose }: { code: string | null; onClose: () => void }) {
  const { t } = useText();
  const { community } = useHub();
  return (
    <Dialog title={code === null ? t.net.sendMod : t.net.newVersion} wide onClose={onClose}>
      {community.server?.signedIn ? (
        <Loaded code={code} onClose={onClose} />
      ) : (
        <Outside onClose={onClose} />
      )}
    </Dialog>
  );
}

function Loaded({ code, onClose }: { code: string | null; onClose: () => void }) {
  const { me, failure } = useMe();
  if (!me) return <Pending failure={failure} />;
  const before = me.publications.find((item) => item.code === code);
  return <Form before={before ?? null} trusted={me.trusted} onClose={onClose} />;
}

interface Props {
  before: Me["publications"][number] | null;
  trusted: boolean;
  onClose: () => void;
}

function Form({ before, trusted, onClose }: Props) {
  const { t, language } = useText();
  const { network, community, say, go } = useHub();
  const sheet = before?.sheet;
  const [permission, setPermission] = useState<Permission | null>(sheet?.permission ?? null);
  const [chosen, setChosen] = useState<{ file: ModFile; report: InsideReport } | null>(null);
  const [looking, setLooking] = useState(false);
  const [form, setForm] = useState({
    title: before?.title ?? "",
    summary: before?.summary ?? "",
    notes: "",
    version: "",
    authors: sheet?.authors ?? "",
    permissionNote: sheet?.permissionNote ?? "",
    page: sheet?.page ?? "",
    needs: sheet?.needs.map(({ name, code }) => code ?? name).join("\n") ?? "",
  });
  const set = (change: Partial<typeof form>) => {
    setForm((last) => ({ ...last, ...change }));
  };
  const [listed, setListed] = useState(before?.listed ?? true);
  const pictures = usePictures(before?.images ?? []);
  const linkOnly = permission === "linkOnly";
  // The author has already said which one it is.
  const fixedVersion = linkOnly ? null : (chosen?.report.version ?? null);
  const notAllowed = !linkOnly && !trusted && (chosen?.report.code.length ?? 0) > 0;
  const ready =
    !network.asking &&
    !pictures.loading &&
    permission !== null &&
    (linkOnly || (chosen !== null && !notAllowed));

  const choose = () => {
    setLooking(true);
    void network
      .ask(async () => {
        const found = await chooseModFile(t.net.chooseFileTitle);
        if (!found) return;
        setChosen(found);
        if (form.title === "") set({ title: (found.report.mods[0] ?? "").slice(0, 60) });
      })
      .then(() => {
        setLooking(false);
      });
  };
  const send = () => {
    if (!ready) return;
    void network
      .ask(() =>
        publishMod({
          title: form.title,
          summary: form.summary,
          notes: form.notes,
          listed,
          challenge: null,
          images: pictures.toSend(),
          code: before?.code ?? null,
          sheet: {
            version: fixedVersion ?? form.version,
            authors: form.authors,
            permission,
            permissionNote: permission === "granted" ? form.permissionNote : "",
            page: form.page.trim() === "" ? null : form.page.trim(),
            needs: form.needs
              .split("\n")
              .map((line) => line.trim())
              .filter((line) => line !== ""),
            file: null,
          },
        }),
      )
      .then((done) => {
        community.changed();
        if (!done) return;
        say(t.net.sent);
        onClose();
        go("community", "account");
      });
  };

  return (
    <form
      className="stack"
      onSubmit={(event) => {
        event.preventDefault();
        send();
      }}
    >
      <p>{before ? t.net.nextModVersion(before.title) : t.net.sendModNote}</p>
      <fieldset>
        <legend>{t.net.canShare}</legend>
        {PERMISSIONS.map((option) => (
          <label key={option} className="choice">
            <input
              type="radio"
              name="permission"
              required
              checked={permission === option}
              onChange={() => {
                setPermission(option);
              }}
            />
            {t.net.permissionChoice[option]}
          </label>
        ))}
      </fieldset>
      {permission === "granted" && (
        <label className="field">
          <span>{t.net.whereAllowed}</span>
          <textarea
            required
            rows={2}
            maxLength={500}
            value={form.permissionNote}
            onChange={(event) => {
              set({ permissionNote: event.target.value });
            }}
          />
          <span className="aside">{t.net.whereAllowedNote}</span>
        </label>
      )}
      {permission !== null && !linkOnly && (
        <fieldset>
          <legend>{t.net.file}</legend>
          {chosen && (
            <>
              <p className="path">
                <strong>{chosen.file.name}</strong>, {fileSize(chosen.file.size, language)}
              </p>
              <Inside report={chosen.report} />
              {notAllowed && (
                <p className="warning" role="alert">
                  {t.net.codeNotTrusted}
                </p>
              )}
            </>
          )}
          <button type="button" aria-disabled={network.asking} onClick={choose}>
            <FileArchive aria-hidden="true" />
            {looking ? t.net.looking : chosen ? t.net.chooseAnother : t.net.chooseFile}
          </button>
          <p className="aside">{t.net.fileNote}</p>
        </fieldset>
      )}
      <label className="field">
        <span>{t.net.modName}</span>
        <input
          required
          maxLength={60}
          value={form.title}
          onChange={(event) => {
            set({ title: event.target.value });
          }}
        />
      </label>
      <label className="field">
        <span>{t.net.summary}</span>
        <textarea
          required
          rows={4}
          maxLength={1000}
          value={form.summary}
          onChange={(event) => {
            set({ summary: event.target.value });
          }}
        />
      </label>
      <label className="field narrow">
        <span>{t.net.modVersion}</span>
        <input
          required
          maxLength={20}
          readOnly={fixedVersion !== null}
          value={fixedVersion ?? form.version}
          onChange={(event) => {
            set({ version: event.target.value });
          }}
        />
      </label>
      {before && (
        <label className="field">
          <span>{t.net.whatChanges}</span>
          <textarea
            rows={2}
            maxLength={1000}
            value={form.notes}
            onChange={(event) => {
              set({ notes: event.target.value });
            }}
          />
        </label>
      )}
      <label className="field">
        <span>{t.net.authors}</span>
        <input
          required
          maxLength={200}
          value={form.authors}
          onChange={(event) => {
            set({ authors: event.target.value });
          }}
        />
        <span className="aside">{t.net.authorsNote}</span>
      </label>
      <label className="field">
        <span>{linkOnly ? t.net.pageNeeded : t.net.pageOptional}</span>
        <input
          type="url"
          required={linkOnly}
          maxLength={500}
          spellCheck={false}
          placeholder="https://"
          value={form.page}
          onChange={(event) => {
            set({ page: event.target.value });
          }}
        />
      </label>
      <label className="field">
        <span>{t.net.needsLabel}</span>
        <textarea
          rows={2}
          maxLength={1500}
          spellCheck={false}
          value={form.needs}
          onChange={(event) => {
            set({ needs: event.target.value });
          }}
        />
        <span className="aside">{t.net.needsNote}</span>
      </label>
      <PictureField label={t.net.picturesOptional} title={form.title} pictures={pictures} />
      <label className="choice">
        <input
          type="checkbox"
          checked={!listed}
          onChange={(event) => {
            setListed(!event.target.checked);
          }}
        />
        {t.net.unlist}
      </label>
      <p className="aside">{t.net.reviewFirst}</p>
      {network.asking && !looking && !linkOnly && <p role="status">{t.net.sendingFile}</p>}
      <div className="actions">
        <button type="submit" className="primary" aria-disabled={!ready}>
          {network.asking && !looking ? t.net.sending : t.net.sendToReview}
        </button>
        <button type="button" onClick={onClose}>
          {t.cancel}
        </button>
      </div>
    </form>
  );
}
