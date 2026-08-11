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
  if (loading) return <div className="activity-empty">Checking your home…</div>;
  if (!entries.length)
    return (
      <div className="activity-empty">
        Haven is monitoring your home. Decisions will appear here.
      </div>
    );
  return (
    <div className="activity-feed">
      {entries.slice(0, limit).map((entry) => {
        const Icon =
          entry.kind === "scene"
            ? Film
            : entry.kind === "automation"
              ? Sparkles
              : Check;
        return (
          <article className={`activity-item ${entry.kind}`} key={entry.id}>
            <span>
              <Icon />
            </span>
            <div>
              <div className="activity-title">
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
