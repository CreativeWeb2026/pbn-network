import { invoke } from "@tauri-apps/api/core";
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

export const api = {
  vaultStatus: () => invoke<VaultStatus>("vault_status"),
  vaultInitialize: (password: string) =>
    invoke<void>("vault_initialize", { password }),
  vaultUnlock: (password: string) => invoke<void>("vault_unlock", { password }),
  vaultLock: () => invoke<void>("vault_lock"),

  listCampaigns: () => invoke<Campaign[]>("list_campaigns"),
  getCampaign: (id: number) => invoke<Campaign>("get_campaign", { id }),
  createCampaign: (input: {
    name: string;
    moneySiteUrl?: string;
    niche?: string;
    notes?: string;
  }) => invoke<Campaign>("create_campaign", { input }),
  updateCampaign: (
    id: number,
    input: {
      name: string;
      moneySiteUrl?: string;
      niche?: string;
      notes?: string;
    },
  ) => invoke<Campaign>("update_campaign", { id, input }),
  deleteCampaign: (id: number) => invoke<void>("delete_campaign", { id }),

  listLots: (campaignId: number) =>
    invoke<Lot[]>("list_lots", { campaignId }),
  createLot: (input: {
    campaignId: number;
    name: string;
    sortOrder?: number;
  }) => invoke<Lot>("create_lot", { input }),
  updateLot: (id: number, name: string, sortOrder: number) =>
    invoke<Lot>("update_lot", { id, name, sortOrder }),
  deleteLot: (id: number) => invoke<void>("delete_lot", { id }),

  listPlatforms: () => invoke<Platform[]>("list_platforms"),
  createPlatform: (input: {
    name: string;
    baseUrl?: string;
    loginUrl?: string;
    notes?: string;
  }) => invoke<Platform>("create_platform", { input }),
  updatePlatform: (
    id: number,
    input: {
      name: string;
      baseUrl?: string;
      loginUrl?: string;
      notes?: string;
    },
  ) => invoke<Platform>("update_platform", { id, input }),
  deletePlatform: (id: number) => invoke<void>("delete_platform", { id }),

  listAccounts: (search?: string) =>
    invoke<Account[]>("list_accounts", { search: search ?? null }),
  createAccount: (input: {
    platformId: number;
    username: string;
    email?: string;
    password?: string;
    notes?: string;
  }) => invoke<Account>("create_account", { input }),
  updateAccount: (
    id: number,
    input: {
      platformId: number;
      username: string;
      email?: string;
      password?: string;
      notes?: string;
    },
  ) => invoke<Account>("update_account", { id, input }),
  deleteAccount: (id: number) => invoke<void>("delete_account", { id }),
  revealPassword: (id: number) =>
    invoke<string>("reveal_account_password", { id }),

  listArticles: (campaignId: number, lotId?: number | null) =>
    invoke<Article[]>("list_articles", {
      campaignId,
      lotId: lotId ?? null,
    }),
  createArticle: (input: {
    campaignId: number;
    lotId?: number | null;
    accountId?: number | null;
    url?: string;
    title?: string;
    seoKeyword?: string;
    tier: number;
    status?: string;
  }) => invoke<Article>("create_article", { input }),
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
  ) => invoke<Article>("update_article", { id, input }),
  deleteArticle: (id: number) => invoke<void>("delete_article", { id }),

  listLinks: (campaignId: number) =>
    invoke<Link[]>("list_links", { campaignId }),
  createLink: (input: {
    fromArticleId: number;
    toArticleId: number;
    anchorText?: string;
    status?: string;
  }) => invoke<Link>("create_link", { input }),
  updateLinkStatus: (id: number, status: string) =>
    invoke<Link>("update_link_status", { id, status }),
  deleteLink: (id: number) => invoke<void>("delete_link", { id }),

  publishAndLink: (input: Record<string, unknown>) =>
    invoke<PublishAndLinkResult>("publish_and_link", { input }),

  getCampaignGraph: (
    campaignId: number,
    lotId?: number | null,
    minTier?: number,
    maxTier?: number,
  ) =>
    invoke<LinkGraph>("get_campaign_graph", {
      campaignId,
      lotId: lotId ?? null,
      minTier: minTier ?? null,
      maxTier: maxTier ?? null,
    }),

  listExcelSheets: (path: string) =>
    invoke<string[]>("list_excel_sheets", { path }),
  importExcelSheet: (path: string, sheetName?: string | null) =>
    invoke<ImportSummary>("import_excel_sheet", {
      path,
      sheetName: sheetName ?? null,
    }),
};

export function errMessage(e: unknown): string {
  if (typeof e === "string") return e;
  if (e && typeof e === "object" && "message" in e) {
    return String((e as { message: unknown }).message);
  }
  return String(e);
}
