use axum::{Json, extract::State, http::StatusCode};
use std::fs;
use webauthn_rs::prelude::*;

use crate::AppState;

pub async fn register_start(
    state: State<AppState>,
) -> Result<Json<CreationChallengeResponse>, StatusCode> {
    state
        .webauthn
        .start_passkey_registration(state.user_id, &state.user_name, &state.user_name, None)
        .inspect_err(|e| eprintln!("start_passkey_registration error {e}"))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        .map(|(ccr, reg_state)| {
            *state.reg_state.lock().unwrap() = Some(reg_state);
            Json(ccr)
        })
}

pub async fn register_finish(
    state: State<AppState>,
    Json(reg): Json<RegisterPublicKeyCredential>,
) -> Result<(), StatusCode> {
    state
        .reg_state
        .lock()
        .unwrap()
        .take()
        .ok_or(StatusCode::BAD_REQUEST)
        .and_then(|reg_state| {
            state
                .webauthn
                .finish_passkey_registration(&reg, &reg_state)
                .inspect_err(|e| eprintln!("finish_passkey_registration error: {e}"))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
        .and_then(|passkey| {
            serde_json::to_string_pretty(&passkey)
                .inspect_err(|e| eprintln!("to_string_pretty error: {e}"))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
        .and_then(|passkey| {
            fs::write("passkey.json", &passkey)
                .inspect_err(|e| eprintln!("write passkey.json error: {e}"))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
}

pub async fn login_start(
    state: State<AppState>,
) -> Result<Json<RequestChallengeResponse>, StatusCode> {
    fs::read_to_string("./passkey.json")
        .map_err(|_| StatusCode::BAD_REQUEST)
        .and_then(|key| {
            serde_json::from_str::<Passkey>(&key).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
        .and_then(|key| {
            state
                .webauthn
                .start_passkey_authentication(&[key])
                .inspect_err(|e| eprintln!("start_passkey_authentication error: {e}"))
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
        .map(|(rcr, auth_state)| {
            *state.auth_state.lock().unwrap() = Some(auth_state);
            Json(rcr)
        })
}

pub async fn login_finish(
    state: State<AppState>,
    Json(auth): Json<PublicKeyCredential>,
) -> Result<(), StatusCode> {
    state
        .auth_state
        .lock()
        .unwrap()
        .take()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
        .and_then(|auth_state| {
            state
                .webauthn
                .finish_passkey_authentication(&auth, &auth_state)
                .inspect_err(|e| eprintln!("finish_passkey_registration error: {e}"))
                .map_err(|_| StatusCode::BAD_REQUEST)
        })
        .map(|_| ()) // ugly
}
