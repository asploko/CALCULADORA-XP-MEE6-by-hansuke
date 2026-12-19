//! Internationalization (PT / EN / ES) for UI and 1920x1080 Apple Bento Grid infographic.

use chrono::Weekday;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Pt,
    En,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Pt, Lang::En, Lang::Es];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "PT",
            Lang::En => "EN",
            Lang::Es => "ES",
        }
    }

    pub fn thousand_sep(self) -> char {
        match self {
            Lang::Pt | Lang::Es => '.',
            Lang::En => ',',
        }
    }

    pub fn format_number(self, value: u64) -> String {
        let sep = self.thousand_sep();
        let s = value.to_string();
        let bytes = s.as_bytes();
        let mut out = String::with_capacity(s.len() + s.len() / 3);
        for (idx, &b) in bytes.iter().enumerate() {
            if idx > 0 && (bytes.len() - idx) % 3 == 0 {
                out.push(sep);
            }
            out.push(b as char);
        }
        out
    }

    pub fn weekday_abbr(self, wd: Weekday) -> &'static str {
        match self {
            Lang::Pt => match wd {
                Weekday::Mon => "SEG",
                Weekday::Tue => "TER",
                Weekday::Wed => "QUA",
                Weekday::Thu => "QUI",
                Weekday::Fri => "SEX",
                Weekday::Sat => "SÁB",
                Weekday::Sun => "DOM",
            },
            Lang::En => match wd {
                Weekday::Mon => "MON",
                Weekday::Tue => "TUE",
                Weekday::Wed => "WED",
                Weekday::Thu => "THU",
                Weekday::Fri => "FRI",
                Weekday::Sat => "SAT",
                Weekday::Sun => "SUN",
            },
            Lang::Es => match wd {
                Weekday::Mon => "LUN",
                Weekday::Tue => "MAR",
                Weekday::Wed => "MIÉ",
                Weekday::Thu => "JUE",
                Weekday::Fri => "VIE",
                Weekday::Sat => "SÁB",
                Weekday::Sun => "DOM",
            },
        }
    }

    pub fn default_username(self) -> &'static str {
        match self {
            Lang::Pt => "Usuário Discord",
            Lang::En => "Discord User",
            Lang::Es => "Usuario de Discord",
        }
    }

    pub fn per_day_suffix(self) -> &'static str {
        match self {
            Lang::Pt => "/ dia",
            Lang::En => "/ day",
            Lang::Es => "/ día",
        }
    }

    pub fn per_day_compact(self) -> &'static str {
        match self {
            Lang::Pt => "msgs/dia",
            Lang::En => "msgs/day",
            Lang::Es => "msgs/día",
        }
    }

    pub fn no_deadline_subtitle(self) -> &'static str {
        match self {
            Lang::Pt => "Sem prazo definido • Ritmo livre",
            Lang::En => "No deadline set • Free pace",
            Lang::Es => "Sin fecha límite • Ritmo libre",
        }
    }

    pub fn deadline_subtitle(
        self,
        day: u32,
        month: u32,
        year: i32,
        hour: u32,
        minute: u32,
        days_remaining: u32,
        expired: bool,
    ) -> String {
        match self {
            Lang::Pt => {
                let w = if days_remaining == 1 { "dia" } else { "dias" };
                let mut s = format!(
                    "Prazo: {day:02}/{month:02}/{year} às {hour:02}:{minute:02} • {days_remaining} {w}"
                );
                if expired {
                    s.push_str(" (prazo vencido)");
                }
                s
            }
            Lang::En => {
                let w = if days_remaining == 1 { "day" } else { "days" };
                let mut s = format!(
                    "Deadline: {month:02}/{day:02}/{year} at {hour:02}:{minute:02} • {days_remaining} {w}"
                );
                if expired {
                    s.push_str(" (expired)");
                }
                s
            }
            Lang::Es => {
                let w = if days_remaining == 1 { "día" } else { "días" };
                let mut s = format!(
                    "Límite: {day:02}/{month:02}/{year} a las {hour:02}:{minute:02} • {days_remaining} {w}"
                );
                if expired {
                    s.push_str(" (vencido)");
                }
                s
            }
        }
    }

    pub fn scenario_fast(self, is_regression: bool) -> &'static str {
        match (self, is_regression) {
            (Lang::Pt, false) => "Otimista",
            (Lang::Pt, true) => "Rápido",
            (Lang::En, false) => "Optimistic",
            (Lang::En, true) => "Fast",
            (Lang::Es, false) => "Optimista",
            (Lang::Es, true) => "Rápido",
        }
    }

    pub fn scenario_medium(self) -> &'static str {
        match self {
            Lang::Pt => "Médio",
            Lang::En => "Average",
            Lang::Es => "Medio",
        }
    }

    pub fn scenario_slow(self, is_regression: bool) -> &'static str {
        match (self, is_regression) {
            (Lang::Pt, false) => "Conservador",
            (Lang::Pt, true) => "Lento",
            (Lang::En, false) => "Conservative",
            (Lang::En, true) => "Slow",
            (Lang::Es, false) => "Conservador",
            (Lang::Es, true) => "Lento",
        }
    }

    // ---- Infographic Texts ----
    pub fn eyebrow_progression(self) -> &'static str {
        match self {
            Lang::Pt => "PLANO DE PROGRESSÃO • MEE6",
            Lang::En => "PROGRESSION PLAN • MEE6",
            Lang::Es => "PLAN DE PROGRESIÓN • MEE6",
        }
    }

    pub fn eyebrow_regression(self) -> &'static str {
        match self {
            Lang::Pt => "PLANO DE REGRESSÃO • MEE6",
            Lang::En => "REVERSE REGRESSION PLAN • MEE6",
            Lang::Es => "PLAN DE REGRESIÓN • MEE6",
        }
    }

    pub fn eyebrow_reached(self) -> &'static str {
        match self {
            Lang::Pt => "META ATINGIDA • MEE6",
            Lang::En => "GOAL REACHED • MEE6",
            Lang::Es => "META ALCANZADA • MEE6",
        }
    }

    pub fn title_progression(self, target: u32) -> String {
        match self {
            Lang::Pt => format!("Rumo ao Nível {target}"),
            Lang::En => format!("Road to Level {target}"),
            Lang::Es => format!("Rumbo al Nivel {target}"),
        }
    }

    pub fn title_regression(self, target: u32) -> String {
        match self {
            Lang::Pt => format!("De volta ao Nível {target}"),
            Lang::En => format!("Back to Level {target}"),
            Lang::Es => format!("De vuelta al Nivel {target}"),
        }
    }

    pub fn title_reached(self, target: u32) -> String {
        match self {
            Lang::Pt => format!("Nível {target} Alcançado"),
            Lang::En => format!("Level {target} Reached"),
            Lang::Es => format!("Nivel {target} Alcanzado"),
        }
    }

    pub fn level_word(self) -> &'static str {
        match self {
            Lang::Pt => "Nível",
            Lang::En => "Level",
            Lang::Es => "Nivel",
        }
    }

    pub fn xp_in_level(self, cur: &str, max: &str, lvl: u32) -> String {
        match self {
            Lang::Pt => format!("{cur} / {max} XP no nível {lvl}"),
            Lang::En => format!("{cur} / {max} XP at level {lvl}"),
            Lang::Es => format!("{cur} / {max} XP en el nivel {lvl}"),
        }
    }

    pub fn diff_label_progression(self) -> &'static str {
        match self {
            Lang::Pt => "XP faltante",
            Lang::En => "XP remaining",
            Lang::Es => "XP faltante",
        }
    }

    pub fn diff_label_regression(self) -> &'static str {
        match self {
            Lang::Pt => "XP de excesso",
            Lang::En => "Excess XP",
            Lang::Es => "XP de exceso",
        }
    }

    pub fn diff_label_reached(self) -> &'static str {
        match self {
            Lang::Pt => "XP restante",
            Lang::En => "XP remaining",
            Lang::Es => "XP restante",
        }
    }

    pub fn verb_msgs_progression(self) -> &'static str {
        match self {
            Lang::Pt => "mensagens válidas",
            Lang::En => "valid messages",
            Lang::Es => "mensajes válidos",
        }
    }

    pub fn verb_msgs_regression(self) -> &'static str {
        match self {
            Lang::Pt => "mensagens a desfazer",
            Lang::En => "messages to undo",
            Lang::Es => "mensajes por deshacer",
        }
    }

    pub fn current_target_xp(self) -> &'static str {
        match self {
            Lang::Pt => "Atual / Alvo XP",
            Lang::En => "Current / Target XP",
            Lang::Es => "Actual / Meta XP",
        }
    }

    pub fn hero_daily_eyebrow(self) -> &'static str {
        match self {
            Lang::Pt => "RITMO DIÁRIO MÉDIO",
            Lang::En => "AVERAGE DAILY PACE",
            Lang::Es => "RITMO DIARIO MEDIO",
        }
    }

    pub fn hero_total_eyebrow(self) -> &'static str {
        match self {
            Lang::Pt => "TEMPO TOTAL MÉDIO",
            Lang::En => "AVERAGE TOTAL TIME",
            Lang::Es => "TIEMPO TOTAL MEDIO",
        }
    }

    pub fn hero_footnote(self) -> &'static str {
        match self {
            Lang::Pt => "Média de 20 XP por minuto (cooldown de 60s)",
            Lang::En => "Average 20 XP per minute (60s cooldown)",
            Lang::Es => "Promedio de 20 XP por minuto (cooldown de 60s)",
        }
    }

    pub fn schedule_header(self) -> &'static str {
        match self {
            Lang::Pt => "CRONOGRAMA DIÁRIO • RITMO MÉDIO",
            Lang::En => "DAILY SCHEDULE • AVERAGE PACE",
            Lang::Es => "CRONOGRAMA DIARIO • RITMO MEDIO",
        }
    }

    pub fn days_remaining_label(self, n: u32) -> String {
        match self {
            Lang::Pt => format!(
                "{n} {}",
                if n == 1 {
                    "dia restante"
                } else {
                    "dias restantes"
                }
            ),
            Lang::En => format!("{n} {}", if n == 1 { "day left" } else { "days left" }),
            Lang::Es => format!(
                "{n} {}",
                if n == 1 {
                    "día restante"
                } else {
                    "días restantes"
                }
            ),
        }
    }

    pub fn more_days_label(self, n: u32) -> String {
        match self {
            Lang::Pt => format!("+{n} DIAS"),
            Lang::En => format!("+{n} DAYS"),
            Lang::Es => format!("+{n} DÍAS"),
        }
    }

    pub fn same_pace(self) -> &'static str {
        match self {
            Lang::Pt => "Mesmo ritmo",
            Lang::En => "Same pace",
            Lang::Es => "Mismo ritmo",
        }
    }

    pub fn scenarios_header(self) -> &'static str {
        match self {
            Lang::Pt => "VARIÁVEIS DE GANHO DE XP • COOLDOWN DE 60 SEGUNDOS",
            Lang::En => "XP GAIN SCENARIOS • 60-SECOND COOLDOWN",
            Lang::Es => "VARIABLES DE GANANCIA DE XP • COOLDOWN DE 60 SEGUNDOS",
        }
    }

    // ---- Desktop UI Texts ----
    pub fn ui_ready_status(self) -> &'static str {
        match self {
            Lang::Pt => "Pronto • Cole uma print com Ctrl+V, arraste uma imagem ou edite os dados.",
            Lang::En => {
                "Ready • Paste a screenshot with Ctrl+V, drag an image, or edit the fields."
            }
            Lang::Es => {
                "Listo • Pega una captura con Ctrl+V, arrastra una imagen o edita los datos."
            }
        }
    }

    pub fn ui_sec_import(self) -> &'static str {
        match self {
            Lang::Pt => "IMPORTAR PRINT (/RANK)",
            Lang::En => "IMPORT SCREENSHOT (/RANK)",
            Lang::Es => "IMPORTAR CAPTURA (/RANK)",
        }
    }

    pub fn ui_btn_import(self) -> &'static str {
        match self {
            Lang::Pt => "Importar Print",
            Lang::En => "Import Image",
            Lang::Es => "Importar Imagen",
        }
    }

    pub fn ui_btn_reading(self) -> &'static str {
        match self {
            Lang::Pt => "Lendo...",
            Lang::En => "Reading...",
            Lang::Es => "Leyendo...",
        }
    }

    pub fn ui_btn_paste(self) -> &'static str {
        match self {
            Lang::Pt => "Colar (Ctrl+V)",
            Lang::En => "Paste (Ctrl+V)",
            Lang::Es => "Pegar (Ctrl+V)",
        }
    }

    pub fn ui_hint_drag(self) -> &'static str {
        match self {
            Lang::Pt => "ou arraste a imagem na janela",
            Lang::En => "or drag an image onto the window",
            Lang::Es => "o arrastra la imagen a la ventana",
        }
    }

    pub fn ui_sec_profile(self) -> &'static str {
        match self {
            Lang::Pt => "PERFIL DO USUÁRIO",
            Lang::En => "USER PROFILE",
            Lang::Es => "PERFIL DE USUARIO",
        }
    }

    pub fn ui_avatar_opt(self) -> &'static str {
        match self {
            Lang::Pt => "Foto de perfil (opcional)",
            Lang::En => "Profile picture (optional)",
            Lang::Es => "Foto de perfil (opcional)",
        }
    }

    pub fn ui_btn_change(self) -> &'static str {
        match self {
            Lang::Pt => "Alterar",
            Lang::En => "Change",
            Lang::Es => "Cambiar",
        }
    }

    pub fn ui_btn_remove(self) -> &'static str {
        match self {
            Lang::Pt => "Remover",
            Lang::En => "Remove",
            Lang::Es => "Quitar",
        }
    }

    pub fn ui_lbl_username(self) -> &'static str {
        match self {
            Lang::Pt => "Nome de usuário",
            Lang::En => "Username",
            Lang::Es => "Nombre de usuario",
        }
    }

    pub fn ui_sec_levels(self) -> &'static str {
        match self {
            Lang::Pt => "NÍVEIS E XP",
            Lang::En => "LEVELS & XP",
            Lang::Es => "NIVELES Y XP",
        }
    }

    pub fn ui_lbl_current_lvl(self) -> &'static str {
        match self {
            Lang::Pt => "Nível Atual",
            Lang::En => "Current Level",
            Lang::Es => "Nivel Actual",
        }
    }

    pub fn ui_lbl_target_lvl(self) -> &'static str {
        match self {
            Lang::Pt => "Nível Alvo",
            Lang::En => "Target Level",
            Lang::Es => "Nivel Meta",
        }
    }

    pub fn ui_lbl_current_xp(self) -> &'static str {
        match self {
            Lang::Pt => "XP Atual no nível",
            Lang::En => "Current level XP",
            Lang::Es => "XP Actual en el nivel",
        }
    }

    pub fn ui_max_level_xp(self, lvl: u32, max_fmt: &str) -> String {
        match self {
            Lang::Pt => format!("Máximo do nível {lvl}: {max_fmt} XP"),
            Lang::En => format!("Level {lvl} max: {max_fmt} XP"),
            Lang::Es => format!("Máximo del nivel {lvl}: {max_fmt} XP"),
        }
    }

    pub fn ui_sec_deadline(self) -> &'static str {
        match self {
            Lang::Pt => "PRAZO E CRONOGRAMA",
            Lang::En => "DEADLINE & SCHEDULE",
            Lang::Es => "PLAZO Y CRONOGRAMA",
        }
    }

    pub fn ui_chk_deadline(self) -> &'static str {
        match self {
            Lang::Pt => "Definir prazo final",
            Lang::En => "Set target deadline",
            Lang::Es => "Definir fecha límite",
        }
    }

    pub fn ui_lbl_date(self) -> &'static str {
        match self {
            Lang::Pt => "Data limite",
            Lang::En => "Target date",
            Lang::Es => "Fecha límite",
        }
    }

    pub fn ui_prefix_day(self) -> &'static str {
        match self {
            Lang::Pt => "Dia ",
            Lang::En => "Day ",
            Lang::Es => "Día ",
        }
    }

    pub fn ui_prefix_month(self) -> &'static str {
        match self {
            Lang::Pt => "Mês ",
            Lang::En => "Mo ",
            Lang::Es => "Mes ",
        }
    }

    pub fn ui_lbl_time(self) -> &'static str {
        match self {
            Lang::Pt => "Horário limite",
            Lang::En => "Target time",
            Lang::Es => "Hora límite",
        }
    }

    pub fn ui_badge_progression(self, xp_fmt: &str) -> String {
        match self {
            Lang::Pt => format!("Progressão • +{xp_fmt} XP"),
            Lang::En => format!("Progression • +{xp_fmt} XP"),
            Lang::Es => format!("Progresión • +{xp_fmt} XP"),
        }
    }

    pub fn ui_badge_regression(self, xp_fmt: &str) -> String {
        match self {
            Lang::Pt => format!("Regressão • -{xp_fmt} XP"),
            Lang::En => format!("Regression • -{xp_fmt} XP"),
            Lang::Es => format!("Regresión • -{xp_fmt} XP"),
        }
    }

    pub fn ui_badge_reached(self) -> &'static str {
        match self {
            Lang::Pt => "Meta atingida • 0 XP",
            Lang::En => "Goal reached • 0 XP",
            Lang::Es => "Meta alcanzada • 0 XP",
        }
    }

    pub fn ui_summary_avg(self, val: &str) -> String {
        match self {
            Lang::Pt => format!("Médio: {val}"),
            Lang::En => format!("Avg: {val}"),
            Lang::Es => format!("Medio: {val}"),
        }
    }

    pub fn ui_btn_save(self) -> &'static str {
        match self {
            Lang::Pt => "Salvar PNG (1920×1080)",
            Lang::En => "Save PNG (1920×1080)",
            Lang::Es => "Guardar PNG (1920×1080)",
        }
    }

    pub fn ui_btn_copy(self) -> &'static str {
        match self {
            Lang::Pt => "Copiar Imagem",
            Lang::En => "Copy Image",
            Lang::Es => "Copiar Imagen",
        }
    }

    pub fn ui_preview_caption(self) -> &'static str {
        match self {
            Lang::Pt => "Pré-visualização ao vivo • Apple Bento Grid",
            Lang::En => "Live preview • Apple Bento Grid",
            Lang::Es => "Vista previa en vivo • Apple Bento Grid",
        }
    }

    pub fn ui_drop_overlay(self) -> &'static str {
        match self {
            Lang::Pt => "Solte a print do /rank aqui para ler automaticamente",
            Lang::En => "Drop your /rank screenshot here to scan automatically",
            Lang::Es => "Suelta la captura de /rank aquí para leer automáticamente",
        }
    }

    pub fn ui_copied_ok(self) -> &'static str {
        match self {
            Lang::Pt => "Imagem 1920x1080 copiada! Cole diretamente no Discord (Ctrl+V).",
            Lang::En => "1920x1080 image copied! Paste directly into Discord (Ctrl+V).",
            Lang::Es => "¡Imagen 1920x1080 copiada! Pégala directamente en Discord (Ctrl+V).",
        }
    }

    pub fn ui_no_clipboard_img(self) -> &'static str {
        match self {
            Lang::Pt => "Nenhuma imagem encontrada na área de transferência.",
            Lang::En => "No image found in clipboard.",
            Lang::Es => "No se encontró ninguna imagen en el portapapeles.",
        }
    }

    pub fn ui_sec_themes(self) -> &'static str {
        match self {
            Lang::Pt => "TEMAS E APARÊNCIA",
            Lang::En => "THEMES & APPEARANCE",
            Lang::Es => "TEMAS Y APARIENCIA",
        }
    }

    pub fn ui_lbl_app_theme(self) -> &'static str {
        match self {
            Lang::Pt => "Tema do aplicativo",
            Lang::En => "App theme",
            Lang::Es => "Tema de la app",
        }
    }

    pub fn ui_lbl_chart_theme(self) -> &'static str {
        match self {
            Lang::Pt => "Tema do resultado (PNG)",
            Lang::En => "Result theme (PNG)",
            Lang::Es => "Tema del resultado (PNG)",
        }
    }

    pub fn ui_lbl_chart_layout(self) -> &'static str {
        match self {
            Lang::Pt => "Estilo do gráfico (PNG)",
            Lang::En => "Chart layout (PNG)",
            Lang::Es => "Estilo del gráfico (PNG)",
        }
    }

    pub fn ui_chk_separate_png_theme(self) -> &'static str {
        match self {
            Lang::Pt => "Usar tema diferente no PNG",
            Lang::En => "Use separate PNG theme",
            Lang::Es => "Usar tema distinto en PNG",
        }
    }

    pub fn rings_header(self) -> &'static str {
        match self {
            Lang::Pt => "ANÉIS DE PROGRESSO • META & NÍVEL ATUAL",
            Lang::En => "PROGRESS RINGS • TARGET & CURRENT LEVEL",
            Lang::Es => "ANILLOS DE PROGRESO • META Y NIVEL ACTUAL",
        }
    }

    pub fn rings_goal_label(self) -> &'static str {
        match self {
            Lang::Pt => "Meta Total",
            Lang::En => "Total Goal",
            Lang::Es => "Meta Total",
        }
    }

    pub fn rings_current_lvl_label(self, lvl: u32) -> String {
        match self {
            Lang::Pt => format!("Nível {lvl} Atual"),
            Lang::En => format!("Level {lvl} Now"),
            Lang::Es => format!("Nivel {lvl} Actual"),
        }
    }

    pub fn keynote_range_line(self, fast: &str, slow: &str) -> String {
        match self {
            Lang::Pt => format!("Faixa estimada entre {fast} (otimista) e {slow} (conservador)."),
            Lang::En => {
                format!("Estimated range from {fast} (optimistic) to {slow} (conservative).")
            }
            Lang::Es => format!("Rango estimado entre {fast} (optimista) y {slow} (conservador)."),
        }
    }

    // ---- 1-Minute MEE6 Cooldown Reminder ----
    pub fn ui_sec_reminder(self) -> &'static str {
        match self {
            Lang::Pt => "AVISO DE MENSAGEM (1 MIN)",
            Lang::En => "MESSAGE REMINDER (1 MIN)",
            Lang::Es => "AVISO DE MENSAJE (1 MIN)",
        }
    }

    pub fn ui_btn_start(self) -> &'static str {
        match self {
            Lang::Pt => "Iniciar",
            Lang::En => "Start",
            Lang::Es => "Iniciar",
        }
    }

    pub fn ui_btn_pause(self) -> &'static str {
        match self {
            Lang::Pt => "Pausar",
            Lang::En => "Pause",
            Lang::Es => "Pausar",
        }
    }

    pub fn ui_btn_reset(self) -> &'static str {
        match self {
            Lang::Pt => "Reiniciar",
            Lang::En => "Reset",
            Lang::Es => "Reiniciar",
        }
    }

    pub fn ui_chk_sound(self) -> &'static str {
        match self {
            Lang::Pt => "Som de alerta",
            Lang::En => "Alert sound",
            Lang::Es => "Sonido de alerta",
        }
    }

    pub fn ui_reminder_alert(self, cycles: u32) -> String {
        match self {
            Lang::Pt => format!("Hora de mandar mensagem no Discord! (Ciclo #{cycles})"),
            Lang::En => format!("Time to send a message on Discord! (Cycle #{cycles})"),
            Lang::Es => format!("¡Hora de enviar un mensaje en Discord! (Ciclo #{cycles})"),
        }
    }

    pub fn ui_reminder_cycles(self, cycles: u32) -> String {
        match self {
            Lang::Pt => format!("Avisos enviados: {cycles}"),
            Lang::En => format!("Alerts triggered: {cycles}"),
            Lang::Es => format!("Avisos enviados: {cycles}"),
        }
    }

    pub fn ui_settings_title(self) -> &'static str {
        match self {
            Lang::Pt => "Configurações",
            Lang::En => "Settings",
            Lang::Es => "Configuración",
        }
    }

    pub fn ui_lbl_language(self) -> &'static str {
        match self {
            Lang::Pt => "Idioma",
            Lang::En => "Language",
            Lang::Es => "Idioma",
        }
    }

    pub fn ui_lbl_alert_sound(self) -> &'static str {
        match self {
            Lang::Pt => "Som da notificação (1 min)",
            Lang::En => "Alert sound (1 min)",
            Lang::Es => "Sonido de alerta (1 min)",
        }
    }

    pub fn ui_btn_test_sound(self) -> &'static str {
        match self {
            Lang::Pt => "Testar",
            Lang::En => "Test",
            Lang::Es => "Probar",
        }
    }

    pub fn ui_btn_close(self) -> &'static str {
        match self {
            Lang::Pt => "Fechar",
            Lang::En => "Close",
            Lang::Es => "Cerrar",
        }
    }

    // ---- v3.0 Features (Mini-Timer, Auto XP, Hours/Day, Milestones, Discord MD, Square, Updates) ----
    pub fn ui_mode_free(self) -> &'static str {
        match self {
            Lang::Pt => "Livre",
            Lang::En => "Free",
            Lang::Es => "Libre",
        }
    }

    pub fn ui_mode_deadline(self) -> &'static str {
        match self {
            Lang::Pt => "Data",
            Lang::En => "Date",
            Lang::Es => "Fecha",
        }
    }

    pub fn ui_mode_daily_hours(self) -> &'static str {
        match self {
            Lang::Pt => "Horas/Dia",
            Lang::En => "Hrs/Day",
            Lang::Es => "Hrs/Día",
        }
    }

    pub fn predicted_date_subtitle(
        self,
        day: u32,
        month: u32,
        year: i32,
        days_needed: u32,
        hours_str: &str,
    ) -> String {
        match self {
            Lang::Pt => {
                let w = if days_needed == 1 { "dia" } else { "dias" };
                format!(
                    "Previsão: {day:02}/{month:02}/{year} • {days_needed} {w} ({hours_str}/dia)"
                )
            }
            Lang::En => {
                let w = if days_needed == 1 { "day" } else { "days" };
                format!("ETA: {month:02}/{day:02}/{year} • {days_needed} {w} ({hours_str}/day)")
            }
            Lang::Es => {
                let w = if days_needed == 1 { "día" } else { "días" };
                format!(
                    "Estimado: {day:02}/{month:02}/{year} • {days_needed} {w} ({hours_str}/día)"
                )
            }
        }
    }

    pub fn ui_lbl_daily_hours(self) -> &'static str {
        match self {
            Lang::Pt => "Horas disponíveis por dia",
            Lang::En => "Available hours per day",
            Lang::Es => "Horas disponibles por día",
        }
    }

    pub fn ui_lbl_milestones(self) -> &'static str {
        match self {
            Lang::Pt => "Cargos / Marcos intermediários",
            Lang::En => "Server Roles / Milestones",
            Lang::Es => "Roles / Metas intermedias",
        }
    }

    pub fn ui_next_milestone_label(self, name: &str, lvl: u32, xp_left: &str) -> String {
        match self {
            Lang::Pt => format!("Próximo marco: {name} (Nv {lvl}) • faltam {xp_left} XP"),
            Lang::En => format!("Next milestone: {name} (Lvl {lvl}) • {xp_left} XP left"),
            Lang::Es => format!("Próxima meta: {name} (Nv {lvl}) • faltan {xp_left} XP"),
        }
    }

    pub fn ui_chk_auto_xp(self) -> &'static str {
        match self {
            Lang::Pt => "Auto +20 XP a cada ciclo",
            Lang::En => "Auto +20 XP each cycle",
            Lang::Es => "Auto +20 XP cada ciclo",
        }
    }

    pub fn ui_btn_mini_timer(self) -> &'static str {
        match self {
            Lang::Pt => "Mini-Timer",
            Lang::En => "Mini-Timer",
            Lang::Es => "Mini-Timer",
        }
    }

    pub fn ui_btn_expand(self) -> &'static str {
        match self {
            Lang::Pt => "Expandir",
            Lang::En => "Expand",
            Lang::Es => "Expandir",
        }
    }

    pub fn ui_btn_copy_md(self) -> &'static str {
        match self {
            Lang::Pt => "Texto Discord",
            Lang::En => "Discord Text",
            Lang::Es => "Texto Discord",
        }
    }

    pub fn ui_copied_md_ok(self) -> &'static str {
        match self {
            Lang::Pt => "Resumo formatado copiado! Cole direto no chat do Discord (Ctrl+V).",
            Lang::En => "Discord Markdown summary copied! Paste directly in chat (Ctrl+V).",
            Lang::Es => "¡Resumen formateado copiado! Pégalo directo en Discord (Ctrl+V).",
        }
    }

    pub fn ui_lbl_export_format(self) -> &'static str {
        match self {
            Lang::Pt => "Formato da imagem (PNG)",
            Lang::En => "Image format (PNG)",
            Lang::Es => "Formato de imagen (PNG)",
        }
    }

    pub fn ui_update_available(self, tag: &str) -> String {
        match self {
            Lang::Pt => format!("Nova versão {tag} disponível!"),
            Lang::En => format!("New version {tag} available!"),
            Lang::Es => format!("¡Nueva versión {tag} disponible!"),
        }
    }
}
