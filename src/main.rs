use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    log::info!("Starting rust-yt-downloader bot...");

    let bot = Bot::from_env();

    teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        if let Some(text) = msg.text() {
            if text.contains("") {
                bot.send_message(msg.chat.id, "⏳ Получил ссылку, скоро научусь скачивать аудио!").await?;
            } else {
                bot.send_message(msg.chat.id, "Отправь мне ссылку на YouTube видео").await?;
            }
        }
        Ok(())
    }).await;
}
