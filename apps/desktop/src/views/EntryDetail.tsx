import { Check, Download, ExternalLink, FileInput } from "lucide-react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  downloadFile,
  importFromPage,
  type Download as Queued,
  type Entry,
  type Origin,
  type Release,
} from "../ipc";
import { Dialog } from "../ui/Dialog";
import { OriginLine } from "./Origin";
import { fileSize, list } from "./format";

type File = Release["files"][number];

const FEW = 4;

export const isTested = (release: Release, build: string | null) =>
  build !== null && release.testedOn.includes(build);

const withFiles = (entry: Entry) => entry.releases.filter((release) => release.files.length > 0);

/** The one that most people want: the newest that is not a preview. */
export function mainRelease(entry: Entry) {
  const usable = withFiles(entry);
  return usable.find((release) => !release.preview) ?? usable[0];
}

function useFile(entry: Entry, release: Release | undefined) {
  const { network, library, into } = useHub();
  const profile = into?.id ?? library.content?.activeProfile;
  return {
    canDownload: profile !== undefined,
    /** One that failed can be asked for again. */
    queued: (file: File): Queued | undefined =>
      network.downloads?.find(
        ({ stage, origin, file: name, profile: other }) =>
          stage !== "failed" &&
          origin.provider === entry.provider &&
          origin.project === entry.project &&
          origin.release === release?.tag &&
          name === file.name &&
          other === profile,
      ),
    download: (file: File) => {
      if (profile === undefined || !release) return;
      // With several mods inside, each one finds its place when it is imported.
      const [mod, ...others] = file.versionOf;
      void network.queue(() =>
        downloadFile(profile, {
          provider: entry.provider,
          project: entry.project,
          tag: release.tag,
          file: file.name,
          versionOf: mod && others.length === 0 ? mod.id : null,
        }),
      );
    },
  };
}

/** The shortest way to have a mod: its only file, or its page to choose one. */
export function InstallButton({ entry }: { entry: Entry }) {
  const { t } = useText();
  const { show, go } = useHub();
  const release = mainRelease(entry);
  const { queued, download, canDownload } = useFile(entry, release);
  const files = release?.files ?? [];
  const [only] = files;
  const active = files.map(queued).find((item) => item !== undefined);
  const see = () => {
    show({ kind: "entry", provider: entry.provider, project: entry.project });
  };
  if (active) {
    return (
      <button
        type="button"
        onClick={() => {
          go("downloads");
        }}
      >
        {t.downloadStage[active.stage]}
      </button>
    );
  }
  if (files.some((file) => file.present)) {
    return (
      <button type="button" onClick={see}>
        <Check aria-hidden="true" />
        {t.packAvailable}
      </button>
    );
  }
  if (files.length === 1 && only) {
    return (
      <button
        type="button"
        className="accent"
        aria-label={t.actionOn(t.install, entry.name)}
        aria-disabled={!canDownload}
        onClick={() => {
          download(only);
        }}
      >
        <Download aria-hidden="true" />
        {t.install}
      </button>
    );
  }
  return (
    <button
      type="button"
      className={files.length > 0 ? "accent" : undefined}
      aria-label={t.actionOn(files.length > 0 ? t.chooseFile : t.seeOptions, entry.name)}
      onClick={see}
    >
      {files.length > 0 ? t.chooseFile : t.seeOptions}
    </button>
  );
}

export function EntryDetail({ entry, onClose }: { entry: Entry; onClose: () => void }) {
  const { t } = useText();
  const { network } = useHub();
  const build = network.explore?.build ?? null;
  const main = mainRelease(entry);
  const others = withFiles(entry).filter((release) => release !== main);
  return (
    <Dialog title={entry.name} wide onClose={onClose}>
      <p className="aside">
        {t.by(entry.author)}
        {entry.category !== null && `. ${entry.category}`}
        {entry.downloads !== null && `. ${t.downloadsOf(entry.downloads)}`}
      </p>
      {entry.summary !== "" && <p>{entry.summary}</p>}
      {main ? (
        <>
          <ReleaseFiles entry={entry} release={main} build={build} />
          <OriginLine
            origin={{ ...entry, release: null, page: "", claimed: false, downloadable: true }}
          />
          {others.length > 0 && (
            <details>
              <summary>{t.otherReleases(others.length)}</summary>
              <div className="stack">
                {others.map((release) => (
                  <ReleaseFiles key={release.tag} entry={entry} release={release} build={build} />
                ))}
              </div>
            </details>
          )}
        </>
      ) : (
        <>
          <p>{t.onlyOnItsPage}</p>
          <PageActions entry={entry} />
        </>
      )}
      <p className="aside">{t.notReviewed}</p>
    </Dialog>
  );
}

function ReleaseFiles({
  entry,
  release,
  build,
}: {
  entry: Entry;
  release: Release;
  build: string | null;
}) {
  const { t, language } = useText();
  const rows = release.files.map((file) => (
    <FileRow key={file.name} entry={entry} release={release} file={file} />
  ));
  return (
    <section>
      <h3>
        {release.tag}{" "}
        {release.date !== null && (
          <span className="aside">
            {new Date(`${release.date}T12:00:00`).toLocaleDateString(language)}
          </span>
        )}{" "}
        {release.preview && <span className="badge">{t.preview}</span>}
      </h3>
      {release.testedOn.length > 0 && (
        <p className="aside">
          {isTested(release, build) ? t.testedOnYours : t.testedOnOthers(release.testedOn[0] ?? "")}
        </p>
      )}
      <ul className="rows">{rows.slice(0, FEW)}</ul>
      {rows.length > FEW && (
        <details>
          <summary>{t.andMore(rows.length - FEW)}</summary>
          <ul className="rows">{rows.slice(FEW)}</ul>
        </details>
      )}
    </section>
  );
}

function FileRow({ entry, release, file }: { entry: Entry; release: Release; file: File }) {
  const { t, language } = useText();
  const { go } = useHub();
  const { queued, download, canDownload } = useFile(entry, release);
  const active = queued(file);
  const label = file.present ? t.downloadAgain : t.download;
  return (
    <li className="row">
      <div className="row-main path">
        <p>
          {file.name} <span className="aside">{fileSize(file.size, language)}</span>
        </p>
        {file.present ? (
          <p className="aside">{t.packAvailable}</p>
        ) : (
          file.versionOf.length > 0 && (
            <p className="aside">
              {t.versionOf(
                list(
                  file.versionOf.map((mod) => mod.name),
                  language,
                ),
              )}
            </p>
          )
        )}
      </div>
      <button
        type="button"
        className={active || file.present ? "small" : "small accent"}
        aria-label={active ? undefined : t.actionOn(label, file.name)}
        aria-disabled={!canDownload}
        onClick={() => {
          if (active) go("downloads");
          else download(file);
        }}
      >
        {active ? t.downloadStage[active.stage] : label}
      </button>
    </li>
  );
}

/** For what the person has to download themselves. */
export function PageActions({ entry }: { entry: Pick<Origin, "provider" | "project"> }) {
  const { t } = useText();
  const { network, bringIn, busy, show } = useHub();
  return (
    <div className="actions">
      <button
        type="button"
        onClick={() => {
          network.open(entry.provider, entry.project);
        }}
      >
        <ExternalLink aria-hidden="true" />
        {t.openPage}
      </button>
      <button
        type="button"
        aria-disabled={busy}
        onClick={() => {
          // What happens with it is told in the page, not over it.
          show(null);
          bringIn(() =>
            importFromPage(
              entry.provider,
              entry.project,
              t.importTitle(t.ofGame["kh3-steam"].files),
            ),
          );
        }}
      >
        <FileInput aria-hidden="true" />
        {t.importDownloaded}
      </button>
    </div>
  );
}
