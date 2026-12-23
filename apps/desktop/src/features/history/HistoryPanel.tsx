import { useCallback, useEffect, useState } from "react";
import { Trash2 } from "lucide-react";
import { errorMessage, ipc, type HistoryEntry } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

export function HistoryPanel() {
  const run = useBrowserStore((s) => s.run);
  const setPanel = useBrowserStore((s) => s.setPanel);
  const activeTab = useBrowserStore((s) => s.tabs.find((t) => t.active) ?? s.tabs[0] ?? null);
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [query, setQuery] = useState("");
  const [confirmClear, setConfirmClear] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setEntries(await ipc.historyList(200, query.trim() || null));
    } catch (err) {
      setLocalError(errorMessage(err));
    }
  }, [query]);

  useEffect(() => {
    const t = setTimeout(() => void load(), 200);
    return () => clearTimeout(t);
  }, [load]);

  const open = async (url: string) => {
    if (!activeTab) return;
    const res = await run(() => ipc.navGo(activeTab.id, url));
    if (res !== null) setPanel("none");
  };

  const clearAll = async () => {
    const res = await run(() => ipc.historyClear(null));
    if (res !== null) {
      setConfirmClear(false);
      await load();
    }
  };

  return (
    <div className="text-[13px]">
      <div className="mb-3 flex gap-2">
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search history"
          aria-label="Search history"
          className="min-w-0 flex-1 rounded-md border px-2 py-1.5 bg-transparent"
          style={{ borderColor: "var(--border)" }}
        />
        {confirmClear ? (
          <>
            <button type="button" className="rounded-md px-2.5 py-1.5 font-medium text-white" style={{ background: "var(--danger)" }} onClick={() => void clearAll()}>
              Confirm clear
            </button>
            <button type="button" className="rounded-md border px-2.5 py-1.5" style={{ borderColor: "var(--border)" }} onClick={() => setConfirmClear(false)}>
              Cancel
            </button>
          </>
        ) : (
          <button
            type="button"
            aria-label="Clear all history"
            title="Clear all history"
            className="rounded-md border p-2"
            style={{ borderColor: "var(--border)", color: "var(--danger)" }}
            onClick={() => setConfirmClear(true)}
          >
            <Trash2 size={15} />
          </button>
        )}
      </div>

      {localError && <p role="alert" className="mb-2 text-[12px]" style={{ color: "var(--danger)" }}>{localError}</p>}

      {entries.length === 0 ? (
        <p style={{ color: "var(--muted)" }}>No history{query.trim() ? " matches your search" : " yet"}. Pages you visit (outside private tabs) will appear here.</p>
      ) : (
        <ul className="space-y-0.5">
          {entries.map((entry) => (
            <li key={entry.id}>
              <button
                type="button"
                className="w-full rounded-md px-2 py-1.5 text-left hover:opacity-90"
                style={{ background: "transparent" }}
                onMouseEnter={(e) => (e.currentTarget.style.background = "var(--hover)")}
                onMouseLeave={(e) => (e.currentTarget.style.background = "transparent")}
                onClick={() => void open(entry.url)}
              >
                <span className="block truncate font-medium">{entry.title || entry.url}</span>
                <span className="block truncate text-[11.5px]" style={{ color: "var(--muted)" }}>
                  {entry.url} · {new Date(entry.visited_at * 1000).toLocaleString()}
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
