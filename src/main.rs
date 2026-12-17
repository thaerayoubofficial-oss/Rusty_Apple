use ffmpeg_sidecar::{command::FfmpegCommand, download::auto_download};
use std::process::Command;
use std::time::{Duration, Instant};

fn main() -> anyhow::Result<()> {
    auto_download()?;

    let frames = FfmpegCommand::new()
        .input("video/bad_apple.mp4")
        .args(["-vf", "scale=180:70"]) // terminal-sized
        .args(["-f", "rawvideo", "-pix_fmt", "gray", "-"])
        .spawn()?
        .iter()?
        .filter_frames();

    let mut start = None;
    for frame in frames {
        if start.is_none() {
            Command::new("ffplay")
                .args(["-nodisp", "-autoexit", "-loglevel", "quiet", "video/bad_apple.mp4"])
                .spawn()?;
            start = Some(Instant::now());
        }
        let mut screen = String::new();

        for row in frame.data.chunks(frame.width as usize) {
            let mut chars: Vec<String> = Vec::new();
            for &pixel in row {
                if pixel >= 127 {
                    chars.push("█".to_string());
                } else {
                    chars.push(" ".to_string());
                }
            }
            screen.push_str(&chars.join(""));
            screen.push('\n');
        }

        print!("{screen}");
        screen = String::from("\x1b[H");
        if let Some(start) = start {
            let due = Duration::from_secs_f32(frame.timestamp + 0.033);
            std::thread::sleep(due.saturating_sub(start.elapsed()));
        }
    }
    Ok(())
}