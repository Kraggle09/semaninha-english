mod lastfm;
mod listenbrainz;

use anyhow::Result;
use reqwest::Client;

pub async fn get_albums(
    client: Client,
    size: u8,
    user: &str,
    period: Period,
    platform: Platform,
) -> Result<(Vec<CommonAlbum>, String)> {
    let albums: Vec<CommonAlbum> = match platform {
        Platform::LastFM => lastfm::get(client, size, user, period).await?,
        Platform::ListenBrainz => listenbrainz::get(client, size, user, period).await?,
    };

    let mut alt_text = format!(
        "colagem de capas de álbuns em uma grade quadrada com {size} linhas e colunas.\n\
        na ordem das linhas, estão ordenadas as seguintes capas:\n"
    );
    for album in &albums {
        let label = format!("\n{}\npor {}\n", album.name, album.artist);
        alt_text.push_str(&label);
    }

    Ok((albums, alt_text))
}

const PLACEHOLDER: &[u8] = include_bytes!("../../res/placeholder.png");

pub async fn get_cover(client: Client, url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let client = client;
    let bytes = match client.get(url).send().await {
        Ok(request) => request.bytes().await?.to_vec(),
        Err(_) => PLACEHOLDER.to_vec(),
    };
    Ok(bytes)
}

pub enum Platform {
    LastFM,
    ListenBrainz,
}

pub enum Period {
    Week,
    Month,
    ThreeMonth,
    SixMonth,
    Year,
    AllTime,
}

pub struct CommonAlbum {
    pub name: String,
    pub artist: String,
    pub cover: Vec<u8>,
}
