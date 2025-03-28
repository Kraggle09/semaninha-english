use crate::collage::Album;
use sha2::{Digest, Sha256};
use std::{path::Path, time::Duration};
use tokio::{fs::{self, DirEntry}, spawn, time::interval};

pub fn gen_hash(albums: &Vec<Album>, text: bool, size: u8) -> String {
    let mut hasher = Sha256::new();
    for album in albums {
        if let Some(image) = album.image.first() {
            hasher.update(&image.text);
        }
    }
    hasher.update(match text {
        true => &[0],
        false => &[1],
    });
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
    if let Ok(metadata) = direntry.metadata().await {
        // use access date on file metadata to determine if the file is unused.
        if let Ok(accessed) = metadata.accessed() {
            if let Ok(elapsed) = accessed.elapsed() {
                // check if file was accessed more than one week (7 days) ago.
                if elapsed.as_secs() > (60 * 60 * 24 * 7) {
                    match fs::remove_file(direntry.path()).await {
                        Err(e) => println!("{:#?}: {e}", direntry.file_name()),
                        Ok(_) => println!(
                            "{:#?}: arquivo excluido",
                            direntry.file_name()
                        ),
                    };
                }
            }
        }
    }
}
