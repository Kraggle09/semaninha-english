use crate::platform::{AlbumCover, CommonAlbum};

use std::{path::Path, time::Duration};

use sha2::{Digest, Sha256};
use tokio::{
    fs::{self, DirEntry},
    spawn,
    time::interval,
};

pub fn gen_hash(albums: &Vec<CommonAlbum>, text: bool, size: u8) -> String {
    let mut hasher = Sha256::new();
    for album in albums {
        match &album.cover {
            AlbumCover::ImageBytes(bytes) => hasher.update(bytes),
            AlbumCover::Hash(hash) => hasher.update(hash.to_ne_bytes()),
        }
        if text {
            hasher.update(&album.name);
            hasher.update(&album.artist);
        }
    }
    hasher.update([size]);
    let hash = hasher.finalize();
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
            };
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
