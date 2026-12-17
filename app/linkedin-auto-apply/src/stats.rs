//! Agregações puras do Início: prontidão da configuração, contagens de hoje,
//! atividade dos últimos 7 dias e taxa de sucesso.
//!
//! Separa do antigo `dashboard.rs` a lógica que não depende de egui — é esta
//! que a UI v2 (Tauri) consome pelos comandos do shell. O desenho do Início
//! na app egui continua em `dashboard.rs`.

use crate::i18n::l;
use crate::logging::{LogRecord, Stats};
use crate::queue::{QueueItem, QueueStatus};
use chrono::Datelike;

// ── Prontidão (checklist de arranque) ────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum StepKey {
    PaisIdioma,
    DadosCv,
    Pesquisas,
    Respostas,
    Validacao,
}

impl StepKey {
    pub fn label(self) -> &'static str {
        match self {
            Self::PaisIdioma => l("País e idioma", "Country & language"),
            Self::DadosCv => l("Dados + CV", "Profile + CV"),
            Self::Pesquisas => l("Pesquisas", "Searches"),
            Self::Respostas => l("Respostas", "Answers"),
            Self::Validacao => l("Validar e iniciar", "Validate & start"),
        }
    }

    /// Frase curta que explica o que falta neste passo.
    pub fn hint(self) -> &'static str {
        match self {
            Self::PaisIdioma => l(
                "Escolhe o país e o idioma no botão no fundo da barra lateral.",
                "Pick the country and language from the button at the bottom of the sidebar.",
            ),
            Self::DadosCv => l(
                "Preenche nome, email e telefone e anexa o CV em PDF.",
                "Fill in name, email and phone and attach the CV as PDF.",
            ),
            Self::Pesquisas => l(
                "Define palavras-chave e localização (ou URLs manuais).",
                "Set keywords and location (or manual URLs).",
            ),
            Self::Respostas => l(
                "Guarda pelo menos uma resposta ou regra em Respostas.",
                "Save at least one answer or rule in Answers.",
            ),
            Self::Validacao => l(
                "Corrige os erros assinalados em Validar.",
                "Fix the errors flagged by Validate.",
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Step {
    pub key: StepKey,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Readiness {
    pub steps: Vec<Step>,
}

impl Readiness {
    pub fn done(&self) -> usize {
        self.steps.iter().filter(|s| s.done).count()
    }

    pub fn total(&self) -> usize {
        self.steps.len()
    }

    pub fn all_done(&self) -> bool {
        self.steps.iter().all(|s| s.done)
    }

    /// Primeiro passo por concluir (o "próximo passo" do ecrã Início).
    pub fn next(&self) -> Option<StepKey> {
        self.steps.iter().find(|s| !s.done).map(|s| s.key)
    }

    pub fn is_done(&self, key: StepKey) -> bool {
        self.steps.iter().any(|s| s.key == key && s.done)
    }
}

/// Entrada pura para calcular a prontidão (testável sem UI).
#[derive(Debug, Clone, Default)]
pub struct ReadinessInput {
    pub language: String,
    pub country: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub resume_path: String,
    pub auto_searches: bool,
    pub keywords: String,
    pub city: String,
    pub postal_code: String,
    pub searches: String,
    /// Respostas + escolhas guardadas no perfil.
    pub profile_rules: usize,
    pub validation_ok: bool,
}

pub fn readiness(input: &ReadinessInput) -> Readiness {
    let has = |s: &str| !s.trim().is_empty();

    let pais_idioma = has(&input.country) && has(&input.language);
    let dados_cv = has(&input.first_name)
        && has(&input.last_name)
        && has(&input.email)
        && has(&input.phone)
        && has(&input.resume_path);
    let pesquisas = if input.auto_searches {
        has(&input.keywords) && (has(&input.city) || has(&input.postal_code))
    } else {
        has(&input.searches)
    };
    let respostas = input.profile_rules > 0;
    let validacao = input.validation_ok;

    Readiness {
        steps: vec![
            Step {
                key: StepKey::PaisIdioma,
                done: pais_idioma,
            },
            Step {
                key: StepKey::DadosCv,
                done: dados_cv,
            },
            Step {
                key: StepKey::Pesquisas,
                done: pesquisas,
            },
            Step {
                key: StepKey::Respostas,
                done: respostas,
            },
            Step {
                key: StepKey::Validacao,
                done: validacao,
            },
        ],
    }
}

// ── Agregações diárias ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TodayCounts {
    pub sent: u32,
    pub dry_run: u32,
    pub skipped: u32,
    pub needs_answers: u32,
}

/// Contagens de hoje a partir dos itens da fila (`today` = `YYYY-MM-DD`).
pub fn today_counts(items: &[QueueItem], today: &str) -> TodayCounts {
    let mut out = TodayCounts::default();
    for item in items {
        if item.day() != today {
            continue;
        }
        match item.status {
            QueueStatus::Sent => out.sent += 1,
            QueueStatus::DryRun => out.dry_run += 1,
            QueueStatus::Skipped => out.skipped += 1,
            QueueStatus::NeedsAnswers => out.needs_answers += 1,
            QueueStatus::Listed | QueueStatus::Failed => {}
        }
    }
    out
}

/// Uma barra do gráfico de atividade (dia `YYYY-MM-DD`, etiqueta curta e total).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DayBar {
    pub day: String,
    pub label: String,
    pub count: u32,
}

fn parse_day(day: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()
}

/// Últimos 7 dias (terminando em `today`, inclusive) com registos por dia.
pub fn last_seven_days(items: &[QueueItem], today: &str) -> Vec<DayBar> {
    let Some(end) = parse_day(today) else {
        return Vec::new();
    };
    (0..7)
        .rev()
        .map(|offset| {
            let date = end - chrono::Duration::days(offset);
            let day = date.format("%Y-%m-%d").to_string();
            let count = items.iter().filter(|item| item.day() == day).count() as u32;
            DayBar {
                day,
                label: date.day().to_string(),
                count,
            }
        })
        .collect()
}

/// Enviadas e taxa de sucesso dos últimos 7 dias (para o rodapé do cartão).
pub fn seven_day_summary(items: &[QueueItem], today: &str) -> (u32, f32) {
    let (Some(end), Some(start)) = (
        parse_day(today),
        parse_day(today).map(|d| d - chrono::Duration::days(6)),
    ) else {
        return (0, 0.0);
    };
    let records: Vec<LogRecord> = items
        .iter()
        .filter(|item| {
            parse_day(item.day())
                .map(|d| d >= start && d <= end)
                .unwrap_or(false)
        })
        .map(|item| item.record.clone())
        .collect();
    let stats = Stats::from_records(&records);
    (stats.sent, stats.success_rate())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logging::LogRecord;

    fn item(timestamp: &str, status: &str) -> QueueItem {
        QueueItem::from_record(LogRecord {
            timestamp: timestamp.into(),
            job_id: format!("id-{timestamp}"),
            title: "Rust Backend Engineer".into(),
            company: "Acme".into(),
            location: "Porto".into(),
            country: "Portugal".into(),
            url: String::new(),
            status: status.into(),
            note: String::new(),
            duration_ms: 1000,
        })
    }

    fn complete_input() -> ReadinessInput {
        ReadinessInput {
            language: "Português".into(),
            country: "Portugal".into(),
            first_name: "Pedro".into(),
            last_name: "Sousa".into(),
            email: "pedro@example.com".into(),
            phone: "+351 912 345 678".into(),
            resume_path: "cv.pdf".into(),
            auto_searches: true,
            keywords: "rust".into(),
            city: "Porto".into(),
            postal_code: String::new(),
            searches: String::new(),
            profile_rules: 2,
            validation_ok: true,
        }
    }

    #[test]
    fn readiness_is_complete_when_all_inputs_are_filled() {
        let r = readiness(&complete_input());
        assert_eq!(r.done(), 5);
        assert!(r.all_done());
        assert!(r.next().is_none());
    }

    #[test]
    fn readiness_points_to_the_first_missing_step() {
        let mut input = complete_input();
        input.country.clear();
        let r = readiness(&input);
        assert_eq!(r.done(), 4);
        assert_eq!(r.next(), Some(StepKey::PaisIdioma));
        assert!(!r.is_done(StepKey::PaisIdioma));

        let mut input = complete_input();
        input.resume_path.clear();
        let r = readiness(&input);
        assert_eq!(r.next(), Some(StepKey::DadosCv));

        let mut input = complete_input();
        input.keywords.clear();
        let r = readiness(&input);
        assert_eq!(r.next(), Some(StepKey::Pesquisas));

        let mut input = complete_input();
        input.profile_rules = 0;
        let r = readiness(&input);
        assert_eq!(r.next(), Some(StepKey::Respostas));

        let mut input = complete_input();
        input.validation_ok = false;
        let r = readiness(&input);
        assert_eq!(r.next(), Some(StepKey::Validacao));
    }

    #[test]
    fn manual_searches_skip_keywords_and_location() {
        let mut input = complete_input();
        input.auto_searches = false;
        input.keywords.clear();
        input.city.clear();
        input.searches.clear();
        assert!(!readiness(&input).is_done(StepKey::Pesquisas));

        input.searches = "https://www.linkedin.com/jobs/search/?keywords=rust".into();
        assert!(readiness(&input).is_done(StepKey::Pesquisas));
    }

    #[test]
    fn postal_code_counts_as_location() {
        let mut input = complete_input();
        input.city.clear();
        input.postal_code = "4000-007".into();
        assert!(readiness(&input).is_done(StepKey::Pesquisas));
    }

    #[test]
    fn today_counts_only_counts_todays_items_by_status() {
        let items = vec![
            item("2026-12-15T09:00:00", "SENT"),
            item("2026-12-15T09:05:00", "SENT"),
            item("2026-12-15T09:10:00", "DRY_RUN"),
            item("2026-12-15T09:15:00", "SKIPPED_KEYWORD"),
            item("2026-12-15T09:20:00", "NEEDS_ANSWERS"),
            item("2026-12-15T09:25:00", "FAILED"),
            item("2026-12-14T23:59:00", "SENT"),
        ];
        let counts = today_counts(&items, "2026-12-15");
        assert_eq!(counts.sent, 2);
        assert_eq!(counts.dry_run, 1);
        assert_eq!(counts.skipped, 1);
        assert_eq!(counts.needs_answers, 1);
    }

    #[test]
    fn last_seven_days_returns_seven_chronological_bars() {
        let items = vec![
            item("2026-12-15T09:00:00", "SENT"),
            item("2026-12-15T10:00:00", "DRY_RUN"),
            item("2026-12-13T10:00:00", "SENT"),
            item("2026-12-08T10:00:00", "SENT"),
            item("2026-12-01T10:00:00", "SENT"),
        ];
        let bars = last_seven_days(&items, "2026-12-15");
        assert_eq!(bars.len(), 7);
        assert_eq!(bars.first().unwrap().day, "2026-12-09");
        assert_eq!(bars.last().unwrap().day, "2026-12-15");
        assert_eq!(bars.last().unwrap().count, 2);
        assert_eq!(bars.last().unwrap().label, "15");
        let total: u32 = bars.iter().map(|b| b.count).sum();
        assert_eq!(total, 3, "2026-12-01 fica fora da janela");
    }

    #[test]
    fn seven_day_summary_counts_sent_and_success_rate() {
        let items = vec![
            item("2026-12-15T09:00:00", "SENT"),
            item("2026-12-14T09:00:00", "FAILED"),
            item("2026-12-13T09:00:00", "DRY_RUN"),
            item("2026-12-01T09:00:00", "SENT"),
        ];
        let (sent, rate) = seven_day_summary(&items, "2026-12-15");
        assert_eq!(sent, 1);
        assert!((rate - 0.5).abs() < 0.001);
    }
}
