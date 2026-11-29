import { FormEvent, useEffect, useMemo, useState } from "react";
import { useSearchParams } from "react-router-dom";
import { api, errMessage } from "../api";
import type { Account, Article, Campaign, Lot, PublishAndLinkResult } from "../types";

export function PostLinkPage() {
  const [params] = useSearchParams();
  const [campaigns, setCampaigns] = useState<Campaign[]>([]);
  const [lots, setLots] = useState<Lot[]>([]);
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [articles, setArticles] = useState<Article[]>([]);
  const [result, setResult] = useState<PublishAndLinkResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const [form, setForm] = useState({
    campaignId: params.get("campaignId") || "",
    lotId: "",
    publishAccountId: "",
    publishUrl: "",
    publishTitle: "",
    publishKeyword: "",
    publishTier: 1,
    mode: "new" as "new" | "existing",
    linkFromArticleId: "",
    linkFromAccountId: "",
    linkFromUrl: "",
    linkFromTier: 2,
    linkFromTitle: "",
    anchorText: "",
    markLinkDone: true,
  });

  useEffect(() => {
    Promise.all([api.listCampaigns(), api.listAccounts()])
      .then(([c, a]) => {
        setCampaigns(c);
        setAccounts(a);
        if (!form.campaignId && c[0]) {
          setForm((f) => ({ ...f, campaignId: String(c[0].id) }));
        }
      })
      .catch((e) => setError(errMessage(e)));
  }, []);

  useEffect(() => {
    const cid = Number(form.campaignId);
    if (!cid) return;
    Promise.all([api.listLots(cid), api.listArticles(cid)])
      .then(([l, a]) => {
        setLots(l);
        setArticles(a);
      })
      .catch((e) => setError(errMessage(e)));
  }, [form.campaignId]);

  const existingTargets = useMemo(
    () => articles.filter((a) => a.url),
    [articles],
  );

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    setError(null);
    setResult(null);
    try {
      const payload: Record<string, unknown> = {
        campaignId: Number(form.campaignId),
        lotId: form.lotId ? Number(form.lotId) : null,
        publishAccountId: Number(form.publishAccountId),
        publishUrl: form.publishUrl,
        publishTitle: form.publishTitle || null,
        publishKeyword: form.publishKeyword || null,
        publishTier: Number(form.publishTier),
        anchorText: form.anchorText || form.publishKeyword || null,
        markLinkDone: form.markLinkDone,
      };

      if (form.mode === "existing" && form.linkFromArticleId) {
        payload.linkFromArticleId = Number(form.linkFromArticleId);
      } else if (form.linkFromUrl) {
        payload.linkFromAccountId = form.linkFromAccountId
          ? Number(form.linkFromAccountId)
          : null;
        payload.linkFromUrl = form.linkFromUrl;
        payload.linkFromTier = Number(form.linkFromTier);
        payload.linkFromTitle = form.linkFromTitle || null;
        payload.linkFromKeyword = form.publishKeyword || null;
      }

      const res = await api.publishAndLink(payload);
      setResult(res);
    } catch (err) {
      setError(errMessage(err));
    }
  }

  return (
    <div>
      <div className="page-head">
        <div>
          <h1>Postează + leagă</h1>
          <p>
            Step 1: register the article on site A. Step 2: create a Link from
            site B → A and mark it done.
          </p>
        </div>
      </div>

      {error && <div className="error">{error}</div>}
      {result && (
        <div className="success">
          Published article #{result.publishedArticle.id}
          {result.link
            ? ` · Link #${result.link.id} (${result.link.status}) from #${result.link.fromArticleId}`
            : " · no link created"}
        </div>
      )}

      <form className="panel steps" onSubmit={onSubmit}>
        <div className="step stack">
          <h3>0. Campaign</h3>
          <div className="grid-2">
            <label>
              Campaign
              <select
                value={form.campaignId}
                onChange={(e) =>
                  setForm({ ...form, campaignId: e.target.value })
                }
                required
              >
                <option value="">Select…</option>
                {campaigns.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Lot (optional)
              <select
                value={form.lotId}
                onChange={(e) => setForm({ ...form, lotId: e.target.value })}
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
        </div>

        <div className="step stack">
          <h3>1. Publish / register on site A</h3>
          <div className="grid-2">
            <label>
              Account (site A)
              <select
                value={form.publishAccountId}
                onChange={(e) =>
                  setForm({ ...form, publishAccountId: e.target.value })
                }
                required
              >
                <option value="">Select…</option>
                {accounts.map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.platformName} / {a.username}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Tier
              <input
                type="number"
                min={1}
                max={10}
                value={form.publishTier}
                onChange={(e) =>
                  setForm({ ...form, publishTier: Number(e.target.value) })
                }
              />
            </label>
          </div>
          <label>
            Published URL
            <input
              value={form.publishUrl}
              onChange={(e) =>
                setForm({ ...form, publishUrl: e.target.value })
              }
              placeholder="https://site-a.example/post"
              required
            />
          </label>
          <div className="grid-2">
            <label>
              Title
              <input
                value={form.publishTitle}
                onChange={(e) =>
                  setForm({ ...form, publishTitle: e.target.value })
                }
              />
            </label>
            <label>
              SEO keyword / anchor
              <input
                value={form.publishKeyword}
                onChange={(e) =>
                  setForm({ ...form, publishKeyword: e.target.value })
                }
              />
            </label>
          </div>
        </div>

        <div className="step stack">
          <h3>2. Link from site B → A</h3>
          <label>
            Mode
            <select
              value={form.mode}
              onChange={(e) =>
                setForm({
                  ...form,
                  mode: e.target.value as "new" | "existing",
                })
              }
            >
              <option value="new">Create / register linking article on B</option>
              <option value="existing">Use existing article as B</option>
            </select>
          </label>

          {form.mode === "existing" ? (
            <label>
              From article (B)
              <select
                value={form.linkFromArticleId}
                onChange={(e) =>
                  setForm({ ...form, linkFromArticleId: e.target.value })
                }
              >
                <option value="">Skip link</option>
                {existingTargets.map((a) => (
                  <option key={a.id} value={a.id}>
                    T{a.tier} · {a.seoKeyword || a.title || a.url}
                  </option>
                ))}
              </select>
            </label>
          ) : (
            <>
              <div className="grid-2">
                <label>
                  Account (site B)
                  <select
                    value={form.linkFromAccountId}
                    onChange={(e) =>
                      setForm({ ...form, linkFromAccountId: e.target.value })
                    }
                  >
                    <option value="">Optional</option>
                    {accounts.map((a) => (
                      <option key={a.id} value={a.id}>
                        {a.platformName} / {a.username}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  Tier on B
                  <input
                    type="number"
                    min={1}
                    max={10}
                    value={form.linkFromTier}
                    onChange={(e) =>
                      setForm({
                        ...form,
                        linkFromTier: Number(e.target.value),
                      })
                    }
                  />
                </label>
              </div>
              <label>
                URL on site B (page that contains the link)
                <input
                  value={form.linkFromUrl}
                  onChange={(e) =>
                    setForm({ ...form, linkFromUrl: e.target.value })
                  }
                  placeholder="Leave empty to skip link step"
                />
              </label>
              <label>
                Title on B
                <input
                  value={form.linkFromTitle}
                  onChange={(e) =>
                    setForm({ ...form, linkFromTitle: e.target.value })
                  }
                />
              </label>
            </>
          )}

          <label>
            Anchor text
            <input
              value={form.anchorText}
              onChange={(e) =>
                setForm({ ...form, anchorText: e.target.value })
              }
              placeholder="Defaults to SEO keyword"
            />
          </label>
          <label style={{ display: "flex", gap: "0.5rem", alignItems: "center" }}>
            <input
              type="checkbox"
              checked={form.markLinkDone}
              onChange={(e) =>
                setForm({ ...form, markLinkDone: e.target.checked })
              }
              style={{ width: "auto" }}
            />
            Mark link as done
          </label>
        </div>

        <button className="primary" type="submit">
          Save publish + link
        </button>
      </form>
    </div>
  );
}
