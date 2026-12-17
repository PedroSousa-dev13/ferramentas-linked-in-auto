//! Perfil pessoal (ecrã Dados): nome, contactos e CV.
//!
//! O perfil guarda estes campos como *respostas* com `matches` fixos — é
//! assim que o egui os trata e é assim que a automação os encontra nos
//! formulários do LinkedIn (`validation::profile_value`).

use linkedin_auto_apply::config::Config;
use linkedin_auto_apply::paths;
use linkedin_auto_apply::persist;
use linkedin_auto_apply::profile::Profile;
use std::sync::Mutex;
use tauri::State;

use crate::state::AppState;

/// Actualiza um campo: valor vazio remove a regra (como no egui).
fn set_field(profile: &mut Profile, matches: &[&str], value: &str) {
    let owned: Vec<String> = matches.iter().map(|m| m.to_string()).collect();
    if value.trim().is_empty() {
        profile.remove_answer(matches[0]);
    } else {
        profile.set_answer_with_matches(owned, value.trim());
    }
}

#[tauri::command]
pub async fn save_personal(
    first_name: String,
    last_name: String,
    email: String,
    phone: String,
    resume_path: Option<String>,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let st = state.lock().unwrap();
    {
        let mut profile = st.profile.lock().unwrap();
        set_field(&mut profile, &["first name", "primeiro nome"], &first_name);
        set_field(&mut profile, &["last name", "sobrenome", "ultimo nome", "último nome"], &last_name);
        set_field(&mut profile, &["email", "e-mail"], &email);
        set_field(
            &mut profile,
            &["phone", "telefone", "celular", "mobile", "whatsapp"],
            &phone,
        );
        persist::save_json(paths::profile_path(), &*profile).map_err(|e| e.to_string())?;
        drop(profile);

        if let Some(path) = resume_path {
            let mut config = st.config.lock().unwrap();
            config.resume_path = path;
            persist::save_json(paths::config_path(), &*config).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Valores actuais dos campos pessoais (derivados das regras do perfil).
pub fn personal_fields(config: &Config, profile: &Profile) -> serde_json::Value {
    use linkedin_auto_apply::validation;
    let v = |keys: &[&str]| validation::profile_value(profile, keys).unwrap_or_default();
    serde_json::json!({
        "first_name": v(&["first name", "primeiro nome"]),
        "last_name": v(&["last name", "sobrenome", "ultimo nome", "último nome"]),
        "email": v(&["email", "e-mail"]),
        "phone": v(&["phone", "telefone", "celular", "mobile", "whatsapp"]),
        "resume_path": config.resume_path,
    })
}