import { FormEvent, useEffect, useMemo, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { api, errMessage } from "../api";
import type { Article, Campaign, Lot } from "../types";
import { LinkGraphView } from "../components/LinkGraphView";

export function CampaignDetailPage() {
  const { id } = useParams();
  const campaignId = Number(id);
  const [campaign, setCampaign] = useState<Campaign | null>(null);
  const [lots, setLots] = useState<Lot[]>([]);
  const [articles, setArticles] = useState<Article[]>([]);
  const [lotFilter, setLotFilter] = useState<number | "all">("all");
  const [lotName, setLotName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [tab, setTab] = useState<"articles" | "graph">("articles");

  const [draft, setDraft] = useState({
    tier: 1,
    url: "",
    title: "",
    seoKeyword: "",
    lotId: "" as string | number,
    status: "draft",
  });

  async function refresh() {
    const [c, l, a] = await Promise.all([
      api.getCampaign(campaignId),
      api.listLots(campaignId),
      api.listArticles(
        campaignId,
        lotFilter === "all" ? null : lotFilter,
      ),
    ]);
    setCampaign(c);
    setLots(l);
    setArticles(a);
  }

  useEffect(() => {
    if (!Number.isFinite(campaignId)) return;
    refresh().catch((e) => setError(errMessage(e)));
  }, [campaignId, lotFilter]);

  const tierSummary = useMemo(() => {
    const map = new Map<number, number>();
    for (const a of articles) {
      map.set(a.tier, (map.get(a.tier) ?? 0) + 1);
    }
    return [...map.entries()].sort((a, b) => a[0] - b[0]);
  }, [articles]);

  async function addLot(e: FormEvent) {
    e.preventDefault();
    await api.createLot({ campaignId, name: lotName });
    setLotName("");
    await refresh();
  }

  async function addArticle(e: FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      await api.createArticle({
        campaignId,
        tier: Number(draft.tier),
        url: draft.url || undefined,
        title: draft.title || undefined,
        seoKeyword: draft.seoKeyword || undefined,
        lotId: draft.lotId === "" ? null : Number(draft.lotId),
        status: draft.status,
      });
      setDraft({
        tier: 1,
        url: "",
        title: "",
        seoKeyword: "",
        lotId: "",
        status: "draft",
      });
      await refresh();
    } catch (err) {
      setError(errMessage(err));
    }
  }

  if (!campaign) {
    return <div className="muted">Loading…</div>;
  }

  return (
    <div>
      <div className="page-head">
        <div>
          <p className="muted">
            <Link to="/">Campaigns</Link> / {campaign.name}
          </p>
          <h1>{campaign.name}</h1>
          <p>
            {campaign.niche || "No niche"} ·{" "}
            {campaign.moneySiteUrl || "no money site URL"}
          </p>
        </div>
        <div className="actions">
          <div className="segmented">
            <button
              className={tab === "articles" ? "active" : ""}
              onClick={() => setTab("articles")}
              type="button"
            >
              Articles
            </button>
            <button
              className={tab === "graph" ? "active" : ""}
              onClick={() => setTab("graph")}
              type="button"
            >
              Link graph
            </button>
          </div>
          <Link to={`/post-link?campaignId=${campaign.id}`}>
            <button type="button">Postează + leagă</button>
          </Link>
        </div>
      </div>

      {error && <div className="error">{error}</div>}

      <div className="toolbar">
        {tierSummary.map(([tier, count]) => (
          <span key={tier} className="badge ok">
            tier {tier}: {count}
          </span>
        ))}
        <label style={{ minWidth: 160 }}>
          Lot filter
          <select
            value={lotFilter === "all" ? "all" : String(lotFilter)}
            onChange={(e) =>
              setLotFilter(
                e.target.value === "all" ? "all" : Number(e.target.value),
              )
            }
          >
            <option value="all">All lots</option>
            {lots.map((l) => (
              <option key={l.id} value={l.id}>
                {l.name}
              </option>
            ))}
          </select>
        </label>
      </div>

      {tab === "graph" ? (
        <LinkGraphView
          campaignId={campaignId}
          lotId={lotFilter === "all" ? null : lotFilter}
        />
      ) : (
        <div className="grid-2">
          <div className="stack">
            <form className="panel stack" onSubmit={addLot}>
              <h2>Lots</h2>
              <div className="muted">
                {lots.map((l) => l.name).join(" · ") || "No lots yet"}
              </div>
              <label>
                New lot name
                <input
                  value={lotName}
                  onChange={(e) => setLotName(e.target.value)}
                  placeholder="Lot 1"
                  required
                />
              </label>
              <button type="submit">Add lot</button>
            </form>

            <form className="panel stack" onSubmit={addArticle}>
              <h2>Add article</h2>
              <div className="grid-2">
                <label>
                  Tier
                  <input
                    type="number"
                    min={1}
                    max={10}
                    value={draft.tier}
                    onChange={(e) =>
                      setDraft({ ...draft, tier: Number(e.target.value) })
                    }
                  />
                </label>
                <label>
                  Lot
                  <select
                    value={draft.lotId}
                    onChange={(e) =>
                      setDraft({ ...draft, lotId: e.target.value })
                    }
                  >
                    <option value="">—</option>
                    {lots.map((l) => (
                      <option key={l.id} value={l.id}>
                        {l.name}
                      </option>
                    ))}
                  </select>
                </label>
              </div>
              <label>
                URL
                <input
                  value={draft.url}
                  onChange={(e) => setDraft({ ...draft, url: e.target.value })}
                />
              </label>
              <label>
                Title
                <input
                  value={draft.title}
                  onChange={(e) => setDraft({ ...draft, title: e.target.value })}
                />
              </label>
              <label>
                SEO keyword
                <input
                  value={draft.seoKeyword}
                  onChange={(e) =>
                    setDraft({ ...draft, seoKeyword: e.target.value })
                  }
                />
              </label>
              <label>
                Status
                <select
                  value={draft.status}
                  onChange={(e) =>
                    setDraft({ ...draft, status: e.target.value })
                  }
                >
                  <option value="draft">draft</option>
                  <option value="published">published</option>
                  <option value="linked">linked</option>
                </select>
              </label>
              <button className="primary" type="submit">
                Save article
              </button>
            </form>
          </div>

          <div className="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Lot</th>
                  <th>Tier</th>
                  <th>Keyword / title</th>
                  <th>URL</th>
                  <th>Account</th>
                  <th>In/Out</th>
                  <th>Status</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {articles.map((a) => (
                  <tr key={a.id}>
                    <td>{a.lotName || "—"}</td>
                    <td>{a.tier}</td>
                    <td>
                      <div>{a.seoKeyword || a.title || "—"}</div>
                      {a.title && a.seoKeyword && (
                        <div className="muted">{a.title}</div>
                      )}
                    </td>
                    <td>
                      {a.url ? (
                        <a href={a.url} target="_blank" rel="noreferrer">
                          open
                        </a>
                      ) : (
                        "—"
                      )}
                    </td>
                    <td>{a.accountUsername || "—"}</td>
                    <td>
                      {a.inboundCount}/{a.outboundCount}
                    </td>
                    <td>
                      <span
                        className={`badge ${
                          a.status === "linked"
                            ? "ok"
                            : a.status === "published"
                              ? "warn"
                              : ""
                        }`}
                      >
                        {a.status}
                      </span>
                    </td>
                    <td>
                      <button
                        className="danger"
                        onClick={async () => {
                          await api.deleteArticle(a.id);
                          await refresh();
                        }}
                      >
                        Delete
                      </button>
                    </td>
                  </tr>
                ))}
                {articles.length === 0 && (
                  <tr>
                    <td colSpan={8} className="muted">
                      No articles in this view.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </div>
  );
}
