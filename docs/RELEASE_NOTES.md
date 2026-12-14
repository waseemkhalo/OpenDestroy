# OpenDestroy 0.1.2 — free Mac preview

A free, open-source voice dictation app for macOS. Hold a shortcut, speak, and your words land in the app you're using. You can also add GIFs, stickers and emoji, or attach a Drive file link, by voice. Speech can run entirely on your Mac, or through your own OpenAI or Gemini key. No account and no subscription.

## What's new in 0.1.2

- **Live words while you talk.** With on-device Parakeet, the notch shows what you're saying as you say it. When you let go, it shows the cleanup: words that were dropped fade out, and words that were added are highlighted.
- **Names spelled the way your screen spells them.** When you start dictating, OpenDestroy reads the names visible in the window you're typing into and fixes near-misses, such as "Chan" to "Chen". The notch shows which names it changed. This stays on your Mac, skips password fields, and can be turned off in Writing settings.
- **No more repeating words.** Fixed transcripts that sometimes ended in loops like "if if if if". Silence at the start and end is trimmed before transcription.
- **Faster after you let go.** The speech model is kept loaded and starts warming up when you press the shortcut. On Apple Silicon, Parakeet is now the default local model.

## Also since 0.1.0

- **Setup explains why Continue won't advance.** If a local model is still downloading, isn't installed, failed its integrity check, or the microphone isn't allowed yet, the reason now appears right above the button instead of nothing happening.
- **A branded installer.** The DMG opens to a drag-to-Applications window.

## Install

Download the DMG for your Mac, open it and drag OpenDestroy into Applications. Apple Silicon builds include NVIDIA Parakeet and Whisper; Intel builds include Whisper and cloud speech. Requires macOS 14 or newer.

Already on 0.1.0? Open **Settings** and check for updates.

Bring your own provider keys for cloud speech, GIPHY and Google Drive (via Composio). This is an early preview: see [PARITY.md](https://github.com/waseemkhalo/OpenDestroy/blob/main/docs/PARITY.md) for current limits.
