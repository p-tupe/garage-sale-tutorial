mod app;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("starting garage-sale server on 127.0.0.1:8091");

    Ok(axum::serve(
        tokio::net::TcpListener::bind("127.0.0.1:8091").await?,
        app::router()?,
    )
    .await?)
}
