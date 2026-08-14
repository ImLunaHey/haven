import { Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useCreateArea } from "../queries/useCreateArea";
import { useDeleteArea } from "../queries/useDeleteArea";
import { useUpdateArea } from "../queries/useUpdateArea";
import { useUpdateRoom } from "../queries/useUpdateRoom";
import type { Home } from "../types";

export default function AreaManager({ home }: { home: Home }) {
  const [name, setName] = useState("");
  const createArea = useCreateArea();
  const updateArea = useUpdateArea();
  const deleteArea = useDeleteArea();
  const updateRoom = useUpdateRoom();
  return (
    <section className="area-manager [margin-top:14px] [padding:16px] max-[620px]:[padding:12px] panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)]">
      <div className="panel-head">
        <div><h2>Areas</h2><p>Group rooms into floors or parts of your home.</p></div>
      </div>
      <form
        className="area-create [display:flex] [gap:8px] [margin:12px_0] [&_input]:[min-width:0] [&_input]:[padding:9px_10px] [&_input]:[border:1px_solid_var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_input]:[flex:1] [&_button]:[display:flex] [&_button]:[align-items:center] [&_button]:[gap:5px] [&_svg]:[width:14px]"
        onSubmit={(event) => {
          event.preventDefault();
          if (!name.trim()) return;
          createArea.mutate({ name: name.trim() }, { onSuccess: () => setName("") });
        }}
      >
        <input aria-label="New area name" placeholder="New area" value={name} onChange={(event) => setName(event.target.value)} />
        <button className="secondary" type="submit" disabled={createArea.isPending || !name.trim()}><Plus />Add</button>
      </form>
      <div className="area-list [display:grid] [gap:6px]">
        {home.areas.map((area) => {
          const assigned = home.rooms.filter((room) => room.area_id === area.id).length;
          return (
            <div className="area-row [&_input]:[min-width:0] [&_input]:[padding:9px_10px] [&_input]:[border:1px_solid_var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_svg]:[width:14px] [display:grid] [grid-template-columns:minmax(0,1fr)_auto_32px] [align-items:center] [gap:8px] [&_small]:[color:var(--text-muted)] max-[620px]:[grid-template-columns:minmax(0,1fr)_32px] max-[620px]:[&_small]:[display:none]" key={area.id}>
              <input
                aria-label={`${area.name} name`}
                defaultValue={area.name}
                onBlur={(event) => {
                  const next = event.target.value.trim();
                  if (next && next !== area.name) updateArea.mutate({ id: area.id, name: next });
                }}
              />
              <small>{assigned} {assigned === 1 ? "room" : "rooms"}</small>
              <button
                className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]"
                aria-label={`Delete ${area.name}`}
                disabled={assigned > 0 || deleteArea.isPending}
                title={assigned > 0 ? "Move its rooms before deleting this area" : "Delete area"}
                onClick={() => deleteArea.mutate(area.id)}
              ><Trash2 /></button>
            </div>
          );
        })}
      </div>
      <div className="room-area-list [&_select]:[min-width:0] [&_select]:[padding:9px_10px] [&_select]:[border:1px_solid_var(--separator)] [&_select]:[border-radius:var(--control-radius)] [&_select]:[color:var(--text)] [&_select]:[background:var(--surface-muted)] [display:grid] [gap:6px] [grid-template-columns:repeat(auto-fit,minmax(190px,1fr))] [margin-top:14px] [padding-top:14px] [border-top:1px_solid_var(--separator)] [&_label]:[display:grid] [&_label]:[gap:5px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:10px]">
        {home.rooms.map((room) => (
          <label key={room.id}>
            <span>{room.name}</span>
            <select
              aria-label={`${room.name} area`}
              value={room.area_id ?? ""}
              disabled={updateRoom.isPending}
              onChange={(event) => updateRoom.mutate({ id: room.id, input: { name: room.name, area_id: event.target.value || null } })}
            >
              <option value="">No area</option>
              {home.areas.map((area) => <option key={area.id} value={area.id}>{area.name}</option>)}
            </select>
          </label>
        ))}
      </div>
    </section>
  );
}
