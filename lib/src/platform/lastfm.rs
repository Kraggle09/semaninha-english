use std::hash::{DefaultHasher, Hasher};

use anyhow::Result;
use futures::future::join_all;
use reqwest::Client;
use serde::Deserialize;

use super::{AlbumCover, CommonAlbum, Period, get_cover};

pub async fn get(client: Client, size: u8, user: &str, period: Period) -> Result<Vec<CommonAlbum>> {
    let period = match period {
        Period::Week => "7day",
        Period::Month => "1month",
        Period::ThreeMonth => "3month",
        Period::SixMonth => "6month",
        Period::Year => "12month",
        Period::AllTime => "overall",
    };
    let track_ammount = size * size;
    let api_key = std::env::var("LASTFM_API_KEY")?;
    let request = client.get("https://ws.audioscrobbler.com/2.0/").query(&[
        ("method", "user.gettopalbums"),
        ("user", user),
        ("limit", &track_ammount.to_string()),
        ("period", period),
        ("api_key", &api_key),
        ("format", "json"),
    ]);

    let response = request.send().await?.error_for_status()?;
    let parsed_response: Response = response.json().await?;

    let mut futures = Vec::new();
    for album in parsed_response.topalbums.album {
        let name = album.name;
        let artist = album.artist.name;
        let cover_url = album
            .image
            .last()
            .map_or(String::new(), |x| x.text.to_owned());

        let client = client.clone();
        futures.push(async move {
            let cover = match get_cover(client, &cover_url).await {
                Ok(bytes) => AlbumCover::ImageBytes(bytes),
                Err(_) => {
                    let mut hasher = DefaultHasher::new();
                    hasher.write(name.as_bytes());
                    hasher.write(artist.as_bytes());
                    AlbumCover::Hash(hasher.finish())
                }
            };
            CommonAlbum {
                name,
                artist,
                cover,
            }
        });
    }

    let albums = join_all(futures).await;
    Ok(albums)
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
pub struct Album {
    name: String,
    artist: Artist,
    pub image: Vec<Image>,
}

#[derive(Deserialize, Debug)]
struct Artist {
    name: String,
}

#[derive(Deserialize, Debug)]
pub struct Image {
    #[serde(rename = "#text")]
    pub text: String,
}
