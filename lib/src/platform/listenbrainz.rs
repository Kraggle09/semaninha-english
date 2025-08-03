use anyhow::Result;
use futures::future::join_all;
use reqwest::Client;
use serde::Deserialize;

use super::{CommonAlbum, PLACEHOLDER, Period, get_cover};

pub async fn get(client: Client, size: u8, user: &str, period: Period) -> Result<Vec<CommonAlbum>> {
    let range = match period {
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
    let response: Response = request.send().await?.json().await?;

    let mut futures = Vec::new();
    for release_group in response.payload.release_groups {
        let cover_url = release_group
            .release_group_mbid
            .map_or(String::new(), |mbid| {
                format!("https://coverartarchive.org/release-group/{mbid}/front-500")
            });

        let client = client.clone();
        futures.push(async move {
            let bytes = get_cover(client, &cover_url)
                .await
                .unwrap_or(PLACEHOLDER.to_owned());
            CommonAlbum {
                name: release_group.release_group_name,
                artist: release_group.artist_name,
                cover: bytes,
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
