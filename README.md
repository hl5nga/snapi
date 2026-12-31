# Snapi

<img src="src-tauri/icons/icon.png" width="128" alt="Snapi logo">

Snapi is a menu bar app that translates the text you select, or any area of your screen. It also types what you say (Korean or English), helps you practise pronunciation, copies text and tables out of images, reads QR codes, and turns what it reads into summaries and to-do lists.

- Runs on **macOS 13 or later**, plus an early **Windows** version
- Interface in English, Korean and Vietnamese
- Translates into Korean, English, Vietnamese, Japanese and Simplified Chinese
- Built with Rust and [Tauri 2](https://v2.tauri.app), with plain HTML and JavaScript for the UI

## Shortcuts

| macOS | Windows | Action |
|---|---|---|
| `⌥⇧T` | `Ctrl+Alt+T` | Translate the selected text |
| `⌥⇧Y` | `Ctrl+Alt+Y` | Refine the selected text without translating it |
| `⌥⇧I` | `Ctrl+Alt+I` | Translate an area of the screen |
| `⌥⇧M` | `Ctrl+Alt+M` | Copy the text in an area of the screen |
| `⌥⇧H` | – | Get the table or article text under the pointer on a web page |
| `Fn` or `⌥⇧V` | – | Voice input: press to speak, press again to type it at the cursor |

You can change these in Settings. The result window has its own shortcuts, shown on its buttons; press `⌘/` to list them all. See the [full shortcut guide](docs/GUIDE.md) (in Korean).

## Features

### Translate
- **Two engines.** Use Apple's built-in translation on your Mac, or an AI model: Claude, Gemini or ChatGPT. You can switch engines in the result window.
- **Replace.** Press `⌘Return` to put the translation back where you selected the text. Snapi never presses Enter for you.
- **Tone.** Default, polite, casual, or to a friend. AI models only.
- **Refine with AI.** Rewrite a translation, or your own text with `⌥⇧Y`, in a set style: polite, formal, plain everyday words, between friends, or modern and refined. Add your own styles in Settings.
- **Glossary.** Keep names, products and company terms consistent. AI models only.
- **Streaming and history.** AI translations appear as they arrive. The last 20 are kept in memory until you quit.
- **Listen.** Hear the translation in a system voice.

### Speak instead of typing
Voice input needs macOS 26 or later and understands Korean or English. It follows your current input source, shown as 한 or A on the floating bar, or you can fix it to one language in Settings.

- **Press `Fn`, speak, press `Fn` again** and the text is typed at the cursor. You can also hold the key and release it. `Esc` cancels, and Snapi never presses Enter.
- **Press `T` while listening** to open the result in the translation window instead of typing it: Korean is translated into English, anything else into Korean.
- **A floating bar** at the bottom of the screen shows that Snapi is listening. Recording stops at 2 minutes, with a warning 10 seconds before. Sound effects can be turned off.
- **Reuse what you said.** Say only “history” (목록) to pick one of your last five dictations, or “previous” (전 꺼), “second previous” (전전 꺼) or “third previous” to type one again. Up to 10 are kept in memory until you quit.
- **Foreign words in original spelling** (optional, Korean speech only) writes English words that were taken down in Hangul in English, for example 버튼 as “button”. It runs on your Mac, needs the English translation language, and can be wrong.
- **AI tidy** (optional) sends the transcribed text, not the audio, to Gemini with your API key to clean it up. If that takes more than 3 seconds, the text is typed as heard.

### Practise pronunciation
Choose **Pronunciation Practice…** in the menu bar (macOS 26 or later, Korean or English).

- Practise **words or sentences**: built-in lists, your own, or the ones you often miss.
- **Listen** with a voice on your Mac, including enhanced and premium voices you have downloaded, at three speeds. Then speak and compare what was recognized with what you meant to say.
- Words (English) or letters (Korean) that came out differently are marked in red, with a match score. **Hear missed words** plays just those.
- **AI Pronunciation Guide** (optional) explains how to say the missed words, using your Claude, Gemini or ChatGPT setup.
- `Space` starts and stops recording, the arrow keys move between items, and `Esc` cancels.

This compares recognized text, not sounds. The recognizer may silently correct a word, so a full match does not prove the pronunciation was exact.

### Copy from the screen
- **Tables** paste into Excel or Google Sheets as separate cells, and can be saved as CSV or Excel files (macOS 26 or later). Lists that stack a price, change and percentage, such as stock watchlists, are split into columns.
- **Whole web tables.** Point at a table on a web page and press `⌥⇧H` to copy all of its rows, including the ones off screen. Save it as CSV or Excel, or press **Wider** to get the article text instead. If the page loads rows as you scroll, scroll to the end first.
- **Add More** joins several captures into one, dropping repeated lines and table headers.
- **QR codes and barcodes** in the area are shown too. Links open only when you click them, and Wi-Fi passwords stay hidden.

### Work with the result
- **Summary and to-dos.** Copy the to-dos you pick as a checklist or table, or save the ones with a due date as a calendar file (`.ics`).
- **Web page text.** `⌥⇧H` skips images, menus and sidebars. Select a starting point first to read from there to the end of the article.
- **Appearance.** Six themes, adjustable opacity and three window widths.

## Platform support

| | macOS 26 or later | macOS 13–25 | Windows |
|---|---|---|---|
| AI translation | Yes | Yes | Yes |
| Apple translation, no API key | Yes | – | – |
| Copy text from the screen | Yes | Yes | Yes |
| Table recognition | Yes | – | – |
| QR codes and barcodes | Yes | Yes | Yes |
| Web page text and tables | Yes | Yes | – |
| Voice input | Yes | – | – |
| Pronunciation practice | Yes | – | – |
| Summary, to-dos and refining with an AI model | Yes | Yes | Yes |
| Summary and to-dos on the device | With Apple Intelligence | – | – |
| Refining on the device | With Apple Intelligence | – | – |
| ChatGPT subscription sign-in | Yes | Yes | – |

The Windows version is built and tested automatically but has not been tried on a real PC yet. Copying text there uses Windows' own text recognition, which needs the language's optical character recognition feature installed.

## Install

Download the latest version from [Releases](https://github.com/hl5nga/snapi/releases/latest):

- **macOS:** open the `.dmg` file and drag Snapi to Applications. It works on Apple silicon and Intel.
- **Windows:** run the `-setup.exe` file (64-bit).

You can also [build it from source](#build-from-source).

Release builds are not yet signed with a paid developer certificate, so the system warns you the first time:

- **macOS:** try to open Snapi once, then go to System Settings > Privacy & Security and click **Open Anyway**. You may need to grant permissions again after installing a new version.
- **Windows:** in the SmartScreen window, click **More info**, then **Run anyway**.

Snapi checks GitHub once a day for a new version and links to the download page. It never installs anything by itself, and you can turn the check off in Settings.

### Permissions on macOS

Snapi guides you through these on first launch.

| Permission | Used for |
|---|---|
| Device Control and Data Access (Accessibility on earlier versions) | Reading the selected text, replacing it, reading web page text, and typing dictated text |
| Microphone | Voice input and pronunciation practice. Recording happens only while you use them |
| Screen & System Audio Recording (Screen Recording on earlier versions) | Reading an area of the screen. Restart Snapi after allowing it |

## Set up translation

**Apple translation** is the default on macOS 26 or later. Download languages in System Settings > General > Language & Region > Translation Languages.

**AI models** need an API key from Anthropic, Google or OpenAI, entered in Settings > Translation. Their usage is billed by that provider.

**ChatGPT subscription:** on a Mac you can sign in with ChatGPT instead of using a key, through OpenAI's [sign-in for open-source apps](https://developers.openai.com/siwc/token-sharing-open-source). Usage counts toward your ChatGPT plan, and it may not be available for every account. Claude and Gemini do not allow subscription sign-in from other apps.

## Privacy

- Apple translation, text recognition, code reading and on-device summaries stay on your device.
- With an AI model, the text is sent to the provider you chose. On a Mac, a screen image is sent only when you click **Retry with Image** or **Send Image**. On Windows, translating a screen area always sends the image.
- Voice is turned into text on your Mac, and the recording is deleted as soon as it is read. Audio is never sent anywhere; the text goes to Gemini only if you turn on AI tidy, and to your translation engine if you press `T`.
- Pronunciation practice turns speech into text on your Mac and deletes the recording. Words you miss are kept as text in a file on your Mac until you clear them. **AI Pronunciation Guide** sends the practice text and the recognized text to your AI provider, only when you click it.
- API keys and sign-in tokens are stored only in the macOS Keychain or Windows Credential Manager.
- Captured images are deleted as soon as they are read.
- The update check asks GitHub for the latest version number and sends no personal data. As with any request, GitHub sees your IP address.

## Build from source

You need [Rust](https://rustup.rs) (stable) and Node.js 20 or later. On a Mac you also need Xcode or its Command Line Tools with the macOS 26 SDK or later.

```bash
npm install
npm test
npm run dev
```

To build and install the Mac app:

```bash
APPLE_SIGNING_IDENTITY=- npm run build
cp -R src-tauri/target/release/bundle/macos/Snapi.app /Applications/
```

`APPLE_SIGNING_IDENTITY=-` signs the app without a certificate, so macOS asks for permissions again after each build. To avoid that, set it to a certificate listed by `security find-identity -v -p codesigning`.

To build the Windows installer, run this on Windows:

```bash
npx tauri build --bundles nsis
```

## Project documents

These are written in Korean.

- [Shortcut guide](docs/GUIDE.md)
- [Release steps and signing](docs/RELEASE.md)
- [Design rules](docs/DESIGN.md)
- [Feature plan](TASK.md)

## License

Copyright (C) 2026 goodmanz

Snapi is free software under the [GNU General Public License v3.0](LICENSE). You may use, change and share it, but if you distribute a changed version you must release its source code under the same license. It comes with no warranty.
