mod collage;
mod templating;

use std::sync::OnceLock;

use anyhow::Result;
use askama::Template;
use axum::response::{Html, IntoResponse};
use axum::{Router, routing::get};
use collage::MyError;
use dotenv::dotenv;
use reqwest::{Client, StatusCode};
use tokio::fs;
use tokio::net::TcpListener;
use tower_http::services::fs::ServeDir;

pub static CLIENT: OnceLock<Client> = OnceLock::new();

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    assert!(std::env::var("LASTFM_API_KEY").is_ok());
    assert!(std::env::var("LISTENBRAINZ_API_KEY").is_ok());

    if !fs::try_exists("collages").await? {
        fs::create_dir("collages").await?
    };

    CLIENT.get_or_init(Client::new);

    if let Err(_) = std::env::var("NO_CLEANUP") {
        tokio::task::spawn(semaninhalib::cache_handler::cleanup_service());
    } else {
        println!("limpeza de arquivos desabilitada!");
    }


    let address = match std::env::var("PORT") {
        Ok(port) => format!("0.0.0.0:{port}"),
        Err(_) => String::from("0.0.0.0:1337"),
    };

    let app = Router::new()
        .fallback_service(ServeDir::new("static"))
        .nest_service("/collages/", ServeDir::new("collages"))
        .route("/", get(index))
        .route("/collage", get(collage::collage));
    axum::serve(TcpListener::bind(address).await?, app).await?;

    Ok(())
}

async fn index() -> Result<axum::response::Response, MyError> {
    Ok((
        StatusCode::OK,
        Html::from(templating::IndexTemplate {}.render()?),
    )
        .into_response())
}
