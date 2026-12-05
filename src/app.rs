use askama::Template;
use axum::{Router, response::Html, routing::get};
use serde::Deserialize;

pub fn router() -> anyhow::Result<Router> {
    let file = include_str!("../garage-sale.json");
    let data: JsonFile = serde_json::from_str(file).unwrap();

    let route = Router::new().route(
        "/",
        get(Html(
            RootTmpl { data: data.items }
                .render()
                .unwrap_or("ok".to_string()),
        )),
    );

    Ok(route)
}

#[derive(Deserialize)]
struct Item {
    src: String,
    // desc: String,
    name: String,
    // reserved: Option<String>,
}

#[derive(Deserialize)]
struct JsonFile {
    items: Vec<Item>,
}

#[derive(Template)]
#[template(path = "root.html")]
struct RootTmpl {
    data: Vec<Item>,
}
