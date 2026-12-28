import type { ReactNode } from "react";
import { TechnicalDetail } from "../TechnicalDetail";
import { useHub, type PlayResult } from "../hub";
import { useText, type Messages } from "../i18n";
import type { PlayRequest } from "../ipc";
import { Dialog } from "../ui/Dialog";
import { FailureText } from "./FailureText";
import { ProblemList } from "./Problems";
import { fileSize, list } from "./format";

interface Explained {
  title: string;
  body: ReactNode;
  files?: string[];
  /** Ways of going on, each with the request that it makes. */
  answers?: [string, PlayRequest][];
  /** Where it is solved. */
  goes?: "profile";
}

const MAX_LISTED_FILES = 8;

/** Why the game did not open, or what has to be decided before. Nothing has been changed yet. */
export function PlayQuestion() {
  const { t, language } = useText();
  const { playResult, dismissPlayResult, play, busy, go } = useHub();
  if (!playResult) return null;
  const { title, body, files = [], answers = [], goes } = explain(playResult, t, language);
  const hidden = files.length - MAX_LISTED_FILES;
  return (
    <Dialog title={title} onClose={dismissPlayResult}>
      {body}
      {files.length > 0 && (
        <ul>
          {files.slice(0, MAX_LISTED_FILES).map((file) => (
            <li key={file} className="path">
              {file}
            </li>
          ))}
          {hidden > 0 && <li>{t.andMore(hidden)}</li>}
        </ul>
      )}
      <div className="actions">
        {answers.map(([label, request]) => (
          <button
            key={label}
            type="button"
            aria-disabled={busy}
            onClick={() => {
              play(request);
            }}
          >
            {label}
          </button>
        ))}
        {goes && (
          <button
            type="button"
            className="primary"
            onClick={() => {
              dismissPlayResult();
              go(goes);
            }}
          >
            {t.solveIt}
          </button>
        )}
        <button type="button" data-start onClick={dismissPlayResult}>
          {answers.length > 0 ? t.cancel : t.dismiss}
        </button>
      </div>
    </Dialog>
  );
}

function explain({ outcome, request }: PlayResult, t: Messages, language: string): Explained {
  const title = request.launch ? t.notStarted : t.notChanged;
  switch (outcome.kind) {
    case "started":
    case "applied":
    case "notSeen":
      return { title: t.launchNotSeenTitle, body: <p>{t.launchNotSeen}</p> };
    case "busy":
      return { title, body: <p>{t.playBusy}</p> };
    case "refused":
      return { title, body: <p>{request.launch ? t.launchRefused : t.changeRefused}</p> };
    case "blocked":
      if (outcome.reason !== "launchPending") {
        return { title, body: <p>{t.changeBlocked[outcome.reason]}</p> };
      }
      return {
        title: t.launchPendingTitle,
        body: <p>{t.launchPendingBody}</p>,
        answers: [[t.launchPendingAccept, { ...request, launchCancelled: true }]],
      };
    case "modDamaged":
      return { title, body: <p>{t.failure.modDamaged(outcome.name)}</p>, goes: "profile" };
    case "cannotMix":
      return {
        title,
        body: (
          <>
            <p>{t.cannotMix(outcome.name)}</p>
            <TechnicalDetail label={t.technicalDetail} text={outcome.detail} />
          </>
        ),
        goes: "profile",
      };
    case "profileIncomplete":
      return {
        title,
        body: <p>{t.profileIncomplete(outcome.mods.length)}</p>,
        files: outcome.mods,
        goes: "profile",
      };
    case "consentRequired":
      return {
        title: t.consentTitle,
        body: <p>{t.consentRequired(list(outcome.mods, language))}</p>,
        goes: "profile",
      };
    case "incompatible":
      return {
        title: t.problemsTitle,
        body: <ProblemList problems={outcome.problems} />,
        goes: "profile",
      };
    case "savesNotCopied":
      return {
        title: t.savesNotCopiedTitle,
        body: (
          <>
            <FailureText failure={outcome.failure} />
            <p>{t.savesNotCopiedBody}</p>
          </>
        ),
        answers: [[t.savesNotCopiedAccept, { ...request, acceptNoCopy: true }]],
      };
    case "noSpace":
      return { title, body: <p>{t.noSpaceInGame(fileSize(outcome.required, language))}</p> };
    case "libraryUnavailable":
      return { title, body: <FailureText failure={outcome.failure} /> };
    case "failed":
      return {
        title,
        body: (
          <>
            <p>{t.playFailed}</p>
            <TechnicalDetail label={t.technicalDetail} text={outcome.detail} />
          </>
        ),
      };
    case "unverifiedVersion":
      return {
        title: t.unverifiedTitle,
        body: <p>{t.unverifiedBody}</p>,
        answers: [[t.unverifiedAccept, { ...request, acceptUnverified: true }]],
      };
    case "externalFiles":
      return {
        title: t.externalTitle,
        body: <p>{request.withMods ? t.externalCodeBody : t.externalBody}</p>,
        files: outcome.files,
        answers: [[t.externalAccept, { ...request, acceptExternal: true }]],
      };
    case "conflicts": {
      const answer = (keep: boolean) => ({
        ...request,
        conflicts: [...request.conflicts, ...outcome.files.map(({ path }) => ({ path, keep }))],
      });
      const obstructed = outcome.files.some((file) => file.kind === "obstructed");
      const keep: [string, PlayRequest] = [t.conflictsKeep, answer(true)];
      return {
        title: t.conflictsTitle,
        body: (
          <>
            <p>{obstructed ? t.conflictsObstructed : t.conflictsBody}</p>
            <p>{request.withMods ? t.conflictsKeepWithMods : t.conflictsKeepWithoutMods}</p>
          </>
        ),
        files: outcome.files.map((file) => `${file.path} (${t.conflictKind[file.kind]})`),
        answers: obstructed ? [keep] : [keep, [t.conflictsReplace, answer(false)]],
      };
    }
  }
}
