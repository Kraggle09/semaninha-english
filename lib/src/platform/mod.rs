mod lastfm;
mod listenbrainz;

use anyhow::Result;
use image::EncodableLayout;
use reqwest::Client;

pub async fn get_albums(
    client: Client,
    size: u8,
    user: &str,
    period: Period,
    platform: Platform,
) -> Result<(Vec<CommonAlbum>, Vec<(String, String)>)> {
    let albums: Vec<CommonAlbum> = match platform {
        Platform::LastFM => lastfm::get(client, size, user, period).await?,
        Platform::ListenBrainz => listenbrainz::get(client, size, user, period).await?,
    };
    let mut alt_text = Vec::new();
    for album in &albums {
        alt_text.push((album.name.clone(), album.artist.clone()));
    }

    Ok((albums, alt_text))
}

pub async fn get_cover(client: Client, url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let request = client.get(url).send().await?.error_for_status()?;
    let bytes = request.bytes().await?.as_bytes().to_vec();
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
    // the cover can either be the image's bytes or a hash used to randomize the placeholder color.
    pub cover: AlbumCover,
}

pub enum AlbumCover {
    ImageBytes(Vec<u8>),
    Hash(u64),
}
