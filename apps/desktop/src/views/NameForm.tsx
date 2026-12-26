import { useState } from "react";
import { useText } from "../i18n";

interface Props {
  label: string;
  initial: string;
  submit: string;
  busy: boolean;
  /** False when there is something to read before. */
  focus?: boolean;
  onSubmit: (name: string) => void;
  onCancel: () => void;
}

export function NameForm({
  label,
  initial,
  submit,
  busy,
  focus = true,
  onSubmit,
  onCancel,
}: Props) {
  const { t } = useText();
  const [name, setName] = useState(initial);
  return (
    <form
      className="name-form"
      onSubmit={(event) => {
        event.preventDefault();
        if (!busy && name.trim() !== "") onSubmit(name);
      }}
    >
      <label className="field">
        <span>{label}</span>
        <input
          data-start={focus ? true : undefined}
          required
          maxLength={60}
          value={name}
          onChange={(event) => {
            setName(event.target.value);
          }}
        />
      </label>
      <div className="actions">
        <button type="submit" className="primary" aria-disabled={busy}>
          {submit}
        </button>
        <button type="button" onClick={onCancel}>
          {t.cancel}
        </button>
      </div>
    </form>
  );
}
