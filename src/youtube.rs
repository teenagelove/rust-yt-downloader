use rusty_ytdl::{Video, VideoOptions, get_video_id};
use bytes::Bytes;
use url::Url;

pub fn is_youtube_url(url: &str) -> bool {
    match Url::parse(url) {
        Ok(parsed) => {
            match parsed.host_str() {
                Some(host) => {
                    host == "youtube.com"
                        || host == "www.youtube.com"
                        || host == "m.youtube.com"
                        || host == "youtu.be"
                        || host.ends_with(".youtube.com")
                }
                None => false,
            }
        }
        Err(_) => false,
    }
}

pub async fn download_audio(url: &str) -> Result<Bytes, String> {
    let video_id = get_video_id(url).ok_or("Could not extract video ID from URL")?;
    
    let options = VideoOptions {
        quality: rusty_ytdl::VideoQuality::HighestAudio,
        filter: rusty_ytdl::VideoSearchOptions::Audio,
        ..Default::default()
    };
    
    let video = Video::new_with_options(&video_id, options).map_err(|e| e.to_string())?;
    let stream = video.stream().await.map_err(|e| e.to_string())?;

    let mut buffer = Vec::new();
    
    while let Some(chunk) = stream.chunk().await.map_err(|e| e.to_string())? {
        buffer.extend_from_slice(&chunk);
    }
    
    Ok(Bytes::from(buffer))
}