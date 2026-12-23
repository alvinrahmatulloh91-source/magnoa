import { AlertTriangle, CheckCircle2, Download, XCircle } from "lucide-react";
import { useBrowserStore } from "../../stores/browserStore";

function riskBadge(risk: string) {
  if (risk === "dangerous")
    return { label: "Dangerous type", color: "var(--danger)", Icon: AlertTriangle };
  if (risk === "warning")
    return { label: "Check before opening", color: "var(--warning)", Icon: AlertTriangle };
  return { label: "Safe type", color: "var(--success)", Icon: CheckCircle2 };
}

export function DownloadsPanel() {
  const downloads = useBrowserStore((s) => s.downloads);

  return (
    <div className="text-[13px]">
      {downloads.length === 0 ? (
        <p className="flex items-start gap-2" style={{ color: "var(--muted)" }}>
          <Download size={15} className="mt-0.5 shrink-0" />
          No downloads yet. Files you download will appear here with a safety assessment.
        </p>
      ) : (
        <ul className="space-y-2">
          {downloads.map((d) => {
            const badge = riskBadge(d.risk);
            const failed = d.status === "failed";
            return (
              <li
                key={d.id}
                className="rounded-md border px-2.5 py-2"
                style={{ borderColor: "var(--border)", background: "var(--elevated)" }}
              >
                <div className="flex items-start justify-between gap-2">
                  <span className="min-w-0 truncate font-medium">{d.filename}</span>
                  {failed ? (
                    <XCircle size={15} className="mt-0.5 shrink-0" style={{ color: "var(--danger)" }} aria-label="Failed" />
                  ) : (
                    <badge.Icon size={15} className="mt-0.5 shrink-0" style={{ color: badge.color }} aria-label={badge.label} />
                  )}
                </div>
                <p className="mt-0.5 truncate text-[11.5px]" style={{ color: "var(--muted)" }} title={d.path}>
                  {d.path} · {d.status}
                </p>
                {d.reason && (
                  <p className="mt-1 text-[11.5px] leading-snug" style={{ color: badge.color }}>
                    {d.reason}
                  </p>
                )}
              </li>
            );
          })}
        </ul>
      )}
      <p className="mt-3 text-[11.5px] leading-relaxed" style={{ color: "var(--muted)" }}>
        Pause/resume is not exposed by the current engine integration, so it
        is not shown as a working control. The browser never executes
        downloaded files.
      </p>
    </div>
  );
}
