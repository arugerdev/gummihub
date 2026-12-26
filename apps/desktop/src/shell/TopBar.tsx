import { getCurrentWindow } from "@tauri-apps/api/window";
import { ArrowLeft, ArrowRight, Bell, Copy, Minus, Search, Square, X } from "lucide-react";
import { useEffect, useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import { Menu } from "../ui/Menu";
import { useNotices } from "./notices";

export function TopBar({ onSearch }: { onSearch: () => void }) {
  const { t } = useText();
  const { goBack, goForward } = useHub();
  const notices = useNotices();
  return (
    <div className="topbar" data-tauri-drag-region>
      <button
        type="button"
        className="icon-button plain"
        aria-label={t.goBack}
        title={t.goBack}
        aria-disabled={!goBack}
        onClick={goBack ?? undefined}
      >
        <ArrowLeft aria-hidden="true" />
      </button>
      <button
        type="button"
        className="icon-button plain"
        aria-label={t.goForward}
        title={t.goForward}
        aria-disabled={!goForward}
        onClick={goForward ?? undefined}
      >
        <ArrowRight aria-hidden="true" />
      </button>
      <button
        type="button"
        className="search-button"
        aria-haspopup="dialog"
        aria-keyshortcuts="Control+K"
        onClick={onSearch}
      >
        <Search aria-hidden="true" />
        <span>{t.searchAll}</span>
        <kbd aria-hidden="true">Ctrl K</kbd>
      </button>
      <Menu
        label={t.noticesCount(notices.length)}
        className="icon-button plain"
        items={
          notices.length > 0
            ? notices
            : [{ label: t.noNotices, disabled: true, onSelect: () => undefined }]
        }
      >
        <Bell aria-hidden="true" />
        {notices.length > 0 && <span className="dot">{notices.length}</span>}
      </Menu>
      <WindowControls />
    </div>
  );
}

function WindowControls() {
  const { t } = useText();
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    const check = () => {
      void getCurrentWindow().isMaximized().then(setMaximized);
    };
    check();
    window.addEventListener("resize", check);
    return () => {
      window.removeEventListener("resize", check);
    };
  }, []);
  const size = maximized ? t.window.restore : t.window.maximize;
  return (
    <div className="window-controls">
      <button
        type="button"
        className="icon-button plain"
        aria-label={t.window.minimize}
        title={t.window.minimize}
        onClick={() => void getCurrentWindow().minimize()}
      >
        <Minus aria-hidden="true" />
      </button>
      <button
        type="button"
        className="icon-button plain"
        aria-label={size}
        title={size}
        onClick={() => void getCurrentWindow().toggleMaximize()}
      >
        {maximized ? <Copy aria-hidden="true" /> : <Square aria-hidden="true" />}
      </button>
      <button
        type="button"
        className="icon-button plain close"
        aria-label={t.window.close}
        title={t.window.close}
        onClick={() => void getCurrentWindow().close()}
      >
        <X aria-hidden="true" />
      </button>
    </div>
  );
}
