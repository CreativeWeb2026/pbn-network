import type {
  Account,
  Article,
  Campaign,
  ImportSummary,
  Link,
  LinkGraph,
  Lot,
  Platform,
  PublishAndLinkResult,
  VaultStatus,
} from "./types";

/** Sample data for Vite UI demos / screenshots when Tauri is unavailable. */
const campaigns: Campaign[] = [
  {
    id: 1,
    name: "Power Cleaning",
    niche: "Home services · RO",
    moneySiteUrl: "https://example-money.ro",
    notes: null,
    createdAt: "2026-03-12T10:00:00Z",
  },
  {
    id: 2,
    name: "Dental Care Cluj",
    niche: "Healthcare",
    moneySiteUrl: "https://dental-example.ro",
    notes: null,
    createdAt: "2026-04-01T09:00:00Z",
  },
];

const lots: Lot[] = [
  { id: 1, campaignId: 1, name: "Lot 1", sortOrder: 1 },
  { id: 2, campaignId: 1, name: "Lot 2", sortOrder: 2 },
];

const platforms: Platform[] = [
  {
    id: 1,
    name: "BlogSpot RO",
    baseUrl: "https://blogspot.example",
    loginUrl: "https://blogspot.example/login",
    notes: null,
  },
  {
    id: 2,
    name: "WP Niche A",
    baseUrl: "https://wp-a.example",
    loginUrl: "https://wp-a.example/wp-admin",
    notes: null,
  },
];

const accounts: Account[] = [
  {
    id: 1,
    platformId: 1,
    username: "pbn.clean.01",
    email: "clean01@example.com",
    notes: "Lot 1 primary",
    hasPassword: true,
    platformName: "BlogSpot RO",
  },
  {
    id: 2,
    platformId: 2,
    username: "editor.tier2",
    email: "tier2@example.com",
    notes: null,
    hasPassword: true,
    platformName: "WP Niche A",
  },
  {
    id: 3,
    platformId: 1,
    username: "pbn.clean.02",
    email: null,
    notes: "spare",
    hasPassword: false,
    platformName: "BlogSpot RO",
  },
];

const articles: Article[] = [
  {
    id: 10,
    campaignId: 1,
    lotId: 1,
    accountId: 1,
    url: "https://site-a.example/curatare-apartamente",
    title: "Curățare apartamente București",
    seoKeyword: "curatare apartamente",
    tier: 1,
    status: "linked",
    inboundCount: 2,
    outboundCount: 0,
    accountUsername: "pbn.clean.01",
    lotName: "Lot 1",
  },
  {
    id: 11,
    campaignId: 1,
    lotId: 1,
    accountId: 2,
    url: "https://site-b.example/ghid-curatenie",
    title: "Ghid curățenie profundă",
    seoKeyword: "ghid curatenie",
    tier: 2,
    status: "published",
    inboundCount: 1,
    outboundCount: 1,
    accountUsername: "editor.tier2",
    lotName: "Lot 1",
  },
  {
    id: 12,
    campaignId: 1,
    lotId: 2,
    accountId: 3,
    url: "https://site-c.example/sfaturi",
    title: "Sfaturi pentru birouri",
    seoKeyword: "curatenie birouri",
    tier: 3,
    status: "draft",
    inboundCount: 0,
    outboundCount: 1,
    accountUsername: "pbn.clean.02",
    lotName: "Lot 2",
  },
];

const links: Link[] = [
  {
    id: 100,
    fromArticleId: 11,
    toArticleId: 10,
    anchorText: "curatare apartamente",
    status: "done",
    fromUrl: articles[1].url,
    toUrl: articles[0].url,
    fromTier: 2,
    toTier: 1,
  },
  {
    id: 101,
    fromArticleId: 12,
    toArticleId: 11,
    anchorText: "ghid curatenie",
    status: "planned",
    fromUrl: articles[2].url,
    toUrl: articles[1].url,
    fromTier: 3,
    toTier: 2,
  },
];

let vault: VaultStatus = {
  initialized: true,
  unlocked: false,
  remembered: false,
};
let rememberedPassword: string | null = null;
let nextId = 200;

function delay<T>(value: T): Promise<T> {
  return Promise.resolve(value);
}

export const demoApi = {
  vaultStatus: () => delay({ ...vault, remembered: rememberedPassword !== null }),
  vaultInitialize: async (password: string, remember = false) => {
    if (password.length < 8) throw new Error("Master password must be at least 8 characters");
    if (remember) rememberedPassword = password;
    vault = { initialized: true, unlocked: true, remembered: rememberedPassword !== null };
  },
  vaultUnlock: async (password: string, remember = false) => {
    if (!password) throw new Error("Password required");
    if (remember) rememberedPassword = password;
    vault = { ...vault, unlocked: true, remembered: rememberedPassword !== null };
  },
  vaultUnlockRemembered: async () => {
    if (!rememberedPassword) return false;
    vault = { ...vault, unlocked: true, remembered: true };
    return true;
  },
  vaultForgetRemembered: async () => {
    rememberedPassword = null;
    vault = { ...vault, remembered: false };
  },
  vaultLock: async () => {
    vault = { ...vault, unlocked: false };
  },

  listCampaigns: () => delay([...campaigns]),
  getCampaign: (id: number) => {
    const c = campaigns.find((x) => x.id === id);
    if (!c) return Promise.reject("Campaign not found");
    return delay({ ...c });
  },
  createCampaign: (input: {
    name: string;
    moneySiteUrl?: string;
    niche?: string;
    notes?: string;
  }) => {
    const c: Campaign = {
      id: ++nextId,
      name: input.name,
      moneySiteUrl: input.moneySiteUrl ?? null,
      niche: input.niche ?? null,
      notes: input.notes ?? null,
      createdAt: new Date().toISOString(),
    };
    campaigns.push(c);
    return delay(c);
  },
  updateCampaign: (
    id: number,
    input: {
      name: string;
      moneySiteUrl?: string;
      niche?: string;
      notes?: string;
    },
  ) => {
    const c = campaigns.find((x) => x.id === id);
    if (!c) return Promise.reject("Campaign not found");
    Object.assign(c, {
      name: input.name,
      moneySiteUrl: input.moneySiteUrl ?? null,
      niche: input.niche ?? null,
      notes: input.notes ?? null,
    });
    return delay({ ...c });
  },
  deleteCampaign: async (id: number) => {
    const i = campaigns.findIndex((x) => x.id === id);
    if (i >= 0) campaigns.splice(i, 1);
  },

  listLots: (campaignId: number) =>
    delay(lots.filter((l) => l.campaignId === campaignId).map((l) => ({ ...l }))),
  createLot: (input: { campaignId: number; name: string; sortOrder?: number }) => {
    const l: Lot = {
      id: ++nextId,
      campaignId: input.campaignId,
      name: input.name,
      sortOrder: input.sortOrder ?? lots.length + 1,
    };
    lots.push(l);
    return delay(l);
  },
  updateLot: (id: number, name: string, sortOrder: number) => {
    const l = lots.find((x) => x.id === id);
    if (!l) return Promise.reject("Lot not found");
    l.name = name;
    l.sortOrder = sortOrder;
    return delay({ ...l });
  },
  deleteLot: async (id: number) => {
    const i = lots.findIndex((x) => x.id === id);
    if (i >= 0) lots.splice(i, 1);
  },

  listPlatforms: () => delay(platforms.map((p) => ({ ...p }))),
  createPlatform: (input: {
    name: string;
    baseUrl?: string;
    loginUrl?: string;
    notes?: string;
  }) => {
    const p: Platform = {
      id: ++nextId,
      name: input.name,
      baseUrl: input.baseUrl ?? null,
      loginUrl: input.loginUrl ?? null,
      notes: input.notes ?? null,
    };
    platforms.push(p);
    return delay(p);
  },
  updatePlatform: (
    id: number,
    input: {
      name: string;
      baseUrl?: string;
      loginUrl?: string;
      notes?: string;
    },
  ) => {
    const p = platforms.find((x) => x.id === id);
    if (!p) return Promise.reject("Platform not found");
    Object.assign(p, {
      name: input.name,
      baseUrl: input.baseUrl ?? null,
      loginUrl: input.loginUrl ?? null,
      notes: input.notes ?? null,
    });
    return delay({ ...p });
  },
  deletePlatform: async (id: number) => {
    const i = platforms.findIndex((x) => x.id === id);
    if (i >= 0) platforms.splice(i, 1);
  },

  listAccounts: (search?: string) => {
    const q = (search ?? "").trim().toLowerCase();
    const rows = accounts.filter((a) => {
      if (!q) return true;
      return (
        a.username.toLowerCase().includes(q) ||
        (a.email ?? "").toLowerCase().includes(q) ||
        (a.platformName ?? "").toLowerCase().includes(q)
      );
    });
    return delay(rows.map((a) => ({ ...a })));
  },
  createAccount: (input: {
    platformId: number;
    username: string;
    email?: string;
    password?: string;
    notes?: string;
  }) => {
    const platform = platforms.find((p) => p.id === input.platformId);
    const a: Account = {
      id: ++nextId,
      platformId: input.platformId,
      username: input.username,
      email: input.email ?? null,
      notes: input.notes ?? null,
      hasPassword: Boolean(input.password),
      platformName: platform?.name ?? null,
    };
    accounts.push(a);
    return delay(a);
  },
  updateAccount: (
    id: number,
    input: {
      platformId: number;
      username: string;
      email?: string;
      password?: string;
      notes?: string;
    },
  ) => {
    const a = accounts.find((x) => x.id === id);
    if (!a) return Promise.reject("Account not found");
    const platform = platforms.find((p) => p.id === input.platformId);
    Object.assign(a, {
      platformId: input.platformId,
      username: input.username,
      email: input.email ?? null,
      notes: input.notes ?? null,
      hasPassword: input.password ? true : a.hasPassword,
      platformName: platform?.name ?? null,
    });
    return delay({ ...a });
  },
  deleteAccount: async (id: number) => {
    const i = accounts.findIndex((x) => x.id === id);
    if (i >= 0) accounts.splice(i, 1);
  },
  revealPassword: async () => "demo-password-not-real",

  listArticles: (campaignId: number, lotId?: number | null) => {
    const rows = articles.filter(
      (a) => a.campaignId === campaignId && (lotId == null || a.lotId === lotId),
    );
    return delay(rows.map((a) => ({ ...a })));
  },
  createArticle: (input: {
    campaignId: number;
    lotId?: number | null;
    accountId?: number | null;
    url?: string;
    title?: string;
    seoKeyword?: string;
    tier: number;
    status?: string;
  }) => {
    const lot = lots.find((l) => l.id === input.lotId);
    const a: Article = {
      id: ++nextId,
      campaignId: input.campaignId,
      lotId: input.lotId ?? null,
      accountId: input.accountId ?? null,
      url: input.url ?? null,
      title: input.title ?? null,
      seoKeyword: input.seoKeyword ?? null,
      tier: input.tier,
      status: input.status ?? "draft",
      inboundCount: 0,
      outboundCount: 0,
      accountUsername: null,
      lotName: lot?.name ?? null,
    };
    articles.push(a);
    return delay(a);
  },
  updateArticle: (
    id: number,
    input: {
      campaignId: number;
      lotId?: number | null;
      accountId?: number | null;
      url?: string;
      title?: string;
      seoKeyword?: string;
      tier: number;
      status?: string;
    },
  ) => {
    const a = articles.find((x) => x.id === id);
    if (!a) return Promise.reject("Article not found");
    const lot = lots.find((l) => l.id === input.lotId);
    Object.assign(a, {
      ...input,
      lotId: input.lotId ?? null,
      accountId: input.accountId ?? null,
      url: input.url ?? null,
      title: input.title ?? null,
      seoKeyword: input.seoKeyword ?? null,
      status: input.status ?? a.status,
      lotName: lot?.name ?? null,
    });
    return delay({ ...a });
  },
  deleteArticle: async (id: number) => {
    const i = articles.findIndex((x) => x.id === id);
    if (i >= 0) articles.splice(i, 1);
  },

  listLinks: (campaignId: number) => {
    const ids = new Set(articles.filter((a) => a.campaignId === campaignId).map((a) => a.id));
    return delay(links.filter((l) => ids.has(l.fromArticleId) || ids.has(l.toArticleId)).map((l) => ({ ...l })));
  },
  createLink: (input: {
    fromArticleId: number;
    toArticleId: number;
    anchorText?: string;
    status?: string;
  }) => {
    const l: Link = {
      id: ++nextId,
      fromArticleId: input.fromArticleId,
      toArticleId: input.toArticleId,
      anchorText: input.anchorText ?? null,
      status: input.status ?? "planned",
    };
    links.push(l);
    return delay(l);
  },
  updateLinkStatus: (id: number, status: string) => {
    const l = links.find((x) => x.id === id);
    if (!l) return Promise.reject("Link not found");
    l.status = status;
    return delay({ ...l });
  },
  deleteLink: async (id: number) => {
    const i = links.findIndex((x) => x.id === id);
    if (i >= 0) links.splice(i, 1);
  },

  publishAndLink: async (input: Record<string, unknown>): Promise<PublishAndLinkResult> => {
    const published = await demoApi.createArticle({
      campaignId: Number(input.campaignId),
      lotId: (input.lotId as number | null) ?? null,
      accountId: (input.publishAccountId as number) ?? null,
      url: String(input.publishUrl ?? ""),
      title: (input.publishTitle as string) ?? undefined,
      seoKeyword: (input.publishKeyword as string) ?? undefined,
      tier: Number(input.publishTier ?? 1),
      status: "published",
    });
    return { publishedArticle: published, linkingArticle: null, link: null };
  },

  getCampaignGraph: async (
    campaignId: number,
    lotId?: number | null,
  ): Promise<LinkGraph> => {
    const nodes = articles
      .filter((a) => a.campaignId === campaignId && (lotId == null || a.lotId === lotId))
      .map((a) => ({
        id: a.id,
        label: a.seoKeyword || a.title || a.url || `#${a.id}`,
        tier: a.tier,
        lotId: a.lotId,
        status: a.status,
        url: a.url,
      }));
    const idSet = new Set(nodes.map((n) => n.id));
    const edges = links
      .filter((e) => idSet.has(e.fromArticleId) && idSet.has(e.toArticleId))
      .map((e) => ({
        id: e.id,
        from: e.fromArticleId,
        to: e.toArticleId,
        status: e.status,
        anchorText: e.anchorText,
      }));
    return { nodes, edges };
  },

  listExcelSheets: async () => ["Power Cleaning", "Dental Care Cluj"],
  importExcelSheet: async (): Promise<ImportSummary> => ({
    campaignId: 1,
    campaignName: "Power Cleaning",
    lots: 2,
    articles: 3,
    platforms: 2,
    accounts: 3,
    links: 2,
    warnings: [],
  }),
};

export function isUiDemo(): boolean {
  return import.meta.env.VITE_UI_DEMO === "1";
}
