mod bot;
mod messages;
mod youtube;

use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    log::info!("Starting rust-yt-donwloader bot..");

    let telegram_bot = Bot::from_env();
    
    teloxide::repl(telegram_bot, bot::handle_message).await;
}