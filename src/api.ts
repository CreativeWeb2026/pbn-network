import { invoke } from "@tauri-apps/api/core";
import { demoApi, isUiDemo } from "./demoApi";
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

type ApiSurface = {
  vaultStatus: () => Promise<VaultStatus>;
  vaultInitialize: (password: string, remember?: boolean) => Promise<void>;
  vaultUnlock: (password: string, remember?: boolean) => Promise<void>;
  vaultUnlockRemembered: () => Promise<boolean>;
  vaultForgetRemembered: () => Promise<void>;
  vaultLock: () => Promise<void>;
  listCampaigns: () => Promise<Campaign[]>;
  getCampaign: (id: number) => Promise<Campaign>;
  createCampaign: (input: {
    name: string;
    moneySiteUrl?: string;
    niche?: string;
    notes?: string;
  }) => Promise<Campaign>;
  updateCampaign: (
    id: number,
    input: {
      name: string;
      moneySiteUrl?: string;
      niche?: string;
      notes?: string;
    },
  ) => Promise<Campaign>;
  deleteCampaign: (id: number) => Promise<void>;
  listLots: (campaignId: number) => Promise<Lot[]>;
  createLot: (input: {
    campaignId: number;
    name: string;
    sortOrder?: number;
  }) => Promise<Lot>;
  updateLot: (id: number, name: string, sortOrder: number) => Promise<Lot>;
  deleteLot: (id: number) => Promise<void>;
  listPlatforms: () => Promise<Platform[]>;
  createPlatform: (input: {
    name: string;
    baseUrl?: string;
    loginUrl?: string;
    notes?: string;
  }) => Promise<Platform>;
  updatePlatform: (
    id: number,
    input: {
      name: string;
      baseUrl?: string;
      loginUrl?: string;
      notes?: string;
    },
  ) => Promise<Platform>;
  deletePlatform: (id: number) => Promise<void>;
  listAccounts: (search?: string) => Promise<Account[]>;
  createAccount: (input: {
    platformId: number;
    username: string;
    email?: string;
    password?: string;
    notes?: string;
  }) => Promise<Account>;
  updateAccount: (
    id: number,
    input: {
      platformId: number;
      username: string;
      email?: string;
      password?: string;
      notes?: string;
    },
  ) => Promise<Account>;
  deleteAccount: (id: number) => Promise<void>;
  revealPassword: (id: number) => Promise<string>;
  listArticles: (campaignId: number, lotId?: number | null) => Promise<Article[]>;
  createArticle: (input: {
    campaignId: number;
    lotId?: number | null;
    accountId?: number | null;
    url?: string;
    title?: string;
    seoKeyword?: string;
    tier: number;
    status?: string;
  }) => Promise<Article>;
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
  ) => Promise<Article>;
  deleteArticle: (id: number) => Promise<void>;
  listLinks: (campaignId: number) => Promise<Link[]>;
  createLink: (input: {
    fromArticleId: number;
    toArticleId: number;
    anchorText?: string;
    status?: string;
  }) => Promise<Link>;
  updateLinkStatus: (id: number, status: string) => Promise<Link>;
  deleteLink: (id: number) => Promise<void>;
  publishAndLink: (input: Record<string, unknown>) => Promise<PublishAndLinkResult>;
  getCampaignGraph: (
    campaignId: number,
    lotId?: number | null,
    minTier?: number,
    maxTier?: number,
  ) => Promise<LinkGraph>;
  listExcelSheets: (path: string) => Promise<string[]>;
  importExcelSheet: (
    path: string,
    sheetName?: string | null,
  ) => Promise<ImportSummary>;
};

const tauriApi: ApiSurface = {
  vaultStatus: () => invoke<VaultStatus>("vault_status"),
  vaultInitialize: (password: string, remember = false) =>
    invoke<void>("vault_initialize", { password, remember }),
  vaultUnlock: (password: string, remember = false) =>
    invoke<void>("vault_unlock", { password, remember }),
  vaultUnlockRemembered: () => invoke<boolean>("vault_unlock_remembered"),
  vaultForgetRemembered: () => invoke<void>("vault_forget_remembered"),
  vaultLock: () => invoke<void>("vault_lock"),

  listCampaigns: () => invoke<Campaign[]>("list_campaigns"),
  getCampaign: (id: number) => invoke<Campaign>("get_campaign", { id }),
  createCampaign: (input) => invoke<Campaign>("create_campaign", { input }),
  updateCampaign: (id, input) =>
    invoke<Campaign>("update_campaign", { id, input }),
  deleteCampaign: (id: number) => invoke<void>("delete_campaign", { id }),

  listLots: (campaignId: number) =>
    invoke<Lot[]>("list_lots", { campaignId }),
  createLot: (input) => invoke<Lot>("create_lot", { input }),
  updateLot: (id: number, name: string, sortOrder: number) =>
    invoke<Lot>("update_lot", { id, name, sortOrder }),
  deleteLot: (id: number) => invoke<void>("delete_lot", { id }),

  listPlatforms: () => invoke<Platform[]>("list_platforms"),
  createPlatform: (input) => invoke<Platform>("create_platform", { input }),
  updatePlatform: (id, input) =>
    invoke<Platform>("update_platform", { id, input }),
  deletePlatform: (id: number) => invoke<void>("delete_platform", { id }),

  listAccounts: (search?: string) =>
    invoke<Account[]>("list_accounts", { search: search ?? null }),
  createAccount: (input) => invoke<Account>("create_account", { input }),
  updateAccount: (id, input) =>
    invoke<Account>("update_account", { id, input }),
  deleteAccount: (id: number) => invoke<void>("delete_account", { id }),
  revealPassword: (id: number) =>
    invoke<string>("reveal_account_password", { id }),

  listArticles: (campaignId: number, lotId?: number | null) =>
    invoke<Article[]>("list_articles", {
      campaignId,
      lotId: lotId ?? null,
    }),
  createArticle: (input) => invoke<Article>("create_article", { input }),
  updateArticle: (id, input) =>
    invoke<Article>("update_article", { id, input }),
  deleteArticle: (id: number) => invoke<void>("delete_article", { id }),

  listLinks: (campaignId: number) =>
    invoke<Link[]>("list_links", { campaignId }),
  createLink: (input) => invoke<Link>("create_link", { input }),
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

export const api: ApiSurface = isUiDemo() ? demoApi : tauriApi;

export function errMessage(e: unknown): string {
  if (typeof e === "string") return e;
  if (e && typeof e === "object" && "message" in e) {
    return String((e as { message: unknown }).message);
  }
  return String(e);
}
