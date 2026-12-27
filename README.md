# TinyASR Desktop

A Windows program that turns speech into text, live from a microphone or from files. It runs entirely on your computer:
no account, no cloud, no internet connection. Recognition is done by [tinyasr](https://github.com/dkaraush/tinyasr) with
[Telegram's TinyASR models](https://huggingface.co/TelegramMessenger/TinyASR).

This is not an official Telegram product.

## The two programs

Download them from the [latest release](https://github.com/NASA60/tinyasr-windows/releases/latest).

| File | Size | What it is |
| --- | --- | --- |
| `TinyASR-Full-EN-FA.exe` | 83 MB | The program with English and Persian inside. Works offline from the first start. |
| `TinyASR.exe` | 14 MB | The same program without languages. Pick them on the Languages page (about 35 MB each), or keep it in the same folder as the Full edition and it uses the languages in there. |

Both are portable: nothing is installed. If you only want one file, take the Full edition. It also understands Russian and
Ukrainian, which come in the same pack as English.

**Needs** 64-bit Windows 10 or 11. The window uses Microsoft's WebView2, which is part of Windows 11 and of up-to-date
Windows 10. Without it the program opens in your web browser instead.

**First start:** the programs are not signed, so Windows SmartScreen may say "Windows protected your PC". Choose
*More info*, then *Run anyway*. `SHA256SUMS.txt` in the release lets you check that the files are unchanged.

## What it does

- **Live transcription** from the microphone, from what the computer is playing (calls, videos), or from both at once.
  With pause and resume, a level meter, and an optional second pass over the whole recording, which is more accurate.
- **Audio and video files**, one or many, chosen or dropped into the window, folders included.
- **Automatic language detection** among the languages you have. 38 language packs can be added.
- **Dictation into other programs:** press `Ctrl+Alt+R` anywhere to start and stop. Turn on "Type what I say into the
  program in front" to have the words typed where the cursor is.
- **Listen and check:** click a word to play from there; the word being spoken is highlighted; speed 0.75× to 2×.
- **Edit** the text, find and replace. Times stay in place.
- **Save as** text, text with times, Word, SRT or VTT subtitles, Markdown, CSV, or JSON with the time of each word.
  Can also save next to each file automatically.
- **Names and terms:** list unusual words and they are recognized more often.
- **Nothing gets lost:** if the program or the computer stops during a recording, what was recorded is recovered and
  transcribed at the next start.
- **History** with search. Deleted transcripts can be restored for a moment with Undo.
- **English and Persian interface**, light and dark.

Keys: `Ctrl+O` open files, `Ctrl+F` find, `Space` play or pause, `←` `→` jump 5 seconds.

## Formats

Built in: MP3, WAV, M4A, AAC, FLAC, ALAC, OGG, OPUS, AIFF, CAF, and the sound of MP4, MOV, MKV and WEBM.

Through Windows' own decoders: WMA, WMV, AVI, and whatever else your Windows can play. "N" editions of Windows need
Microsoft's free Media Feature Pack for these.

Less common ones such as FLV, TS, AC3 and MP2 depend on your Windows. If one does not open, put `ffmpeg.exe` next to the
program and it will be used.

## Where things are kept

In a folder `TinyASR-Data` next to the program, so it can travel on a USB stick. If that place cannot be written to:
`%LOCALAPPDATA%\TinyASR`. To remove the program, delete the .exe and that folder.

The internet is used only when you press Download on the Languages page. Downloads are checked against known SHA-256 sums.

## Command line

```
TinyASR transcribe talk.mp3 --lang fa --format srt,docx --out C:\Texts
TinyASR transcribe *.wav --out -            (print the text)
TinyASR packs                               (languages present and available)
TinyASR download de fr
TinyASR bundle --out MyTinyASR.exe en-ru-uk fa ar     (a copy with these languages inside)
TinyASR help
```

PowerShell does not wait for windowed programs; add `| Out-Default` to wait for the result.

## Building

On 64-bit Linux (or WSL) with `curl`, `tar`, `xz` and `gcc`:

```
tools/build.sh
```

The first run downloads Rust, llvm-mingw and the two language packs, about 2.5 GB once unpacked, into
`~/.cache/tinyasr-build`; delete that folder whenever you like. The programs land in `dist/`. `cargo test` runs the tests.

`src/` is the program, `ui/` its pages, `vendor/tinyasr` the unmodified engine, and `vendor/webview2-com-sys` the WebView2
bindings, changed to link Microsoft's loader statically so that there is no DLL to carry around.
Accuracy measurements are in [docs/ACCURACY.md](docs/ACCURACY.md).

## What has been tested

The programs were built on Linux and tested under Wine, a Windows compatibility layer, with the interface running in
Chrome: recording, 30 kinds of audio and video files, editing, saving, downloads, recovery after a crash, and the command line.

Not yet seen on a real Windows computer: the program's own WebView2 window, the file dialogs, dropping files into that
window, the global shortcut, and typing into other programs. If the window gives trouble, `TinyASR.exe --browser` opens
the same interface in your browser.

## Licences

GPL-3.0-or-later (see `LICENSE`), because the tinyasr engine is GPL-3.0. If you pass the programs on, pass on the source
code too. The models were trained by the tinyasr authors mostly on YODAS v3 (CC BY 3.0). Voice detection is Silero VAD
(MIT), the font is Vazirmatn (OFL, `ui/vazirmatn-OFL.txt`), and the WebView2 loader is Microsoft's. All libraries are
listed in [docs/THIRD-PARTY.txt](docs/THIRD-PARTY.txt).
