mod collage;
mod templating;

use std::net::SocketAddr;
use std::sync::OnceLock;

use anyhow::Result;
use askama::Template;
use axum::response::{Html, IntoResponse};
use axum::{Router, routing::get};
use dotenv::dotenv;
use reqwest::{Client, StatusCode};
use tokio::fs;
use tokio::net::TcpListener;
use tower_http::services::fs::ServeDir;

use crate::templating::ExceptionTemplate;

pub static CLIENT: OnceLock<Client> = OnceLock::new();

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    assert!(std::env::var("LASTFM_API_KEY").is_ok());
    assert!(std::env::var("LISTENBRAINZ_API_KEY").is_ok());

    if !fs::try_exists("collages").await? {
        fs::create_dir("collages").await?;
    }

    CLIENT.get_or_init(Client::new);

    if std::env::var("NO_CLEANUP").is_err() {
        tokio::task::spawn(semaninhalib::cache_handler::cleanup_service());
    } else {
        println!("limpeza de arquivos desabilitada!");
    }

    let port = std::env::var("PORT").unwrap_or("1337".to_string()).parse::<u16>()?;
    let address = SocketAddr::from(([127, 0, 0, 1], port));

    let app = Router::new()
        .fallback_service(ServeDir::new("static"))
        .nest_service("/collages/", ServeDir::new("collages"))
        .route("/", get(index))
        .route("/collage", get(collage::collage));
    axum::serve(TcpListener::bind(address).await?, app).await?;

    Ok(())
}

async fn index() -> Result<axum::response::Response, Error> {
    Ok((
        StatusCode::OK,
        Html::from(templating::IndexTemplate {}.render()?),
    )
        .into_response())
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("não há álbuns para exibir. tente ouvir algumas músicas!")]
    NoContent,
    #[error("o usuário não foi encontrado!")]
    UserNotFound,
    #[error("plataforma inválida!")]
    InvalidPlatform,
    #[error("período inválido!")]
    InvalidPeriod,
    #[error(transparent)]
    TemplateError(#[from] askama::Error),
    #[error(transparent)]
    LibError(#[from] semaninhalib::Error),
}
// convert errors easily :p
impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let mut error_debug = format!("{self:#?}");
        if let Ok(api_key) = std::env::var("LASTFM_API_KEY") {
            error_debug = error_debug.replace(&api_key, "xxx");
        }
        let exception = match self {
            Error::NoContent => ExceptionTemplate {
                code: StatusCode::NO_CONTENT,
                description: &self.to_string(),
                debug: None,
            },
            Error::UserNotFound => ExceptionTemplate {
                code: StatusCode::NOT_FOUND,
                description: &self.to_string(),
                debug: None,
            },
            Error::InvalidPlatform | Error::InvalidPeriod => ExceptionTemplate {
                code: StatusCode::BAD_REQUEST,
                description: &self.to_string(),
                debug: None,
            },
            Error::TemplateError(_) | Error::LibError(_) => ExceptionTemplate {
                code: StatusCode::INTERNAL_SERVER_ERROR,
                description: "erro interno do servidor.",
                debug: Some(&error_debug),
            },
        };
        (
            exception.code,
            Html::from(exception.render().unwrap_or_else(|e| e.to_string())),
        )
            .into_response()
    }
}
