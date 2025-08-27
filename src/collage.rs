use crate::templating::{CollageTemplate, ExceptionTemplate};
use crate::{CLIENT, Error};
use anyhow::Result;
use askama::Template;
use axum::{extract::Query, http::StatusCode, response::Html, response::IntoResponse};
use reqwest::Client;
use semaninhalib::platform::Period;
use semaninhalib::platform::Platform;
use serde::Deserialize;

pub async fn collage(Query(params): Query<Input>) -> Result<impl IntoResponse, Error> {
    let client = CLIENT.get_or_init(Client::new);

    let platform = match params.platform.as_str() {
        "lastfm" => Platform::LastFM,
        "listenbrainz" => Platform::ListenBrainz,
        _ => {
            return Ok((
                StatusCode::BAD_REQUEST,
                Html::from(
                    ExceptionTemplate::from((StatusCode::BAD_REQUEST, "plataforma inválida!"))
                        .render()?,
                ),
            )
                .into_response());
        }
    };

    let period = match params.period.as_str() {
        "semana" => Period::Week,
        "mês" => Period::Month,
        "3meses" => Period::ThreeMonth,
        "6meses" => Period::SixMonth,
        "ano" => Period::Year,
        "sempre" => Period::AllTime,
        _ => {
            return Ok((
                StatusCode::BAD_REQUEST,
                Html::from(
                    ExceptionTemplate::from((StatusCode::BAD_REQUEST, "período inválido!"))
                        .render()?,
                ),
            )
                .into_response());
        }
    };

    let (albums, alt_text) = semaninhalib::platform::get_albums(
        client.clone(),
        params.size,
        &params.user,
        period,
        platform,
    )
    .await?;

    if albums.is_empty() {
        return Ok((
            StatusCode::NO_CONTENT,
            Html::from(
                ExceptionTemplate::from((
                    StatusCode::NO_CONTENT,
                    "não há álbuns para exibir. tente ouvir algumas músicas!",
                ))
                .render()?,
            ),
        )
            .into_response());
    }

    let image_path =
        semaninhalib::cached_generate_image(params.size, params.names.is_some(), &albums).await?;
    let alt_text: Vec<(&str, &str)> = alt_text
        .iter()
        .map(|x| (x.0.as_str(), x.1.as_str()))
        .collect();

    let collage = CollageTemplate {
        image_path: &image_path,
        alt_text: &alt_text,
        size: params.size,
    };

    Ok(Html::from(collage.render()?).into_response())
}

#[derive(Deserialize)]
pub struct Input {
    user: String,
    size: u8,
    period: String,
    names: Option<String>,
    platform: String,
}
