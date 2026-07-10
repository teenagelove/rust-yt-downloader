pub const HELP: &str = "I can save audio from YouTube videos 🎬. Just send me a link to the YouTube video and after a few moments i will send you the audio.";

pub const WAIT: &str = "Just a moment 👻!";
pub const OOPS: &str = "Oops! Something went wrong!";
pub const NOT_A_LINK: &str = "Send me a YouTube link 🔗";

pub fn hello() -> String {
    format!("Hi there! 👾\n\n{}", HELP)
}