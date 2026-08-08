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
    <section className="area-manager panel">
      <div className="panel-head">
        <div><h2>Areas</h2><p>Group rooms into floors or parts of your home.</p></div>
      </div>
      <form
        className="area-create"
        onSubmit={(event) => {
          event.preventDefault();
          if (!name.trim()) return;
          createArea.mutate({ name: name.trim() }, { onSuccess: () => setName("") });
        }}
      >
        <input aria-label="New area name" placeholder="New area" value={name} onChange={(event) => setName(event.target.value)} />
        <button className="secondary" type="submit" disabled={createArea.isPending || !name.trim()}><Plus />Add</button>
      </form>
      <div className="area-list">
        {home.areas.map((area) => {
          const assigned = home.rooms.filter((room) => room.area_id === area.id).length;
          return (
            <div className="area-row" key={area.id}>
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
                className="icon-action"
                aria-label={`Delete ${area.name}`}
                disabled={assigned > 0 || deleteArea.isPending}
                title={assigned > 0 ? "Move its rooms before deleting this area" : "Delete area"}
                onClick={() => deleteArea.mutate(area.id)}
              ><Trash2 /></button>
            </div>
          );
        })}
      </div>
      <div className="room-area-list">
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
