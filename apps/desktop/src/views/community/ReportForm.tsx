import { useState } from "react";
import type { Reason, Subject } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Dialog } from "../../ui/Dialog";
import { useSend } from "./parts";

const REASONS: Reason[] = ["rights", "harmful", "abuse", "personal", "other"];

export function ReportForm({
  subject,
  name,
  onClose,
}: {
  subject: Subject;
  name: string;
  onClose: () => void;
}) {
  const { t } = useText();
  const { network } = useHub();
  const send = useSend();
  const [reason, setReason] = useState<Reason>("rights");
  const [body, setBody] = useState("");
  return (
    <Dialog title={t.actionOn(t.net.report, name)} onClose={onClose}>
      <form
        className="stack"
        onSubmit={(event) => {
          event.preventDefault();
          void send({ do: "report", subject, reason, body }, t.net.reported).then((done) => {
            if (done) onClose();
          });
        }}
      >
        <fieldset>
          <legend>{t.net.whatHappens}</legend>
          {REASONS.map((option) => (
            <label key={option} className="choice">
              <input
                type="radio"
                name="reason"
                checked={reason === option}
                onChange={() => {
                  setReason(option);
                }}
              />
              {t.net.reasons[option]}
            </label>
          ))}
        </fieldset>
        <label className="field">
          <span>{t.net.moreDetail}</span>
          <textarea
            rows={3}
            maxLength={1000}
            value={body}
            onChange={(event) => {
              setBody(event.target.value);
            }}
          />
        </label>
        <p className="aside">{t.net.reportNote}</p>
        <div className="actions">
          <button type="submit" className="primary" aria-disabled={network.asking}>
            {t.net.sendReport}
          </button>
          <button type="button" onClick={onClose}>
            {t.cancel}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
