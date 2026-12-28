import { useState } from "react";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Dialog } from "../../ui/Dialog";

/** Goes to what someone published, from the code that they passed on. */
export function OpenCode({ onClose }: { onClose: () => void }) {
  const { t } = useText();
  const { show } = useHub();
  const [code, setCode] = useState("");
  return (
    <Dialog title={t.net.haveCode} onClose={onClose}>
      <form
        className="name-form"
        onSubmit={(event) => {
          event.preventDefault();
          show({ kind: "publication", code });
        }}
      >
        <label className="field">
          <span>{t.net.codeNote}</span>
          <input
            data-start
            required
            spellCheck={false}
            maxLength={20}
            placeholder="ABCD-2345"
            value={code}
            onChange={(event) => {
              setCode(event.target.value);
            }}
          />
        </label>
        <div className="actions">
          <button type="submit" className="primary">
            {t.net.openCode}
          </button>
          <button type="button" onClick={onClose}>
            {t.cancel}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
