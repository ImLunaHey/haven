import { Cog } from "lucide-react";
export default function NotFoundPage() {
  return (
    <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)]">
      <Cog />
      <h2>Beautifully simple, coming next</h2>
      <p>This part of Haven is ready for its next integration.</p>
    </div>
  );
}
