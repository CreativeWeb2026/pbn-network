import { FormEvent, useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { api, errMessage } from "../api";
import type { Campaign } from "../types";

export function CampaignsPage() {
  const [campaigns, setCampaigns] = useState<Campaign[]>([]);
  const [name, setName] = useState("");
  const [niche, setNiche] = useState("");
  const [moneySiteUrl, setMoneySiteUrl] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function refresh() {
    setCampaigns(await api.listCampaigns());
  }

  useEffect(() => {
    refresh().catch((e) => setError(errMessage(e)));
  }, []);

  async function onCreate(e: FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      await api.createCampaign({
        name,
        niche: niche || undefined,
        moneySiteUrl: moneySiteUrl || undefined,
      });
      setName("");
      setNiche("");
      setMoneySiteUrl("");
      await refresh();
    } catch (err) {
      setError(errMessage(err));
    }
  }

  return (
    <div>
      <div className="page-head">
        <div>
          <h1>Campaigns</h1>
          <p>Each campaign is a niche / money-site workspace (Excel sheet).</p>
        </div>
      </div>

      {error && <div className="error">{error}</div>}

      <div className="grid-2">
        <form className="panel stack" onSubmit={onCreate}>
          <h2>New campaign</h2>
          <label>
            Name
            <input value={name} onChange={(e) => setName(e.target.value)} required />
          </label>
          <label>
            Niche
            <input value={niche} onChange={(e) => setNiche(e.target.value)} />
          </label>
          <label>
            Money site URL
            <input
              value={moneySiteUrl}
              onChange={(e) => setMoneySiteUrl(e.target.value)}
              placeholder="https://…"
            />
          </label>
          <button className="primary" type="submit">
            Create
          </button>
        </form>

        <div className="campaign-list">
          {campaigns.length === 0 && (
            <div className="panel muted">No campaigns yet — create one or import Excel.</div>
          )}
          {campaigns.map((c) => (
            <Link key={c.id} to={`/campaigns/${c.id}`} className="campaign-item">
              <div>
                <strong>{c.name}</strong>
                <div className="muted">{c.niche || c.moneySiteUrl || "—"}</div>
              </div>
              <span className="badge">open</span>
            </Link>
          ))}
        </div>
      </div>
    </div>
  );
}
