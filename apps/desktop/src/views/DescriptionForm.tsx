import { useEffect, useState } from "react";
import { useText } from "../i18n";
import type { Description, Explained } from "../ipc";

interface Props {
  initial: Description;
  busy: boolean;
  problems: Explained[];
  onEdited: (edited: boolean) => void;
  onDiscard: () => void;
  /** Resolves to what was saved, if it was. */
  onSubmit: (description: Description) => Promise<Description | null>;
}

/** What `gummihub.json` says about the mod. */
export function DescriptionForm({ initial, busy, problems, onEdited, onDiscard, onSubmit }: Props) {
  const { t } = useText();
  const [description, setDescription] = useState(initial);
  const [incompatible, setIncompatible] = useState(initial.incompatible.join(", "));
  const current = {
    ...description,
    incompatible: incompatible
      .split(",")
      .map((id) => id.trim())
      .filter((id) => id !== ""),
  };
  const edited = JSON.stringify(current) !== JSON.stringify(initial);
  useEffect(() => {
    onEdited(edited);
    return () => {
      onEdited(false);
    };
  }, [edited, onEdited]);

  const submit = async () => {
    const saved = await onSubmit(current);
    if (!saved) return;
    // It may have been put in order. What was typed meanwhile stays.
    setDescription((last) => (last === description ? saved : last));
    setIncompatible((last) => (last === incompatible ? saved.incompatible.join(", ") : last));
  };

  const { requires } = description;
  const setRequires = (next: Description["requires"]) => {
    setDescription({ ...description, requires: next });
  };
  return (
    <form
      className="panel"
      onSubmit={(event) => {
        event.preventDefault();
        if (!busy) void submit();
      }}
    >
      <h2>{t.forge.description}</h2>
      <NameFields description={description} onChange={setDescription} />
      <fieldset>
        <legend>{t.forge.requires}</legend>
        {requires.map((item, index) => {
          const edit = (change: Partial<typeof item>) => {
            setRequires(
              requires.map((other, place) => (place === index ? { ...other, ...change } : other)),
            );
          };
          return (
            <div key={index} className="fields">
              <label>
                <span>{t.forge.id}</span>
                <input
                  required
                  value={item.id}
                  onChange={(event) => {
                    edit({ id: event.target.value });
                  }}
                />
              </label>
              <label>
                <span>{t.forge.range}</span>
                <input
                  required
                  placeholder="^1.0"
                  value={item.range}
                  onChange={(event) => {
                    edit({ range: event.target.value });
                  }}
                />
              </label>
              <button
                type="button"
                aria-label={t.actionOn(t.remove, item.id)}
                onClick={() => {
                  setRequires(requires.filter((_, place) => place !== index));
                }}
              >
                {t.remove}
              </button>
            </div>
          );
        })}
        <button
          type="button"
          className="small"
          onClick={() => {
            setRequires([...requires, { id: "", range: "" }]);
          }}
        >
          {t.forge.addRequired}
        </button>
      </fieldset>
      <div className="fields">
        <label>
          <span>{t.forge.incompatible}</span>
          <input
            value={incompatible}
            onChange={(event) => {
              setIncompatible(event.target.value);
            }}
          />
        </label>
      </div>
      <InvalidDescription problems={problems} />
      <div className="actions">
        <button type="submit" className="primary" aria-disabled={busy}>
          {t.forge.saveDescription}
        </button>
        {edited && (
          <button type="button" onClick={onDiscard}>
            {t.forge.discard}
          </button>
        )}
      </div>
    </form>
  );
}

interface NameFieldsProps {
  description: Description;
  focus?: boolean;
  onChange: (description: Description) => void;
}

export function NameFields({ description, focus = false, onChange }: NameFieldsProps) {
  const { t } = useText();
  return (
    <>
      <div className="fields">
        <label>
          <span>{t.modName}</span>
          <input
            autoFocus={focus}
            required
            maxLength={60}
            value={description.name}
            onChange={(event) => {
              onChange({ ...description, name: event.target.value });
            }}
          />
        </label>
        <label>
          <span>{t.forge.id}</span>
          <input
            required
            maxLength={64}
            placeholder={t.forge.idExample}
            spellCheck={false}
            value={description.id}
            onChange={(event) => {
              onChange({ ...description, id: event.target.value });
            }}
          />
        </label>
        <label>
          <span>{t.forge.version}</span>
          <input
            required
            placeholder="1.0.0"
            value={description.version}
            onChange={(event) => {
              onChange({ ...description, version: event.target.value });
            }}
          />
        </label>
      </div>
      <p className="aside">{t.forge.idNote}</p>
    </>
  );
}

export function InvalidDescription({ problems }: { problems: Explained[] }) {
  if (problems.length === 0) return null;
  return (
    <ul className="warning" role="alert">
      {problems.map((problem, index) => (
        <li key={index}>
          {problem.message} {problem.solution}
        </li>
      ))}
    </ul>
  );
}
