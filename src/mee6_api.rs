//! Conexão direta com a API pública do Leaderboard do MEE6 (sem precisar de token ou login do Discord).
//! Permite sincronizar Nível, XP atual, Rank no servidor, Avatar do Discord e Cargos/Metas automaticamente!

use image::RgbaImage;

use crate::math::Milestone;
use crate::ocr::make_circular_avatar;

#[derive(Debug, Clone)]
pub struct Mee6SyncData {
    pub guild_name: String,
    pub username: String,
    pub level: u32,
    pub current_xp: u64,
    pub rank: usize,
    pub avatar: Option<RgbaImage>,
    pub role_milestones: Vec<Milestone>,
}

/// Extrai o ID numérico do servidor a partir de um ID puro (`123456789012345678`)
/// ou de um link completo do MEE6 (`https://mee6.xyz/en/leaderboard/123456789012345678`).
pub fn extract_guild_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().all(|c| c.is_ascii_digit()) && trimmed.len() >= 15 {
        return Some(trimmed.to_string());
    }
    // Procura a maior sequência de 15–22 dígitos dentro de uma URL
    let mut best = String::new();
    let mut cur = String::new();
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else {
            if cur.len() >= 15 && cur.len() > best.len() {
                best = cur.clone();
            }
            cur.clear();
        }
    }
    if cur.len() >= 15 && cur.len() > best.len() {
        best = cur;
    }
    if best.len() >= 15 {
        Some(best)
    } else {
        None
    }
}

const PAGE_SIZE: usize = 1000;
pub enum SyncEvent {
    Searching(usize),
    Finished(Result<Mee6SyncData, String>),
}

pub fn rank_hint(input: &str) -> Option<usize> {
    input.trim().trim_start_matches('#').replace(['.', ',', ' '], "")
        .parse::<u32>().ok().filter(|n| *n > 0).map(|n| n as usize)
}

// Check the last known page and its neighbors before scanning the remaining pages.
fn search_pages(rank: Option<usize>) -> impl Iterator<Item = usize> {
    let center = rank.and_then(|n| n.checked_sub(1)).map(|n| n / PAGE_SIZE);
    let preferred = [center, center.and_then(|p| p.checked_sub(1)), center.map(|p| p + 1)];
    preferred.into_iter().flatten().chain((0..).filter(move |p| !preferred.contains(&Some(*p))))
}

fn leaderboard_rank(page: usize, index: usize) -> usize {
    page * PAGE_SIZE + index + 1
}

fn normalize_query(input: &str) -> &str {
    let input = input.trim();
    if let Some(id) = input.strip_prefix("<@").and_then(|v| v.strip_suffix('>')) {
        return id.strip_prefix('!').unwrap_or(id);
    }
    input.strip_prefix('@').unwrap_or(input).trim()
}

fn matches_player(player: &RawPlayer, query: &str) -> bool {
    player.id == query || player.username.eq_ignore_ascii_case(query)
}

pub fn fetch_mee6_player(guild_input: &str, user_query: &str, hint: Option<usize>, tx: &std::sync::mpsc::Sender<SyncEvent>) -> Result<Mee6SyncData, String> {
    let guild_id = extract_guild_id(guild_input)
        .ok_or_else(|| "ID do servidor inválido (cole o ID ou link mee6.xyz/leaderboard/...)".to_string())?;
    let query = normalize_query(user_query);
    if query.is_empty() {
        return Err("Digite seu @username ou ID do Discord".to_string());
    }

    let mut end = usize::MAX;
    let mut first_ids = std::collections::HashSet::new();
    for (attempt, page) in search_pages(hint).enumerate() {
        if page >= end {
            if attempt < 3 && hint.is_some() { continue; }
            break;
        }
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(350));
        }
        let start = leaderboard_rank(page, 0);
        tx.send(SyncEvent::Searching(start)).map_err(|_| "Busca cancelada")?;
        let path = format!("/api/plugins/levels/leaderboard/{guild_id}?page={page}&limit={PAGE_SIZE}");
        let body = winhttp_get_bytes("mee6.xyz", &path)
            .ok_or_else(|| "Falha na consulta. Tente novamente usando a posição do /rank.".to_string())?;
        let text = String::from_utf8_lossy(&body);

        match extract_json_u64(&text, "\"status_code\"") {
            Some(401 | 403) => return Err("Ranking privado no MEE6".into()),
            Some(404) => return Err("Servidor não encontrado no MEE6".into()),
            Some(429) => return Err("Limite de consultas do MEE6. Tente novamente em instantes.".into()),
            _ if !text.contains("\"players\"") => return Err("Resposta inválida do MEE6. Confira se o ranking é público.".into()),
            _ => {}
        }

        if !text.trim_end().ends_with('}') || extract_json_u64(&text, "\"page\"") != Some(page as u64) {
            return Err("Página incompleta ou inesperada do MEE6. Tente novamente.".into());
        }
        let players = parse_players_from_page(&text);
        if let Some(first) = players.first() {
            if !first_ids.insert(first.id.clone()) {
                return Err("O MEE6 repetiu uma página do ranking. Tente novamente.".into());
            }
        }

        for (idx, p) in players.iter().enumerate() {
            if matches_player(p, query) {
                let avatar = p.avatar_hash.as_deref().and_then(|hash| {
                    let av_path = format!("/avatars/{}/{}.png?size=256", p.id, hash);
                    let bytes = winhttp_get_bytes("cdn.discordapp.com", &av_path)?;
                    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
                    Some(make_circular_avatar(&img, 180))
                });
                return Ok(Mee6SyncData {
                    guild_name: extract_guild_name(&text).unwrap_or_else(|| format!("Servidor {guild_id}")),
                    username: p.username.clone(),
                    level: p.level,
                    current_xp: p.current_xp,
                    rank: leaderboard_rank(page, idx),
                    avatar,
                    role_milestones: extract_role_milestones(&text),
                });
            }
        }

        if players.len() < PAGE_SIZE {
            end = page;
            if page == 0 || hint.is_none() || attempt >= 3 { break; }
        }
    }
    Err("Usuário ausente no ranking público. Confira o servidor e o nome ou ID.".into())
}

#[derive(Debug, Clone)]
struct RawPlayer {
    id: String,
    username: String,
    avatar_hash: Option<String>,
    level: u32,
    current_xp: u64,
}

fn extract_guild_name(json: &str) -> Option<String> {
    let g_idx = json.find("\"guild\"")?;
    let slice = &json[g_idx..];
    extract_json_str(slice, "\"name\"")
}

fn extract_role_milestones(json: &str) -> Vec<Milestone> {
    let mut out = Vec::new();
    let Some(rr_idx) = json.find("\"role_rewards\"") else {
        return out;
    };
    let slice = &json[rr_idx..];
    let Some(arr_start) = slice.find('[') else {
        return out;
    };
    let rest = &slice[arr_start + 1..];
    // Percorre cada objeto de role_reward até o fechamento do array
    let mut depth = 0i32;
    let mut obj_start = None;
    for (i, ch) in rest.char_indices() {
        match ch {
            '{' => {
                if depth == 0 {
                    obj_start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s) = obj_start.take() {
                        let obj = &rest[s..=i];
                        if let (Some(rank), Some(name)) = (
                            extract_json_u64(obj, "\"rank\""),
                            extract_json_str(obj, "\"name\""),
                        ) {
                            if rank > 0 && rank <= 999 && !name.is_empty() {
                                out.push(Milestone {
                                    level: rank as u32,
                                    name,
                                });
                            }
                        }
                    }
                }
            }
            ']' if depth == 0 => break,
            _ => {}
        }
    }
    out.sort_by_key(|m| m.level);
    out.dedup_by_key(|m| m.level);
    out
}

fn parse_players_from_page(json: &str) -> Vec<RawPlayer> {
    let mut out = Vec::new();
    let Some(p_idx) = json.find("\"players\"") else {
        return out;
    };
    let slice = &json[p_idx..];
    let Some(arr_start) = slice.find('[') else {
        return out;
    };
    let rest = &slice[arr_start + 1..];
    let mut depth = 0i32;
    let mut obj_start = None;
    let mut in_str = false;
    let mut escape = false;

    for (i, ch) in rest.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    obj_start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s) = obj_start.take() {
                        let obj = &rest[s..=i];
                        if let (Some(id), Some(username), Some(level)) = (
                            extract_json_str(obj, "\"id\""),
                            extract_json_str(obj, "\"username\""),
                            extract_json_u64(obj, "\"level\""),
                        ) {
                            let avatar_hash = extract_json_str(obj, "\"avatar\"")
                                .filter(|s| !s.is_empty() && s != "null");
                            let current_xp = extract_detailed_xp_first(obj).unwrap_or(0);
                            out.push(RawPlayer {
                                id,
                                username,
                                avatar_hash,
                                level: level as u32,
                                current_xp,
                            });
                        }
                    }
                }
            }
            ']' if depth == 0 => break,
            _ => {}
        }
    }
    out
}

fn extract_json_str(obj: &str, key: &str) -> Option<String> {
    let idx = obj.find(key)?;
    let rest = &obj[idx + key.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with("null") {
        return None;
    }
    let after = after.strip_prefix('"')?;
    let mut out = String::new();
    let mut escape = false;
    for ch in after.chars() {
        if escape {
            out.push(ch);
            escape = false;
        } else if ch == '\\' {
            escape = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_u64(obj: &str, key: &str) -> Option<u64> {
    let idx = obj.find(key)?;
    let rest = &obj[idx + key.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn extract_detailed_xp_first(obj: &str) -> Option<u64> {
    let idx = obj.find("\"detailed_xp\"")?;
    let rest = &obj[idx..];
    let lb = rest.find('[')?;
    let after = rest[lb + 1..].trim_start();
    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

#[cfg(windows)]
fn winhttp_get_bytes(host: &str, path: &str) -> Option<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let ua: Vec<u16> = "MEE6-Dynamic-Insland/3.1\0".encode_utf16().collect();
    let host_w: Vec<u16> = format!("{host}\0").encode_utf16().collect();
    let path_w: Vec<u16> = format!("{path}\0").encode_utf16().collect();
    let verb_w: Vec<u16> = "GET\0".encode_utf16().collect();

    unsafe {
        let session = WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let _ = windows::Win32::Networking::WinHttp::WinHttpSetTimeouts(session, 10000, 10000, 15000, 60000);
        let connect = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if connect.is_null() {
            let _ = WinHttpCloseHandle(session);
            return None;
        }
        let request = WinHttpOpenRequest(
            connect,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return None;
        }

        let mut out = Vec::new();
        let ok = WinHttpSendRequest(request, None, None, 0, 0, 0).is_ok()
            && WinHttpReceiveResponse(request, std::ptr::null_mut()).is_ok();

        if ok {
            let mut avail = 0u32;
            while WinHttpQueryDataAvailable(request, &mut avail).is_ok() && avail > 0 {
                let mut buf = vec![0u8; avail as usize];
                let mut read = 0u32;
                if WinHttpReadData(
                    request,
                    buf.as_mut_ptr() as *mut _,
                    avail,
                    &mut read,
                )
                .is_ok()
                    && read > 0
                {
                    out.extend_from_slice(&buf[..read as usize]);
                    if out.len() > 4 * 1024 * 1024 {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        let _ = WinHttpCloseHandle(request);
        let _ = WinHttpCloseHandle(connect);
        let _ = WinHttpCloseHandle(session);

        if out.is_empty() {
            None
        } else {
            Some(out)
        }
    }
}

#[cfg(not(windows))]
fn winhttp_get_bytes(_host: &str, _path: &str) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_search_and_hint() {
        assert_eq!(search_pages(None).nth(500), Some(500));
        assert_eq!(leaderboard_rank(500, 999), 501000);
        assert_eq!(rank_hint("#500.001"), Some(500001));
        assert_eq!(rank_hint("0"), None);
        assert_eq!(search_pages(Some(500001)).take(5).collect::<Vec<_>>(), [500,499,501,0,1]);
        let mut pages = search_pages(Some(1985)).take(1002).collect::<Vec<_>>();
        pages.sort();
        assert_eq!(pages, (0..1002).collect::<Vec<_>>());
    }

    #[test]
    fn rank_after_first_thousand() {
        assert_eq!(leaderboard_rank(0, 999), 1000);
        assert_eq!(leaderboard_rank(1, 0), 1001);
        assert_eq!(leaderboard_rank(1, 984), 1985);
    }

    #[test]
    fn discord_username_and_mentions() {
        let players = parse_players_from_page(r#"{"players":[{"id":"123","username":"hansuke_1","level":4}]}"#);
        for input in [" @Hansuke_1 ", "hansuke_1", "<@123>", "<@!123>", "123"] {
            assert!(matches_player(&players[0], normalize_query(input)));
        }
        assert!(!matches_player(&players[0], normalize_query("@hansuke")));
        assert!(normalize_query(" @ ").is_empty());
    }

    #[test]
    fn test_extract_guild_id_and_json_parser() {
        assert_eq!(
            extract_guild_id("https://mee6.xyz/en/leaderboard/123456789012345678"),
            Some("123456789012345678".to_string())
        );
        assert_eq!(
            extract_guild_id("987654321098765432"),
            Some("987654321098765432".to_string())
        );

        let sample = r#"{
            "guild": {"id": "123", "name": "Hansuke Server"},
            "role_rewards": [{"rank": 20, "role": {"name": "Ativo"}}],
            "players": [{"id": "555", "username": "cazcudo_", "avatar": "abc123", "level": 29, "detailed_xp": [5590, 5750, 99999]}]
        }"#;
        assert_eq!(extract_guild_name(sample).as_deref(), Some("Hansuke Server"));
        let ms = extract_role_milestones(sample);
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0].level, 20);
        assert_eq!(ms[0].name, "Ativo");
        let ps = parse_players_from_page(sample);
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].username, "cazcudo_");
        assert_eq!(ps[0].level, 29);
        assert_eq!(ps[0].current_xp, 5590);
    }
}
