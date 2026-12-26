import { X } from "lucide-react";
import { useId, useLayoutEffect, useRef, type ReactNode } from "react";
import { useText } from "../i18n";
import { Problems } from "../views/Alerts";

interface Props {
  title: string;
  wide?: boolean;
  onClose: () => void;
  children: ReactNode;
}

/**
 * The browser keeps the focus inside and gives it back when it closes. It starts in what has
 * `data-start`, if anything does.
 */
export function Dialog({ title, wide = false, onClose, children }: Props) {
  const { t } = useText();
  const dialog = useRef<HTMLDialogElement>(null);
  const heading = useId();
  // Before it is taken out of the page, or the focus could not go back.
  useLayoutEffect(() => {
    const element = dialog.current;
    element?.showModal();
    element?.querySelector<HTMLElement>("[data-start]")?.focus();
    return () => {
      element?.close();
    };
  }, []);
  return (
    <dialog
      ref={dialog}
      className={wide ? "dialog wide" : "dialog"}
      aria-labelledby={heading}
      onCancel={(event) => {
        // A file picker inside also sends it.
        if (event.target !== event.currentTarget) return;
        event.preventDefault();
        onClose();
      }}
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="dialog-body">
        <header>
          <h2 id={heading}>{title}</h2>
          <button
            type="button"
            className="icon-button plain"
            aria-label={t.close}
            onClick={onClose}
          >
            <X aria-hidden="true" />
          </button>
        </header>
        <Problems />
        {children}
      </div>
    </dialog>
  );
}
