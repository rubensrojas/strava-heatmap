import { useEffect, useMemo, useRef, useState } from "react";
import maplibregl, { GeoJSONSource, MapLayerMouseEvent } from "maplibre-gl";
import type { HeatPoint, RoutePayload } from "../types";
import { formatDate, formatDistance } from "../lib/format";

type HeatmapMapProps = {
  routes: RoutePayload[];
  heatPoints: HeatPoint[];
  selectedActivityId: number | null;
  hoveredActivityId: number | null;
  onRouteSelect: (activityId: number) => void;
  onVisibleRouteIdsChange: (activityIds: number[]) => void;
};

type TooltipState = {
  x: number;
  y: number;
  name: string;
  meta: string;
} | null;

const STYLE_URL = "https://basemaps.cartocdn.com/gl/dark-matter-gl-style/style.json";

export function HeatmapMap({
  routes,
  heatPoints,
  selectedActivityId,
  hoveredActivityId,
  onRouteSelect,
  onVisibleRouteIdsChange,
}: HeatmapMapProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<maplibregl.Map | null>(null);
  const [mapReady, setMapReady] = useState(false);
  const [hoveredRouteId, setHoveredRouteId] = useState<number | null>(null);
  const [tooltip, setTooltip] = useState<TooltipState>(null);

  const routeFeatureCollection = useMemo(
    () => ({
      type: "FeatureCollection",
      features: routes
        .filter((route) => route.coordinates.length > 1)
        .map((route) => ({
          type: "Feature",
          id: route.id,
          properties: {
            id: route.id,
            name: route.name,
            sportType: route.sportType,
            startTime: route.startTime,
            distanceM: route.distanceM,
          },
          geometry: {
            type: "LineString",
            coordinates: route.coordinates,
          },
        })),
    }),
    [routes],
  );

  const heatFeatureCollection = useMemo(
    () => ({
      type: "FeatureCollection",
      features: heatPoints.map((point) => ({
        type: "Feature",
        properties: { weight: point.weight },
        geometry: {
          type: "Point",
          coordinates: [point.lon, point.lat],
        },
      })),
    }),
    [heatPoints],
  );

  useEffect(() => {
    if (!containerRef.current || mapRef.current) return;

    const map = new maplibregl.Map({
      container: containerRef.current,
      style: STYLE_URL,
      center: [-43.2, -22.9],
      zoom: 9,
      attributionControl: false,
    });

    map.addControl(
      new maplibregl.NavigationControl({ showCompass: false }),
      "bottom-right",
    );
    map.addControl(new maplibregl.AttributionControl({ compact: true }), "bottom-left");

    map.on("load", () => {
      map.addSource("heat-points", {
        type: "geojson",
        data: heatFeatureCollection as GeoJSON.GeoJSON,
      });

      map.addLayer({
        id: "activity-heat",
        type: "heatmap",
        source: "heat-points",
        maxzoom: 15,
        paint: {
          "heatmap-weight": ["interpolate", ["linear"], ["get", "weight"], 0, 0, 1, 1],
          "heatmap-intensity": ["interpolate", ["linear"], ["zoom"], 0, 0.95, 13, 2.65],
          "heatmap-radius": ["interpolate", ["linear"], ["zoom"], 2, 3, 12, 21],
          "heatmap-opacity": ["interpolate", ["linear"], ["zoom"], 5, 0.82, 15, 0.46],
          "heatmap-color": [
            "interpolate",
            ["linear"],
            ["heatmap-density"],
            0,
            "rgba(5, 18, 48, 0)",
            0.12,
            "rgba(18, 67, 142, 0.78)",
            0.3,
            "rgb(38, 128, 214)",
            0.52,
            "rgb(255, 126, 28)",
            0.76,
            "rgb(255, 94, 8)",
            1,
            "rgb(255, 178, 44)",
          ],
        },
      });

      map.addSource("activity-routes", {
        type: "geojson",
        data: routeFeatureCollection as GeoJSON.GeoJSON,
      });

      map.addLayer({
        id: "route-lines",
        type: "line",
        source: "activity-routes",
        layout: {
          "line-cap": "round",
          "line-join": "round",
        },
        paint: {
          "line-color": "#ff6a21",
          "line-opacity": 0.52,
          "line-width": ["interpolate", ["linear"], ["zoom"], 4, 1, 12, 3.2, 16, 7],
        },
      });

      map.addSource("highlight-route", {
        type: "geojson",
        data: emptyFeatureCollection() as GeoJSON.GeoJSON,
      });

      map.addLayer({
        id: "highlight-line",
        type: "line",
        source: "highlight-route",
        layout: {
          "line-cap": "round",
          "line-join": "round",
        },
        paint: {
          "line-color": "#fff1df",
          "line-opacity": 0.95,
          "line-width": ["interpolate", ["linear"], ["zoom"], 4, 2.5, 12, 5, 16, 9],
        },
      });

      setMapReady(true);
    });

    map.on("mousemove", "route-lines", (event: MapLayerMouseEvent) => {
      const feature = event.features?.[0];
      const activityId = Number(feature?.properties?.id);
      if (!activityId) return;
      setHoveredRouteId(activityId);
      setTooltip({
        x: event.point.x,
        y: event.point.y,
        name: String(feature?.properties?.name ?? "Activity"),
        meta: `${formatDate(String(feature?.properties?.startTime ?? ""))} / ${formatDistance(
          Number(feature?.properties?.distanceM ?? 0),
        )}`,
      });
      map.getCanvas().style.cursor = "pointer";
    });

    map.on("mouseleave", "route-lines", () => {
      setHoveredRouteId(null);
      setTooltip(null);
      map.getCanvas().style.cursor = "";
    });

    map.on("click", "route-lines", (event) => {
      const feature = event.features?.[0];
      const activityId = Number(feature?.properties?.id);
      if (activityId) onRouteSelect(activityId);
    });

    mapRef.current = map;

    return () => {
      map.remove();
      mapRef.current = null;
    };
  }, []);

  useEffect(() => {
    if (!mapReady || !mapRef.current) return;
    const source = mapRef.current.getSource("activity-routes") as GeoJSONSource | undefined;
    source?.setData(routeFeatureCollection as GeoJSON.GeoJSON);
  }, [mapReady, routeFeatureCollection]);

  useEffect(() => {
    if (!mapReady || !mapRef.current) return;
    const source = mapRef.current.getSource("heat-points") as GeoJSONSource | undefined;
    source?.setData(heatFeatureCollection as GeoJSON.GeoJSON);
  }, [mapReady, heatFeatureCollection]);

  useEffect(() => {
    if (!mapReady || !mapRef.current || routes.length === 0) return;
    const bounds = new maplibregl.LngLatBounds();
    routes.forEach((route) => {
      bounds.extend([route.minLon, route.minLat]);
      bounds.extend([route.maxLon, route.maxLat]);
    });
    if (!bounds.isEmpty()) {
      mapRef.current.fitBounds(bounds, { padding: 64, duration: 900 });
    }
  }, [mapReady, routes]);

  useEffect(() => {
    if (!mapReady || !mapRef.current) return;
    const map = mapRef.current;

    const updateVisibleRouteIds = () => {
      const bounds = map.getBounds();
      const visibleIds = routes
        .filter((route) =>
          route.coordinates.some((coordinate) => bounds.contains(coordinate)),
        )
        .map((route) => route.id);
      onVisibleRouteIdsChange(visibleIds);
    };

    map.on("moveend", updateVisibleRouteIds);
    map.on("zoomend", updateVisibleRouteIds);
    updateVisibleRouteIds();
    const timeout = window.setTimeout(updateVisibleRouteIds, 950);

    return () => {
      window.clearTimeout(timeout);
      map.off("moveend", updateVisibleRouteIds);
      map.off("zoomend", updateVisibleRouteIds);
    };
  }, [mapReady, onVisibleRouteIdsChange, routes]);

  useEffect(() => {
    if (!mapReady || !mapRef.current) return;
    const activityId = hoveredRouteId ?? hoveredActivityId ?? selectedActivityId;
    const route = routes.find((item) => item.id === activityId);
    const source = mapRef.current.getSource("highlight-route") as GeoJSONSource | undefined;
    source?.setData(
      route
        ? ({
            type: "FeatureCollection",
            features: [
              {
                type: "Feature",
                properties: {},
                geometry: {
                  type: "LineString",
                  coordinates: route.coordinates,
                },
              },
            ],
          } as GeoJSON.GeoJSON)
        : (emptyFeatureCollection() as GeoJSON.GeoJSON),
    );
  }, [hoveredActivityId, hoveredRouteId, mapReady, routes, selectedActivityId]);

  useEffect(() => {
    if (!mapReady || !mapRef.current || !selectedActivityId) return;
    const route = routes.find((item) => item.id === selectedActivityId);
    if (!route) return;
    const bounds = new maplibregl.LngLatBounds();
    bounds.extend([route.minLon, route.minLat]);
    bounds.extend([route.maxLon, route.maxLat]);
    if (!bounds.isEmpty()) {
      mapRef.current.fitBounds(bounds, { padding: 120, duration: 700, maxZoom: 15 });
    }
  }, [mapReady, routes, selectedActivityId]);

  return (
    <section className="map-stage" aria-label="Imported activity map">
      <div ref={containerRef} className="map-container" />
      <div className="map-overlay">
        <span>Routes</span>
        <strong>{routes.length.toLocaleString()}</strong>
      </div>
      {tooltip ? (
        <div className="map-tooltip" style={{ transform: `translate(${tooltip.x}px, ${tooltip.y}px)` }}>
          <strong>{tooltip.name}</strong>
          <span>{tooltip.meta}</span>
        </div>
      ) : null}
    </section>
  );
}

function emptyFeatureCollection() {
  return {
    type: "FeatureCollection",
    features: [],
  };
}
