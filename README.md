<p align="center">
  <img src="apps/desktop/public/art/voice-ink.png" alt="A red sun over ink-wash mountains" width="720">
</p>

<h1 align="center">OpenDestroy</h1>

<p align="center">
  <b>Your voice, in ink.</b><br>
  Hold a key, speak, and release. Your words land in the Mac app you’re already using.<br>
  Open source. No account. No subscription. Speech can stay entirely on your Mac.
</p>

<p align="center">
  <a href="#mission">Mission</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-you-can-say">What you can say</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="docs/PARITY.md">Status &amp; limitations</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

> **Free Mac preview (0.1.1).** [Download the signed, notarized app](https://github.com/waseemkhalo/OpenDestroy/releases/latest) for Apple Silicon or Intel (macOS 14+), or build it from source. It's early: see [status](#status) for what's still being verified.

<!-- Add a 30–60 second demo GIF or video here, recorded on a real Mac. -->

## Mission

Online conversation isn’t just a wall of text. We talk in GIFs, stickers, emoji, images, video, voice notes and links, and nearly all of it still means stopping to search, copy and paste. Destroy is building a new way to communicate online, where your voice can reach every one of those forms as easily as it reaches words.

- **Beyond text.** Today you can speak words, emoji, GIFs, stickers, voice notes and file links into any app. Images, video and more expressive formats are where we’re headed next.
- **Voice next to the keyboard, not instead of it.** The keyboard isn’t going away. Destroy is for the moments you’d rather talk, like at home or anywhere private, and it stays out of the way the rest of the time.

## Why Destroy

- **Works where you already type.** Slack, Gmail, Notion, Cursor, ChatGPT, Docs. If the field is editable, Destroy inserts into that exact field. Secure and read-only fields are never touched.
- **You choose where speech runs.** Run a local model such as NVIDIA Parakeet on your Mac, so audio never leaves the machine. Or use your own OpenAI or Gemini key, or your own self-hosted relay. Destroy never silently switches to a different provider.
- **More than dictation.** Pick an emoji, GIF or sticker by voice. Attach a Drive file by saying “attach my resume”. Hand off a voice note. Undo the last insertion by voice.
- **Nothing to sign up for.** Keys live in the macOS Keychain. Transcripts stay in memory, not on disk. There is no Destroy account and no hosted service.

## What you can say

| Say | What happens |
|---|---|
| *hold ⌘` and speak* | Clean text is inserted into the field you were typing in |
| “**undo that**” / “**scratch that**” | Removes your last insertion from the same field |
| “That demo was incredible. **Add a proud reaction GIF**” | Keeps your sentence, then offers three GIFs; say “**two**” or “**show me more**” |
| “**Insert a sticker of** thumbs up” | Sticker picker |
| “**Add a** celebration **emoji**” | Three emoji choices you can pick by voice or keyboard |
| “Hey Amy, **attach my pitch deck**” | Finds the file in Google Drive or your saved links and inserts its existing link; sharing is unchanged |
| “**Voice note**” | Your next hold records a voice note and hands it to the current app |
| *a saved snippet phrase* | Inserts the snippet, with your saved variables filled in |

Writing preferences, vocabulary and snippets are in **Dictionary** and **Writing** in the app.

**Needs the self-hosted service:** “…**rewrite**” at the end of an utterance, voice edits to selected text, and corrections like “**change Tuesday to Wednesday**”. In on-device and bring-your-own-key modes these are turned off rather than sent anywhere unexpected. See [Self-hosting](docs/SELF_HOSTING.md).

GIFs use your own [GIPHY](https://developers.giphy.com/) key. Drive search uses your own [Composio](https://composio.dev/) project with read-only metadata access. Both are optional and set up during onboarding or later in Settings. See [Integrations](docs/INTEGRATIONS.md).

## Quick start

**Download:** get the DMG for your Mac (Apple Silicon or Intel) from the [latest release](https://github.com/waseemkhalo/OpenDestroy/releases/latest), open it and drag OpenDestroy into Applications. Installed copies can update themselves from **Settings**. Parakeet runs on Apple Silicon only; Intel Macs use Whisper or a cloud provider.

**Or build from source.** Requirements: macOS 14+, Xcode Command Line Tools, CMake, Rust stable and Node.js 22+.

```sh
git clone https://github.com/waseemkhalo/OpenDestroy.git
cd OpenDestroy/apps/desktop
npm ci
npm run dev
```

The first launch walks you through three steps:

1. **Speech.** Choose **On this Mac** and download a local model. The pinned Parakeet model is about 640 MB and checksum-verified (see [local models](docs/LOCAL_MODELS.md)). Or paste an OpenAI or Gemini key.
2. **Your Mac.** Allow Microphone. Allow Accessibility so text goes straight into the field; without it, Destroy falls back to copy-and-paste. Pick a shortcut if ⌘` is taken.
3. **Connections.** Optionally add GIPHY or Google Drive.

Then click into any text field, hold your shortcut, speak and release.

> `npm run dev` builds and launches the native app. `npm run dev:web` only previews the interface in a browser; it can’t dictate. Never disable Gatekeeper to run a build.

<details>
<summary><b>Advanced: run the self-hosted service</b></summary>

The optional service adds provider-backed rewrite, selection editing, correction and live transcription. It runs on your own Mac or server, and provider keys stay on the service.

```sh
python3 scripts/init-backend.py   # creates a private .env; set OPENAI_API_KEY
python3 scripts/run-backend.py    # serves http://127.0.0.1:8787
```

In onboarding, choose **Advanced connection** and enter `http://127.0.0.1:8787` and the token from `data/desktop-access-token.txt`. Remote deployments need HTTPS and the controls described in [Self-hosting](docs/SELF_HOSTING.md).
</details>

## Privacy

- **On this Mac:** audio is transcribed in-process and never leaves your machine. There is no fallback to a cloud provider, and no analytics or telemetry.
- **Your own key:** audio goes only to the provider you chose (OpenAI or Gemini), billed to your account.
- **Transient data:** raw recordings and selected text are not kept. Recent transcripts live in memory for the session. A voice note is written to a temporary file for the app you hand it to and deleted after 10 minutes.
- **Local storage:** only settings, vocabulary, snippets, saved links, favorites and daily word and speaking-time counts are stored, never transcript text. You can export or delete them from Settings.
- **Optional connections send only what they need:**
  - **GIF search:** the search words, plus a random ID generated on your Mac, go to GIPHY with your key.
  - **Drive:** file-name searches go to Google Drive through your Composio project.
  - **Model:** it is downloaded once from Hugging Face.
- **Clipboard:** to insert text, Destroy briefly puts it on the clipboard, pastes it and then restores what you had copied. That brief copy is marked [transient](http://nspasteboard.org), so clipboard managers that honor the convention (Maccy, Alfred, Raycast, Paste and others) don't record it. If pasting isn't possible, the text stays on the clipboard for you to paste, unmarked.
- **Names from your screen:** when you dictate, Destroy reads the window you're typing in once, on your Mac, to spell names the way they're written there. Only the names are kept, only for that dictation, and nothing is sent anywhere. Password fields are never read. You can turn it off in Dictionary.
- **No actions on your behalf:** Destroy never sends messages or changes file sharing from speech.

Full details: [Privacy](docs/PRIVACY.md) · [Security](SECURITY.md)

## Status

OpenDestroy is a **free community preview**. Signed, notarized builds are published on [Releases](https://github.com/waseemkhalo/OpenDestroy/releases), and the source builds with its automated suites passing. Still being verified on real hardware:

- microphone and editor behavior across apps
- local model speed on Apple Silicon and Intel
- provider calls
- updating an installed copy to a newer signed release

[PARITY.md](docs/PARITY.md) lists every capability with its remaining limits. [VERIFICATION.md](docs/VERIFICATION.md) records what has been tested and how.

**Not included:** transcribing imported audio or video files, Windows or Linux apps, and bundled model weights (models download on demand).

## Contributing

Bug reports, editor-compatibility reports and focused pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md) and [Architecture](docs/ARCHITECTURE.md). Please don’t put recordings, tokens or personal text in public issues; report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## License

Source code is [MIT](LICENSE). Dependencies keep their own licenses ([notices](THIRD_PARTY_NOTICES.md)). The optional Parakeet model is published by its authors under CC BY 4.0 and downloaded separately; see [model licenses](docs/MODEL_LICENSES.md). No provider credentials, accounts or service entitlements are included.
