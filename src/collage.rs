use crate::CLIENT;
use anyhow::Error;
use anyhow::Result;
use axum::{extract::Query, http::StatusCode, response::IntoResponse};
use build_html::{Html, HtmlContainer};
use reqwest::Client;
use semaninhalib::platform::Period;
use semaninhalib::platform::Platform;
use serde::Deserialize;

pub async fn collage(Query(params): Query<Input>) -> Result<axum::response::Response, MyError> {
    let client = CLIENT.get_or_init(Client::new);

    let platform = match params.platform.as_str() {
        "lastfm" => Platform::LastFM,
        "listenbrainz" => Platform::ListenBrainz,
        _ => return Ok((StatusCode::BAD_REQUEST, "plataforma inválida!").into_response()),
    };

    let period = match params.period.as_str() {
        "semana" => Period::Week,
        "mês" => Period::Month,
        "3meses" => Period::ThreeMonth,
        "6meses" => Period::SixMonth,
        "ano" => Period::Year,
        "sempre" => Period::AllTime,
        _ => return Ok((StatusCode::BAD_REQUEST, "período inválido!").into_response()),
    };

    let (albums, alt_text) = semaninhalib::platform::get_albums(
        client.clone(),
        params.size,
        &params.user,
        period,
        platform,
    )
    .await?;

    let image_path =
        semaninhalib::cached_generate_image(params.size, params.names.is_some(), &albums).await?;

    let page = build_html::HtmlPage::new()
        .with_title("semaninha : )")
        .with_meta(vec![
            ("name", "viewport"),
            ("content", "width=device-width, initial-scale=1"),
        ])
        .with_head_link("favicon.ico", "icon")
        .with_stylesheet("collage.css")
        .with_image(image_path, &alt_text)
        .with_preformatted(alt_text);

    Ok(axum::response::Html::from(page.to_html_string()).into_response())
}

#[derive(Deserialize)]
pub struct Input {
    user: String,
    size: u8,
    period: String,
    names: Option<String>,
    platform: String,
}

// convert errors easily :p
pub struct MyError(Error);
impl IntoResponse for MyError {
    fn into_response(self) -> axum::response::Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("{:?}: {:#?}", self.0, self.0),
        )
            .into_response()
    }
}
impl<E> From<E> for MyError
where
    E: Into<Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
