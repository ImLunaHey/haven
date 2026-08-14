import { Check, Film, Sparkles } from "lucide-react";
import type { ActivityEntry } from "../types";

function relativeTime(value: string) {
  const seconds = Math.max(
    0,
    Math.round((Date.now() - new Date(value).getTime()) / 1000),
  );
  if (seconds < 60) return "Just now";
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
  if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ago`;
  return `${Math.floor(seconds / 86400)}d ago`;
}

export default function ActivityFeed({
  entries,
  limit = 5,
  loading,
}: {
  entries: ActivityEntry[];
  limit?: number;
  loading: boolean;
}) {
  if (loading) return <div className="activity-empty [padding:32px_20px] [color:#7d899b] [text-align:center] [font-size:11px]">Checking your home…</div>;
  if (!entries.length)
    return (
      <div className="activity-empty [padding:32px_20px] [color:#7d899b] [text-align:center] [font-size:11px]">
        Haven is monitoring your home. Decisions will appear here.
      </div>
    );
  return (
    <div className="activity-feed [padding:2px_16px]">
      {entries.slice(0, limit).map((entry) => {
        const Icon =
          entry.kind === "scene"
            ? Film
            : entry.kind === "automation"
              ? Sparkles
              : Check;
        return (
          <article className={`activity-item [display:grid] [grid-template-columns:37px_minmax(0,1fr)] [gap:12px] [padding:12px_0] [border-bottom:1px_solid_#edf0f4] [&:last-child]:[border-bottom:0] [&>span]:[display:grid] [&>span]:[place-items:center] [&>span]:[width:32px] [&>span]:[height:32px] [&>span]:[border-radius:6px] [&>span]:[color:#3478f6] [&>span]:[background:#eaf1ff] [&.scene>span]:[color:#7a61c8] [&.scene>span]:[background:#f0ebff] [&.system>span]:[color:#278d66] [&.system>span]:[background:#e5f6ee] [&_svg]:[width:17px] [&_p]:[margin:4px_0] [&_p]:[color:#687589] [&_p]:[font-size:11px] [&_p]:[line-height:1.45] [&_small]:[color:#24865f] [&_small]:[font-size:10px] [[data-theme=dark]_&>span]:[background:#292a2f] [[data-theme=dark]_&]:[border-color:var(--separator)] [border-color:var(--separator)] ${entry.kind}`} key={entry.id}>
            <span>
              <Icon />
            </span>
            <div>
              <div className="activity-title [display:flex] [justify-content:space-between] [gap:12px] [&_b]:[font-size:12px] [&_time]:[flex:0_0_auto] [&_time]:[color:#929dad] [&_time]:[font-size:9px]">
                <b>{entry.title}</b>
                <time>{relativeTime(entry.created_at)}</time>
              </div>
              <p>{entry.reason}</p>
              <small>{entry.outcome}</small>
            </div>
          </article>
        );
      })}
    </div>
  );
}
