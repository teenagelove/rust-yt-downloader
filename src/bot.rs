use crate::messages;
use crate::youtube;
use teloxide::prelude::*;
use teloxide::types::InputFile;

pub async fn handle_message(bot: Bot, msg: Message) -> ResponseResult<()> {
    let Some(text) = msg.text() else {
        return Ok(());
    };

    if text.starts_with("/start") {
        bot.send_message(msg.chat.id, messages::hello()).await?;
        return Ok(());
    }

    if text.starts_with("/help") {
        bot.send_message(msg.chat.id, messages::HELP).await?;
        return Ok(());
    }

    if !youtube::is_youtube_url(text) {
        bot.send_message(msg.chat.id, messages::NOT_A_LINK).await?;
        return Ok(());
    }

    bot.send_message(msg.chat.id, messages::WAIT).await?;

    match youtube::download_audio(text).await {
        Ok(audio_bytes) => {
            let file = InputFile::memory(audio_bytes).file_name("audio.m4a");
            
            if let Err(e) = bot.send_audio(msg.chat.id, file).await {
                log::error!("Failed to send audio to chat {}: {:?}", msg.chat.id, e);
                bot.send_message(msg.chat.id, messages::OOPS).await?;
            }
        }
        Err(e) => {
            log::error!("Failed to download audio for url {}: {:?}", text, e);
            bot.send_message(msg.chat.id, messages::OOPS).await?;
        }
    }

    Ok(())
}