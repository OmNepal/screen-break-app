//! Short reminder chimes, generated in code (no sound files to ship).
//!
//! Played from Rust rather than from the web page: webviews often block
//! audio that starts without a click, and a reminder has no click.

use rodio::{buffer::SamplesBuffer, DeviceSinkBuilder, Player};
use std::{f32::consts::TAU, num::NonZero, thread};

const SAMPLE_RATE: u32 = 44_100;
const LENGTH_SECS: f32 = 1.4;
/// Loudest point of the chime, as a fraction of full volume. Kept soft on
/// purpose; the system volume still applies on top.
const VOLUME: f32 = 0.35;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Chime {
    /// One soft, high "ding".
    Blink,
    /// Two rising notes, a little more noticeable.
    Break,
}

/// Plays the chime on a background thread, so the caller never waits.
/// If there's no audio device (e.g. headphones unplugged mid-switch), it
/// logs and gives up quietly.
pub fn play(chime: Chime) {
    thread::spawn(move || {
        let mut sink = match DeviceSinkBuilder::open_default_sink() {
            Ok(sink) => sink,
            Err(e) => {
                eprintln!("no audio output available: {e}");
                return;
            }
        };
        sink.log_on_drop(false);
        let player = Player::connect_new(sink.mixer());
        player.append(SamplesBuffer::new(
            NonZero::new(1).unwrap(),
            NonZero::new(SAMPLE_RATE).unwrap(),
            samples(chime),
        ));
        player.sleep_until_end();
    });
}

/// Builds the chime as raw audio samples: each note is a sine wave plus a
/// quieter overtone, fading in over 10 ms (avoids a click) and dying away
/// like a small bell.
fn samples(chime: Chime) -> Vec<f32> {
    // (frequency in Hz, start time in seconds)
    let notes: &[(f32, f32)] = match chime {
        Chime::Blink => &[(1318.5, 0.0)],             // E6
        Chime::Break => &[(523.25, 0.0), (783.99, 0.28)], // C5, then G5
    };

    let mut out = vec![0.0f32; (SAMPLE_RATE as f32 * LENGTH_SECS) as usize];
    for &(freq, start) in notes {
        for (i, sample) in out.iter_mut().enumerate() {
            let t = i as f32 / SAMPLE_RATE as f32 - start;
            if t < 0.0 {
                continue;
            }
            let fade_in = (t / 0.01).min(1.0);
            let decay = (-t * 4.0).exp();
            let tone = (TAU * freq * t).sin() + 0.3 * (TAU * 2.0 * freq * t).sin();
            *sample += fade_in * decay * tone;
        }
    }

    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    out.iter_mut().for_each(|s| *s *= VOLUME / peak);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chimes_are_soft_and_start_and_end_silently() {
        for chime in [Chime::Blink, Chime::Break] {
            let s = samples(chime);
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((peak - VOLUME).abs() < 1e-4, "peak is exactly the chosen volume");
            assert!(s[0].abs() < 0.01, "no click at the start");
            assert!(s[s.len() - 1].abs() < 0.01, "no click at the end");
        }
    }
}
