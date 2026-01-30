use std::hash::{DefaultHasher, Hasher};

use futures::future::join_all;
use reqwest::{Client, StatusCode};
use serde::Deserialize;

use super::{AlbumCover, CommonAlbum, Period, get_cover};
use crate::Error;

pub async fn get(
    client: Client,
    size: u8,
    user: &str,
    period: Period,
) -> Result<Vec<CommonAlbum>, Error> {
    let range = match period {
        // diferente do last.fm, que conta 7 dias desde o request, o listenbrainz tem dois intervalos, 'this_week' e 'week'.
        // o primeiro conta desde a segunda-feira dessa semana e o segundo desde a segunda-feira da semana anterior.
        // o mesmo ocorre com 'this_month' e demais.
        Period::Week => "this_week",
        Period::Month => "this_month",
        Period::ThreeMonth => "quarter",
        Period::SixMonth => "half_yearly",
        Period::Year => "this_year",
        Period::AllTime => "all_time",
    };
    let track_ammount = size * size;
    let api_key = std::env::var("LISTENBRAINZ_API_KEY")?;

    let url = format!("https://api.listenbrainz.org/1/stats/user/{user}/release-groups");
    let request = client
        .get(url)
        .header("Authorization", format!("Token {api_key}"))
        .query(&[("range", range), ("count", &track_ammount.to_string())]);

    let response = request.send().await?;
    match response.status() {
        StatusCode::NO_CONTENT => return Err(Error::NoAlbums),
        StatusCode::NOT_FOUND => return Err(Error::UserNotFound),
        _ => {}
    }
    let parsed_response: Response = response.json().await?;

    let mut futures = Vec::new();
    for release_group in parsed_response.payload.release_groups {
        let client = client.clone();
        futures.push(async move {
            let name = release_group.release_group_name;
            let artist = release_group.artist_name;
            let cover = if let Some(mbid) = release_group.release_group_mbid
                && let cover_url =
                    format!("https://coverartarchive.org/release-group/{mbid}/front-500")
                && let Ok(bytes) = get_cover(client, &cover_url).await
            {
                AlbumCover::ImageBytes(bytes)
            } else {
                let mut hasher = DefaultHasher::new();
                hasher.write(name.as_bytes());
                hasher.write(artist.as_bytes());
                AlbumCover::Hash(hasher.finish())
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

#[derive(Deserialize)]
struct Response {
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    release_groups: Vec<ReleaseGroups>,
}

#[derive(Deserialize)]
struct ReleaseGroups {
    artist_name: String,
    release_group_name: String,
    release_group_mbid: Option<String>,
}
