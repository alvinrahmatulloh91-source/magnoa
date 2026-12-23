import { EyeOff, Globe, Loader2, Pin, Plus, X } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

function displayTitle(url: string, title: string): string {
  if (title.trim()) return title;
  try {
    return new URL(url).hostname || url;
  } catch {
    return url || "New tab";
  }
}

export function TabBar() {
  const tabs = useBrowserStore((s) => s.tabs);
  const run = useBrowserStore((s) => s.run);

  return (
    <div
      className="flex h-10 shrink-0 items-end gap-1 overflow-x-auto border-b px-2 pt-1"
      style={{ background: "var(--surface)", borderColor: "var(--border)" }}
      role="tablist"
      aria-label="Tabs"
    >
      {tabs.map((tab) => {
        const loading = tab.status === "creating";
        const crashed = tab.status === "crashed";
        return (
          <div
            key={tab.id}
            role="tab"
            aria-selected={tab.active}
            title={tab.url}
            onClick={() => void run(() => ipc.tabActivate(tab.id))}
            onAuxClick={(e) => {
              if (e.button === 1) void run(() => ipc.tabClose(tab.id));
            }}
            className="group flex h-9 min-w-0 max-w-56 flex-1 cursor-pointer items-center gap-2 rounded-t-md px-2.5 text-[13px] select-none"
            style={{
              background: tab.active ? "var(--elevated)" : "transparent",
              color: tab.active ? "var(--text)" : "var(--muted)",
              boxShadow: tab.active ? "inset 0 2px 0 var(--accent)" : undefined,
            }}
          >
            {loading ? (
              <Loader2 size={14} className="spin shrink-0" aria-label="Loading" />
            ) : crashed ? (
              <span className="shrink-0 font-bold" style={{ color: "var(--danger)" }} aria-label="Crashed">
                !
              </span>
            ) : tab.private ? (
              <EyeOff size={14} className="shrink-0" aria-label="Private tab" />
            ) : tab.pinned ? (
              <Pin size={13} className="shrink-0" aria-label="Pinned" />
            ) : (
              <Globe size={14} className="shrink-0 opacity-70" />
            )}
            <span className="min-w-0 flex-1 truncate">
              {displayTitle(tab.url, tab.title)}
              {tab.status === "suspended" ? " (suspended)" : ""}
            </span>
            <button
              type="button"
              aria-label={`Close tab ${displayTitle(tab.url, tab.title)}`}
              className="shrink-0 rounded p-0.5 opacity-0 transition-opacity group-hover:opacity-100 hover:bg-black/20"
              onClick={(e) => {
                e.stopPropagation();
                void run(() => ipc.tabClose(tab.id));
              }}
            >
              <X size={13} />
            </button>
          </div>
        );
      })}
      <button
        type="button"
        aria-label="New tab"
        title="New tab (Ctrl+T)"
        className="mb-1 flex h-7 w-7 shrink-0 items-center justify-center rounded-md"
        style={{ color: "var(--muted)" }}
        onClick={() => void run(() => ipc.tabOpen("", false))}
      >
        <Plus size={16} />
      </button>
      <button
        type="button"
        aria-label="New private tab"
        title="New private tab (Ctrl+Shift+N)"
        className="mb-1 flex h-7 w-7 shrink-0 items-center justify-center rounded-md"
        style={{ color: "var(--muted)" }}
        onClick={() => void run(() => ipc.tabOpen("", true))}
      >
        <EyeOff size={15} />
      </button>
    </div>
  );
}
