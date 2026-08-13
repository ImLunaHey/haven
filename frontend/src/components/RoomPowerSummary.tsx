import { Zap } from "lucide-react";
import { formatEnergy, formatPower } from "../energy";
import { useEnergyQuery } from "../queries/useEnergyQuery";

export default function RoomPowerSummary({ roomId }: { roomId: string }) {
  const energy = useEnergyQuery();

  if (energy.isPending) {
    return <span aria-label="Room power use" className="inline-flex items-center gap-1"><Zap className="size-3.5" />Power …</span>;
  }
  if (energy.isError) {
    return <span aria-label="Room power use" className="inline-flex items-center gap-1"><Zap className="size-3.5" />Power unavailable</span>;
  }

  const room = energy.data.rooms.find((candidate) => candidate.id === roomId);
  if (!room) {
    return <span aria-label="Room power use" className="inline-flex items-center gap-1"><Zap className="size-3.5" />Power not metered</span>;
  }

  const detail = [
    room.measured_power_w > 0 ? `${formatPower(room.measured_power_w)} measured` : null,
    room.estimated_power_w > 0 ? `${formatPower(room.estimated_power_w)} estimated` : null,
    room.energy_today_kwh == null ? null : `${formatEnergy(room.energy_today_kwh)} recorded today`,
  ].filter(Boolean).join(" · ");

  return (
    <span aria-label="Room power use" className="inline-flex items-center gap-1" title={detail || undefined}>
      <Zap className="size-3.5" />Power {formatPower(room.power_w)}
      {room.estimated_power_w > 0 && <small className="text-[10px] opacity-75">({formatPower(room.estimated_power_w)} estimated)</small>}
    </span>
  );
}
