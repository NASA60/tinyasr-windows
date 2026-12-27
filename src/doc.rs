//! A transcript: sentences with their words and times, and the files it can be saved as.

use serde::{Deserialize, Serialize};
use tinyasr::Word;

use crate::engine::is_break;

/// A word: text, start, end (s). A word written without a space before it starts with U+2060 (word joiner).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct W(pub String, pub f32, pub f32);

const JOIN: char = '\u{2060}';

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub start: f32,
    pub end: f32,
    pub text: String,
    /// Starts a new paragraph.
    #[serde(default)]
    pub para: bool,
    #[serde(default)]
    pub words: Vec<W>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Doc {
    pub id: String,
    pub title: String,
    /// ms since 1970
    pub created: u64,
    /// "file" or "live"
    pub kind: String,
    /// The audio: the file that was transcribed, or the recording.
    pub audio: String,
    pub lang: String,
    pub sure: Option<f32>,
    pub pack: String,
    pub duration: f64,
    /// Seconds the recognition took.
    pub took: f64,
    pub edited: bool,
    /// Still being recorded (after a crash: what was saved until then).
    pub open: bool,
    pub segments: Vec<Segment>,
}

pub fn is_rtl(lang: &str) -> bool {
    matches!(lang, "ku-Sorani") || matches!(crate::packs::base(lang), "fa" | "ar" | "he" | "ur")
}

fn ends_sentence(w: &str) -> bool {
    w.trim_end_matches(['"', '\'', '»', '”', '’', ')', ']']).ends_with(['.', '?', '!', '؟', '۔', '。', '？', '！', '…', '।', '։', '။'])
}

fn soft_end(w: &str) -> bool {
    w.ends_with([',', '،', ';', '؛', ':', '、', '，', '—', '-'])
}

pub fn join(words: &[W]) -> String {
    let mut s = String::new();
    for w in words {
        match w.0.strip_prefix(JOIN) {
            Some(t) => s.push_str(t),
            None => {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(&w.0);
            }
        }
    }
    s
}

/// Sentences out of the recognizer's words.
pub fn segments(words: &[Word]) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::new();
    let mut cur: Vec<W> = Vec::new();
    let mut para = true;
    let mut flush = |cur: &mut Vec<W>, para: &mut bool| {
        if let (Some(a), Some(b)) = (cur.first(), cur.last()) {
            out.push(Segment { start: a.1, end: b.2.max(a.1), text: join(cur), para: *para, words: std::mem::take(cur) });
            *para = false;
        }
    };
    for w in words {
        if is_break(w) {
            flush(&mut cur, &mut para);
            para = true;
            continue;
        }
        if w.text.trim().is_empty() {
            continue;
        }
        if let Some(l) = cur.last() {
            let long = w.start - cur[0].1 > 30.0;
            if w.start - l.2 > 2.0 || long && soft_end(&l.0) || w.start - cur[0].1 > 45.0 {
                flush(&mut cur, &mut para);
            }
        }
        let t = w.text.trim();
        cur.push(W(if w.join { format!("{JOIN}{t}") } else { t.to_string() }, w.start, w.end));
        if ends_sentence(&w.text) {
            flush(&mut cur, &mut para);
        }
    }
    flush(&mut cur, &mut para);
    out
}

impl Segment {
    /// Gives the words of an edited text times: those that stayed keep theirs, the new ones share the time between.
    pub fn retime(&mut self) {
        self.text = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if join(&self.words) == self.text {
            return;
        }
        let new: Vec<&str> = self.text.split(' ').filter(|t| !t.is_empty()).collect();
        let old = std::mem::take(&mut self.words);
        let (n, m) = (old.len(), new.len());
        // the longest common subsequence of old and new words
        let mut len = vec![0u16; (n + 1) * (m + 1)];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                len[i * (m + 1) + j] = if old[i].0 == new[j] { len[(i + 1) * (m + 1) + j + 1] + 1 } else { len[(i + 1) * (m + 1) + j].max(len[i * (m + 1) + j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        let mut kept: Vec<Option<(f32, f32)>> = vec![None; m];
        while i < n && j < m {
            if old[i].0 == new[j] {
                kept[j] = Some((old[i].1, old[i].2));
                (i, j) = (i + 1, j + 1);
            } else if len[(i + 1) * (m + 1) + j] >= len[i * (m + 1) + j + 1] {
                i += 1
            } else {
                j += 1
            }
        }
        let mut j = 0;
        while j < m {
            if let Some((a, b)) = kept[j] {
                self.words.push(W(new[j].to_string(), a, b));
                j += 1;
                continue;
            }
            let end = (j..m).find(|&k| kept[k].is_some()).unwrap_or(m);
            let from = self.words.last().map_or(self.start, |w| w.2);
            let to = if end < m { kept[end].unwrap().0 } else { self.end }.max(from);
            let chars: usize = new[j..end].iter().map(|t| t.chars().count()).sum();
            let mut t = from;
            for w in &new[j..end] {
                let d = (to - from) * w.chars().count() as f32 / chars.max(1) as f32;
                self.words.push(W(w.to_string(), t, t + d));
                t += d;
            }
            j = end;
        }
    }
}

// ---- subtitles

pub struct Cue {
    pub start: f32,
    pub end: f32,
    pub text: String,
}

const LINE: usize = 42;
const CUE: usize = 2 * LINE;
const SECS: f32 = 6.0;

fn chars(w: &[W]) -> usize {
    join(w).chars().count()
}

/// Splits a sentence until every piece fits on screen, near the middle, best after a comma or in a pause.
fn split_cues(w: &[W], out: &mut Vec<Cue>) {
    let (Some(a), Some(b)) = (w.first(), w.last()) else { return };
    if w.len() == 1 || chars(w) <= CUE && b.2 - a.1 <= SECS {
        out.push(Cue { start: a.1, end: b.2, text: wrap(w) });
        return;
    }
    let total = chars(w) as f32;
    let mut left = 0.0;
    let mut best = (f32::MAX, 1);
    for i in 1..w.len() {
        left += w[i - 1].0.chars().count() as f32 + 1.0;
        let mut cost = (left / total - 0.5).abs();
        if soft_end(&w[i - 1].0) {
            cost -= 0.18;
        }
        cost -= (w[i].1 - w[i - 1].2).clamp(0.0, 1.0) * 0.25;
        if w[i].0.starts_with(JOIN) {
            cost += 0.1;
        }
        if cost < best.0 {
            best = (cost, i);
        }
    }
    split_cues(&w[..best.1], out);
    split_cues(&w[best.1..], out);
}

/// One line, or two of about the same length.
fn wrap(w: &[W]) -> String {
    let n = chars(w);
    if n <= LINE || w.len() < 2 {
        return join(w);
    }
    let i = (1..w.len()).min_by_key(|&i| (chars(&w[..i]) as i64 - chars(&w[i..]) as i64).abs()).unwrap();
    format!("{}\n{}", join(&w[..i]), join(&w[i..]))
}

pub fn cues(segs: &[Segment]) -> Vec<Cue> {
    let mut out = Vec::new();
    for s in segs {
        if s.words.is_empty() {
            if !s.text.trim().is_empty() {
                out.push(Cue { start: s.start, end: s.end, text: s.text.clone() });
            }
        } else {
            split_cues(&s.words, &mut out);
        }
    }
    // long enough to read, never over the next one
    for i in 0..out.len() {
        let next = out.get(i + 1).map_or(f32::MAX, |c| c.start);
        let want = (out[i].start + 1.0).max(out[i].end + 0.2);
        out[i].end = want.min(next).max(out[i].start + 0.05);
    }
    out
}

fn stamp(t: f32, sep: char) -> String {
    let ms = (t.max(0.0) as f64 * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}{sep}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

fn clock(t: f32) -> String {
    let s = t.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

// ---- files

pub const FORMATS: &[(&str, &str)] = &[
    ("txt", "text/plain"),
    ("txt-time", "text/plain"),
    ("srt", "application/x-subrip"),
    ("vtt", "text/vtt"),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ("md", "text/markdown"),
    ("csv", "text/csv"),
    ("json", "application/json"),
];

/// The extension of a format's file.
pub fn extension(fmt: &str) -> &str {
    if fmt == "txt-time" { "txt" } else { fmt }
}

impl Doc {
    pub fn paragraphs(&self) -> Vec<(f32, String)> {
        let mut out: Vec<(f32, String)> = Vec::new();
        for s in self.segments.iter().filter(|s| !s.text.is_empty()) {
            match out.last_mut() {
                Some((_, t)) if !s.para => {
                    t.push(' ');
                    t.push_str(&s.text);
                }
                _ => out.push((s.start, s.text.clone())),
            }
        }
        out
    }

    pub fn export(&self, fmt: &str) -> Result<Vec<u8>, String> {
        // Windows' own programs expect these line ends, and take UTF-8 for granted only with the mark in front
        let win = |s: String| [b"\xEF\xBB\xBF", s.replace('\n', "\r\n").as_bytes()].concat();
        Ok(match fmt {
            "txt" => win(self.paragraphs().into_iter().map(|(_, t)| t + "\n").collect::<Vec<_>>().join("\n")),
            "txt-time" => win(self.segments.iter().map(|s| format!("[{}] {}\n", clock(s.start), s.text)).collect()),
            "srt" => win(cues(&self.segments).iter().enumerate().map(|(i, c)| format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(c.start, ','), stamp(c.end, ','), c.text)).collect()),
            "vtt" => {
                let esc = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                let body: String = cues(&self.segments).iter().map(|c| format!("{} --> {}\n{}\n\n", stamp(c.start, '.'), stamp(c.end, '.'), esc(&c.text))).collect();
                format!("WEBVTT\n\n{body}").into_bytes()
            }
            "md" => {
                let body: String = self.paragraphs().into_iter().map(|(t, p)| format!("**{}** {p}\n\n", clock(t))).collect();
                format!("# {}\n\n{body}", self.title).into_bytes()
            }
            "csv" => {
                let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
                let rows: String = self.segments.iter().map(|s| format!("{:.2},{:.2},{}\n", s.start, s.end, q(&s.text))).collect();
                win(format!("start,end,text\n{rows}"))
            }
            "json" => {
                let words = |s: &Segment| s.words.iter().map(|w| serde_json::json!({"text": w.0.trim_start_matches(JOIN), "start": w.1, "end": w.2})).collect::<Vec<_>>();
                let segs: Vec<_> = self.segments.iter().map(|s| serde_json::json!({"start": s.start, "end": s.end, "text": s.text, "words": words(s)})).collect();
                let text = self.paragraphs().into_iter().map(|p| p.1).collect::<Vec<_>>().join("\n\n");
                serde_json::to_vec_pretty(&serde_json::json!({"title": self.title, "language": self.lang, "duration": self.duration, "text": text, "segments": segs})).map_err(|e| e.to_string())?
            }
            "docx" => self.docx(),
            _ => return Err(format!("unknown format: {fmt}")),
        })
    }

    fn docx(&self) -> Vec<u8> {
        let esc = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").chars().filter(|c| *c >= ' ').collect::<String>();
        let rtl = is_rtl(&self.lang);
        let (ppr, rpr) = if rtl { ("<w:bidi/>", "<w:rtl/>") } else { ("", "") };
        let para = |t: &str, size: u32, bold: bool| {
            let b = if bold { "<w:b/><w:bCs/>" } else { "" };
            format!(
                "<w:p><w:pPr>{ppr}<w:spacing w:after=\"160\" w:line=\"300\" w:lineRule=\"auto\"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:cs=\"Tahoma\"/>{b}<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/>{rpr}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                esc(t)
            )
        };
        let mut body = para(&self.title, 32, true);
        self.paragraphs().iter().for_each(|(_, t)| body.push_str(&para(t, 24, false)));
        let head = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
        let doc = format!("{head}<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>");
        zip(&[
            ("[Content_Types].xml", &format!("{head}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>")),
            ("_rels/.rels", &format!("{head}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>")),
            ("word/document.xml", &doc),
        ])
    }
}

/// A zip archive of small text files, stored as they are.
fn zip(files: &[(&str, &String)]) -> Vec<u8> {
    let (mut out, mut dir) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let mut crc = flate2::Crc::new();
        crc.update(data.as_bytes());
        let at = out.len() as u32;
        let mut h = Vec::new();
        h.extend_from_slice(&[20, 0, 0, 8, 0, 0, 0, 0, 0x21, 0x5A]); // version 2.0, UTF-8 names, stored, 2025-01-01
        h.extend_from_slice(&crc.sum().to_le_bytes());
        h.extend_from_slice(&(data.len() as u32).to_le_bytes());
        h.extend_from_slice(&(data.len() as u32).to_le_bytes());
        h.extend_from_slice(&(name.len() as u16).to_le_bytes());
        h.extend_from_slice(&[0, 0]);
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&h);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data.as_bytes());
        dir.extend_from_slice(b"PK\x01\x02\x14\x00");
        dir.extend_from_slice(&h);
        dir.extend_from_slice(&[0; 10]);
        dir.extend_from_slice(&at.to_le_bytes());
        dir.extend_from_slice(name.as_bytes());
    }
    let (at, n) = (out.len() as u32, files.len() as u16);
    out.extend_from_slice(&dir);
    out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(&(dir.len() as u32).to_le_bytes());
    out.extend_from_slice(&at.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<Word> {
        text.split(' ').enumerate().map(|(i, t)| Word { text: t.into(), start: i as f32 * 0.4, end: i as f32 * 0.4 + 0.3, join: t.starts_with('\n') }).collect()
    }

    #[test]
    fn sentences_and_paragraphs() {
        let s = segments(&words("سلام دنیا. حال شما چطور است؟ \n\n Second paragraph here."));
        assert_eq!(s.iter().map(|s| (s.text.as_str(), s.para)).collect::<Vec<_>>(), [("سلام دنیا.", true), ("حال شما چطور است؟", false), ("Second paragraph here.", true)]);
        let d = Doc { segments: s, ..Default::default() };
        assert_eq!(d.paragraphs().len(), 2);
    }

    #[test]
    fn editing_keeps_times() {
        let mut s = segments(&words("one two three four.")).remove(0);
        s.text = "one 2 three  and four.".into();
        s.retime();
        assert_eq!(s.text, "one 2 three and four.");
        assert_eq!(s.words[0], W("one".into(), 0.0, 0.3));
        assert_eq!(s.words[2], W("three".into(), 0.8, 1.1));
        assert_eq!(s.words[4], W("four.".into(), 1.2, 1.5));
        assert!(s.words.windows(2).all(|w| w[0].2 <= w[1].1 + 1e-6 && w[0].1 <= w[0].2));
        s.text = String::new();
        s.retime();
        assert!(s.words.is_empty());
    }

    #[test]
    fn subtitles_fit_the_screen() {
        let text = vec!["word"; 90].join(" ") + ".";
        let segs = segments(&words(&text));
        let c = cues(&segs);
        assert!(c.len() > 4);
        for c in &c {
            assert!(c.text.lines().count() <= 2 && c.text.lines().all(|l| l.chars().count() <= LINE + 6), "{}", c.text);
        }
        assert!(c.windows(2).all(|c| c[0].end <= c[1].start));
        assert_eq!(c.iter().map(|c| c.text.split_whitespace().count()).sum::<usize>(), 90);
        assert_eq!(stamp(3661.5, ','), "01:01:01,500");
    }

    #[test]
    fn every_format_writes() {
        let d = Doc { title: "A & B".into(), lang: "fa".into(), segments: segments(&words("سلام دنیا. <b> \"quoted\" text.")), ..Default::default() };
        for (f, _) in FORMATS {
            assert!(!d.export(f).unwrap().is_empty(), "{f}");
        }
        assert!(d.export("exe").is_err());
        assert!(String::from_utf8(d.export("csv").unwrap()).unwrap().contains("\"\"quoted\"\""));
    }
}
