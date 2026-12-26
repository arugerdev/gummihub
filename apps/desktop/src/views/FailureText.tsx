import { useEffect, useRef, type ReactNode } from "react";
import { TechnicalDetail } from "../TechnicalDetail";
import { useText } from "../i18n";
import type { Failure } from "../ipc";

export function FailureText({ failure }: { failure: Failure }) {
  const { t } = useText();
  return (
    <>
      <p>{t.failure[failure.reason](failure.subject ?? "")}</p>
      <TechnicalDetail label={t.technicalDetail} text={failure.detail} />
    </>
  );
}

/** Something that was not done. The control that failed may be far below. */
export function Notice({ about, children }: { about: unknown; children: ReactNode }) {
  const notice = useRef<HTMLElement>(null);
  useEffect(() => {
    notice.current?.scrollIntoView({ block: "nearest" });
  }, [about]);
  return (
    <section className="notice" role="alert" ref={notice}>
      {children}
    </section>
  );
}
