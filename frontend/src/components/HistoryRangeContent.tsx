import type { Capability } from "../types";
import type { HistoryRange } from "../historyRanges";
import { useSuspenseHistoryQuery } from "../queries/useHistoryQuery";
import MiniChart from "./MiniChart";
import { formatCapabilityNumber } from "../capabilityValueFormat";

function statistic(value: number | undefined, unit?: string | null) {
  return value == null ? "—" : formatCapabilityNumber(value, unit);
}

export default function HistoryRangeContent({
  capability,
  range,
}: {
  capability: Capability;
  range: HistoryRange;
}) {
  const { data: points } = useSuspenseHistoryQuery(capability.id, range);
  const recordedPoints = points.filter(
    (point) => point.recording_state === "recorded" && point.value != null,
  );
  const values = recordedPoints.map((point) => point.value as number);
  const minimum = values.length > 0 ? Math.min(...values) : undefined;
  const maximum = values.length > 0 ? Math.max(...values) : undefined;
  const average = values.length > 0
    ? values.reduce((total, value) => total + value, 0) / values.length
    : undefined;

  return (
    <>
      <MiniChart capability={capability} points={points} range={range} />
      <div className="history-stats [display:grid] [grid-template-columns:repeat(4,1fr)] [border-top:1px_solid_#eaedf2] [margin-top:8px] [padding-top:20px] [&_div]:[display:flex] [&_div]:[flex-direction:column] [&_div]:[align-items:center] [&_div+div]:[border-left:1px_solid_#eaedf2] [&_b]:[font-size:16px] [&_small]:[color:#8994a5] [&_small]:[font-size:10px] [&_small]:[margin-top:3px] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&_div+div]:[border-color:var(--separator)]">
        <div>
          <b>{statistic(average, capability.unit)}</b>
          <small>Recorded average</small>
        </div>
        <div>
          <b>{statistic(maximum, capability.unit)}</b>
          <small>Recorded maximum</small>
        </div>
        <div>
          <b>{statistic(minimum, capability.unit)}</b>
          <small>Recorded minimum</small>
        </div>
        <div>
          <b>{recordedPoints.length}</b>
          <small>Recorded readings</small>
        </div>
      </div>
    </>
  );
}
