import type { LucideIcon } from "lucide-react";
import { useId, useRef, type KeyboardEvent, type ReactNode } from "react";

export interface MenuItem {
  label: string;
  icon?: LucideIcon | undefined;
  /** In place of the icon. */
  picture?: ReactNode;
  onSelect: () => void;
  disabled?: boolean;
  danger?: boolean;
}

interface Props {
  /** What the button is called for who cannot see it. */
  label: string;
  className?: string;
  children: ReactNode;
  /** `null` leaves a line between groups. */
  items: (MenuItem | null)[];
}

/** A button that opens a list of actions. The browser closes it on Escape or a click outside. */
export function Menu({ label, className = "icon-button", children, items }: Props) {
  const id = useId();
  const anchor = `--menu-${id.replace(/[^a-zA-Z0-9]/g, "")}`;
  const list = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const options = () => [...(list.current?.querySelectorAll("button") ?? [])];

  const move = (event: KeyboardEvent) => {
    const all = options();
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    const next = {
      ArrowDown: (at + 1) % all.length,
      ArrowUp: (at - 1 + all.length) % all.length,
      Home: 0,
      End: all.length - 1,
    }[event.key];
    if (next !== undefined) {
      event.preventDefault();
      all[next]?.focus();
    } else if (event.key === "Tab") {
      list.current?.hidePopover();
    }
  };

  return (
    <>
      <button
        type="button"
        ref={button}
        className={className}
        aria-label={label}
        title={label}
        aria-haspopup="menu"
        popoverTarget={id}
        style={{ anchorName: anchor }}
        onKeyDown={(event) => {
          if (event.key !== "ArrowDown") return;
          event.preventDefault();
          list.current?.showPopover();
        }}
      >
        {children}
      </button>
      <div
        id={id}
        ref={list}
        role="menu"
        aria-label={label}
        popover="auto"
        className="menu"
        style={{ positionAnchor: anchor }}
        onKeyDown={move}
        onToggle={(event) => {
          if (event.newState === "open") options()[0]?.focus();
        }}
      >
        {items.map((item, index) =>
          item === null ? (
            <hr key={index} />
          ) : (
            <button
              key={item.label}
              type="button"
              role="menuitem"
              tabIndex={-1}
              className={item.danger ? "danger-text" : undefined}
              aria-disabled={item.disabled}
              onClick={() => {
                if (item.disabled) return;
                list.current?.hidePopover();
                button.current?.focus();
                item.onSelect();
              }}
            >
              {item.picture}
              {item.icon && <item.icon aria-hidden="true" />}
              {item.label}
            </button>
          ),
        )}
      </div>
    </>
  );
}
