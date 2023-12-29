use axum::{extract::Query, http::StatusCode, response::IntoResponse, routing::get, Router};
use base64::{engine::general_purpose, Engine as _};
use build_html::{Html, HtmlContainer};
use futures::future::try_join_all;
use image::codecs::png::PngEncoder;
use image::{io::Reader, GenericImage, RgbImage, Rgba};
use imageproc::drawing::draw_text_mut;
use rusttype::{Font, Scale};
use serde::Deserialize;
use std::{error::Error, io::Cursor};
use tokio::net::TcpListener;
use tower_http::services::fs::ServeDir;

const API_KEY: &str = env!("API_KEY");
const FONT: &[u8] = include_bytes!("../res/font.ttf");

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let app = Router::new()
        .nest_service("/", ServeDir::new("static"))
        .route("/collage", get(collage));
    axum::serve(TcpListener::bind("0.0.0.0:1337").await?, app).await?;

    Ok(())
}

async fn collage(Query(params): Query<Input>) -> Result<axum::response::Response, MyError> {
    let track_ammount = params.size * params.size;
    let request: Response = reqwest::get(format!(
        "http://ws.audioscrobbler.com/2.0/\
        ?method=user.gettopalbums\
        &user={}\
        &limit={}\
        &period={}\
        &api_key={}\
        &format=json",
        params.user, track_ammount, params.period, API_KEY
    ))
    .await?
    .json()
    .await?;

    let size = 300 * params.size as u32;
    let mut alt_text = String::new();
    let mut full_image = RgbImage::new(size, size);
    let mut futures = Vec::new();
    for album in request.topalbums.album {
        let url = album
            .image
            .iter()
            .last()
            .ok_or("no image found...")?
            .text
            .clone();
        futures.push(get_cover(url, album.name, album.artist.name));
    }
    let covers = try_join_all(futures).await?;
    for (i, (cover, name, artist)) in covers.iter().enumerate() {
        let label = format!("{}. {} by {}", i + 1, name, artist);
        alt_text.push_str(&label);
        alt_text.push('\n');
        let mut image = match Reader::new(Cursor::new(cover)).with_guessed_format() {
            Ok(image) => image.decode()?,
            Err(_) => Reader::new(Cursor::new(axum::body::Bytes::copy_from_slice(
                include_bytes!("../res/placeholder.png"),
            )))
            .decode()?,
        };
        if params.names.is_some() {
            let font = &Font::try_from_bytes(FONT).ok_or("couldn't read font.")?;
            draw_text_mut(
                &mut image,
                Rgba::from([0, 0, 0, 255]),
                6,
                6,
                Scale::uniform(24.0),
                font,
                artist,
            );
            draw_text_mut(
                &mut image,
                Rgba::from([255, 255, 255, 255]),
                5,
                5,
                Scale::uniform(24.0),
                font,
                artist,
            );
            draw_text_mut(
                &mut image,
                Rgba::from([0, 0, 0, 255]),
                6,
                30,
                Scale::uniform(16.0),
                font,
                name,
            );
            draw_text_mut(
                &mut image,
                Rgba::from([255, 255, 255, 255]),
                5,
                29,
                Scale::uniform(16.0),
                font,
                name,
            );
        }
        let (x, y) = (i as u32 / params.size as u32, i as u32 % params.size as u32);
        full_image.copy_from(&image.into_rgb8(), y * 300, x * 300)?;
    }

    let mut buffer = Vec::new();
    let encoder = PngEncoder::new_with_quality(
        Cursor::new(&mut buffer),
        image::codecs::png::CompressionType::Best,
        image::codecs::png::FilterType::Adaptive,
    );
    full_image.write_with_encoder(encoder)?;

    let image = format!(
        "data:image/png;base64,{}",
        general_purpose::STANDARD.encode(&buffer)
    );
    let page = build_html::HtmlPage::new()
        .with_title("semaninha : )")
        .with_meta(vec![
            ("name", "viewport"),
            ("content", "width=device-width, initial-scale=1"),
        ])
        .with_stylesheet("style.css")
        .with_image(image, &alt_text)
        .with_preformatted(alt_text);

    Ok(axum::response::Html::from(page.to_html_string()).into_response())
}

async fn get_cover(
    url: String,
    name: String,
    artist: String,
) -> Result<(axum::body::Bytes, String, String), reqwest::Error> {
    let bytes = match reqwest::get(url).await {
        Ok(request) => request.bytes().await?,
        Err(_) => axum::body::Bytes::copy_from_slice(include_bytes!("../res/placeholder.png")),
    };
    Ok((bytes, name, artist))
}

#[derive(Deserialize)]
struct Input {
    user: String,
    size: u8,
    period: String,
    names: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Response {
    topalbums: TopAlbum,
}

#[derive(Deserialize, Debug)]
struct TopAlbum {
    album: Vec<Album>,
}

#[derive(Deserialize, Debug)]
struct Album {
    name: String,
    artist: Artist,
    image: Vec<Image>,
}

#[derive(Deserialize, Debug)]
struct Artist {
    name: String,
}

#[derive(Deserialize, Debug)]
struct Image {
    #[serde(rename = "#text")]
    text: String,
}

// convert errors easily :p
struct MyError(Box<dyn Error>);
impl IntoResponse for MyError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()).into_response()
    }
}
impl<E> From<E> for MyError
where
    E: Into<Box<dyn Error>>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
