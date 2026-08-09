import { ChevronRight } from "lucide-react";
import { Link } from "react-router-dom";
export default function SectionTitle({
  title,
  action,
  actionTo,
}: {
  title: string;
  action?: string;
  actionTo?: string;
}) {
  return (
    <div className="mb-2.5 mt-5.5 flex items-center justify-between">
      <h2 className="m-0 text-[13px] font-semibold">{title}</h2>
      {action && actionTo && (
        <Link className="flex items-center text-[10px] text-[var(--accent)] no-underline" to={actionTo}>
          {action}
          <ChevronRight size={15} />
        </Link>
      )}
    </div>
  );
}
