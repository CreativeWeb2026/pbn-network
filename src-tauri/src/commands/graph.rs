use crate::error::AppResult;
use crate::models::{GraphEdge, GraphNode, LinkGraph};
use crate::state::AppState;
use rusqlite::params;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn get_campaign_graph(
    state: State<'_, Arc<AppState>>,
    campaign_id: i64,
    lot_id: Option<i64>,
    min_tier: Option<i64>,
    max_tier: Option<i64>,
) -> AppResult<LinkGraph> {
    let conn = state.conn.lock();
    let min_t = min_tier.unwrap_or(1);
    let max_t = max_tier.unwrap_or(99);

    let nodes = {
        let sql = if lot_id.is_some() {
            "SELECT id, COALESCE(NULLIF(title, ''), NULLIF(seo_keyword, ''), NULLIF(url, ''), 'Article ' || id),
                    tier, lot_id, status, url
             FROM article
             WHERE campaign_id = ?1 AND lot_id = ?2 AND tier BETWEEN ?3 AND ?4
             ORDER BY tier, id"
        } else {
            "SELECT id, COALESCE(NULLIF(title, ''), NULLIF(seo_keyword, ''), NULLIF(url, ''), 'Article ' || id),
                    tier, lot_id, status, url
             FROM article
             WHERE campaign_id = ?1 AND tier BETWEEN ?2 AND ?3
             ORDER BY tier, id"
        };

        if let Some(lid) = lot_id {
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt.query_map(params![campaign_id, lid, min_t, max_t], |row| {
                Ok(GraphNode {
                    id: row.get(0)?,
                    label: truncate_label(row.get::<_, String>(1)?),
                    tier: row.get(2)?,
                    lot_id: row.get(3)?,
                    status: row.get(4)?,
                    url: row.get(5)?,
                })
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        } else {
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt.query_map(params![campaign_id, min_t, max_t], |row| {
                Ok(GraphNode {
                    id: row.get(0)?,
                    label: truncate_label(row.get::<_, String>(1)?),
                    tier: row.get(2)?,
                    lot_id: row.get(3)?,
                    status: row.get(4)?,
                    url: row.get(5)?,
                })
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        }
    };

    let node_ids: std::collections::HashSet<i64> = nodes.iter().map(|n| n.id).collect();

    let mut stmt = conn.prepare(
        "SELECT l.id, l.from_article_id, l.to_article_id, l.status, l.anchor_text
         FROM link l
         JOIN article fa ON fa.id = l.from_article_id
         JOIN article ta ON ta.id = l.to_article_id
         WHERE fa.campaign_id = ?1 AND ta.campaign_id = ?1",
    )?;
    let edge_rows = stmt.query_map(params![campaign_id], |row| {
        Ok(GraphEdge {
            id: row.get(0)?,
            from: row.get(1)?,
            to: row.get(2)?,
            status: row.get(3)?,
            anchor_text: row.get(4)?,
        })
    })?;

    let edges = edge_rows
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|e| node_ids.contains(&e.from) && node_ids.contains(&e.to))
        .collect();

    Ok(LinkGraph { nodes, edges })
}

fn truncate_label(s: String) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= 42 {
        trimmed.to_string()
    } else {
        let short: String = trimmed.chars().take(39).collect();
        format!("{short}…")
    }
}
