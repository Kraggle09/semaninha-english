use crate::{
    ARTIST_FONT, ALBUM_FONT, PLACEHOLDER,
    platform::{AlbumCover, CommonAlbum},
};

use std::{path::Path, time::Duration};

use sha2::{Digest, Sha256};
use tokio::{
    fs::{self, DirEntry},
    spawn,
    time::{Instant, interval},
};

pub fn gen_hash(albums: &[CommonAlbum], text: bool, size: u8) -> String {
    let instant = Instant::now();
    let mut hasher = Sha256::new();
    hasher.update(PLACEHOLDER);
    for album in albums {
        match &album.cover {
            AlbumCover::ImageBytes(bytes) => hasher.update(bytes),
            AlbumCover::Hash(hash) => hasher.update(hash.to_ne_bytes()),
        }
        if text {
            hasher.update(ALBUM_FONT);
            hasher.update(&album.name);
            hasher.update(ARTIST_FONT);
            hasher.update(&album.artist);
        }
    }
    hasher.update([size]);
    let hash = hasher.finalize();
    let hex_hash = hex::encode(hash);
    println!(
        "{}: hashing demorou {}ms",
        hex_hash,
        instant.elapsed().as_millis()
    );
    hex::encode(hash)
}

pub async fn cleanup_service() -> ! {
    let cache_folder = Path::new("collages");
    // check cache folder in daily intervals.
    let mut interval = interval(Duration::from_secs(60 * 60 * 24));
    loop {
        interval.tick().await;
        println!("limpando arquivos velhos...");

        let mut tasks = Vec::new();
        match fs::read_dir(cache_folder).await {
            Err(e) => println!("{e}"),
            Ok(mut readdir) => {
                // iterate through files in the cache folder.
                while let Ok(Some(direntry)) = readdir.next_entry().await {
                    tasks.push(spawn(check_and_remove(direntry)));
                }
            }
        }

        for task in tasks {
            if let Err(e) = task.await {
                println!("{e}");
            }
        }
    }
}

async fn check_and_remove(direntry: DirEntry) {
    if let Ok(metadata) = direntry.metadata().await
        // use access date on file metadata to determine if the file is unused.
        && let Ok(accessed) = metadata.accessed()
        && let Ok(elapsed) = accessed.elapsed()
        // check if file was accessed more than one week (7 days) ago.
        && elapsed.as_secs() > (60 * 60 * 24 * 7)
    {
        match fs::remove_file(direntry.path()).await {
            Err(e) => println!("{:#?}: {e}", direntry.file_name()),
            Ok(_) => println!("{:#?}: arquivo excluido", direntry.file_name()),
        }
    }
}
