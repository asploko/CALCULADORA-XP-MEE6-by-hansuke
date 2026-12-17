use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Instant;

pub fn today() -> i32 {
    Local::now().date_naive().num_days_from_ce()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub profiles: Vec<Profile>,
    pub size: u8,
    pub game: bool,
    pub month: bool,
    pub active: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub guild: String,
    pub user: String,
    pub name: String,
    pub username: String,
    pub rank: usize,
    pub target: u32,
    pub goal: u64,
    pub level: u32,
    pub xp: u64,
    pub days: BTreeMap<i32, u64>,
    #[serde(skip)]
    pub session: Option<Instant>,
    #[serde(skip)]
    pub gained: u64,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            profiles: vec![],
            size: 1,
            game: false,
            month: false,
            active: None,
        }
    }
}
impl Progress {
    pub fn current(&self) -> Option<&Profile> {
        self.profiles.get(self.active?)
    }

    pub fn observe(
        &mut self,
        guild: String,
        data: &crate::mee6_api::Mee6SyncData,
        target: u32,
        day: i32,
    ) -> bool {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.guild == guild && p.user == data.user_id)
            .unwrap_or_else(|| {
                self.profiles.push(Profile {
                    guild,
                    user: data.user_id.clone(),
                    name: String::new(),
                    username: String::new(),
                    rank: data.rank,
                    target,
                    goal: 1000,
                    level: data.level,
                    xp: data.current_xp,
                    days: BTreeMap::new(),
                    session: None,
                    gained: 0,
                });
                self.profiles.len() - 1
            });
        self.active = Some(idx);
        let p = &mut self.profiles[idx];
        p.name.clone_from(&data.guild_name);
        p.username.clone_from(&data.username);
        p.rank = data.rank;
        p.target = target;
        p.record(data.level, data.current_xp, day)
    }
}

impl Profile {
    fn record(&mut self, level: u32, xp: u64, day: i32) -> bool {
        use crate::math::xp_total_at_level;
        let before = xp_total_at_level(self.level).saturating_add(self.xp);
        let after = xp_total_at_level(level).saturating_add(xp);
        let gain = after.saturating_sub(before);
        let up = level > self.level;
        if self.session.is_some() {
            self.gained = self.gained.saturating_add(gain);
        } else {
            self.session = Some(Instant::now());
        }
        self.days.retain(|d, _| *d >= day - 29 && *d <= day);
        // A primeira leitura de um dia estabelece a base, sem atribuir XP de dias anteriores.
        self.days
            .entry(day)
            .and_modify(|v| *v = v.saturating_add(gain))
            .or_insert(0);
        self.level = level;
        self.xp = xp;
        up
    }

    pub fn estimate(&self, day: i32, remaining: u64) -> String {
        let from = (day - 7)
            .max(self.days.keys().next().copied().unwrap_or(day))
            .min(day);
        let count = (day - from) as u64;
        let sum = self
            .days
            .range(from..day)
            .fold(0u64, |acc, (_, v)| acc.saturating_add(*v));
        if remaining == 0 {
            return "Meta atingida".into();
        }
        if sum == 0 {
            return "Previsão pessoal · aguardando um dia com ganhos de XP".into();
        }
        let days = remaining.saturating_mul(count).div_ceil(sum);
        let date = NaiveDate::from_num_days_from_ce_opt(day)
            .and_then(|d| d.checked_add_days(chrono::Days::new(days)))
            .map(|d| d.format("%d/%m/%Y").to_string())
            .unwrap_or_else(|| "fora do calendário".into());
        format!(
            "Ritmo pessoal · {} XP/dia · meta em {date}",
            sum.div_ceil(count)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(id: &str, level: u32, xp: u64) -> crate::mee6_api::Mee6SyncData {
        crate::mee6_api::Mee6SyncData {
            user_id: id.into(),
            guild_name: "Grupo".into(),
            username: "Alex".into(),
            rank: 7,
            level,
            current_xp: xp,
            avatar: None,
            role_milestones: vec![],
        }
    }
    #[test]
    fn level_session_and_history() {
        let mut m = Progress::default();
        assert!(!m.observe("a".into(), &sample("1", 0, 90), 5, 100));
        assert!(m.observe("a".into(), &sample("1", 1, 10), 5, 100));
        assert!(!m.observe("a".into(), &sample("1", 1, 10), 5, 100));
        let p = m.current().unwrap();
        assert_eq!(p.gained, 20);
        assert_eq!(p.days[&100], 20);
        assert!(p.estimate(101, 100).contains("20 XP/dia"));
        let mut loaded: Progress =
            serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(loaded.current().unwrap().days[&100], 20);
        assert!(loaded.current().unwrap().session.is_none());
        loaded.observe("a".into(), &sample("1", 1, 40), 5, 100);
        assert_eq!(loaded.current().unwrap().gained, 0);
        assert_eq!(loaded.current().unwrap().days[&100], 50);
    }
    #[test]
    fn forecast_uses_previous_seven_days_and_handles_clock_changes() {
        let mut m = Progress::default();
        m.observe("a".into(), &sample("1", 0, 0), 5, 100);
        let profile = &mut m.profiles[0];
        profile.days.insert(100, 10000);
        profile.days.insert(101, 700);
        profile.days.insert(108, 8000);
        assert!(profile.estimate(108, 200).contains("100 XP/dia"));
        assert!(profile.estimate(99, 200).contains("aguardando"));
        assert!(profile.estimate(108, 0).contains("atingida"));
    }

    #[test]
    fn profiles_and_days_are_isolated() {
        let mut m = Progress::default();
        for (g, u) in [("a", "1"), ("b", "1"), ("a", "2")] {
            m.observe(g.into(), &sample(u, 0, 10), 5, 100);
            m.observe(g.into(), &sample(u, 0, 30), 5, 101);
            assert_eq!(m.current().unwrap().days[&101], 0);
        }
        assert_eq!(m.profiles.len(), 3);
        m.observe("a".into(), &sample("1", 0, 35), 5, 130);
        assert_eq!(m.current().unwrap().days.len(), 2);
        assert_eq!(m.current().unwrap().days[&130], 0);
    }
}
