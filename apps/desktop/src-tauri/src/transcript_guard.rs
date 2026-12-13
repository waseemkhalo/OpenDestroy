//! Engine-independent guards around speech transcription.
//!
//! Speech models, Whisper in particular, can fall into decoding loops on
//! trailing silence or noise and emit the same token or phrase dozens of
//! times ("F F F F …", "if if if if …"). Two cheap guards run around every
//! transcription:
//!
//! * [`trim_silence`] removes leading and trailing silence before inference,
//!   which is where loops usually start and which also shortens the audio the
//!   model has to process after the user releases the shortcut.
//! * [`collapse_repetition_loops`] collapses any short phrase repeated far
//!   more often than people ever say it, keeping a single copy.
//!
//! Both are pure functions over the transient audio/text and keep nothing.

/// 16 kHz mono input; 20 ms analysis frames.
const FRAME: usize = 320;
/// Speech kept on each side of the detected voiced region (300 ms), so soft
/// onsets and word endings are never clipped.
const PADDING: usize = 16_000 * 3 / 10;
/// Frame RMS that always counts as sound, whatever the loudest frame is.
const ABSOLUTE_THRESHOLD: f32 = 0.004;
/// Frames this far below the loudest frame count as silence, so quiet
/// microphones are not trimmed to nothing.
const RELATIVE_THRESHOLD: f32 = 0.1;
/// Loudest frame below this is treated as no input at all (digital silence).
const NO_INPUT_RMS: f32 = 0.000_1;

fn frame_rms(frame: &[f32]) -> f32 {
    if frame.is_empty() {
        return 0.0;
    }
    (frame.iter().map(|sample| sample * sample).sum::<f32>() / frame.len() as f32).sqrt()
}

/// Return the voiced region of 16 kHz mono `samples`, with padding.
///
/// Returns an empty slice when the recording holds no input at all.
pub fn trim_silence(samples: &[f32]) -> &[f32] {
    let rms: Vec<f32> = samples.chunks(FRAME).map(frame_rms).collect();
    let loudest = rms.iter().copied().fold(0.0_f32, f32::max);
    if loudest < NO_INPUT_RMS {
        return &[];
    }
    let threshold = ABSOLUTE_THRESHOLD.min(loudest * RELATIVE_THRESHOLD);
    let first = rms
        .iter()
        .position(|value| *value >= threshold)
        .unwrap_or(0);
    let last = rms
        .iter()
        .rposition(|value| *value >= threshold)
        .unwrap_or(rms.len().saturating_sub(1));
    let start = (first * FRAME).saturating_sub(PADDING);
    let end = ((last + 1) * FRAME)
        .saturating_add(PADDING)
        .min(samples.len());
    &samples[start..end]
}

/// Minimum consecutive repeats of a phrase of `n` words treated as a loop.
/// People say "no no no" or "very very very"; nobody says one word four
/// times running in dictation, or a 2–4 word phrase three times running.
fn loop_threshold(n: usize) -> usize {
    if n == 1 {
        4
    } else {
        3
    }
}

const MAX_PHRASE_WORDS: usize = 4;

fn normalize(word: &str) -> String {
    word.trim_matches(|character: char| !character.is_alphanumeric())
        .to_lowercase()
}

fn same_phrase(normalized: &[String], a: usize, b: usize, n: usize) -> bool {
    (0..n).all(|offset| {
        let left = &normalized[a + offset];
        !left.is_empty() && *left == normalized[b + offset]
    })
}

/// Collapse runaway repetitions of 1–4 word phrases to one occurrence.
///
/// Ordinary emphasis ("no no no", "very very very") is below the threshold
/// and is left untouched.
pub fn collapse_repetition_loops(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let normalized: Vec<String> = words.iter().map(|word| normalize(word)).collect();
    let mut kept: Vec<&str> = Vec::with_capacity(words.len());
    let mut index = 0;
    'outer: while index < words.len() {
        // Prefer the shortest repeating unit so "if if if if" collapses to
        // "if" rather than "if if".
        for n in 1..=MAX_PHRASE_WORDS {
            if index + n * loop_threshold(n) > words.len() {
                break;
            }
            let mut repeats = 1;
            while index + (repeats + 1) * n <= words.len()
                && same_phrase(&normalized, index, index + repeats * n, n)
            {
                repeats += 1;
            }
            if repeats >= loop_threshold(n) {
                // Keep the last copy: it carries any trailing punctuation.
                let last_copy = index + (repeats - 1) * n;
                kept.extend_from_slice(&words[last_copy..last_copy + n]);
                index += repeats * n;
                continue 'outer;
            }
        }
        kept.push(words[index]);
        index += 1;
    }
    kept.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_single_letter_and_word_loops() {
        assert_eq!(
            collapse_repetition_loops("when I let go I said F F F F F F F F F F"),
            "when I let go I said F"
        );
        assert_eq!(
            collapse_repetition_loops("and if if if if if if if if we make this"),
            "and if we make this"
        );
    }

    #[test]
    fn collapses_phrase_loops_and_keeps_final_punctuation() {
        assert_eq!(
            collapse_repetition_loops("thank you. thank you. thank you. thank you."),
            "thank you."
        );
        assert_eq!(
            collapse_repetition_loops("I mean we should I mean we should I mean we should go"),
            "I mean we should go"
        );
    }

    #[test]
    fn leaves_ordinary_emphasis_and_text_alone() {
        for text in [
            "no no no, that's not it",
            "it was very very very good",
            "that that is fine",
            "Had had a great time. Yes, yes.",
            "",
        ] {
            assert_eq!(
                collapse_repetition_loops(text),
                text.split_whitespace().collect::<Vec<_>>().join(" ")
            );
        }
    }

    #[test]
    fn punctuation_only_tokens_are_not_treated_as_a_loop() {
        assert_eq!(collapse_repetition_loops("- - - - list"), "- - - - list");
    }

    fn tone(len: usize, amplitude: f32) -> Vec<f32> {
        (0..len)
            .map(|index| amplitude * (index as f32 * 0.07).sin())
            .collect()
    }

    #[test]
    fn trims_leading_and_trailing_silence_with_padding() {
        let mut samples = vec![0.0; 16_000];
        samples.extend(tone(8_000, 0.2));
        samples.extend(vec![0.0; 32_000]);
        let trimmed = trim_silence(&samples);
        assert!(trimmed.len() >= 8_000 + 2 * PADDING - 2 * FRAME);
        assert!(trimmed.len() <= 8_000 + 2 * PADDING + 2 * FRAME);
    }

    #[test]
    fn quiet_microphones_are_not_trimmed_to_nothing() {
        let mut samples = vec![0.0; 16_000];
        samples.extend(tone(8_000, 0.003));
        samples.extend(vec![0.0; 16_000]);
        let trimmed = trim_silence(&samples);
        assert!(trimmed.len() >= 8_000);
        assert!(trimmed.len() < samples.len());
    }

    #[test]
    fn digital_silence_is_no_input() {
        assert!(trim_silence(&vec![0.0; 32_000]).is_empty());
        assert!(trim_silence(&[]).is_empty());
    }

    #[test]
    fn short_speech_without_silence_is_kept_whole() {
        let samples = tone(4_000, 0.3);
        assert_eq!(trim_silence(&samples).len(), samples.len());
    }
}
