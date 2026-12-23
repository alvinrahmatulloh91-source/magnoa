import { useEffect, useRef } from "react";
import { AlertTriangle, X } from "lucide-react";
import { TabBar } from "../features/tabs/TabBar";
import { Toolbar } from "../features/browser/Toolbar";
import { PrivacyPanel } from "../features/privacy/PrivacyPanel";
import { HistoryPanel } from "../features/history/HistoryPanel";
import { BookmarksPanel } from "../features/bookmarks/BookmarksPanel";
import { DownloadsPanel } from "../features/downloads/DownloadsPanel";
import { DeveloperPanel } from "../features/developer/DeveloperPanel";
import { SettingsPanel } from "../features/settings/SettingsPanel";
import { errorMessage, ipc } from "../lib/ipc";
import { useBrowserStore, type PanelId } from "../stores/browserStore";

const PANEL_TITLES: Record<Exclude<PanelId, "none">, string> = {
  privacy: "Privacy Center",
  history: "History",
  bookmarks: "Bookmarks",
  downloads: "Downloads",
  developer: "Developer tools",
  settings: "Settings",
};

function PanelBody({ panel }: { panel: Exclude<PanelId, "none"> }) {
  switch (panel) {
    case "privacy":
      return <PrivacyPanel />;
    case "history":
      return <HistoryPanel />;
    case "bookmarks":
      return <BookmarksPanel />;
    case "downloads":
      return <DownloadsPanel />;
    case "developer":
      return <DeveloperPanel />;
    case "settings":
      return <SettingsPanel />;
  }
}

export function Shell() {
  const panel = useBrowserStore((s) => s.panel);
  const setPanel = useBrowserStore((s) => s.setPanel);
  const error = useBrowserStore((s) => s.error);
  const setError = useBrowserStore((s) => s.setError);
  const permissionPrompt = useBrowserStore((s) => s.permissionPrompt);
  const setPermissionPrompt = useBrowserStore((s) => s.setPermissionPrompt);
  const theme = useBrowserStore((s) => s.theme);
  const run = useBrowserStore((s) => s.run);
  const contentRef = useRef<HTMLDivElement>(null);
  const rafRef = useRef<number | null>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  // Report the content-area rect to the core so the active tab's native
  // webview exactly covers it (and hides under the shell chrome).
  useEffect(() => {
    const el = contentRef.current;
    if (!el) return;
    const report = () => {
      if (rafRef.current !== null) return;
      rafRef.current = requestAnimationFrame(() => {
        rafRef.current = null;
        const rect = el.getBoundingClientRect();
        void ipc
          .tabLayout(rect.x, rect.y, rect.width, rect.height)
          .catch(() => {
            /* core not ready yet; next resize/observer tick retries */
          });
      });
    };
    report();
    const observer = new ResizeObserver(report);
    observer.observe(el);
    window.addEventListener("resize", report);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", report);
    };
  }, [panel]);

  // Keyboard shortcuts (scope: shell-focused navigation).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      const tabs = useBrowserStore.getState().tabs;
      const active = tabs.find((t) => t.active) ?? tabs[0];
      if (mod && e.key.toLowerCase() === "t") {
        e.preventDefault();
        void run(() => ipc.tabOpen("", false));
      } else if (mod && e.shiftKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        void run(() => ipc.tabOpen("", true));
      } else if (mod && e.key.toLowerCase() === "w" && active) {
        e.preventDefault();
        void run(() => ipc.tabClose(active.id));
      } else if (mod && e.key.toLowerCase() === "l") {
        e.preventDefault();
        window.dispatchEvent(new Event("magnoa:focus-address"));
      } else if (mod && e.key === "Tab" && tabs.length > 1) {
        e.preventDefault();
        const idx = tabs.findIndex((t) => t.active);
        const next = tabs[(idx + (e.shiftKey ? -1 : 1) + tabs.length) % tabs.length];
        if (next) void run(() => ipc.tabActivate(next.id));
      } else if (e.key === "F12" && active) {
        e.preventDefault();
        void run(() => ipc.devtoolsOpen(active.id));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [run]);

  const respondPermission = async (allow: boolean) => {
    if (!permissionPrompt) return;
    const req = permissionPrompt;
    setPermissionPrompt(null);
    await run(() => ipc.permissionRespond(req.origin, req.kind, allow, allow));
  };

  return (
    <div className="flex h-full flex-col" data-theme={theme}>
      <TabBar />
      <Toolbar />

      {error && (
        <div
          role="alert"
          className="flex shrink-0 items-center gap-2 border-b px-3 py-1.5 text-[12.5px]"
          style={{ borderColor: "var(--border)", background: "var(--elevated)", color: "var(--danger)" }}
        >
          <AlertTriangle size={14} className="shrink-0" />
          <span className="min-w-0 flex-1 truncate">{error}</span>
          <button type="button" aria-label="Dismiss error" onClick={() => setError(null)}>
            <X size={14} />
          </button>
        </div>
      )}

      {permissionPrompt && (
        <div
          role="alertdialog"
          aria-label="Permission requested"
          className="flex shrink-0 flex-wrap items-center gap-2 border-b px-3 py-2 text-[12.5px]"
          style={{ borderColor: "var(--border)", background: "var(--elevated)" }}
        >
          <span className="min-w-0 flex-1">
            <strong>{permissionPrompt.origin}</strong> requested{" "}
            <strong>{permissionPrompt.kind}</strong>. It was denied by default;
            allowing remembers this choice (then reload the site).
          </span>
          <button
            type="button"
            className="rounded-md px-2.5 py-1 font-medium text-white"
            style={{ background: "var(--accent-strong)" }}
            onClick={() => void respondPermission(true)}
          >
            Allow &amp; remember
          </button>
          <button
            type="button"
            className="rounded-md border px-2.5 py-1"
            style={{ borderColor: "var(--border)" }}
            onClick={() => void respondPermission(false)}
          >
            Keep denied
          </button>
        </div>
      )}

      <div className="flex min-h-0 flex-1">
        <div ref={contentRef} className="relative min-w-0 flex-1" style={{ background: "#ffffff" }} aria-label="Web content" />
        {panel !== "none" && (
          <aside
            className="flex w-[360px] shrink-0 flex-col border-l"
            style={{ background: "var(--surface)", borderColor: "var(--border)" }}
            aria-label={PANEL_TITLES[panel]}
          >
            <div
              className="flex h-10 shrink-0 items-center justify-between border-b px-3"
              style={{ borderColor: "var(--border)" }}
            >
              <h2 className="text-[13px] font-semibold">{PANEL_TITLES[panel]}</h2>
              <button
                type="button"
                aria-label="Close panel"
                className="rounded p-1"
                style={{ color: "var(--muted)" }}
                onClick={() => setPanel("none")}
              >
                <X size={15} />
              </button>
            </div>
            <div className="min-h-0 flex-1 overflow-y-auto p-3">
              <PanelBody key={panel} panel={panel} />
            </div>
          </aside>
        )}
      </div>

      <StatusBar />
    </div>
  );
}

function StatusBar() {
  const tabs = useBrowserStore((s) => s.tabs);
  const active = tabs.find((t) => t.active);
  const downloads = useBrowserStore((s) => s.downloads);
  const activeDownloads = downloads.filter((d) => d.status === "active").length;
  return (
    <footer
      className="flex h-6 shrink-0 items-center gap-3 border-t px-3 text-[11px]"
      style={{ background: "var(--surface)", borderColor: "var(--border)", color: "var(--muted)" }}
    >
      <span className="font-medium" style={{ color: "var(--text)" }}>Magnoa</span>
      <span className="truncate">{active ? `${active.status}${active.private ? " · private tab" : ""}` : "no tab"}</span>
      <span className="ml-auto shrink-0">
        {tabs.length} tab{tabs.length === 1 ? "" : "s"}
        {activeDownloads > 0 ? ` · ${activeDownloads} downloading` : ""}
      </span>
    </footer>
  );
}

// Re-exported for panels that surface IPC errors locally.
export { errorMessage };
