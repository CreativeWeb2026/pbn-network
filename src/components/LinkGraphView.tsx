import { useEffect, useMemo, useState } from "react";
import { api, errMessage } from "../api";
import type { LinkGraph } from "../types";

type Props = {
  campaignId: number;
  lotId?: number | null;
};

export function LinkGraphView({ campaignId, lotId }: Props) {
  const [graph, setGraph] = useState<LinkGraph>({ nodes: [], edges: [] });
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .getCampaignGraph(campaignId, lotId)
      .then(setGraph)
      .catch((e) => setError(errMessage(e)));
  }, [campaignId, lotId]);

  const layout = useMemo(() => {
    const byTier = new Map<number, typeof graph.nodes>();
    for (const n of graph.nodes) {
      const list = byTier.get(n.tier) ?? [];
      list.push(n);
      byTier.set(n.tier, list);
    }
    const tiers = [...byTier.keys()].sort((a, b) => a - b);
    const width = 900;
    const height = Math.max(480, tiers.length * 110 + 80);
    const positions = new Map<number, { x: number; y: number }>();

    tiers.forEach((tier, ti) => {
      const nodes = byTier.get(tier) ?? [];
      const y = 70 + ti * 110;
      nodes.forEach((n, ni) => {
        const x = ((ni + 1) / (nodes.length + 1)) * width;
        positions.set(n.id, { x, y });
      });
    });

    return { width, height, positions };
  }, [graph]);

  if (error) return <div className="error">{error}</div>;

  return (
    <div className="panel stack">
      <div className="page-head" style={{ marginBottom: 0 }}>
        <div>
          <h2 style={{ margin: 0 }}>Link graph</h2>
          <p className="muted">
            Nodes = articles · edges = Link (lower tier → higher / money-side).
          </p>
        </div>
        <span className="badge">
          {graph.nodes.length} nodes · {graph.edges.length} edges
        </span>
      </div>
      <div className="graph-canvas" style={{ height: layout.height }}>
        <svg className="graph-svg" viewBox={`0 0 ${layout.width} ${layout.height}`}>
          {graph.edges.map((e) => {
            const a = layout.positions.get(e.from);
            const b = layout.positions.get(e.to);
            if (!a || !b) return null;
            return (
              <g key={e.id}>
                <line
                  x1={a.x}
                  y1={a.y}
                  x2={b.x}
                  y2={b.y}
                  stroke={e.status === "done" ? "#0f6e63" : "#8a9bab"}
                  strokeWidth={2}
                  markerEnd="url(#arrow)"
                />
              </g>
            );
          })}
          <defs>
            <marker
              id="arrow"
              markerWidth="8"
              markerHeight="8"
              refX="6"
              refY="3"
              orient="auto"
            >
              <path d="M0,0 L6,3 L0,6 Z" fill="#0f6e63" />
            </marker>
          </defs>
        </svg>
        {graph.nodes.map((n) => {
          const p = layout.positions.get(n.id);
          if (!p) return null;
          return (
            <div
              key={n.id}
              className="graph-node"
              style={{ left: `${(p.x / layout.width) * 100}%`, top: p.y }}
              title={n.url || n.label}
            >
              <div className="tier">T{n.tier}</div>
              <div>{n.label}</div>
            </div>
          );
        })}
        {graph.nodes.length === 0 && (
          <div className="muted" style={{ padding: "2rem" }}>
            No articles to plot yet.
          </div>
        )}
      </div>
    </div>
  );
}
