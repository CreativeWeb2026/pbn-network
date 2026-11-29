use crate::commands::articles::get_article;
use crate::error::{AppError, AppResult};
use crate::models::{NewArticle, NewLink, PublishAndLinkInput, PublishAndLinkResult};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

/// Guided workflow: register published article on site A, then create Link from site B → A.
#[tauri::command]
pub fn publish_and_link(
    state: State<'_, Arc<AppState>>,
    input: PublishAndLinkInput,
) -> AppResult<PublishAndLinkResult> {
    if input.publish_url.trim().is_empty() {
        return Err(AppError::Message("publish URL is required".into()));
    }

    let published = {
        let conn = state.conn.lock();
        conn.execute(
            "INSERT INTO article(campaign_id, lot_id, account_id, url, title, seo_keyword, tier, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'published')",
            params![
                input.campaign_id,
                input.lot_id,
                input.publish_account_id,
                input.publish_url.trim(),
                input.publish_title,
                input.publish_keyword,
                input.publish_tier
            ],
        )?;
        let id = conn.last_insert_rowid();
        drop(conn);
        get_article(state.clone(), id)?
    };

    let want_link = input.link_from_article_id.is_some()
        || input
            .link_from_url
            .as_ref()
            .map(|u| !u.trim().is_empty())
            .unwrap_or(false);

    if !want_link {
        return Ok(PublishAndLinkResult {
            published_article: published,
            linking_article: None,
            link: None,
        });
    }

    let linking_article = if let Some(from_id) = input.link_from_article_id {
        get_article(state.clone(), from_id)?
    } else {
        let from_tier = input
            .link_from_tier
            .unwrap_or(input.publish_tier.saturating_add(1).max(2));
        let create = NewArticle {
            campaign_id: input.campaign_id,
            lot_id: input.lot_id,
            account_id: input.link_from_account_id,
            url: input.link_from_url.clone(),
            title: input.link_from_title.clone(),
            seo_keyword: input
                .link_from_keyword
                .clone()
                .or_else(|| input.publish_keyword.clone()),
            tier: from_tier,
            status: Some("published".into()),
        };
        crate::commands::articles::create_article(state.clone(), create)?
    };

    let link_status = if input.mark_link_done.unwrap_or(true) {
        "done"
    } else {
        "planned"
    };

    let link = crate::commands::links::create_link(
        state.clone(),
        NewLink {
            from_article_id: linking_article.id,
            to_article_id: published.id,
            anchor_text: input
                .anchor_text
                .or_else(|| input.publish_keyword.clone()),
            status: Some(link_status.into()),
        },
    )?;

    let published = get_article(state.clone(), published.id)?;

    Ok(PublishAndLinkResult {
        published_article: published,
        linking_article: Some(linking_article),
        link: Some(link),
    })
}
