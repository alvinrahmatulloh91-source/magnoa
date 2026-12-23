import { useEffect, useState } from "react";
import { errorMessage, ipc } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

const SEARCH_PRESETS: Record<string, string> = {
  DuckDuckGo: "https://duckduckgo.com/?q={}",
  "Brave Search": "https://search.brave.com/search?q={}",
  Google: "https://www.google.com/search?q={}",
  Bing: "https://www.bing.com/search?q={}",
};

const inputCls = "rounded-md border px-2 py-1.5 bg-transparent w-full";
const inputStyle = { borderColor: "var(--border)" } as const;
const selectStyle = { borderColor: "var(--border)", background: "var(--elevated)", color: "var(--text)" } as const;

export function SettingsPanel() {
  const run = useBrowserStore((s) => s.run);
  const theme = useBrowserStore((s) => s.theme);

  const [searchTemplate, setSearchTemplate] = useState("https://duckduckgo.com/?q={}");
  const [homepage, setHomepage] = useState("https://duckduckgo.com/");
  const [themeLocal, setThemeLocal] = useState<"dark" | "light">(theme);
  const [suspendTimeout, setSuspendTimeout] = useState("300");
  const [savedNote, setSavedNote] = useState<string | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  useEffect(() => {
    (async () => {
      try {
        const rows = await ipc.settingsGet();
        const map = new Map(rows);
        if (map.get("search_engine")) setSearchTemplate(map.get("search_engine")!);
        if (map.get("homepage")) setHomepage(map.get("homepage")!);
        if (map.get("suspend_timeout_secs")) setSuspendTimeout(map.get("suspend_timeout_secs")!);
        if (map.get("theme") === "light" || map.get("theme") === "dark") {
          setThemeLocal(map.get("theme") as "dark" | "light");
        }
      } catch (err) {
        setLocalError(errorMessage(err));
      }
    })();
  }, []);

  const save = async (key: string, value: string, label: string) => {
    setSavedNote(null);
    const res = await run(() => ipc.settingsSet(key, value));
    if (res !== null) setSavedNote(`${label} saved.`);
  };

  const presetName =
    Object.entries(SEARCH_PRESETS).find(([, v]) => v === searchTemplate)?.[0] ?? "Custom";

  return (
    <div className="space-y-5 text-[13px]">
      <section>
        <h3 className="mb-2 font-semibold">Appearance</h3>
        <label className="block">
          <span style={{ color: "var(--muted)" }}>Theme</span>
          <select
            value={themeLocal}
            aria-label="Theme"
            className="mt-1 w-full rounded-md border px-2 py-1.5"
            style={selectStyle}
            onChange={(e) => {
              const t = e.target.value as "dark" | "light";
              setThemeLocal(t);
              useBrowserStore.setState({ theme: t });
              void save("theme", t, "Theme");
            }}
          >
            <option value="dark">Dark</option>
            <option value="light">Light</option>
          </select>
        </label>
      </section>

      <section>
        <h3 className="mb-2 font-semibold">Search engine</h3>
        <select
          value={presetName}
          aria-label="Search engine preset"
          className="w-full rounded-md border px-2 py-1.5"
          style={selectStyle}
          onChange={(e) => {
            const v = SEARCH_PRESETS[e.target.value];
            if (v) {
              setSearchTemplate(v);
              void save("search_engine", v, "Search engine");
            }
          }}
        >
          {Object.keys(SEARCH_PRESETS).map((name) => (
            <option key={name} value={name}>{name}</option>
          ))}
          <option value="Custom">Custom</option>
        </select>
        <input
          value={searchTemplate}
          onChange={(e) => setSearchTemplate(e.target.value)}
          aria-label="Search URL template"
          className={`${inputCls} mt-2 font-mono text-[12px]`}
          style={inputStyle}
          placeholder="https://example.com/search?q={}"
        />
        <button
          type="button"
          className="mt-2 rounded-md px-3 py-1.5 font-medium text-white"
          style={{ background: "var(--accent-strong)" }}
          onClick={() => void save("search_engine", searchTemplate, "Search engine")}
        >
          Save search engine
        </button>
        <p className="mt-1 text-[11.5px]" style={{ color: "var(--muted)" }}>
          The template must contain {"{}"} where the query goes.
        </p>
      </section>

      <section>
        <h3 className="mb-2 font-semibold">New-tab homepage</h3>
        <input
          value={homepage}
          onChange={(e) => setHomepage(e.target.value)}
          aria-label="Homepage URL"
          className={`${inputCls} font-mono text-[12px]`}
          style={inputStyle}
        />
        <button
          type="button"
          className="mt-2 rounded-md px-3 py-1.5 font-medium text-white"
          style={{ background: "var(--accent-strong)" }}
          onClick={() => void save("homepage", homepage, "Homepage")}
        >
          Save homepage
        </button>
      </section>

      <section>
        <h3 className="mb-2 font-semibold">Background tabs</h3>
        <label className="block">
          <span style={{ color: "var(--muted)" }}>
            Suspend idle tabs after (frees memory; tab state is kept)
          </span>
          <select
            value={suspendTimeout}
            aria-label="Tab suspension timeout"
            className="mt-1 w-full rounded-md border px-2 py-1.5"
            style={selectStyle}
            onChange={(e) => {
              setSuspendTimeout(e.target.value);
              void save("suspend_timeout_secs", e.target.value, "Suspension timeout");
            }}
          >
            <option value="60">1 minute</option>
            <option value="300">5 minutes</option>
            <option value="900">15 minutes</option>
            <option value="3600">1 hour</option>
          </select>
        </label>
      </section>

      {savedNote && <p className="text-[12px]" style={{ color: "var(--success)" }}>{savedNote}</p>}
      {localError && <p role="alert" className="text-[12px]" style={{ color: "var(--danger)" }}>{localError}</p>}
    </div>
  );
}
