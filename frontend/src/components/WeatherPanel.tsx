import { CloudRain, CloudSun, Wind } from "lucide-react";
import { useWeatherQuery } from "../queries/useWeatherQuery";

export default function WeatherPanel() {
  const { data, isPending, isError } = useWeatherQuery(48);
  const points = data?.points.filter((_, index) => index % 6 === 0).slice(0, 8) ?? [];
  return (
    <section className="panel planner-panel weather-panel">
      <div className="panel-head"><div><h2>Outside</h2><p>A local forecast contract for weather adapters.</p></div><CloudSun /></div>
      {isPending && <p className="planner-empty">Building the forecast…</p>}
      {isError && <p className="quiet-error">The forecast is unavailable.</p>}
      <div className="forecast-strip">
        {points.map((point) => (
          <div key={point.timestamp}>
            <time dateTime={point.timestamp}>{new Intl.DateTimeFormat(undefined, { weekday: "short", hour: "2-digit" }).format(new Date(point.timestamp))}</time>
            {point.condition === "rainy" ? <CloudRain /> : <CloudSun />}
            <strong>{point.temperature.toFixed(1)}{data?.unit}</strong>
            <small><Wind />{point.wind_speed.toFixed(0)} km/h</small>
          </div>
        ))}
      </div>
    </section>
  );
}
