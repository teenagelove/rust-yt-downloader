# YouTube Downloader Bot

A lightweight Rust-based Telegram bot that extracts and downloads audio from YouTube links.

[![Rust Version](https://img.shields.io/badge/Rust-2024+-000000?logo=rust)](https://www.rust-lang.org)
[![Teloxide](https://img.shields.io/badge/Teloxide-0.17-FF6B35?logo=telegram&logoColor=white)](https://github.com/teloxide/teloxide)
[![Tokio](https://img.shields.io/badge/Tokio-1.x-007648?logo=rust&logoColor=white)](https://tokio.rs)

## Features

- Paste a YouTube URL in Telegram → receive an audio file (M4A)
- Simple command flow with `/start` and `/help`
- Lightweight and fast with async Rust
- Minimal dependencies

## Architecture

- Language: Rust (100%)
- Bot framework: `teloxide` – Telegram bot interactions
- Async runtime: `tokio` – Multi-threaded async executor
- YouTube: `rusty_ytdl` – YouTube video/audio extraction
- Modules:
  - `bot` – Message handling and command routing
  - `messages` – Bot text constants and responses
  - `youtube` – URL validation and audio download logic

## Prerequisites

- Rust 2024 edition
- Telegram Bot Token from [@BotFather](https://t.me/BotFather)

## Configuration

Create a `.env` file in the project root:

```
TELEGRAM_BOT_TOKEN=your_token_here
```

## Local Development

1. Clone the repository:
```
git clone https://github.com/your-username/rust-yt-downloader.git
cd rust-yt-downloader
```

2. Run the bot:
```
cargo run
```

3. Send a YouTube link to your bot in Telegram and receive audio back.

## Commands (Bot usage)

- `/start` – Greeting and introduction
- `/help` – Show usage information
- Send a message containing a YouTube URL. The bot:
  - Validates the link (supports youtube.com, youtu.be, m.youtube.com)
  - Extracts audio
  - Sends the audio file back to the chat

## Project Structure

```
.
├── src/
│   ├── main.rs        # Entry point and bot initialization
│   ├── bot.rs         # Message handling and command routing
│   ├── messages.rs    # Bot text constants and responses
│   └── youtube.rs     # YouTube URL validation and audio download
├── Cargo.toml         # Dependencies and project metadata
├── Cargo.lock         # Locked dependency versions
├── .gitignore         # Git ignore rules
└── README.md          # This file
```

## License

MIT
