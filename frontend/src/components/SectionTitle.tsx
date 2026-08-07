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
    <div className="title">
      <h2>{title}</h2>
      {action && actionTo && (
        <Link to={actionTo}>
          {action}
          <ChevronRight size={15} />
        </Link>
      )}
    </div>
  );
}
