use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Campaign {
    pub id: i64,
    pub name: String,
    pub money_site_url: Option<String>,
    pub niche: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lot {
    pub id: i64,
    pub campaign_id: i64,
    pub name: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Platform {
    pub id: i64,
    pub name: String,
    pub base_url: Option<String>,
    pub login_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: i64,
    pub platform_id: i64,
    pub username: String,
    pub email: Option<String>,
    pub notes: Option<String>,
    pub has_password: bool,
    pub platform_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: i64,
    pub campaign_id: i64,
    pub lot_id: Option<i64>,
    pub account_id: Option<i64>,
    pub url: Option<String>,
    pub title: Option<String>,
    pub seo_keyword: Option<String>,
    pub tier: i64,
    pub status: String,
    pub inbound_count: i64,
    pub outbound_count: i64,
    pub account_username: Option<String>,
    pub lot_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub id: i64,
    pub from_article_id: i64,
    pub to_article_id: i64,
    pub anchor_text: Option<String>,
    pub status: String,
    pub from_url: Option<String>,
    pub to_url: Option<String>,
    pub from_tier: Option<i64>,
    pub to_tier: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    pub id: i64,
    pub label: String,
    pub tier: i64,
    pub lot_id: Option<i64>,
    pub status: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub id: i64,
    pub from: i64,
    pub to: i64,
    pub status: String,
    pub anchor_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub campaign_id: i64,
    pub campaign_name: String,
    pub lots: i64,
    pub articles: i64,
    pub platforms: i64,
    pub accounts: i64,
    pub links: i64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub initialized: bool,
    pub unlocked: bool,
    /// True when a master password is stored in the OS keychain for this device.
    pub remembered: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewCampaign {
    pub name: String,
    pub money_site_url: Option<String>,
    pub niche: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewLot {
    pub campaign_id: i64,
    pub name: String,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPlatform {
    pub name: String,
    pub base_url: Option<String>,
    pub login_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewAccount {
    pub platform_id: i64,
    pub username: String,
    pub email: Option<String>,
    pub password: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewArticle {
    pub campaign_id: i64,
    pub lot_id: Option<i64>,
    pub account_id: Option<i64>,
    pub url: Option<String>,
    pub title: Option<String>,
    pub seo_keyword: Option<String>,
    pub tier: i64,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewLink {
    pub from_article_id: i64,
    pub to_article_id: i64,
    pub anchor_text: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishAndLinkInput {
    pub campaign_id: i64,
    pub lot_id: Option<i64>,
    pub publish_account_id: i64,
    pub publish_url: String,
    pub publish_title: Option<String>,
    pub publish_keyword: Option<String>,
    pub publish_tier: i64,
    pub link_from_account_id: Option<i64>,
    pub link_from_article_id: Option<i64>,
    pub link_from_url: Option<String>,
    pub link_from_tier: Option<i64>,
    pub link_from_title: Option<String>,
    pub link_from_keyword: Option<String>,
    pub anchor_text: Option<String>,
    pub mark_link_done: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishAndLinkResult {
    pub published_article: Article,
    pub linking_article: Option<Article>,
    pub link: Option<Link>,
}
