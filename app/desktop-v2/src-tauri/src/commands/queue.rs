//! Ações da fila e das pendentes — o equivalente ao inspetor do egui.

use linkedin_auto_apply::config::Config;
use linkedin_auto_apply::stats::ReadinessInput;
use linkedin_auto_apply::persist;
use linkedin_auto_apply::paths;
use linkedin_auto_apply::profile::Profile;
use linkedin_auto_apply::validation;
use std::sync::Mutex;
use tauri::State;

use crate::state::AppState;

/// Ações do inspetor. `delete` remove o registo; as outras mudam o estado.
#[tauri::command]
pub async fn queue_action(
    id: String,
    action: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let Some((timestamp, job_id)) = id.split_once(':') else {
        return Err(format!("id inválido: {id}"));
    };
    let logger = { state.lock().unwrap().logger.clone() };
    let mut guard = logger.lock().await;
    let done = match action.as_str() {
        "applied" => guard.set_status(timestamp, job_id, "SENT"),
        "pending" => guard.set_status(timestamp, job_id, "NEEDS_ANSWERS"),
        "failed" => guard.set_status(timestamp, job_id, "FAILED"),
        "listed" => guard.set_status(timestamp, job_id, "LISTED"),
        "delete" => guard.remove_record(timestamp, job_id),
        other => return Err(format!("ação desconhecida: {other}")),
    }
    .map_err(|e| e.to_string())?;
    drop(guard);
    if !done {
        return Err("registo não encontrado (já foi alterado?)".into());
    }
    Ok(())
}

/// Abre a vaga no browser padrão do sistema.
#[tauri::command]
pub fn open_job(url: String) -> Result<(), String> {
    if url.trim().is_empty() {
        return Err("sem URL para abrir".into());
    }
    webbrowser::open(&url).map_err(|e| e.to_string())
}

/// Responde a uma pergunta pendente: comentário torna-se regra do perfil
/// (resposta para texto, escolha para `choice`) e a pendente é removida.
#[tauri::command]
pub async fn answer_pending(
    question: String,
    answer: String,
    kind: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let st = state.lock().unwrap();
    {
        let mut profile = st.profile.lock().unwrap();
        if answer.trim().is_empty() {
            return Err("resposta vazia".into());
        }
        if kind == "choice" {
            profile.set_choice(&question, &answer);
        } else {
            profile.set_answer(&question, &answer);
        }
        persist::save_json(paths::profile_path(), &*profile).map_err(|e| e.to_string())?;
        drop(profile);

        let mut pending = st.pending.lock().unwrap();
        pending.remove_question(&question);
        pending.save().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Remove uma pendente sem criar regra (descartar).
#[tauri::command]
pub async fn dismiss_pending(
    question: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let st = state.lock().unwrap();
    {
        let mut pending = st.pending.lock().unwrap();
        pending.remove_question(&question);
        pending.save().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Entrada de prontidão do Início, derivada de config + perfil (pura).
pub fn readiness_input(config: &Config, profile: &Profile) -> ReadinessInput {
    let v = |keys: &[&str]| validation::profile_value(profile, keys).unwrap_or_default();
    let validation_ok = validation::validate_for_run(config, profile)
        .errors
        .is_empty();
    ReadinessInput {
        language: config.language.clone(),
        country: config.country.clone(),
        first_name: v(&["first name", "primeiro nome"]),
        last_name: v(&["last name", "sobrenome", "ultimo nome", "último nome"]),
        email: v(&["email", "e-mail"]),
        phone: v(&["phone", "telefone", "celular", "mobile", "whatsapp"]),
        resume_path: config.resume_path.clone(),
        auto_searches: config.auto_searches,
        keywords: config.keywords.join(", "),
        city: config.city.clone(),
        postal_code: config.postal_code.clone(),
        searches: config.searches.join("\n"),
        profile_rules: profile.answers.len() + profile.choices.len(),
        validation_ok,
    }
}