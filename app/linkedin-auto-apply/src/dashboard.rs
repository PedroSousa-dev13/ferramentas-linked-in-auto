//! Ecrã Início (dashboard): prontidão da configuração, resumo de hoje,
//! últimas vagas e coluna contextual (sessão, pendentes, atividade).
//!
//! A lógica de prontidão e de agregação diária é pura (sem egui) para poder
//! ser testada sem abrir janela; os métodos de desenho vivem em `impl App`.

use crate::i18n::l;
use crate::icons::{self, Icon};
use crate::logging::{LogRecord, Stats};
use crate::queue::{self, QueueFilter, QueueItem, QueueStatus};
use crate::theme::{self, tokens as t};
use crate::ui::{App, NavSection, RunMode};
use chrono::Datelike;
use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, Stroke, Vec2};

// ── Prontidão (checklist de arranque) ────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub key: StepKey,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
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

// ── Desenho: ecrã Início (organização da template) ──────────────────────────

impl App {
    fn readiness(&self) -> Readiness {
        let input = ReadinessInput {
            language: self.state.language.clone(),
            country: self.state.country.clone(),
            first_name: self.state.first_name.clone(),
            last_name: self.state.last_name.clone(),
            email: self.state.email.clone(),
            phone: self.state.phone.clone(),
            resume_path: self.state.resume_path.clone(),
            auto_searches: self.state.auto_searches,
            keywords: self.state.keywords_text.clone(),
            city: self.state.city.clone(),
            postal_code: self.state.postal_code.clone(),
            searches: self.state.searches_text.clone(),
            profile_rules: self.profile.answers.len() + self.profile.choices.len(),
            validation_ok: self.config_validation().is_ok(),
        };
        readiness(&input)
    }

    /// Conteúdo do ecrã Início: cartão destaque, cartão de ação, secção de
    /// configuração em grelha e secção de últimas vagas.
    pub(crate) fn render_inicio(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let readiness = self.readiness();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let counts = today_counts(&self.state.queue_items, &today);
        let limit = self.state.max_per_day.trim().parse::<u32>().unwrap_or(0);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 18.0;
                self.render_hero(ui, &counts, limit);
                self.render_cta_card(ui, &readiness, &ctx);
                self.render_setup_section(ui, &readiness);
                self.render_latest_jobs(ui);
                ui.add_space(4.0);
            });
    }

    /// Coluna direita contextual do ecrã Início (3 cartões empilhados).
    pub(crate) fn render_inicio_aside(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 16.0;
                self.render_session_card(ui, &ctx);
                self.render_pending_card(ui);
                self.render_activity_card(ui);
                ui.add_space(4.0);
            });
    }

    /// Cartão destaque (azul sólido, como o cartão principal da template sem
    /// gradiente): candidaturas de hoje + 4 indicadores translúcidos.
    fn render_hero(&self, ui: &mut egui::Ui, counts: &TodayCounts, limit: u32) {
        let white = t::ON_PRIMARY();
        egui::Frame::none()
            .fill(t::PRIMARY())
            .rounding(egui::Rounding::same(20.0))
            .inner_margin(egui::Margin::same(24.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(
                            RichText::new(l("Candidaturas hoje", "Applications today"))
                                .size(t::FONT_BODY)
                                .color(theme::tint(white, 215)),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.label(
                                RichText::new(counts.sent.to_string())
                                    .size(40.0)
                                    .strong()
                                    .color(white),
                            );
                            ui.label(
                                RichText::new(format!("/ {limit}"))
                                    .size(18.0)
                                    .color(theme::tint(white, 200)),
                            );
                        });
                        ui.label(
                            RichText::new(format!(
                                "{} {} · {} {} min",
                                l("Limite diário", "Daily limit"),
                                limit,
                                l("intervalo", "interval"),
                                self.state.interval_min.trim()
                            ))
                            .size(t::FONT_CAPTION)
                            .color(theme::tint(white, 200)),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        let mode = RunMode::from_state(&self.state);
                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 36))
                            .stroke(Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 70),
                            ))
                            .rounding(egui::Rounding::same(999.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (dot, _) =
                                        ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                                    ui.painter().circle_filled(dot.center(), 3.0, white);
                                    ui.label(
                                        RichText::new(mode.label())
                                            .size(t::FONT_CAPTION)
                                            .strong()
                                            .color(white),
                                    );
                                });
                            });
                    });
                });
                ui.add_space(18.0);

                // Barra de progresso translúcida (usado / limite).
                let frac = if limit > 0 {
                    (counts.sent as f32 / limit as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    egui::Rounding::same(4.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 40),
                );
                if frac > 0.0 {
                    let filled = egui::Rect::from_min_size(
                        rect.min,
                        Vec2::new(rect.width() * frac, rect.height()),
                    );
                    ui.painter()
                        .rect_filled(filled, egui::Rounding::same(4.0), white);
                }
                ui.add_space(18.0);

                ui.columns(4, |cols| {
                    hero_stat(&mut cols[0], l("Enviadas", "Sent"), counts.sent);
                    hero_stat(&mut cols[1], "Dry run", counts.dry_run);
                    hero_stat(&mut cols[2], l("Puladas", "Skipped"), counts.skipped);
                    hero_stat(
                        &mut cols[3],
                        l("Pendentes", "Pending"),
                        self.state.pending.len() as u32,
                    );
                });
            });
    }

    /// Cartão de ação por baixo do destaque (como o "Belum ada data pelanggan"
    /// da template): diz o que falta e dá o botão principal.
    fn render_cta_card(&mut self, ui: &mut egui::Ui, readiness: &Readiness, ctx: &egui::Context) {
        theme::card_ui(ui, |ui| {
            if readiness.all_done() {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(
                            RichText::new(l("Tudo pronto para arrancar", "Ready to start"))
                                .size(t::FONT_SECTION)
                                .strong()
                                .color(t::TEXT()),
                        );
                        theme::caption(
                            ui,
                            l(
                                "Os 5 passos estão concluídos. Inicia a automação ou revê as vagas na fila.",
                                "All 5 steps are done. Start the automation or review the queue.",
                            ),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.state.running {
                            if theme::secondary_button(
                                ui,
                                if self.state.paused {
                                    l("Retomar", "Resume")
                                } else {
                                    l("Pausar", "Pause")
                                },
                                true,
                            )
                            .clicked()
                            {
                                self.toggle_pause();
                            }
                        } else if theme::primary_button_icon(
                            ui,
                            Icon::Play,
                            l("Iniciar automação", "Start automation"),
                            true,
                        )
                        .clicked()
                        {
                            self.start_automation(ctx);
                        }
                        if theme::secondary_button(ui, l("Abrir fila", "Open queue"), true).clicked()
                        {
                            self.state.nav = NavSection::Fila;
                        }
                    });
                });
            } else {
                let remaining = readiness.total() - readiness.done();
                let next = readiness.next().unwrap_or(StepKey::Validacao);
                let title = if remaining == 1 {
                    l("Falta 1 passo para arrancar", "1 step left to start").to_string()
                } else if crate::i18n::english() {
                    format!("{remaining} steps left to start")
                } else {
                    format!("Faltam {remaining} passos para arrancar")
                };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(
                            RichText::new(title)
                                .size(t::FONT_SECTION)
                                .strong()
                                .color(t::TEXT()),
                        );
                        theme::caption(ui, format!("{}: {}", next.label(), next.hint()));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::primary_button_icon(
                            ui,
                            Icon::ArrowRight,
                            l("Continuar", "Continue"),
                            true,
                        )
                        .clicked()
                        {
                            match next {
                                StepKey::PaisIdioma => self.state.show_language_country = true,
                                StepKey::DadosCv => self.state.nav = NavSection::Dados,
                                StepKey::Pesquisas => self.state.nav = NavSection::Pesquisas,
                                StepKey::Respostas => self.state.nav = NavSection::Respostas,
                                StepKey::Validacao => self.state.validation_open = true,
                            }
                        }
                        if theme::secondary_button(ui, l("Validar", "Validate"), true).clicked() {
                            self.state.validation_open = true;
                        }
                    });
                });
            }
        });
    }

    /// Secção em grelha (como "Produk asuransi klien"): estado dos 3 blocos de
    /// configuração, cada um clicável.
    fn render_setup_section(&mut self, ui: &mut egui::Ui, readiness: &Readiness) {
        let keywords = self
            .state
            .keywords_text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count();
        let rules = self.profile.answers.len() + self.profile.choices.len();
        let dados_ok = readiness.is_done(StepKey::DadosCv);
        let pesquisas_ok = readiness.is_done(StepKey::Pesquisas);
        let respostas_ok = readiness.is_done(StepKey::Respostas);

        let dados_detail = if dados_ok {
            l("perfil e CV", "profile and CV").to_string()
        } else {
            l("dados ou CV", "details or CV").to_string()
        };
        let pesquisas_detail = if self.state.auto_searches {
            if keywords > 0 {
                format!("{} {}", keywords, l("palavras-chave", "keywords"))
            } else {
                l("sem palavras-chave", "no keywords").to_string()
            }
        } else {
            l("URLs manuais", "manual URLs").to_string()
        };
        let respostas_detail = if respostas_ok {
            format!("{} {}", rules, l("regras guardadas", "saved rules"))
        } else {
            l("sem respostas", "no answers").to_string()
        };

        let mut go: Option<NavSection> = None;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l("Configuração", "Setup"))
                        .size(t::FONT_SECTION)
                        .strong()
                        .color(t::TEXT()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::link_button(ui, l("Ver estado", "See status")).clicked() {
                        self.state.validation_open = true;
                    }
                });
            });
            ui.columns(3, |cols| {
                if setup_card(
                    &mut cols[0],
                    "dados",
                    Icon::User,
                    l("Dados e CV", "Profile & CV"),
                    &dados_detail,
                    dados_ok,
                ) {
                    go = Some(NavSection::Dados);
                }
                if setup_card(
                    &mut cols[1],
                    "pesquisas",
                    Icon::Search,
                    l("Pesquisas", "Searches"),
                    &pesquisas_detail,
                    pesquisas_ok,
                ) {
                    go = Some(NavSection::Pesquisas);
                }
                if setup_card(
                    &mut cols[2],
                    "respostas",
                    Icon::Chat,
                    l("Respostas", "Answers"),
                    &respostas_detail,
                    respostas_ok,
                ) {
                    go = Some(NavSection::Respostas);
                }
            });
        });
        if let Some(section) = go {
            self.state.nav = section;
        }
    }

    /// Secção "Últimas vagas" (como "Jatuh tempo tercekat"): lista curta ou
    /// estado vazio simpático.
    fn render_latest_jobs(&mut self, ui: &mut egui::Ui) {
        let mut go_queue = false;
        let mut selected: Option<String> = None;
        let items: Vec<QueueItem> =
            queue::visible(&self.state.queue_items, QueueFilter::All, "", 4)
                .into_iter()
                .cloned()
                .collect();

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l("Últimas vagas", "Latest jobs"))
                        .size(t::FONT_SECTION)
                        .strong()
                        .color(t::TEXT()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::link_button(ui, l("Ver fila", "Open queue")).clicked() {
                        go_queue = true;
                    }
                });
            });
            theme::card_ui(ui, |ui| {
                if items.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                        ui.painter()
                            .circle_filled(rect.center(), 26.0, theme::tint(t::PRIMARY(), 22));
                        icons::paint(
                            ui.painter(),
                            egui::Rect::from_center_size(rect.center(), Vec2::splat(24.0)),
                            Icon::List,
                            t::PRIMARY(),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(l(
                                "Ainda sem vagas registadas",
                                "No jobs logged yet",
                            ))
                            .size(t::FONT_BODY)
                            .strong()
                            .color(t::TEXT()),
                        );
                        ui.label(
                            RichText::new(l(
                                "Quando iniciares a automação, as vagas aparecem aqui e na Fila.",
                                "When you start the automation, jobs show up here and in the Queue.",
                            ))
                            .size(t::FONT_CAPTION)
                            .color(t::MUTED()),
                        );
                        ui.add_space(8.0);
                    });
                } else {
                    for item in &items {
                        let resp = theme::queue_row(
                            ui,
                            false,
                            item.title(),
                            item.company(),
                            item.location(),
                            item.status.label(),
                            item.status.color(),
                            &item.duration_label(),
                        );
                        if resp.clicked() {
                            selected = Some(item.id());
                        }
                    }
                }
            });
        });

        if let Some(id) = selected {
            self.state.queue_selected = Some(id);
            go_queue = true;
        }
        if go_queue {
            self.state.nav = NavSection::Fila;
        }
    }

    /// Cartão "Sessão" na coluna direita (como "Agenda tercekat"): modo de
    /// execução + botão principal.
    fn render_session_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        theme::card_ui(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let current = RunMode::from_state(&self.state);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l("Sessão", "Session"))
                        .size(t::FONT_SECTION)
                        .strong()
                        .color(t::TEXT()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::chip_small(ui, current.label(), Some(current.color()));
                });
            });
            let mut chosen = current;
            for mode in [RunMode::ListOnly, RunMode::DryRun, RunMode::Live] {
                if !self.state.running && mode_option(ui, mode, mode == current) {
                    chosen = mode;
                }
            }
            if chosen != current {
                chosen.apply(&mut self.state);
                self.persist_run_mode();
            }
            ui.add_space(4.0);
            if self.state.running {
                if theme::secondary_button_wide_icon(
                    ui,
                    Icon::Pause,
                    if self.state.paused {
                        l("Retomar", "Resume")
                    } else {
                        l("Pausar", "Pause")
                    },
                    true,
                )
                .clicked()
                {
                    self.toggle_pause();
                }
            } else if theme::primary_button_wide_icon(
                ui,
                Icon::Play,
                l("Iniciar automação", "Start automation"),
                true,
            )
            .clicked()
            {
                self.start_automation(ctx);
            }
        });
    }

    /// Cartão "Pendentes" (como "Pengingat perpanjangan"): linhas com ponto de
    /// cor + contagem, total e botão de largura total.
    fn render_pending_card(&mut self, ui: &mut egui::Ui) {
        let count_status = |status: QueueStatus| {
            self.state
                .queue_items
                .iter()
                .filter(|item| item.status == status)
                .count() as u32
        };
        let needs = count_status(QueueStatus::NeedsAnswers);
        let failed = count_status(QueueStatus::Failed);
        let skipped = count_status(QueueStatus::Skipped);
        let no_easy = self
            .state
            .queue_items
            .iter()
            .filter(|item| item.record.status == "NO_EASY_APPLY")
            .count() as u32;
        let total = self.state.queue_items.len() as u32;
        let mut open = false;

        theme::card_ui(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l("Pendentes", "Pending"))
                        .size(t::FONT_SECTION)
                        .strong()
                        .color(t::TEXT()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::chip_small(ui, &format!("{total} {}", l("na fila", "in queue")), None);
                });
            });
            alert_row(ui, l("Sem resposta", "Needs answers"), needs, t::WARNING());
            alert_row(ui, l("Falharam", "Failed"), failed, t::DANGER());
            alert_row(
                ui,
                l("Sem Easy Apply", "No Easy Apply"),
                no_easy,
                t::FAINT(),
            );
            alert_row(ui, l("Puladas", "Skipped"), skipped, t::MUTED());
            ui.add_space(2.0);
            theme::divider(ui);
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                theme::caption(ui, l("Total na fila", "Total in queue"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(total.to_string())
                            .size(t::FONT_BODY)
                            .strong()
                            .color(t::TEXT()),
                    );
                });
            });
            ui.add_space(2.0);
            if theme::primary_button_wide(ui, l("Abrir pendentes", "Open pending"), true).clicked()
            {
                open = true;
            }
        });
        if open {
            self.state.nav = NavSection::Pendentes;
        }
    }

    /// Cartão "Atividade · 7 dias" (como "Pendapatan 6 bulan"): barras simples.
    fn render_activity_card(&mut self, ui: &mut egui::Ui) {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let bars = last_seven_days(&self.state.queue_items, &today);
        let (sent, rate) = seven_day_summary(&self.state.queue_items, &today);
        let mut open = false;

        theme::card_ui(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(l("Atividade · 7 dias", "Activity · 7 days"))
                        .size(t::FONT_SECTION)
                        .strong()
                        .color(t::TEXT()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::link_button(ui, l("Estatísticas", "Stats")).clicked() {
                        open = true;
                    }
                });
            });

            let max = bars.iter().map(|b| b.count).max().unwrap_or(0).max(1);
            let bar_h = 64.0;
            let label_h = 18.0;
            let total_w = ui.available_width();
            let col_w = total_w / (bars.len().max(1) as f32);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(total_w, bar_h + label_h), Sense::hover());
            let painter = ui.painter();
            for (index, bar) in bars.iter().enumerate() {
                let cx = rect.min.x + col_w * (index as f32 + 0.5);
                let frac = bar.count as f32 / max as f32;
                let h = (bar_h * frac).max(if bar.count > 0 { 4.0 } else { 3.0 });
                let half = 9.0_f32.min(col_w * 0.3);
                let bar_rect = egui::Rect::from_min_max(
                    egui::pos2(cx - half, rect.min.y + bar_h - h),
                    egui::pos2(cx + half, rect.min.y + bar_h),
                );
                let color = if bar.count > 0 {
                    t::PRIMARY()
                } else {
                    t::BORDER()
                };
                painter.rect_filled(bar_rect, egui::Rounding::same(3.0), color);
                painter.text(
                    egui::pos2(cx, rect.min.y + bar_h + label_h * 0.5),
                    egui::Align2::CENTER_CENTER,
                    &bar.label,
                    egui::FontId::proportional(t::FONT_MICRO),
                    t::FAINT(),
                );
            }

            ui.add_space(2.0);
            theme::divider(ui);
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                theme::caption(ui, format!("{} {}", l("Enviadas", "Sent"), sent));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::caption(
                        ui,
                        format!(
                            "{} {:.0}%",
                            l("Taxa de sucesso", "Success rate"),
                            rate * 100.0
                        ),
                    );
                });
            });
        });
        if open {
            self.state.nav = NavSection::Estatisticas;
        }
    }
}

// ── Componentes locais ───────────────────────────────────────────────────────

/// Caixa translúcida dentro do cartão destaque.
fn hero_stat(ui: &mut egui::Ui, label: &str, value: u32) {
    egui::Frame::none()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 28))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(label)
                    .size(t::FONT_CAPTION)
                    .color(theme::tint(t::ON_PRIMARY(), 210)),
            );
            ui.label(
                RichText::new(value.to_string())
                    .size(t::FONT_NUM)
                    .strong()
                    .color(t::ON_PRIMARY()),
            );
        });
}

/// Quadrado de ícone tingido (como os ícones dos cartões de produto da template).
fn icon_tile(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(12.0), theme::tint(color, 24));
    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(size * 0.48));
    icons::paint(ui.painter(), icon_rect, icon, color);
}

/// Cartão clicável (navega para a secção correspondente).
fn link_card(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let resp = theme::card()
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
        .response;
    let clicked = ui.interact(resp.rect, egui::Id::new(("home-card", id)), Sense::click());
    if clicked.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    clicked.clicked()
}

fn setup_card(
    ui: &mut egui::Ui,
    id: &str,
    icon: Icon,
    title: &str,
    detail: &str,
    done: bool,
) -> bool {
    link_card(ui, id, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let color = if done { t::PRIMARY() } else { t::WARNING() };
        icon_tile(ui, icon, 38.0, color);
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .size(t::FONT_BODY)
                .strong()
                .color(t::TEXT()),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let status = if done {
                l("Pronto", "Ready")
            } else {
                l("Em falta", "Missing")
            };
            let status_color = if done { t::SUCCESS() } else { t::WARNING() };
            ui.label(
                RichText::new(status)
                    .size(t::FONT_CAPTION)
                    .strong()
                    .color(status_color),
            );
            ui.label(
                RichText::new(format!("· {detail}"))
                    .size(t::FONT_CAPTION)
                    .color(t::MUTED()),
            );
        });
    })
}

/// Opção compacta do modo de execução (cartão Sessão).
fn mode_option(ui: &mut egui::Ui, mode: RunMode, selected: bool) -> bool {
    let accent = t::PRIMARY();
    let height = 46.0;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    let hovered = resp.hovered();
    let painter = ui.painter();

    if selected {
        painter.rect_filled(
            rect,
            egui::Rounding::same(t::RADIUS_CONTROL),
            theme::tint(accent, 16),
        );
        painter.rect_stroke(
            rect.shrink(0.5),
            egui::Rounding::same(t::RADIUS_CONTROL),
            Stroke::new(1.5_f32, accent),
        );
    } else {
        painter.rect_filled(
            rect,
            egui::Rounding::same(t::RADIUS_CONTROL),
            if hovered { t::SUBTLE() } else { t::CARD() },
        );
        painter.rect_stroke(
            rect.shrink(0.5),
            egui::Rounding::same(t::RADIUS_CONTROL),
            Stroke::new(
                1.0_f32,
                if hovered {
                    t::BORDER_STRONG()
                } else {
                    t::BORDER()
                },
            ),
        );
    }

    let cx = rect.min.x + 20.0;
    let cy = rect.center().y;
    painter.circle_stroke(
        egui::pos2(cx, cy),
        6.5,
        Stroke::new(1.5_f32, if selected { accent } else { t::BORDER_STRONG() }),
    );
    if selected {
        painter.circle_filled(egui::pos2(cx, cy), 3.2, accent);
    }
    painter.text(
        egui::pos2(cx + 16.0, cy - 8.0),
        egui::Align2::LEFT_CENTER,
        mode.label(),
        egui::FontId::proportional(t::FONT_BODY),
        if selected { t::TEXT() } else { t::MUTED() },
    );
    let hint = match mode {
        RunMode::ListOnly => l("Não gasta limite diário", "Uses no daily limit"),
        RunMode::DryRun => l("Preenche sem enviar", "Fills without sending"),
        RunMode::Live => l("Validação + confirmação", "Validation + confirmation"),
    };
    painter.text(
        egui::pos2(cx + 16.0, cy + 9.0),
        egui::Align2::LEFT_CENTER,
        hint,
        egui::FontId::proportional(t::FONT_CAPTION),
        t::MUTED(),
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn alert_row(ui: &mut egui::Ui, label: &str, count: u32, dot: Color32) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, dot);
        ui.label(RichText::new(label).size(t::FONT_BODY).color(t::TEXT()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(count.to_string())
                    .size(t::FONT_BODY)
                    .strong()
                    .color(if count > 0 { t::TEXT() } else { t::FAINT() }),
            );
        });
    });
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
