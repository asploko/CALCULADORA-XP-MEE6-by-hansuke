//! Conexão direta com a API pública do Leaderboard do MEE6 (sem precisar de token ou login do Discord).
//! Permite sincronizar Nível, XP atual, Rank no servidor, Avatar do Discord e Cargos/Metas automaticamente!

use crate::mee6_http::{Client, Request, Response, Runtime};
use image::RgbaImage;
use serde::Deserialize;
use std::{
    borrow::Cow,
    sync::mpsc,
    time::{Duration, Instant},
};

use crate::math::Milestone;
use crate::ocr::make_circular_avatar;

#[derive(Debug, Clone)]
pub struct Mee6SyncData {
    pub user_id: String,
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
    Retry(Instant),
    Finished(Result<Mee6SyncData, String>),
}

pub fn rank_hint(input: &str) -> Option<usize> {
    input
        .trim()
        .trim_start_matches('#')
        .replace(['.', ',', ' '], "")
        .parse::<u32>()
        .ok()
        .filter(|n| *n > 0)
        .map(|n| n as usize)
}

// Check the last known page and its neighbors before scanning the remaining pages.
fn search_pages(rank: Option<usize>) -> impl Iterator<Item = usize> {
    let center = rank.and_then(|n| n.checked_sub(1)).map(|n| n / PAGE_SIZE);
    let preferred = [
        center,
        center.and_then(|p| p.checked_sub(1)),
        center.map(|p| p + 1),
    ];
    preferred
        .into_iter()
        .flatten()
        .chain((0..).filter(move |p| !preferred.contains(&Some(*p))))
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

// Keep only a bounded set of hashed server/account pairs, never leaderboard pages.
#[derive(Clone, Debug, Default)]
pub struct RankCache(Vec<(String, usize)>);
impl RankCache {
    fn key(guild: &str, user: &str) -> Option<String> {
        use sha2::{Digest, Sha256};
        let id = extract_guild_id(guild)?;
        let query = normalize_query(user).to_ascii_lowercase();
        if query.is_empty() {
            return None;
        }
        Some(format!("{:x}", Sha256::digest(format!("{id}:{query}"))))
    }
    pub fn lookup(&self, guild: &str, user: &str) -> Option<usize> {
        let k = Self::key(guild, user)?;
        self.0.iter().find(|(key, _)| key == &k).map(|(_, n)| *n)
    }
    pub fn remember(&mut self, guild: &str, user: &str, rank: usize) {
        if let Some(key) = Self::key(guild, user) {
            self.insert(key, rank)
        }
    }
    fn insert(&mut self, key: String, rank: usize) {
        self.0.retain(|(k, _)| k != &key);
        self.0.push((key, rank));
        if self.0.len() > 16 {
            self.0.remove(0);
        }
    }
    pub fn save(&self, out: &mut String) {
        for (key, n) in &self.0 {
            out.push_str(&format!("rank_cache={key}:{n}\n"));
        }
    }
    pub fn load(&mut self, value: &str) {
        if let Some((key, n)) = value.split_once(':') {
            if key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()) {
                if let Some(rank) = rank_hint(n) {
                    self.insert(key.to_owned(), rank)
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct RawPlayer<'a> {
    id: &'a str,
    #[serde(borrow)]
    username: Cow<'a, str>,
    avatar: Option<&'a str>,
    level: u32,
    detailed_xp: [u64; 3],
}
#[derive(Deserialize)]
struct Named {
    name: String,
}
#[derive(Deserialize)]
struct Reward {
    rank: u32,
    role: Option<Named>,
}
#[derive(Deserialize)]
struct Page<'a> {
    page: usize,
    #[serde(borrow)]
    players: Vec<RawPlayer<'a>>,
    guild: Option<Named>,
    role_rewards: Option<Vec<Reward>>,
}
impl Page<'_> {
    fn milestones(&mut self) -> Vec<Milestone> {
        let mut roles: Vec<_> = self
            .role_rewards
            .take()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|r| {
                let name = r.role?.name;
                ((1..=999).contains(&r.rank) && !name.is_empty()).then_some(Milestone {
                    level: r.rank,
                    name,
                })
            })
            .collect();
        roles.sort_by_key(|m| m.level);
        roles.dedup_by_key(|m| m.level);
        roles
    }
}

// The caller owns the cancellation sender. Dropping it also interrupts backoff.
pub struct Search {
    pub events: mpsc::Receiver<SyncEvent>,
    _cancel: mpsc::Sender<()>,
}
pub fn start(guild: String, user: String, hint: Option<usize>, automatic: bool) -> Search {
    let (tx, events) = mpsc::channel();
    let (_cancel, stop) = mpsc::channel();
    std::thread::spawn(move || {
        let result = fetch_mee6_player(&guild, &user, hint, automatic, &tx, &stop);
        let _ = tx.send(SyncEvent::Finished(result));
    });
    Search { events, _cancel }
}

fn pause(stop: &mpsc::Receiver<()>, duration: Duration) -> Result<(), String> {
    match stop.recv_timeout(duration) {
        Err(mpsc::RecvTimeoutError::Timeout) => Ok(()),
        _ => Err("Busca cancelada".into()),
    }
}

// Shared across manual, timer and automatic searches, even after cancellation.
static BLOCKED_UNTIL: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

fn cooldown(attempt: usize, server: Option<u64>) -> Duration {
    let fallback = 60u64 << attempt.min(3);
    Duration::from_secs(server.unwrap_or(fallback).max(5).saturating_add(1))
}

fn limit_file() -> Option<std::path::PathBuf> {
    crate::config::config_path().map(|p| p.with_file_name("mee6-retry-until"))
}

fn saved_limit(path: &std::path::Path, now: i64) -> Option<Duration> {
    let until = std::fs::read_to_string(path)
        .ok()?
        .trim()
        .parse::<i64>()
        .ok()?;
    let remaining = until.checked_sub(now)?;
    (remaining > 0).then(|| Duration::from_secs(remaining as u64))
}

fn blocked_until() -> Option<Instant> {
    let now = Instant::now();
    let memory = *BLOCKED_UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    let saved = limit_file()
        .and_then(|p| saved_limit(&p, chrono::Utc::now().timestamp()))
        .and_then(|d| now.checked_add(d));
    memory.max(saved).filter(|t| *t > now)
}

fn register_limit(attempt: usize, server: Option<u64>) -> Result<Instant, String> {
    let deadline = Instant::now()
        .checked_add(cooldown(attempt, server))
        .ok_or("Prazo de espera do MEE6 inválido.")?;
    let mut shared = BLOCKED_UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    let until = shared.map_or(deadline, |previous| previous.max(deadline));
    *shared = Some(until);
    if let Some(path) = limit_file() {
        let seconds = until
            .saturating_duration_since(Instant::now())
            .as_secs()
            .saturating_add(1);
        let expiry = chrono::Utc::now()
            .timestamp()
            .saturating_add_unsigned(seconds);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::fs::write(path, expiry.to_string());
        }
    }
    Ok(until)
}

const MAX_PARALLEL: usize = 3;
#[derive(Default)]
struct Pace {
    successes: usize,
    limit: usize,
}
impl Pace {
    fn success(&mut self) {
        self.successes += 1;
        if self.successes >= 3 {
            self.limit = (self.limit + 1).min(MAX_PARALLEL);
            self.successes = 0;
        }
    }
    fn slow_down(&mut self) {
        self.limit = 1;
        self.successes = 0;
    }
}

fn response_page(response: &Response, page: usize) -> Result<Page<'_>, (String, Option<u64>)> {
    let code = response.status;
    let permanent = |msg: String| Err((msg, None));
    let reason = match code {
        401 | 403 => {
            return permanent(format!(
                "Acesso negado (HTTP {code}). Confira o ranking no navegador."
            ))
        }
        404 => return permanent("Servidor não encontrado no MEE6.".into()),
        429 => "Limite de consultas do MEE6 (HTTP 429)".to_string(),
        0 => "Falha de conexão com o MEE6".to_string(),
        408 | 500..=599 => format!("MEE6 temporariamente indisponível (HTTP {code})"),
        200 => {
            if let Ok(result) = serde_json::from_slice::<Page>(&response.body) {
                if result.page == page && result.players.len() <= PAGE_SIZE {
                    return Ok(result);
                }
            }
            if response.body.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'<') {
                return permanent(
                    "O MEE6 retornou uma página web. Confira o ranking no navegador.".into(),
                );
            }
            "Resposta incompleta do MEE6".to_string()
        }
        _ => return permanent(format!("Consulta recusada pelo MEE6 (HTTP {code}).")),
    };
    Err((
        reason,
        Some(
            response
                .retry_after
                .unwrap_or(if code == 429 { 15 } else { 2 })
                .max(1),
        ),
    ))
}

fn avatar(client: &Client, player: &RawPlayer, stop: &mpsc::Receiver<()>) -> Option<RgbaImage> {
    let hash = player.avatar?;
    if hash.is_empty()
        || !hash.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !player.id.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let request = client
        .get(&format!(
            "https://cdn.discordapp.com/avatars/{}/{}.png?size=128",
            player.id, hash
        ))
        .ok()?;
    while !request.ready() {
        pause(stop, Duration::from_millis(20)).ok()?;
    }
    let response = request.finish()?;
    if response.status != 200 {
        return None;
    }
    let img = image::load_from_memory(&response.body).ok()?.to_rgba8();
    Some(make_circular_avatar(&img, 128))
}

fn fetch_mee6_player(
    guild_input: &str,
    user_query: &str,
    hint: Option<usize>,
    automatic: bool,
    tx: &mpsc::Sender<SyncEvent>,
    stop: &mpsc::Receiver<()>,
) -> Result<Mee6SyncData, String> {
    let guild_id = extract_guild_id(guild_input).ok_or("Informe o ID ou link do servidor.")?;
    let query = normalize_query(user_query);
    if query.is_empty() {
        return Err("Informe o usuário ou ID do Discord.".into());
    }
    let _runtime = Runtime::init().map_err(|_| "Não foi possível iniciar a rede do Windows.")?;
    let client = Client::new().map_err(|_| "Não foi possível iniciar o cliente HTTP.")?;
    // Never let a stale rank turn a background refresh into a full guild scan.
    let nearby_only = automatic && hint.is_some();
    let mut pages = search_pages(hint)
        .take(if nearby_only { 3 } else { usize::MAX })
        .enumerate()
        .peekable();
    let mut first_ids = std::collections::HashSet::new();
    let mut end = usize::MAX;
    let mut pace = Pace {
        limit: MAX_PARALLEL,
        successes: 0,
    };
    let mut pending: Vec<(usize, usize, Request)> = Vec::with_capacity(MAX_PARALLEL);
    let mut retries = std::collections::VecDeque::new();
    let mut next = Instant::now();
    let mut probing = true;
    let previous = blocked_until();
    if let Some(until) = previous.filter(|t| *t > next) {
        next = until;
        pace.slow_down();
        tx.send(SyncEvent::Retry(until))
            .map_err(|_| "Busca cancelada")?;
    }
    loop {
        pause(stop, Duration::ZERO)?;
        // Probe just one page on startup: most refreshes are cache hits.
        if pending.is_empty() && next > Instant::now() {
            pause(stop, next.saturating_duration_since(Instant::now()))?;
        }
        let limit = if probing { 1 } else { pace.limit };
        // Process completed requests before sending more, especially a 429 or a hit.
        if pending.len() < limit
            && Instant::now() >= next
            && !pending.iter().any(|(_, _, r)| r.ready())
        {
            let job = retries.pop_front().or_else(|| {
                while let Some(&(idx, page)) = pages.peek() {
                    if page >= end && (hint.is_none() || idx >= 3) {
                        return None;
                    }
                    pages.next();
                    if page < end {
                        return Some((page, 0usize));
                    }
                }
                None
            });
            if let Some((page, attempt)) = job {
                let start = leaderboard_rank(page, 0);
                tx.send(SyncEvent::Searching(start))
                    .map_err(|_| "Busca cancelada")?;
                let url=format!("https://mee6.xyz/api/plugins/levels/leaderboard/{guild_id}?page={page}&limit={PAGE_SIZE}");
                let request = client
                    .get(&url)
                    .map_err(|_| "Não foi possível consultar o MEE6.")?;
                pending.push((page, attempt, request));
                next = Instant::now()
                    + Duration::from_millis(if limit == 1 && !probing { 1000 } else { 500 });
            } else if pending.is_empty() {
                break;
            }
        }
        let Some(index) = pending.iter().position(|(_, _, r)| r.ready()) else {
            pause(stop, Duration::from_millis(20))?;
            continue;
        };
        let (page, attempt, request) = pending.swap_remove(index);
        let response = request.finish().unwrap_or(Response {
            status: 0,
            retry_after: None,
            body: Vec::new(),
        });
        let mut response = response;
        if response.status == 200 && response.body.len() <= 4096 {
            #[derive(Deserialize)]
            struct ApiError {
                status_code: u32,
            }
            if matches!(
                serde_json::from_slice(&response.body),
                Ok(ApiError { status_code: 429 })
            ) {
                response.status = 429;
            }
        }
        if response.status == 429 {
            let until = register_limit(attempt, response.retry_after)?;
            if attempt >= 4 {
                return Err(
                    "O MEE6 continua limitando as consultas. Aguarde antes de sincronizar.".into(),
                );
            }
            pace.slow_down();
            next = next.max(until);
            retries.push_front((page, attempt + 1));
            tx.send(SyncEvent::Retry(next))
                .map_err(|_| "Busca cancelada")?;
            continue;
        }
        let mut result = match response_page(&response, page) {
            Ok(result) => result,
            Err((_, Some(delay))) if attempt < 2 && delay <= 30 => {
                pace.slow_down();
                let wait = delay.max(2 << attempt);
                next = next.max(Instant::now() + Duration::from_secs(wait));
                retries.push_back((page, attempt + 1));
                tx.send(SyncEvent::Retry(next))
                    .map_err(|_| "Busca cancelada")?;
                continue;
            }
            Err((reason, _)) => {
                return Err(format!("{reason} Tente novamente com a posição do /rank."))
            }
        };
        probing = false;
        pace.success();
        if let Some(first) = result.players.first() {
            if !first_ids.insert(first.id.to_owned()) {
                return Err("O MEE6 repetiu uma página. Tente novamente.".into());
            }
        }
        if let Some((idx, p)) = result
            .players
            .iter()
            .enumerate()
            .find(|(_, p)| matches_player(p, query))
        {
            pending.clear();
            let avatar = avatar(&client, p, stop);
            return Ok(Mee6SyncData {
                guild_name: result
                    .guild
                    .take()
                    .map(|g| g.name)
                    .unwrap_or_else(|| format!("Servidor {guild_id}")),
                user_id: p.id.to_owned(),
                username: p.username.to_string(),
                level: p.level,
                current_xp: p.detailed_xp[0],
                rank: leaderboard_rank(page, idx),
                avatar,
                role_milestones: result.milestones(),
            });
        }
        if result.players.len() < PAGE_SIZE {
            end = end.min(page);
            pending.retain(|(p, _, _)| *p < end);
            retries.retain(|(p, _)| *p < end);
        }
    }
    if nearby_only {
        return Err("Posição desatualizada. Informe o /rank ou clique em Sincronizar para buscar no ranking.".into());
    }
    Err("Usuário ausente no ranking público. Confira o servidor e o nome ou ID.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_pause_expires_without_resetting() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("pause");
        std::fs::write(&file, "1550").unwrap();
        assert_eq!(saved_limit(&file, 1000), Some(Duration::from_secs(550)));
        assert_eq!(saved_limit(&file, 1500), Some(Duration::from_secs(50)));
        assert_eq!(saved_limit(&file, 1550), None);
        std::fs::write(&file, "invalid").unwrap();
        assert_eq!(saved_limit(&file, 1000), None);
    }

    #[test]
    fn long_retry_after_and_backoff() {
        assert!(cooldown(0, Some(95)) >= Duration::from_secs(95));
        assert!(cooldown(0, None) >= Duration::from_secs(60));
        assert!(cooldown(1, None) > cooldown(0, None));
        assert!(cooldown(2, None) > cooldown(1, None));
        assert!(cooldown(0, Some(0)) > Duration::ZERO);
    }

    #[test]
    fn deep_search_and_hint() {
        assert_eq!(search_pages(None).nth(500), Some(500));
        assert_eq!(leaderboard_rank(500, 999), 501000);
        assert_eq!(rank_hint("#500.001"), Some(500001));
        assert_eq!(rank_hint("0"), None);
        assert_eq!(
            search_pages(Some(500001)).take(5).collect::<Vec<_>>(),
            [500, 499, 501, 0, 1]
        );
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
        let players = serde_json::from_str::<Page>(r#"{"page":0,"players":[{"id":"123","username":"hansuke_1","level":4,"detailed_xp":[1,2,3]}]}"#).unwrap().players;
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
            "page":0, "guild": {"id": "123", "name": "Hansuke Server"},
            "role_rewards": [{"rank": 20, "role": {"name": "Ativo"}}],
            "players": [{"id": "555", "username": "cazcudo_", "avatar": "abc123", "level": 29, "detailed_xp": [5590, 5750, 99999]}]
        }"#;
        let mut data: Page = serde_json::from_str(sample).unwrap();
        assert_eq!(data.guild.as_ref().unwrap().name, "Hansuke Server");
        let ms = data.milestones();
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0].level, 20);
        assert_eq!(ms[0].name, "Ativo");
        let ps = data.players;
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].username, "cazcudo_");
        assert_eq!(ps[0].level, 29);
        assert_eq!(ps[0].detailed_xp[0], 5590);
    }
    #[test]
    fn cache_is_bounded_and_scoped() {
        let mut cache = RankCache::default();
        let guild = "123456789012345678";
        cache.remember(guild, "@Example", 456);
        assert_eq!(cache.lookup(guild, "example"), Some(456));
        assert_eq!(cache.lookup("223456789012345678", "example"), None);
        assert_eq!(cache.lookup(guild, "other"), None);
        cache.remember(guild, "example", 123);
        assert_eq!(cache.lookup(guild, "example"), Some(123));
        for i in 1..=16 {
            cache.remember(guild, &i.to_string(), i);
        }
        assert_eq!(cache.0.len(), 16);
        assert!(cache.lookup(guild, "example").is_none());
    }
    #[test]
    fn cancellation_interrupts_backoff() {
        let (tx, rx) = mpsc::channel();
        drop(tx);
        assert!(pause(&rx, Duration::from_secs(20)).is_err());
    }
    #[test]
    fn throttle_recovers_gradually() {
        let mut pace = Pace::default();
        pace.slow_down();
        assert_eq!(pace.limit, 1);
        for _ in 0..3 {
            pace.success();
        }
        assert_eq!(pace.limit, 2);
        for _ in 0..10 {
            pace.success();
        }
        assert_eq!(pace.limit, 3);
        pace.slow_down();
        assert_eq!(pace.limit, 1);
    }
    #[test]
    fn status_and_retry_after() {
        for (status, wait) in [(429, Some(7)), (502, Some(7)), (403, None), (404, None)] {
            let response = Response {
                status,
                retry_after: Some(7),
                body: Vec::new(),
            };
            assert_eq!(response_page(&response, 0).err().unwrap().1, wait);
        }
    }
    #[test]
    fn rejects_html_and_malformed_pages() {
        for body in [
            "<html>",
            r#"{"page":1,"players":[]}"#,
            r#"{"page":0,"players":[{}]}"#,
        ] {
            let response = Response {
                status: 200,
                retry_after: None,
                body: body.as_bytes().to_vec(),
            };
            assert!(response_page(&response, 0).is_err());
        }
    }
}
