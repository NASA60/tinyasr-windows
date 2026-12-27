# Which language pack is used

Several packs know the same language. These measurements decided which one goes first (`PREFER` in `src/engine.rs`) and
which are inside the Full edition.

Test speech: FLEURS test clips, default accuracy setting (beam 4), language given. Lower is better. WER is the share of wrong words,
CER the share of wrong letters. Punctuation, case and Persian spelling variants (half-space, ي/ی, digits) are not counted.

| Language | Pack | Clips | WER | CER |
| --- | --- | ---: | ---: | ---: |
| English | **`en-ru-uk`** | 45 | **6.2 %** | **3.0 %** |
| English | `en-fa` | 45 | 12.4 % | 8.8 % |
| Persian | **`fa`** | 39 | 8.3 % | 2.5 % |
| Persian | `en-fa` | 39 | 8.1 % | 1.7 % |

- English: `en-ru-uk` is clearly better.
- Persian: a tie at this sample size. `fa` was chosen because it is the pack with published results.
- `en-fa` (30 MB, one pack for both) is smaller, at the price of about twice as many errors in English.

The authors' results on the whole FLEURS test set: English 7.8 / 3.4 and Persian 5.5 / 1.9 (WER / CER). Samples of about
40 clips are good for comparing packs with each other, not for exact figures. Noisy rooms, distant microphones and
several people talking at once give more errors than this clean, read-aloud speech.
