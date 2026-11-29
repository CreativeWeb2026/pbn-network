use crate::error::{AppError, AppResult};
use crate::models::ImportSummary;
use crate::state::AppState;
use calamine::{open_workbook_auto, Data, Reader};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tauri::State;
use url::Url;

/// Import a campaign Excel sheet (validated against Power Cleaning layout).
/// Mapping: sheet → Campaign; Lot N → Lot; tier rows → Article; User/Parola blocks → Account;
/// consecutive tiers with URLs within a lot → Link(from=lower, to=higher).
#[tauri::command]
pub fn import_excel_sheet(
    state: State<'_, Arc<AppState>>,
    path: String,
    sheet_name: Option<String>,
) -> AppResult<ImportSummary> {
    let path = Path::new(&path);
    if !path.exists() {
        return Err(AppError::Import(format!("file not found: {}", path.display())));
    }

    let mut workbook = open_workbook_auto(path)
        .map_err(|e| AppError::Import(format!("open workbook: {e}")))?;

    let sheet = sheet_name
        .filter(|s| !s.trim().is_empty())
        .or_else(|| workbook.sheet_names().first().cloned())
        .ok_or_else(|| AppError::Import("workbook has no sheets".into()))?;

    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|e| AppError::Import(format!("sheet '{sheet}': {e}")))?;

    let rows: Vec<Vec<String>> = range
        .rows()
        .map(|row| {
            row.iter()
                .map(|c| cell_to_string(c))
                .collect::<Vec<_>>()
        })
        .collect();

    let parsed = parse_power_cleaning_like(&sheet, &rows)?;
    let key = state.require_vault().ok();

    let mut conn = state.conn.lock();
    let tx = conn.transaction()?;

    let campaign_id = upsert_campaign(&tx, &parsed.campaign_name, parsed.niche.as_deref())?;

    let mut lot_ids: HashMap<String, i64> = HashMap::new();
    for lot in &parsed.lots {
        let id = upsert_lot(&tx, campaign_id, &lot.name, lot.sort_order)?;
        lot_ids.insert(lot.name.clone(), id);
    }

    let mut platform_cache: HashMap<String, i64> = HashMap::new();
    let mut account_ids = 0i64;
    let mut platforms = 0i64;

    for acc in &parsed.accounts {
        let platform_id = if let Some(id) = platform_cache.get(&acc.platform_name) {
            *id
        } else {
            let id = upsert_platform(&tx, &acc.platform_name, acc.platform_url.as_deref())?;
            platform_cache.insert(acc.platform_name.clone(), id);
            platforms += 1;
            id
        };

        let encrypted = match (&key, &acc.password) {
            (Some(k), Some(pw)) if !pw.is_empty() => Some(k.encrypt(pw)?),
            _ => None,
        };

        let inserted = upsert_account(
            &tx,
            platform_id,
            &acc.username,
            acc.email.as_deref(),
            encrypted.as_deref(),
        )?;
        if inserted {
            account_ids += 1;
        }
    }

    let mut article_count = 0i64;
    // lot_name -> tier -> article_id (last URL for that tier in lot)
    let mut tier_articles: HashMap<(String, i64), i64> = HashMap::new();

    for art in &parsed.articles {
        let lot_id = art
            .lot_name
            .as_ref()
            .and_then(|n| lot_ids.get(n).copied());
        let account_id = art.username.as_ref().and_then(|u| {
            find_account_id(&tx, u, art.platform_hint.as_deref()).ok().flatten()
        });

        let status = if art.url.as_ref().map(|u| !u.is_empty()).unwrap_or(false) {
            "published"
        } else {
            "draft"
        };

        tx.execute(
            "INSERT INTO article(campaign_id, lot_id, account_id, url, title, seo_keyword, tier, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                campaign_id,
                lot_id,
                account_id,
                art.url,
                art.title,
                art.seo_keyword,
                art.tier,
                status
            ],
        )?;
        let id = tx.last_insert_rowid();
        article_count += 1;

        if let (Some(lot), true) = (
            &art.lot_name,
            art.url.as_ref().map(|u| !u.is_empty()).unwrap_or(false),
        ) {
            tier_articles.insert((lot.clone(), art.tier), id);
        }
    }

    let mut link_count = 0i64;
    for ((lot, tier), from_id) in &tier_articles {
        if *tier <= 1 {
            continue;
        }
        if let Some(to_id) = tier_articles.get(&(lot.clone(), tier - 1)) {
            let n = tx.execute(
                "INSERT OR IGNORE INTO link(from_article_id, to_article_id, anchor_text, status)
                 VALUES (?1, ?2, NULL, 'planned')",
                params![from_id, to_id],
            )?;
            if n > 0 {
                link_count += 1;
                tx.execute(
                    "UPDATE article SET status = 'linked' WHERE id = ?1 AND status = 'published'",
                    params![to_id],
                )?;
            }
        }
    }

    tx.commit()?;

    Ok(ImportSummary {
        campaign_id,
        campaign_name: parsed.campaign_name,
        lots: lot_ids.len() as i64,
        articles: article_count,
        platforms,
        accounts: account_ids,
        links: link_count,
        warnings: parsed.warnings,
    })
}

#[tauri::command]
pub fn list_excel_sheets(path: String) -> AppResult<Vec<String>> {
    let workbook = open_workbook_auto(Path::new(&path))
        .map_err(|e| AppError::Import(format!("open workbook: {e}")))?;
    Ok(workbook.sheet_names().to_vec())
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("ERR:{e}"),
    }
}

#[derive(Default)]
struct ParsedSheet {
    campaign_name: String,
    niche: Option<String>,
    lots: Vec<ParsedLot>,
    articles: Vec<ParsedArticle>,
    accounts: Vec<ParsedAccount>,
    warnings: Vec<String>,
}

struct ParsedLot {
    name: String,
    sort_order: i64,
}

struct ParsedArticle {
    lot_name: Option<String>,
    tier: i64,
    url: Option<String>,
    title: Option<String>,
    seo_keyword: Option<String>,
    username: Option<String>,
    platform_hint: Option<String>,
}

struct ParsedAccount {
    platform_name: String,
    platform_url: Option<String>,
    username: String,
    password: Option<String>,
    email: Option<String>,
}

fn parse_power_cleaning_like(sheet: &str, rows: &[Vec<String>]) -> AppResult<ParsedSheet> {
    let mut out = ParsedSheet {
        campaign_name: sheet.trim().to_string(),
        niche: Some(sheet.trim().to_string()),
        ..Default::default()
    };

    let mut current_lot = "Lot 1".to_string();
    let mut lot_counter = 1i64;
    out.lots.push(ParsedLot {
        name: current_lot.clone(),
        sort_order: 1,
    });

    let mut i = 0usize;
    let mut saw_tier = false;
    let mut saw_account_header = false;

    while i < rows.len() {
        let row = &rows[i];
        let joined = row.iter().cloned().filter(|c| !c.is_empty()).collect::<Vec<_>>();
        if joined.is_empty() {
            i += 1;
            continue;
        }

        // Explicit Lot header
        if let Some(lot_name) = detect_lot_header(&joined) {
            current_lot = lot_name;
            lot_counter += 1;
            if !out.lots.iter().any(|l| l.name == current_lot) {
                out.lots.push(ParsedLot {
                    name: current_lot.clone(),
                    sort_order: lot_counter,
                });
            }
            i += 1;
            continue;
        }

        // Account table header: Tier | User | Parola | Email | Link | cuvant cheie
        if is_account_header(&joined) {
            saw_account_header = true;
            // Start a new lot block when we hit a credentials table after tiers
            if saw_tier {
                lot_counter += 1;
                current_lot = format!("Lot {lot_counter}");
                if !out.lots.iter().any(|l| l.name == current_lot) {
                    out.lots.push(ParsedLot {
                        name: current_lot.clone(),
                        sort_order: lot_counter,
                    });
                }
            }
            i += 1;
            while i < rows.len() {
                let r = &rows[i];
                let vals: Vec<_> = r.iter().cloned().filter(|c| !c.is_empty()).collect();
                if vals.is_empty() {
                    break;
                }
                if is_account_header(&vals) || detect_tier(&vals[0]).is_some() || detect_lot_header(&vals).is_some() {
                    break;
                }
                if let Some(acc) = parse_account_row(r) {
                    // Also create article if Link present
                    if let Some(url) = acc.link.clone() {
                        let tier = acc.tier.unwrap_or(1);
                        out.articles.push(ParsedArticle {
                            lot_name: Some(current_lot.clone()),
                            tier,
                            url: Some(url),
                            title: None,
                            seo_keyword: acc.keyword.clone(),
                            username: Some(acc.username.clone()),
                            platform_hint: acc.platform_name.clone(),
                        });
                        saw_tier = true;
                    }
                    out.accounts.push(ParsedAccount {
                        platform_name: acc.platform_name.unwrap_or_else(|| {
                            acc.link
                                .as_deref()
                                .and_then(host_from_url)
                                .unwrap_or_else(|| "Unknown".into())
                        }),
                        platform_url: acc.link.as_ref().and_then(|u| origin_from_url(u)),
                        username: acc.username,
                        password: acc.password,
                        email: acc.email,
                    });
                }
                i += 1;
            }
            continue;
        }

        // Compact credential cells like "https://site.com,user,pass"
        for cell in row.iter().filter(|c| !c.is_empty()) {
            if let Some(acc) = parse_compact_credential(cell) {
                out.accounts.push(acc);
            }
        }

        // Tier rows
        if let Some(tier) = row.first().and_then(|c| detect_tier(c)) {
            saw_tier = true;
            let url = row
                .iter()
                .skip(1)
                .find(|c| looks_like_url(c))
                .cloned();
            let keyword = row
                .iter()
                .rev()
                .find(|c| {
                    !c.is_empty()
                        && !looks_like_url(c)
                        && detect_tier(c).is_none()
                        && c.len() > 2
                        && !looks_like_password(c)
                })
                .cloned();
            let username = row.iter().find(|c| {
                !c.is_empty()
                    && !looks_like_url(c)
                    && detect_tier(c).is_none()
                    && keyword.as_ref() != Some(c)
                    && c.len() < 40
                    && !c.contains(' ')
            }).cloned();

            // New lot heuristic: after a blank gap we already handled; also when we see tier 1 again after higher tiers
            out.articles.push(ParsedArticle {
                lot_name: Some(current_lot.clone()),
                tier,
                url,
                title: None,
                seo_keyword: keyword,
                username,
                platform_hint: None,
            });
            i += 1;
            continue;
        }

        i += 1;
    }

    if !saw_tier && out.articles.is_empty() {
        out.warnings.push(
            "No tier rows detected — sheet layout may differ from Power Cleaning reference".into(),
        );
    }
    if !saw_account_header && out.accounts.is_empty() {
        out.warnings
            .push("No User/Parola account table detected".into());
    }
    if out.articles.is_empty() && out.accounts.is_empty() {
        return Err(AppError::Import(
            "could not map sheet; expected tier rows and/or User/Parola blocks like Power Cleaning"
                .into(),
        ));
    }

    // Deduplicate lots that stayed empty-name only default
    Ok(out)
}

fn detect_lot_header(cells: &[String]) -> Option<String> {
    for c in cells {
        let lower = c.to_lowercase();
        if lower.starts_with("lot ") || lower == "lot" {
            return Some(c.trim().to_string());
        }
    }
    None
}

fn detect_tier(cell: &str) -> Option<i64> {
    let lower = cell.trim().to_lowercase();
    if let Some(rest) = lower.strip_prefix("tier") {
        let num: String = rest.chars().filter(|ch| ch.is_ascii_digit()).collect();
        if let Ok(n) = num.parse::<i64>() {
            if (1..=10).contains(&n) {
                return Some(n);
            }
        }
    }
    None
}

fn is_account_header(cells: &[String]) -> bool {
    let lower: Vec<_> = cells.iter().map(|c| c.to_lowercase()).collect();
    let has_user = lower.iter().any(|c| c == "user" || c.contains("user"));
    let has_pass = lower
        .iter()
        .any(|c| c.contains("parola") || c.contains("password") || c == "pass");
    has_user && has_pass
}

struct AccRow {
    tier: Option<i64>,
    username: String,
    password: Option<String>,
    email: Option<String>,
    link: Option<String>,
    keyword: Option<String>,
    platform_name: Option<String>,
}

fn parse_account_row(row: &[String]) -> Option<AccRow> {
    let mut cells: Vec<_> = row.iter().cloned().filter(|c| !c.is_empty()).collect();
    if cells.is_empty() {
        return None;
    }

    let mut tier = None;
    if let Ok(n) = cells[0].parse::<i64>() {
        if (1..=10).contains(&n) {
            tier = Some(n);
            cells.remove(0);
        }
    } else if let Some(t) = detect_tier(&cells[0]) {
        tier = Some(t);
        cells.remove(0);
    }

    if cells.is_empty() {
        return None;
    }

    let username = cells.remove(0);
    if username.len() < 2 || looks_like_url(&username) {
        return None;
    }

    let mut password = None;
    let mut email = None;
    let mut link = None;
    let mut keyword = None;

    for c in cells {
        if looks_like_url(&c) && link.is_none() {
            link = Some(c);
        } else if c.contains('@') && email.is_none() {
            email = Some(c);
        } else if password.is_none() && (looks_like_password(&c) || c.len() >= 6) {
            password = Some(c);
        } else if keyword.is_none() {
            keyword = Some(c);
        }
    }

    let platform_name = link.as_deref().and_then(host_from_url);

    Some(AccRow {
        tier,
        username,
        password,
        email,
        link,
        keyword,
        platform_name,
    })
}

fn parse_compact_credential(cell: &str) -> Option<ParsedAccount> {
    let parts: Vec<_> = cell.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if parts.len() < 3 || !looks_like_url(parts[0]) {
        return None;
    }
    let platform_url = origin_from_url(parts[0]);
    let platform_name = host_from_url(parts[0]).unwrap_or_else(|| "Unknown".into());
    Some(ParsedAccount {
        platform_name,
        platform_url,
        username: parts[1].to_string(),
        password: Some(parts[2].to_string()),
        email: parts.get(3).map(|s| s.to_string()).filter(|s| s.contains('@')),
    })
}

fn looks_like_url(s: &str) -> bool {
    let t = s.trim().to_lowercase();
    t.starts_with("http://") || t.starts_with("https://") || t.starts_with("www.")
}

fn looks_like_password(s: &str) -> bool {
    let has_digit = s.chars().any(|c| c.is_ascii_digit());
    let has_special = s.chars().any(|c| !c.is_alphanumeric());
    s.len() >= 6 && (has_digit || has_special) && !s.contains(' ')
}

fn host_from_url(s: &str) -> Option<String> {
    let raw = if s.starts_with("http") {
        s.to_string()
    } else {
        format!("http://{s}")
    };
    Url::parse(&raw).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
}

fn origin_from_url(s: &str) -> Option<String> {
    let raw = if s.starts_with("http") {
        s.to_string()
    } else {
        format!("http://{s}")
    };
    Url::parse(&raw).ok().map(|u| {
        format!(
            "{}://{}",
            u.scheme(),
            u.host_str().unwrap_or_default()
        )
    })
}

fn upsert_campaign(conn: &Connection, name: &str, niche: Option<&str>) -> AppResult<i64> {
    conn.execute(
        "INSERT INTO campaign(name, niche) VALUES (?1, ?2)
         ON CONFLICT(name) DO UPDATE SET niche = COALESCE(excluded.niche, campaign.niche)",
        params![name, niche],
    )?;
    let id: i64 = conn.query_row(
        "SELECT id FROM campaign WHERE name = ?1",
        params![name],
        |r| r.get(0),
    )?;
    Ok(id)
}

fn upsert_lot(conn: &Connection, campaign_id: i64, name: &str, order: i64) -> AppResult<i64> {
    conn.execute(
        "INSERT INTO lot(campaign_id, name, sort_order) VALUES (?1, ?2, ?3)
         ON CONFLICT(campaign_id, name) DO UPDATE SET sort_order = excluded.sort_order",
        params![campaign_id, name, order],
    )?;
    let id: i64 = conn.query_row(
        "SELECT id FROM lot WHERE campaign_id = ?1 AND name = ?2",
        params![campaign_id, name],
        |r| r.get(0),
    )?;
    Ok(id)
}

fn upsert_platform(conn: &Connection, name: &str, base_url: Option<&str>) -> AppResult<i64> {
    conn.execute(
        "INSERT INTO platform(name, base_url) VALUES (?1, ?2)
         ON CONFLICT(name) DO UPDATE SET base_url = COALESCE(excluded.base_url, platform.base_url)",
        params![name, base_url],
    )?;
    let id: i64 = conn.query_row(
        "SELECT id FROM platform WHERE name = ?1",
        params![name],
        |r| r.get(0),
    )?;
    Ok(id)
}

fn upsert_account(
    conn: &Connection,
    platform_id: i64,
    username: &str,
    email: Option<&str>,
    password_encrypted: Option<&[u8]>,
) -> AppResult<bool> {
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM account WHERE platform_id = ?1 AND username = ?2",
            params![platform_id, username],
            |r| r.get(0),
        )
        .ok();
    if let Some(id) = existing {
        if password_encrypted.is_some() || email.is_some() {
            conn.execute(
                "UPDATE account SET email = COALESCE(?1, email),
                 password_encrypted = COALESCE(?2, password_encrypted)
                 WHERE id = ?3",
                params![email, password_encrypted, id],
            )?;
        }
        return Ok(false);
    }
    conn.execute(
        "INSERT INTO account(platform_id, username, email, password_encrypted)
         VALUES (?1, ?2, ?3, ?4)",
        params![platform_id, username, email, password_encrypted],
    )?;
    Ok(true)
}

fn find_account_id(
    conn: &Connection,
    username: &str,
    _platform_hint: Option<&str>,
) -> AppResult<Option<i64>> {
    let id = conn
        .query_row(
            "SELECT id FROM account WHERE username = ?1 COLLATE NOCASE LIMIT 1",
            params![username.trim()],
            |r| r.get(0),
        )
        .ok();
    Ok(id)
}
