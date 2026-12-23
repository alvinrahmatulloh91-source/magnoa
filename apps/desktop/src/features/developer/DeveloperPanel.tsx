import { useState } from "react";
import { Code2, Globe, Braces } from "lucide-react";
import { errorMessage, ipc } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

const inputCls = "rounded-md border px-2 py-1.5 bg-transparent w-full";
const inputStyle = { borderColor: "var(--border)" } as const;

export function DeveloperPanel() {
  const run = useBrowserStore((s) => s.run);
  const activeTab = useBrowserStore((s) => s.tabs.find((t) => t.active) ?? s.tabs[0] ?? null);

  const [dnsHost, setDnsHost] = useState("");
  const [dnsType, setDnsType] = useState("A");
  const [dnsResult, setDnsResult] = useState<string[] | null>(null);
  const [dnsError, setDnsError] = useState<string | null>(null);

  const [jsonBody, setJsonBody] = useState("");
  const [jsonOut, setJsonOut] = useState<string | null>(null);
  const [jsonError, setJsonError] = useState<string | null>(null);

  const doDns = async () => {
    setDnsError(null);
    setDnsResult(null);
    try {
      setDnsResult(await ipc.devDnsLookup(dnsHost.trim(), dnsType));
    } catch (err) {
      setDnsError(errorMessage(err));
    }
  };

  const doJson = async () => {
    setJsonError(null);
    setJsonOut(null);
    try {
      setJsonOut(await ipc.devJsonPretty(jsonBody));
    } catch (err) {
      setJsonError(errorMessage(err));
    }
  };

  return (
    <div className="space-y-5 text-[13px]">
      <section>
        <h3 className="mb-2 flex items-center gap-2 font-semibold">
          <Code2 size={15} /> Web inspector
        </h3>
        <p className="mb-2 text-[12px] leading-relaxed" style={{ color: "var(--muted)" }}>
          Opens the engine inspector for the active tab (enabled in debug builds;
          release builds require the engine devtools feature). Per-request
          network observation is not exposed by the current engine
          integration, so no traffic data is fabricated here.
        </p>
        <button
          type="button"
          className="rounded-md px-3 py-1.5 font-medium text-white disabled:opacity-40"
          style={{ background: "var(--accent-strong)" }}
          disabled={!activeTab}
          onClick={() => activeTab && void run(() => ipc.devtoolsOpen(activeTab.id))}
        >
          Open inspector
        </button>
      </section>

      <section>
        <h3 className="mb-2 flex items-center gap-2 font-semibold">
          <Globe size={15} /> DNS lookup
        </h3>
        <div className="flex gap-2">
          <input
            value={dnsHost}
            onChange={(e) => setDnsHost(e.target.value)}
            placeholder="example.com"
            aria-label="Hostname"
            className={inputCls}
            style={inputStyle}
            onKeyDown={(e) => e.key === "Enter" && void doDns()}
          />
          <select
            value={dnsType}
            onChange={(e) => setDnsType(e.target.value)}
            aria-label="Record type"
            className="rounded-md border px-1 py-1.5"
            style={{ borderColor: "var(--border)", background: "var(--elevated)", color: "var(--text)" }}
          >
            <option>A</option>
            <option>AAAA</option>
            <option>MX</option>
            <option>TXT</option>
          </select>
          <button type="button" className="rounded-md border px-3 py-1.5" style={inputStyle} onClick={() => void doDns()}>
            Query
          </button>
        </div>
        {dnsResult && (
          <ul className="mt-2 space-y-0.5 font-mono text-[12px]">
            {dnsResult.length === 0 ? (
              <li style={{ color: "var(--muted)" }}>No records returned.</li>
            ) : (
              dnsResult.map((r) => <li key={r}>{r}</li>)
            )}
          </ul>
        )}
        {dnsError && <p role="alert" className="mt-2 text-[12px]" style={{ color: "var(--danger)" }}>{dnsError}</p>}
        <p className="mt-1 text-[11.5px]" style={{ color: "var(--muted)" }}>
          Runs on demand only, via the system resolver (A/AAAA). MX/TXT are reported as unsupported rather than faked.
        </p>
      </section>

      <section>
        <h3 className="mb-2 flex items-center gap-2 font-semibold">
          <Braces size={15} /> JSON viewer
        </h3>
        <textarea
          value={jsonBody}
          onChange={(e) => setJsonBody(e.target.value)}
          placeholder='{"paste":"json"}'
          aria-label="JSON body"
          rows={5}
          className={`${inputCls} font-mono text-[12px]`}
          style={inputStyle}
        />
        <button
          type="button"
          className="mt-2 rounded-md border px-3 py-1.5"
          style={inputStyle}
          onClick={() => void doJson()}
        >
          Pretty-print
        </button>
        {jsonOut && (
          <pre className="mt-2 max-h-64 overflow-auto rounded-md border p-2 font-mono text-[11.5px]" style={{ borderColor: "var(--border)" }}>
            {jsonOut}
          </pre>
        )}
        {jsonError && <p role="alert" className="mt-2 text-[12px]" style={{ color: "var(--danger)" }}>{jsonError}</p>}
      </section>
    </div>
  );
}
