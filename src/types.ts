export type VaultStatus = {
  initialized: boolean;
  unlocked: boolean;
  /** Master password saved in the OS keychain for this device. */
  remembered: boolean;
};

export type Campaign = {
  id: number;
  name: string;
  moneySiteUrl?: string | null;
  niche?: string | null;
  notes?: string | null;
  createdAt: string;
};

export type Lot = {
  id: number;
  campaignId: number;
  name: string;
  sortOrder: number;
};

export type Platform = {
  id: number;
  name: string;
  baseUrl?: string | null;
  loginUrl?: string | null;
  notes?: string | null;
};

export type Account = {
  id: number;
  platformId: number;
  username: string;
  email?: string | null;
  notes?: string | null;
  hasPassword: boolean;
  platformName?: string | null;
};

export type Article = {
  id: number;
  campaignId: number;
  lotId?: number | null;
  accountId?: number | null;
  url?: string | null;
  title?: string | null;
  seoKeyword?: string | null;
  tier: number;
  status: string;
  inboundCount: number;
  outboundCount: number;
  accountUsername?: string | null;
  lotName?: string | null;
};

export type Link = {
  id: number;
  fromArticleId: number;
  toArticleId: number;
  anchorText?: string | null;
  status: string;
  fromUrl?: string | null;
  toUrl?: string | null;
  fromTier?: number | null;
  toTier?: number | null;
};

export type GraphNode = {
  id: number;
  label: string;
  tier: number;
  lotId?: number | null;
  status: string;
  url?: string | null;
};

export type GraphEdge = {
  id: number;
  from: number;
  to: number;
  status: string;
  anchorText?: string | null;
};

export type LinkGraph = {
  nodes: GraphNode[];
  edges: GraphEdge[];
};

export type ImportSummary = {
  campaignId: number;
  campaignName: string;
  lots: number;
  articles: number;
  platforms: number;
  accounts: number;
  links: number;
  warnings: string[];
};

export type PublishAndLinkResult = {
  publishedArticle: Article;
  linkingArticle?: Article | null;
  link?: Link | null;
};
