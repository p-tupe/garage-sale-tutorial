use std::{
    fs,
    sync::{Arc, Mutex},
};

use askama::Template;
use axum::{
    Router,
    response::Html,
    routing::{delete, get, patch, post},
};
use serde::Deserialize;
use webauthn_rs::{
    Webauthn, WebauthnBuilder,
    prelude::{PasskeyAuthentication, PasskeyRegistration, Url, Uuid},
};

use crate::auth::{login_finish, login_start, register_finish, register_start};

mod auth;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let json_file = fs::read_to_string("./garage-sale.json")?;
    let data: JsonFile = serde_json::from_str(&json_file)?;

    let app_state = AppState {
        user_name: data.app.user_name.clone(),
        user_id: data.app.user_id,
        webauthn: Arc::new(
            WebauthnBuilder::new(&data.app.id, &Url::parse(&data.app.origin)?)?.build()?,
        ),
        reg_state: Arc::new(Mutex::new(None)),
        auth_state: Arc::new(Mutex::new(None)),
    };

    let route = Router::new()
        .route(
            "/",
            get(Html(
                RootTmpl { data: data.items }
                    .render()
                    .unwrap_or("ok".to_string()),
            )),
        )
        .route(
            "/admin",
            get(Html(AdminTmpl {}.render().unwrap_or("ok".to_string()))),
        )
        .route("/admin/register/start", post(register_start))
        .route("/admin/register/finish", post(register_finish))
        .route("/admin/login/start", post(login_start))
        .route("/admin/login/finish", post(login_finish))
        .route("/admin/items", get("OK"))
        .route("/admin/item", post("OK"))
        .route("/admin/item/{name}", get("OK"))
        .route("/admin/item/{name}", patch("OK"))
        .route("/admin/item/{name}", delete("OK"))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8089").await?;
    Ok(axum::serve(listener, route).await?)
}

#[derive(Deserialize)]
struct Item {
    src: String,
    desc: String,
    name: String,
}

#[derive(Deserialize)]
struct JsonFile {
    app: App,
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    origin: String,
    user_name: String,
    user_id: Uuid,
}

#[derive(Clone)]
struct AppState {
    user_name: String,
    user_id: Uuid,
    webauthn: Arc<Webauthn>,
    reg_state: Arc<Mutex<Option<PasskeyRegistration>>>,
    auth_state: Arc<Mutex<Option<PasskeyAuthentication>>>,
}

#[derive(Template)]
#[template(path = "root.html")]
struct RootTmpl {
    data: Vec<Item>,
}

#[derive(Template)]
#[template(path = "admin.html")]
struct AdminTmpl {}
