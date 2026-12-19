//! Official MEE6 XP formulas, progression/regression engine, and daily schedule builder.

use chrono::{Datelike, Duration, Local, NaiveDateTime, Timelike};

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanMode {
    Progression,
    Regression,
    Reached,
}

#[derive(Debug, Clone)]
pub struct ScenarioResult {
    pub label: String,
    pub xp_per_msg: u64,
    pub total_messages: u64,
    pub total_minutes: u64,
    pub total_time_str: String,
    pub daily_messages: Option<f64>,
    pub daily_minutes: Option<f64>,
    pub daily_time_str: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DailyScheduleItem {
    pub day_number: String,
    pub weekday_abbr: &'static str,
    pub hours_str: String,
    pub messages: u64,
    pub is_today: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeadlineMode {
    None,
    TargetDate(NaiveDateTime),
    DailyHours(f32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Milestone {
    pub level: u32,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct NextMilestoneInfo {
    pub level: u32,
    pub name: String,
    pub xp_remaining: u64,
}

#[derive(Debug, Clone)]
pub struct XPPlan {
    pub username: String,
    pub current_level: u32,
    pub current_level_xp: u64,
    pub current_level_max_xp: u64,
    pub target_level: u32,

    pub current_total_xp: u64,
    pub target_total_xp: u64,
    pub xp_difference: i64,
    pub abs_xp_difference: u64,
    pub mode: PlanMode,

    pub progress_ratio: f64,
    pub progress_percent: f64,

    pub has_deadline: bool,
    pub deadline_expired: bool,
    pub days_remaining: u32,
    pub subtitle_text: String,

    pub optimistic: ScenarioResult,
    pub medium: ScenarioResult,
    pub conservative: ScenarioResult,

    pub daily_schedule: Vec<DailyScheduleItem>,
    pub overflow_days: u32,
    pub next_milestone: Option<NextMilestoneInfo>,
}

/// XP necessário para upar do nível `n` para `n + 1`:
/// `xp_nivel(n) = 5 * (n^2) + 50 * n + 100`
pub fn xp_for_level(level: u32) -> u64 {
    let n = level as u64;
    5 * n * n + 50 * n + 100
}

/// XP total acumulado até o início do nível `L`:
/// `xp_total(L) = (5 / 6) * L * (2 * L^2 + 27 * L + 91)`
pub fn xp_total_at_level(level: u32) -> u64 {
    let l = level as u128;
    ((5 * l * (2 * l * l + 27 * l + 91)) / 6) as u64
}

/// Formata minutos como `Xh Ym` (ou `Xh` quando `compact_zero_min` e minutos == 0).
pub fn format_minutes(total_minutes: f64, compact_zero_min: bool) -> String {
    let rounded = total_minutes.round().max(0.0) as u64;
    let hours = rounded / 60;
    let mins = rounded % 60;
    if hours == 0 {
        format!("{mins}m")
    } else if compact_zero_min && mins == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {mins:02}m")
    }
}

/// Formata inteiro com separador de milhar por ponto (padrão pt-BR).
pub fn format_xp_number(value: u64) -> String {
    let s = value.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx) % 3 == 0 {
            out.push('.');
        }
        out.push(b as char);
    }
    out
}

fn build_scenario(
    label: &str,
    xp_per_msg: u64,
    abs_xp_diff: u64,
    has_deadline: bool,
    days_remaining: u32,
    lang: Lang,
) -> ScenarioResult {
    // 1 mensagem válida = 1 minuto (cooldown fixo de 60s)
    let total_messages = if abs_xp_diff == 0 {
        0
    } else {
        abs_xp_diff.div_ceil(xp_per_msg)
    };
    let total_minutes = total_messages;
    let total_time_str = format_minutes(total_minutes as f64, false);

    let (daily_messages, daily_minutes, daily_time_str) = if has_deadline && days_remaining > 0 {
        let d_msgs = total_messages as f64 / days_remaining as f64;
        let d_mins = total_minutes as f64 / days_remaining as f64;
        let d_str = format!("{} {}", format_minutes(d_mins, true), lang.per_day_suffix());
        (Some(d_msgs), Some(d_mins), Some(d_str))
    } else {
        (None, None, None)
    };

    ScenarioResult {
        label: label.to_string(),
        xp_per_msg,
        total_messages,
        total_minutes,
        total_time_str,
        daily_messages,
        daily_minutes,
        daily_time_str,
    }
}

impl XPPlan {
    pub fn bar_width(&self, width: f32) -> f32 {
        if self.mode == PlanMode::Reached {
            width
        } else {
            // Keep the final pixel empty until the XP threshold is reached.
            (width * self.progress_ratio as f32).min((width - 1.0).max(0.0))
        }
    }

    // Equivalent messages at the scenario rate, not a count of Discord events.
    pub fn estimated_sent(&self, sc: &ScenarioResult) -> u64 {
        self.current_total_xp / sc.xp_per_msg
    }

    pub fn message_summary(&self, sc: &ScenarioResult, lang: Lang) -> String {
        let sent = lang.format_number(self.estimated_sent(sc));
        let left = lang.format_number(sc.total_messages);
        match lang {
            Lang::Pt => format!("≈ {sent} enviadas · faltam {left} msgs"),
            Lang::En => format!("≈ {sent} sent · {left} msgs left"),
            Lang::Es => format!("≈ {sent} enviadas · faltan {left} msgs"),
        }
    }
}

pub enum Target {
    AtLeast(u32),
    Exact(u32),
}

#[allow(clippy::too_many_arguments)]
pub fn calculate_xp_plan(
    username: &str,
    current_level: u32,
    current_level_xp: u64,
    target: Target,
    deadline_mode: DeadlineMode,
    now_override: Option<NaiveDateTime>,
    max_schedule_cards: u32,
    lang: Lang,
    milestones: &[Milestone],
) -> XPPlan {
    let clean_name = {
        let trimmed = username.trim();
        if trimmed.is_empty() {
            lang.default_username().to_string()
        } else {
            trimmed.to_string()
        }
    };

    let current_level_max_xp = xp_for_level(current_level);
    let clamped_xp = current_level_xp.min(current_level_max_xp);

    let current_total_xp = xp_total_at_level(current_level) + clamped_xp;
    let target_level = match target {
        Target::AtLeast(n) | Target::Exact(n) => n,
    };
    let target_total_xp = xp_total_at_level(target_level);
    let xp_difference = match target {
        Target::AtLeast(_) => target_total_xp.saturating_sub(current_total_xp) as i64,
        Target::Exact(_) => target_total_xp as i64 - current_total_xp as i64,
    };
    let abs_xp_diff = xp_difference.unsigned_abs();

    let mode = if xp_difference > 0 {
        PlanMode::Progression
    } else if xp_difference < 0 {
        PlanMode::Regression
    } else {
        PlanMode::Reached
    };

    let ratio = match mode {
        PlanMode::Progression => {
            if target_total_xp > 0 {
                (current_total_xp as f64 / target_total_xp as f64).clamp(0.0, 1.0)
            } else {
                1.0
            }
        }
        PlanMode::Regression => {
            if current_total_xp > 0 {
                (target_total_xp as f64 / current_total_xp as f64).clamp(0.0, 1.0)
            } else {
                0.0
            }
        }
        PlanMode::Reached => 1.0,
    };
    let progress_percent = if mode == PlanMode::Reached {
        100.0
    } else {
        ((ratio * 1000.0).round() / 10.0).min(99.9)
    };

    let ref_now = now_override.unwrap_or_else(|| Local::now().naive_local());
    let mut deadline_active = false;
    let mut deadline_expired = false;
    let mut days_remaining: u32 = 0;
    let subtitle_text: String;

    match deadline_mode {
        DeadlineMode::None => {
            subtitle_text = lang.no_deadline_subtitle().to_string();
        }
        DeadlineMode::TargetDate(dl) => {
            deadline_active = true;
            if dl <= ref_now {
                deadline_expired = true;
                days_remaining = 1;
            } else {
                let delta_days = (dl.date() - ref_now.date()).num_days();
                days_remaining = (delta_days + 1).max(1) as u32;
            }
            subtitle_text = lang.deadline_subtitle(
                dl.day(),
                dl.month(),
                dl.year(),
                dl.hour(),
                dl.minute(),
                days_remaining,
                deadline_expired,
            );
        }
        DeadlineMode::DailyHours(hrs) => {
            let safe_hrs = hrs.clamp(0.25, 24.0) as f64;
            let medium_msgs = if abs_xp_diff == 0 {
                0
            } else {
                abs_xp_diff.div_ceil(20)
            };
            let mins_per_day = safe_hrs * 60.0;
            let days_needed = ((medium_msgs as f64 / mins_per_day).ceil() as u32).max(1);
            deadline_active = true;
            days_remaining = days_needed;
            let eta_date = ref_now.date() + Duration::days((days_needed.saturating_sub(1)) as i64);
            let hrs_str = format_minutes(mins_per_day, true);
            subtitle_text = lang.predicted_date_subtitle(
                eta_date.day(),
                eta_date.month(),
                eta_date.year(),
                days_needed,
                &hrs_str,
            );
        }
    }

    let is_regression = mode == PlanMode::Regression;
    let optimistic = build_scenario(
        lang.scenario_fast(is_regression),
        25,
        abs_xp_diff,
        deadline_active,
        days_remaining,
        lang,
    );
    let medium = build_scenario(
        lang.scenario_medium(),
        20,
        abs_xp_diff,
        deadline_active,
        days_remaining,
        lang,
    );
    let conservative = build_scenario(
        lang.scenario_slow(is_regression),
        15,
        abs_xp_diff,
        deadline_active,
        days_remaining,
        lang,
    );

    let mut daily_schedule = Vec::new();
    let mut overflow_days = 0;

    if deadline_active && days_remaining > 0 {
        let per_day_msgs = medium.daily_messages.unwrap_or(0.0).ceil() as u64;
        let per_day_hours = format_minutes(medium.daily_minutes.unwrap_or(0.0), true);
        let visible = days_remaining.min(max_schedule_cards);
        overflow_days = days_remaining.saturating_sub(visible);

        let start_date = ref_now.date();
        for idx in 0..visible {
            let d = start_date + Duration::days(idx as i64);
            daily_schedule.push(DailyScheduleItem {
                day_number: format!("{:02}", d.day()),
                weekday_abbr: lang.weekday_abbr(d.weekday()),
                hours_str: per_day_hours.clone(),
                messages: per_day_msgs,
                is_today: idx == 0,
            });
        }
    }

    // Find next upcoming milestone between current_level and target_level (in progression mode)
    let next_milestone = if mode == PlanMode::Progression {
        milestones
            .iter()
            .filter(|m| {
                m.level > current_level && m.level <= target_level && !m.name.trim().is_empty()
            })
            .min_by_key(|m| m.level)
            .map(|m| {
                let m_xp = xp_total_at_level(m.level);
                NextMilestoneInfo {
                    level: m.level,
                    name: m.name.trim().to_string(),
                    xp_remaining: m_xp.saturating_sub(current_total_xp),
                }
            })
    } else {
        None
    };

    XPPlan {
        username: clean_name,
        current_level,
        current_level_xp: clamped_xp,
        current_level_max_xp,
        target_level,
        current_total_xp,
        target_total_xp,
        xp_difference,
        abs_xp_difference: abs_xp_diff,
        mode,
        progress_ratio: ratio,
        progress_percent,
        has_deadline: deadline_active,
        deadline_expired,
        days_remaining,
        subtitle_text,
        optimistic,
        medium,
        conservative,
        daily_schedule,
        overflow_days,
        next_milestone,
    }
}

/// Build a clean Discord-ready Markdown summary for quick pasting into Discord chat.
pub fn build_discord_markdown(plan: &XPPlan, lang: Lang) -> String {
    let title = match plan.mode {
        PlanMode::Progression => lang.title_progression(plan.target_level),
        PlanMode::Regression => lang.title_regression(plan.target_level),
        PlanMode::Reached => lang.title_reached(plan.target_level),
    };
    let sign = if plan.mode == PlanMode::Regression {
        "-"
    } else {
        "+"
    };
    let xp_diff = format!("{}{} XP", sign, lang.format_number(plan.abs_xp_difference));
    let mut lines = vec![
        format!("### {} — {}", title, plan.username),
        format!(
            "**{} {} → {} {}** • `{}` (`{:.1}%`)",
            lang.level_word(),
            plan.current_level,
            lang.level_word(),
            plan.target_level,
            xp_diff,
            plan.progress_percent
        ),
        format!("📅 {}", plan.subtitle_text),
    ];

    if let Some(ms) = &plan.next_milestone {
        lines.push(format!(
            "🏅 {}",
            lang.ui_next_milestone_label(&ms.name, ms.level, &lang.format_number(ms.xp_remaining))
        ));
    }

    let fmt_sc = |sc: &ScenarioResult, icon: &str| -> String {
        let time = match &sc.daily_time_str {
            Some(daily) => format!("{daily} • {} total", sc.total_time_str),
            None => sc.total_time_str.clone(),
        };
        format!(
            "{icon} **{} ({} XP/msg):** `{time}` ({})",
            sc.label,
            sc.xp_per_msg,
            plan.message_summary(sc, lang)
        )
    };

    lines.push(String::new());
    lines.push(fmt_sc(&plan.optimistic, "🟢"));
    lines.push(fmt_sc(&plan.medium, "🔵"));
    lines.push(fmt_sc(&plan.conservative, "🟠"));
    lines.push("-# MEE6 Dynamic Insland by hansuke".to_string());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_official_mee6_formulas() {
        assert_eq!(xp_for_level(0), 100);
        assert_eq!(xp_for_level(1), 155);
        assert_eq!(xp_for_level(10), 1100);

        let mut running = 0u64;
        for lvl in 0..150 {
            assert_eq!(xp_total_at_level(lvl), running);
            running += xp_for_level(lvl);
        }
    }

    #[test]
    fn test_progression_and_regression_modes() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 15)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap();
        let dl = NaiveDate::from_ymd_opt(2026, 12, 25)
            .unwrap()
            .and_hms_opt(23, 50, 0)
            .unwrap();

        let prog = calculate_xp_plan(
            "Alex",
            45,
            7780,
            Target::Exact(60),
            DeadlineMode::None,
            Some(now),
            14,
            Lang::Pt,
            &[],
        );
        assert_eq!(prog.mode, PlanMode::Progression);
        assert!(prog.xp_difference > 0);
        assert_eq!(prog.optimistic.label, "Otimista");

        let reg = calculate_xp_plan(
            "Alex",
            50,
            2000,
            Target::Exact(40),
            DeadlineMode::TargetDate(dl),
            Some(now),
            14,
            Lang::Pt,
            &[],
        );
        assert_eq!(reg.mode, PlanMode::Regression);
        assert!(reg.xp_difference < 0);
        assert_eq!(reg.days_remaining, 11);
        assert_eq!(reg.daily_schedule.len(), 11);
        assert_eq!(reg.optimistic.label, "Rápido");

        let ms = vec![Milestone {
            level: 15,
            name: "Prata".into(),
        }];
        let eta = calculate_xp_plan(
            "Alex",
            10,
            500,
            Target::Exact(20),
            DeadlineMode::DailyHours(2.0),
            Some(now),
            14,
            Lang::En,
            &ms,
        );
        assert!(eta.has_deadline);
        assert!(eta.subtitle_text.starts_with("ETA:"));
        assert_eq!(eta.next_milestone.as_ref().unwrap().name, "Prata");
        let md = build_discord_markdown(&eta, Lang::En);
        assert!(md.contains("Road to Level 20"));
    }

    #[test]
    fn forecast_tracks_xp_across_all_rates_and_keeps_completed_goals() {
        let plan = |level, xp, goal| {
            calculate_xp_plan(
                "Alex",
                level,
                xp,
                Target::AtLeast(goal),
                DeadlineMode::None,
                None,
                10,
                Lang::Pt,
                &[],
            )
        };
        let start = plan(0, 0, 1);
        assert_eq!(start.progress_ratio, 0.0);
        let mid = plan(0, 50, 1);
        assert_eq!(mid.progress_percent, 50.0);
        for (sc, sent, left) in [
            (&mid.optimistic, 2, 2),
            (&mid.medium, 2, 3),
            (&mid.conservative, 3, 4),
        ] {
            assert_eq!(mid.estimated_sent(sc), sent);
            assert_eq!(sc.total_messages, left);
        }
        assert!(build_discord_markdown(&mid, Lang::Pt).contains("faltam 3 msgs"));
        let last = plan(31, xp_for_level(31) - 1, 32);
        assert!(last.progress_percent < 100.0);
        assert_eq!(last.bar_width(120.0), 119.0);
        assert_eq!(last.medium.total_messages, 1);
        for done in [plan(1, 0, 1), plan(1, 10, 1), plan(2, 0, 1)] {
            assert_eq!(done.mode, PlanMode::Reached);
            assert_eq!(done.progress_ratio, 1.0);
            assert_eq!(done.progress_percent, 100.0);
            assert_eq!(done.bar_width(120.0), 120.0);
            assert_eq!(done.abs_xp_difference, 0);
            assert_eq!(done.medium.total_messages, 0);
        }
    }

    #[test]
    fn test_format_helpers() {
        assert_eq!(format_xp_number(1234567), "1.234.567");
        assert_eq!(format_minutes(300.0, true), "5h");
        assert_eq!(format_minutes(23709.0, false), "395h 09m");
    }
}
