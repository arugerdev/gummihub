import { LayoutGrid, List } from "lucide-react";
import { useState } from "react";
import { useText } from "../i18n";

/** Whether something is seen as a list. It is remembered under `key`. */
export function useAsList(key: string) {
  const [asList, setAsList] = useState(() => localStorage.getItem(key) === "true");
  return [
    asList,
    (next: boolean) => {
      setAsList(next);
      localStorage.setItem(key, String(next));
    },
  ] as const;
}

interface Props {
  asList: boolean;
  onChange: (asList: boolean) => void;
}

export function LayoutToggle({ asList, onChange }: Props) {
  const { t } = useText();
  return (
    <div className="segmented" role="group" aria-label={t.layout}>
      {[
        { list: false, label: t.asGrid, Icon: LayoutGrid },
        { list: true, label: t.asList, Icon: List },
      ].map(({ list, label, Icon }) => (
        <button
          key={label}
          type="button"
          className="icon-button"
          aria-label={label}
          title={label}
          aria-pressed={asList === list}
          onClick={() => {
            onChange(list);
          }}
        >
          <Icon aria-hidden="true" />
        </button>
      ))}
    </div>
  );
}
