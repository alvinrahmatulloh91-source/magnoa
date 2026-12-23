import { useEffect, useRef, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Bookmark,
  Code2,
  Download,
  Globe,
  History,
  Home,
  Lock,
  RotateCw,
  Settings,
  Shield,
  Square,
  Star,
} from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

const iconBtn =
  "flex h-8 w-8 shrink-0 items-center justify-center rounded-md disabled:opacity-35";

export function Toolbar() {
  const activeTab = useBrowserStore((s) => s.tabs.find((t) => t.active) ?? s.tabs[0] ?? null);
  const bookmarks = useBrowserStore((s) => s.bookmarks);
  const downloads = useBrowserStore((s) => s.downloads);
  const panel = useBrowserStore((s) => s.panel);
  const togglePanel = useBrowserStore((s) => s.togglePanel);
  const refreshBookmarks = useBrowserStore((s) => s.refreshBookmarks);
  const run = useBrowserStore((s) => s.run);

  const [address, setAddress] = useState("");
  const [editing, setEditing] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onFocusAddress = () => {
      inputRef.current?.focus();
      inputRef.current?.select();
    };
    window.addEventListener("magnoa:focus-address", onFocusAddress);
    return () => window.removeEventListener("magnoa:focus-address", onFocusAddress);
  }, []);

  useEffect(() => {
    if (!editing) setAddress(activeTab?.url ?? "");
  }, [activeTab?.url, editing]);

  if (!activeTab) return null;

  const loading = activeTab.status === "creating";
  const isHttps = activeTab.url.startsWith("https://");
  const isBookmarked = bookmarks.some((b) => b.url === activeTab.url);
  const activeDownloads = downloads.filter((d) => d.status === "active").length;

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    const value = address.trim();
    if (!value) return;
    setEditing(false);
    void run(() => ipc.navGo(activeTab.id, value));
  };

  const toggleBookmark = async () => {
    if (isBookmarked) {
      const found = bookmarks.find((b) => b.url === activeTab.url);
      if (found) await run(() => ipc.bookmarkDelete(found.id));
    } else {
      await run(() => ipc.bookmarkAdd(activeTab.url, activeTab.title));
    }
    await refreshBookmarks();
  };

  const panelButton = (id: Parameters<typeof togglePanel>[0], label: string, icon: React.ReactNode, badge?: number) => (
    <button
      type="button"
      aria-label={label}
      title={label}
      aria-pressed={panel === id}
      className={iconBtn}
      style={{
        color: panel === id ? "var(--accent)" : "var(--muted)",
        background: panel === id ? "var(--hover)" : "transparent",
      }}
      onClick={() => togglePanel(id)}
    >
      <span className="relative">
        {icon}
        {badge !== undefined && badge > 0 ? (
          <span
            className="absolute -top-1.5 -right-2 flex h-4 min-w-4 items-center justify-center rounded-full px-0.5 text-[10px] font-semibold text-white"
            style={{ background: "var(--accent-strong)" }}
          >
            {badge}
          </span>
        ) : null}
      </span>
    </button>
  );

  return (
    <div
      className="flex h-12 shrink-0 items-center gap-1 border-b px-2"
      style={{ background: "var(--surface)", borderColor: "var(--border)" }}
    >
      <button
        type="button"
        aria-label="Back"
        title="Back"
        className={iconBtn}
        style={{ color: "var(--muted)" }}
        disabled={!activeTab.canGoBack}
        onClick={() => void run(() => ipc.navBack(activeTab.id))}
      >
        <ArrowLeft size={17} />
      </button>
      <button
        type="button"
        aria-label="Forward"
        title="Forward"
        className={iconBtn}
        style={{ color: "var(--muted)" }}
        disabled={!activeTab.canGoForward}
        onClick={() => void run(() => ipc.navForward(activeTab.id))}
      >
        <ArrowRight size={17} />
      </button>
      <button
        type="button"
        aria-label={loading ? "Stop loading" : "Reload"}
        title={loading ? "Stop" : "Reload"}
        className={iconBtn}
        style={{ color: "var(--muted)" }}
        onClick={() =>
          void run(() =>
            loading ? ipc.navStop(activeTab.id) : ipc.navReload(activeTab.id),
          )
        }
      >
        {loading ? <Square size={15} /> : <RotateCw size={16} />}
      </button>
      <button
        type="button"
        aria-label="Home"
        title="Home"
        className={iconBtn}
        style={{ color: "var(--muted)" }}
        onClick={() => void run(() => ipc.navGo(activeTab.id, "magnoa:home"))}
      >
        <Home size={16} />
      </button>

      <form onSubmit={submit} className="mx-1 flex min-w-0 flex-1 items-center">
        <div
          className="flex h-9 w-full items-center gap-2 rounded-full border px-3"
          style={{
            background: "var(--bg)",
            borderColor: "var(--border)",
            color: "var(--muted)",
          }}
        >
          {isHttps ? <Lock size={14} aria-label="Secure connection" /> : <Globe size={14} aria-label="Not secure or local" />}
          <input
            ref={inputRef}
            data-address-input
            value={address}
            aria-label="Address and search bar"
            placeholder="Search or enter address"
            className="min-w-0 flex-1 bg-transparent text-[13.5px] outline-none"
            style={{ color: "var(--text)" }}
            onChange={(e) => {
              setEditing(true);
              setAddress(e.target.value);
            }}
            onFocus={(e) => {
              setEditing(true);
              e.target.select();
            }}
            onBlur={() => setEditing(false)}
          />
        </div>
      </form>

      <button
        type="button"
        aria-label={isBookmarked ? "Remove bookmark" : "Bookmark this page"}
        aria-pressed={isBookmarked}
        title={isBookmarked ? "Remove bookmark" : "Bookmark this page"}
        className={iconBtn}
        style={{ color: isBookmarked ? "var(--warning)" : "var(--muted)" }}
        onClick={() => void toggleBookmark()}
      >
        <Star size={16} fill={isBookmarked ? "currentColor" : "none"} />
      </button>

      {panelButton("privacy", "Privacy Center", <Shield size={17} />)}
      {panelButton("downloads", "Downloads", <Download size={17} />, activeDownloads)}
      {panelButton("bookmarks", "Bookmarks", <Bookmark size={17} />)}
      {panelButton("history", "History", <History size={17} />)}
      {panelButton("developer", "Developer tools", <Code2 size={17} />)}
      {panelButton("settings", "Settings", <Settings size={17} />)}
    </div>
  );
}
