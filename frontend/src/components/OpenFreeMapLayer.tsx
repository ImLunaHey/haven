import "maplibre-gl/dist/maplibre-gl.css";
import "@maplibre/maplibre-gl-leaflet";

import * as L from "leaflet";
import { useEffect } from "react";
import { useMap } from "react-leaflet";

const attribution =
  '<a href="https://openfreemap.org/">OpenFreeMap</a> <a href="https://www.openmaptiles.org/">© OpenMapTiles</a> Data from <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>';

export default function OpenFreeMapLayer() {
  const map = useMap();

  useEffect(() => {
    const layer = L.maplibreGL({
      attributionControl: false,
      style: "https://tiles.openfreemap.org/styles/liberty",
    }).addTo(map);
    map.attributionControl.addAttribution(attribution);

    return () => {
      map.attributionControl.removeAttribution(attribution);
      layer.remove();
    };
  }, [map]);

  return null;
}
