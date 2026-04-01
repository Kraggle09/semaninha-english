pub mod cache_handler;
pub mod platform;

use std::env::VarError;
use std::fs::FileTimes;
use std::io::{self, Cursor};
use std::path::PathBuf;
use std::time::SystemTime;

use ab_glyph::{FontRef, InvalidFont, PxScale};
use image::codecs::png::PngEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImage, ImageError, ImageReader, RgbImage, Rgba};
use imageproc::drawing::{draw_text_mut, text_size};
use platform::{AlbumCover, CommonAlbum};

use tokio::fs;

const ARTIST_FONT: &[u8] = include_bytes!("../res/MonaSans-ExtraBold.otf");
const ALBUM_FONT: &[u8] = include_bytes!("../res/MonaSans-Italic.otf");

pub async fn cached_generate_image(
    size: u8,
    names: bool,
    albums: &[CommonAlbum],
) -> Result<String, Error> {
    let hash = cache_handler::gen_hash(albums, names, size);
    let hash_path = format!("collages/{hash}.png");
    match fs::try_exists(&hash_path).await {
        Ok(true) => {
            println!("{hash}: cache hit");
            let file = fs::File::open(&hash_path).await?;
            let metadata = file.metadata().await?;
            let times = FileTimes::new()
                .set_modified(metadata.modified()?)
                .set_accessed(SystemTime::now());
            file.into_std().await.set_times(times)?;
        }
        Ok(false) => {
            println!("{hash}: gerando imagem...");
            let size = size as u32;
            generate_image(size, names, albums, &hash_path, &hash)?;
            println!("{hash}: gerado!");
        }
        Err(e) => return Err(e.into()),
    }
    Ok(hash_path)
}

pub fn generate_image(
    size: u32,
    names: bool,
    albums: &[CommonAlbum],
    location: &str,
    hash: &str,
) -> Result<PathBuf, Error> {
    let mut full_image = RgbImage::new(size * 300, size * 300);

    println!("{hash}: todas as capas baixadas.");
    for (i, album) in albums.iter().enumerate() {
        let (mut image, is_placeholder) = match &album.cover {
            AlbumCover::ImageBytes(bytes) => (
                ImageReader::new(Cursor::new(bytes))
                    .with_guessed_format()?
                    .decode()?,
                false,
            ),
            AlbumCover::Hash(hash) => (gen_placeholder(hash)?, true),
        };

        if image.width() != 300 || image.height() != 300 {
            image = image.resize_to_fill(300, 300, FilterType::Lanczos3);
        }
        if names || is_placeholder {
            let background_color = Rgba::from([0, 0, 0, 255]);
            let foreground_color = Rgba::from([255, 255, 255, 15]);
            let artist_font = &FontRef::try_from_slice(ARTIST_FONT)?;
            let artist_font_size = 32.0;
            draw_text_mut(
                &mut image,
                background_color,
                6,
                6,
                PxScale::from(artist_font_size),
                artist_font,
                &album.artist,
            );
            draw_text_mut(
                &mut image,
                foreground_color,
                4,
                4,
                PxScale::from(artist_font_size),
                artist_font,
                &album.artist,
            );
            let album_font = &FontRef::try_from_slice(ALBUM_FONT)?;
            let mut album_font_size = 24.0;
            // garantir que o nome do álbum cabe na imagem.
            // o cálculo (300 - 12) diz respeito aos 12px de padding.
            while text_size(PxScale::from(album_font_size), album_font, &album.name).0 > (300 - 12)
            {
                album_font_size -= 1.0;
            }
            draw_text_mut(
                &mut image,
                background_color,
                6,
                32,
                PxScale::from(album_font_size),
                album_font,
                &album.name,
            );
            draw_text_mut(
                &mut image,
                foreground_color,
                4,
                30,
                PxScale::from(album_font_size),
                album_font,
                &album.name,
            );
        }
        let (x, y) = (i as u32 / size, i as u32 % size);
        full_image.copy_from(&image.into_rgb8(), y * 300, x * 300)?;
    }
    println!("{hash}: codificando imagem.");
    let mut buffer = Vec::new();
    let encoder = PngEncoder::new_with_quality(
        Cursor::new(&mut buffer),
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Adaptive,
    );
    full_image.write_with_encoder(encoder)?;

    let path = PathBuf::from(location);
    full_image.save(&path)?;

    Ok(path)
}

const PLACEHOLDER: &[u8] = include_bytes!("../res/placeholder.png");

pub fn gen_placeholder(hash: &u64) -> Result<DynamicImage, Error> {
    let hash = *hash;
    // (hash / MAX) * 360, but dividing first to fit a u64.
    let a = u64::MAX / 360;
    let hueshift = hash / a;

    let image = ImageReader::new(Cursor::new(PLACEHOLDER))
        .with_guessed_format()?
        .decode()?;
    Ok(image.huerotate(hueshift as i32))
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no albums on user profile!")]
    NoAlbums,
    #[error("user not found!")]
    UserNotFound,
    #[error(transparent)]
    MissingVar(#[from] VarError),
    #[error(transparent)]
    ReqwestError(#[from] reqwest::Error),
    #[error(transparent)]
    IoError(#[from] io::Error),
    #[error(transparent)]
    ImageError(#[from] ImageError),
    #[error(transparent)]
    InvalidFont(#[from] InvalidFont),
}
