import { useState } from "react";
import { useText } from "../i18n";
import type { Description, Explained } from "../ipc";
import { InvalidDescription, NameFields } from "./DescriptionForm";

const TEMPLATES = ["content", "lua", "cpp"] as const;

interface Props {
  busy: boolean;
  problems: Explained[];
  onSubmit: (template: string, description: Description) => void;
  onCancel: () => void;
}

export function NewProject({ busy, problems, onSubmit, onCancel }: Props) {
  const { t } = useText();
  const [template, setTemplate] = useState<string>("content");
  const [description, setDescription] = useState<Description>({
    id: "",
    name: "",
    version: "1.0.0",
    requires: [],
    incompatible: [],
  });
  return (
    <form
      className="panel"
      onSubmit={(event) => {
        event.preventDefault();
        if (!busy) onSubmit(template, description);
      }}
    >
      <h2>{t.forge.newProject}</h2>
      <fieldset className="templates">
        <legend>{t.forge.template}</legend>
        {TEMPLATES.map((name) => (
          <label key={name}>
            <input
              type="radio"
              name="template"
              value={name}
              checked={template === name}
              onChange={() => {
                setTemplate(name);
              }}
            />
            <span>
              <strong>{t.forge.templates[name].title}</strong>
              <span className="aside">{t.forge.templates[name].body}</span>
            </span>
          </label>
        ))}
      </fieldset>
      <NameFields description={description} focus onChange={setDescription} />
      <InvalidDescription problems={problems} />
      <p className="aside">{t.forge.createNote}</p>
      <div className="actions">
        <button type="submit" className="primary" aria-disabled={busy}>
          {t.forge.create}
        </button>
        <button type="button" onClick={onCancel}>
          {t.cancel}
        </button>
      </div>
    </form>
  );
}
