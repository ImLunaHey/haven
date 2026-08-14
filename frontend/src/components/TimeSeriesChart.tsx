import { useMemo } from "react";
import { areaY, defineChart, lineY } from "@tanstack/charts";
import { Chart } from "@tanstack/charts/react";
import { scaleLinear } from "@tanstack/charts/scales/linear";
import { tooltip } from "@tanstack/charts/tooltip";
import { scaleUtc } from "d3-scale";
import { curveStepAfter } from "d3-shape";
import { d3Curve } from "@tanstack/charts/d3/shape";
import { timeSeriesExtent } from "./timeSeriesExtent";

export type TimeSeriesDatum = {
  id: string;
  timestamp: Date;
  value: number | null;
  lower?: number | null;
  upper?: number | null;
  detail?: string;
  tooltip?: boolean;
};

export type TimeSeries = {
  id: string;
  label: string;
  color: string;
  data: TimeSeriesDatum[];
  area?: boolean;
  areaBaseline?: "zero" | "data-min";
  interval?: boolean;
  dashed?: boolean;
  points?: boolean;
  fillOpacity?: number;
  curve?: "linear" | "step-after";
};

export default function TimeSeriesChart({
  ariaLabel,
  ariaDescription,
  series,
  height,
  hideAxes = false,
  xLabel,
  yLabel,
  formatX,
  formatY,
}: {
  ariaLabel: string;
  ariaDescription?: string;
  series: TimeSeries[];
  height: number;
  hideAxes?: boolean;
  xLabel?: string;
  yLabel?: string;
  formatX: (value: Date) => string;
  formatY: (value: number) => string;
}) {
  const definition = useMemo(() => {
    const dataMinimum = timeSeriesExtent(series)?.[0] ?? 0;
    const rows = series.flatMap((item) => item.data.map((datum) => ({
      ...datum,
      seriesId: item.id,
      seriesLabel: item.label,
      color: item.color,
    })));
    const marks = series.flatMap((item) => {
      const itemRows = rows.filter((row) => row.seriesId === item.id);
      if (item.interval) {
        return [areaY(itemRows, {
          id: `${item.id}-interval`,
          x: "timestamp",
          y1: "lower",
          y2: "upper",
          z: "seriesId",
          fill: item.color,
          fillOpacity: item.fillOpacity ?? 0.15,
          curve: item.curve === "step-after" ? d3Curve(curveStepAfter) : undefined,
        })];
      }
      const line = lineY(itemRows, {
        id: `${item.id}-line`,
        x: "timestamp",
        y: "value",
        z: "seriesId",
        stroke: item.color,
        strokeWidth: 2.25,
        strokeDasharray: item.dashed ? "5 4" : undefined,
        points: item.points,
        curve: item.curve === "step-after" ? d3Curve(curveStepAfter) : undefined,
      });
      if (!item.area) return [line];
      return [
        areaY(itemRows, {
          id: `${item.id}-area`,
          x: "timestamp",
          y1: item.areaBaseline === "data-min" ? dataMinimum : 0,
          y2: "value",
          z: "seriesId",
          fill: item.color,
          fillOpacity: item.fillOpacity ?? 0.18,
          curve: item.curve === "step-after" ? d3Curve(curveStepAfter) : undefined,
        }),
        line,
      ];
    });
    return defineChart({
      marks,
      guides: !hideAxes,
      margin: hideAxes ? 6 : { top: 10, right: 12 },
      theme: {
        foreground: "var(--text-muted)",
        muted: "var(--text-muted)",
        grid: "var(--separator)",
        background: "transparent",
        palette: series.map((item) => item.color),
      },
      x: {
        scale: scaleUtc,
        axis: hideAxes ? false : {
          label: xLabel,
          ticks: { spacing: 72, format: formatX },
          tickLabels: { fontSize: 9, thin: { minGap: 24, priority: "ends" } },
        },
      },
      y: {
        scale: scaleLinear,
        nice: true,
        grid: !hideAxes,
        axis: hideAxes ? false : {
          label: yLabel,
          ticks: { spacing: 45, format: formatY },
          tickLabels: { fontSize: 9 },
        },
      },
      focus: "group-x",
      keyboard: true,
      tooltip: {
        use: tooltip,
        sticky: true,
        content: (points) => ({
          title: points[0] ? formatX(points[0].xValue as Date) : undefined,
          rows: points
            .filter((point) => point.datum.tooltip !== false)
            .filter((point, index, all) => all.findIndex((candidate) => candidate.datum.seriesId === point.datum.seriesId) === index)
            .map((point) => ({
              label: point.datum.seriesLabel,
              value: point.datum.detail ?? formatY(point.yValue as number),
              color: point.datum.color,
            })),
        }),
      },
    });
  }, [formatX, formatY, hideAxes, series, xLabel, yLabel]);

  return <Chart ariaDescription={ariaDescription} ariaLabel={ariaLabel} definition={definition} height={height} initialWidth={640} />;
}
