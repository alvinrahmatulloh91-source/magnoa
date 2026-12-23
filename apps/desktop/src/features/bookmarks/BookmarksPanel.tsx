import { Trash2 } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

export function BookmarksPanel() {
  const bookmarks = useBrowserStore((s) => s.bookmarks);
  const refresh = useBrowserStore((s) => s.refreshBookmarks);
  const run = useBrowserStore((s) => s.run);
  const setPanel = useBrowserStore((s) => s.setPanel);
  const activeTab = useBrowserStore((s) => s.tabs.find((t) => t.active) ?? s.tabs[0] ?? null);

  const open = async (url: string) => {
    if (!activeTab) return;
    const res = await run(() => ipc.navGo(activeTab.id, url));
    if (res !== null) setPanel("none");
  };

  const remove = async (id: number) => {
    await run(() => ipc.bookmarkDelete(id));
    await refresh();
  };

  return (
    <div className="text-[13px]">
      {bookmarks.length === 0 ? (
        <p style={{ color: "var(--muted)" }}>
          No bookmarks yet. Use the star in the toolbar to bookmark the current page.
        </p>
      ) : (
        <ul className="space-y-0.5">
          {bookmarks.map((b) => (
            <li key={b.id} className="flex items-center gap-1">
              <button
                type="button"
                className="min-w-0 flex-1 rounded-md px-2 py-1.5 text-left"
                onMouseEnter={(e) => (e.currentTarget.style.background = "var(--hover)")}
                onMouseLeave={(e) => (e.currentTarget.style.background = "transparent")}
                onClick={() => void open(b.url)}
              >
                <span className="block truncate font-medium">{b.title || b.url}</span>
                <span className="block truncate text-[11.5px]" style={{ color: "var(--muted)" }}>{b.url}</span>
              </button>
              <button
                type="button"
                aria-label={`Delete bookmark ${b.title || b.url}`}
                className="rounded p-1.5"
                style={{ color: "var(--danger)" }}
                onClick={() => void remove(b.id)}
              >
                <Trash2 size={14} />
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
