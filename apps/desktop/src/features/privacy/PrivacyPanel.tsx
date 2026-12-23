import { useCallback, useEffect, useState } from "react";
import { ShieldCheck, Trash2 } from "lucide-react";
import { errorMessage, ipc, type PermissionGrant, type PrivacyStats } from "../../lib/ipc";
import { useBrowserStore } from "../../stores/browserStore";

const KINDS = ["camera", "microphone", "location", "notifications"] as const;

export function PrivacyPanel() {
  const run = useBrowserStore((s) => s.run);
  const [stats, setStats] = useState<PrivacyStats | null>(null);
  const [permissions, setPermissions] = useState<PermissionGrant[]>([]);
  const [origin, setOrigin] = useState("");
  const [level, setLevel] = useState("standard");
  const [localError, setLocalError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const [s, p] = await Promise.all([ipc.privacyStats(), ipc.permissionList()]);
      setStats(s);
      setPermissions(p);
    } catch (err) {
      setLocalError(errorMessage(err));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const applyPolicy = async () => {
    const res = await run(() => ipc.privacySitePolicySet(origin.trim(), level));
    if (res !== null) await load();
  };

  const revoke = async (grant: PermissionGrant) => {
    const res = await run(() => ipc.permissionRevoke(grant.origin, grant.kind));
    if (res !== null) await load();
  };

  const blockedSites = stats
    ? Object.entries(stats.blocked_per_site).sort((a, b) => b[1] - a[1])
    : [];

  return (
    <div className="space-y-5 text-[13px]">
      <section>
        <h3 className="mb-2 flex items-center gap-2 font-semibold">
          <ShieldCheck size={15} style={{ color: "var(--success)" }} /> Protection status
        </h3>
        {stats ? (
          <dl className="space-y-1" style={{ color: "var(--muted)" }}>
            <div className="flex justify-between"><dt>Trackers blocked (this session)</dt><dd style={{ color: "var(--text)" }}>{stats.total_blocked}</dd></div>
            <div className="flex justify-between"><dt>HTTP → HTTPS upgrades</dt><dd style={{ color: "var(--text)" }}>{stats.https_upgrades}</dd></div>
            <div className="flex justify-between"><dt>Built-in filter domains</dt><dd style={{ color: "var(--text)" }}>{stats.filter_domains}</dd></div>
          </dl>
        ) : (
          <p style={{ color: "var(--muted)" }}>Loading privacy statistics…</p>
        )}
        <p className="mt-2 text-[12px] leading-relaxed" style={{ color: "var(--muted)" }}>
          Tracker blocking is strict-by-default: known trackers and third-party
          cookies are blocked, HTTP is upgraded to HTTPS. Private tabs use an
          ephemeral engine context and are never written to history — they do
          not hide traffic from your network or the sites themselves.
        </p>
      </section>

      {blockedSites.length > 0 && (
        <section>
          <h4 className="mb-2 font-semibold">Blocked per site</h4>
          <ul className="space-y-1">
            {blockedSites.map(([host, count]) => (
              <li key={host} className="flex justify-between gap-2">
                <span className="truncate">{host}</span>
                <span style={{ color: "var(--muted)" }}>{count}</span>
              </li>
            ))}
          </ul>
        </section>
      )}

      <section>
        <h4 className="mb-2 font-semibold">Per-site protection level</h4>
        <div className="flex gap-2">
          <input
            value={origin}
            onChange={(e) => setOrigin(e.target.value)}
            placeholder="https://shop.example"
            aria-label="Site origin"
            className="min-w-0 flex-1 rounded-md border px-2 py-1.5 bg-transparent"
            style={{ borderColor: "var(--border)" }}
          />
          <select
            value={level}
            onChange={(e) => setLevel(e.target.value)}
            aria-label="Protection level"
            className="rounded-md border px-1 py-1.5"
            style={{ borderColor: "var(--border)", background: "var(--elevated)", color: "var(--text)" }}
          >
            <option value="strict">Strict</option>
            <option value="standard">Standard</option>
            <option value="permissive">Permissive</option>
          </select>
          <button
            type="button"
            className="rounded-md px-3 py-1.5 font-medium text-white"
            style={{ background: "var(--accent-strong)" }}
            onClick={() => void applyPolicy()}
          >
            Save
          </button>
        </div>
        {stats && stats.site_policies.length > 0 && (
          <ul className="mt-2 space-y-1" style={{ color: "var(--muted)" }}>
            {stats.site_policies.map(([org, lvl]) => (
              <li key={org} className="flex justify-between gap-2">
                <span className="truncate">{org}</span>
                <span style={{ color: "var(--text)" }}>{lvl}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section>
        <h4 className="mb-2 font-semibold">Site permissions</h4>
        <p className="mb-2 text-[12px]" style={{ color: "var(--muted)" }}>
          All categories default to denied. Grants below are remembered exceptions.
        </p>
        {permissions.length === 0 ? (
          <p style={{ color: "var(--muted)" }}>No grants stored. {KINDS.join(", ")} are denied by default.</p>
        ) : (
          <ul className="space-y-1.5">
            {permissions.map((g) => (
              <li key={`${g.origin}|${g.kind}`} className="flex items-center justify-between gap-2">
                <span className="min-w-0 truncate">
                  {g.origin} <span style={{ color: "var(--muted)" }}>· {g.kind} · {g.allowed ? "allowed" : "denied"}</span>
                </span>
                <button
                  type="button"
                  aria-label={`Revoke ${g.kind} for ${g.origin}`}
                  className="rounded p-1"
                  style={{ color: "var(--danger)" }}
                  onClick={() => void revoke(g)}
                >
                  <Trash2 size={14} />
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>

      {localError && (
        <p role="alert" className="text-[12px]" style={{ color: "var(--danger)" }}>{localError}</p>
      )}
    </div>
  );
}
