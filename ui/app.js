"use strict";
// ---------------------------------------------------------------- words of the interface
const T = {
  en: {
    record: "Record", openFiles: "Open audio or video", searchAll: "Search transcripts", languages: "Languages", settings: "Settings", dropHere: "Drop files to transcribe them",
    startTitle: "Turn speech into text", startSub: "Everything runs on this computer. Nothing is sent anywhere.",
    spoken: "Spoken language", auto: "Detect automatically", from: "Listen to", mic: "Microphone", system: "Computer sound", both: "Both", device: "Device", defaultDevice: "Default device",
    startRec: "Start recording", orKey: "or press {k} in any program", filesTitle: "Already have a recording?", filesSub: "MP3, WAV, M4A, OGG, OPUS, FLAC, WMA, MP4, MKV and more. You can also drop files or folders anywhere in this window.", chooseFiles: "Choose files",
    starting: "Starting…", detecting: "Listening for the language…", listening: "Listening", paused: "Paused", speak: "Speak now. The text appears here.", pause: "Pause", resume: "Resume", stop: "Stop and save", finishing: "Finishing…",
    noSpeech: "No speech was heard, so nothing was saved.", saved: "Saved", refined: "The transcript was checked once more against the whole recording.",
    queued: "Waiting", running: "Transcribing", refining: "Second pass", done: "Done", failed: "Failed", cancelled: "Cancelled", cancel: "Cancel", retry: "Try again", clear: "Clear finished", show: "Open",
    today: "Today", yesterday: "Yesterday", earlier: "Earlier", noDocs: "Your transcripts will be listed here.", noFound: "Nothing found.",
    copy: "Copy text", copied: "Copied", export: "Save as", edit: "Edit", doneEdit: "Done", again: "Transcribe again", del: "Delete", deleted: "Deleted", undo: "Undo", find: "Find", replace: "Replace with", replaceAll: "Replace all", replaced: "{n} replaced", next: "Next", close: "Close",
    showFile: "Show file", words: "{n} words", sure: "{n}% sure of the language", wrongLang: "Wrong language? Choose the right one under “Transcribe again”.", edited: "Edited", empty: "No speech was recognized in this audio.", untitled: "Untitled", title: "Title", play: "Play", speed: "Speed", position: "Position", noAudio: "The audio file is no longer there, so it can’t be played.", recovered: "This recording was interrupted. What was heard until then is here.",
    f_txt: "Text", "f_txt-time": "Text with times", f_srt: "Subtitles", f_vtt: "Web subtitles", f_docx: "Word", f_md: "Markdown", f_csv: "Table", f_json: "All words with times",
    exported: "Saved to {p}", packsTitle: "Languages", packsSub: "Each pack is about 35 MB and works offline once it is here.", needPack: "Choose the languages you need. This edition comes without them; the Full edition has English and Persian inside.",
    builtIn: "Built in", beside: "From the Full edition", installed: "Installed", download: "Download", remove: "Remove", importPack: "Add a pack from a file", findLang: "Find a language", mb: "{n} MB",
    sLook: "Appearance", sUi: "Interface language", sTheme: "Theme", asWindows: "Same as Windows", light: "Light", dark: "Dark", sFont: "Text size", sTop: "Keep the window in front of others",
    sRec: "Recognition", sBeam: "Accuracy", fast: "Fast", balanced: "Balanced", careful: "Thorough", sWords: "Names and terms", sWordsHint: "One per line. Unusual names and technical words listed here are recognized more often.", sPara: "Divide long texts into paragraphs", sThreads: "Processor threads", autoN: "Automatic ({n})",
    sLive: "Recording", sRefine: "Transcribe again when a recording ends", sRefineHint: "Goes over the whole recording once more, which is more accurate than live text.", sKeep: "Keep the audio of recordings", sKey: "Shortcut to start and stop from any program", sKeyName: "Shortcut", sKeyHint: "Click the box and press the keys.", sType: "Type what I say into the program in front", sTypeHint: "Start with the shortcut while the cursor is in a document, a chat or an e-mail.",
    sFiles: "Files", sAuto: "Also save next to each transcribed file", sData: "Transcripts, recordings and languages are in", openFolder: "Open folder", about: "About", aboutText: "TinyASR Desktop {v}. Speech recognition by tinyasr (dkaraush, Telegram), free software under GPL-3.0. This is not an official Telegram product.",
    gone: "The program was closed.", goneSub: "Open TinyASR again to continue.", keyTaken: "Another program uses {k}. Choose a different shortcut in Settings.", quit: "Quit TinyASR",
    "no-mic": "No microphone was found. Connect one, or choose “Computer sound”.", "no-output": "No sound output was found.", "mic-denied": "Windows does not let programs use the microphone. Turn on “Let desktop apps access your microphone” in Windows Settings, Privacy, Microphone.", "device-busy": "Another program is using this device.", "no-packs": "Add a language first.", "audio-gone": "The audio file is no longer there.",
  },
  fa: {
    record: "ضبط", openFiles: "باز کردن صدا یا ویدیو", searchAll: "جستجو در متن‌ها", languages: "زبان‌ها", settings: "تنظیمات", dropHere: "فایل‌ها را رها کنید تا به متن تبدیل شوند",
    startTitle: "گفتار را به متن تبدیل کنید", startSub: "همه‌چیز روی همین کامپیوتر انجام می‌شود و چیزی به جایی فرستاده نمی‌شود.",
    spoken: "زبان گفتار", auto: "تشخیص خودکار", from: "منبع صدا", mic: "میکروفون", system: "صدای کامپیوتر", both: "هر دو", device: "دستگاه", defaultDevice: "دستگاه پیش‌فرض",
    startRec: "شروع ضبط", orKey: "یا {k} را در هر برنامه‌ای بزنید", filesTitle: "فایل ضبط‌شده دارید؟", filesSub: "MP3، WAV، M4A، OGG، OPUS، FLAC، WMA، MP4، MKV و قالب‌های دیگر. می‌توانید فایل یا پوشه را هر جای این پنجره رها کنید.", chooseFiles: "انتخاب فایل",
    starting: "در حال شروع…", detecting: "در حال تشخیص زبان…", listening: "در حال شنیدن", paused: "مکث", speak: "صحبت کنید. متن همین‌جا نوشته می‌شود.", pause: "مکث", resume: "ادامه", stop: "پایان و ذخیره", finishing: "در حال پایان…",
    noSpeech: "گفتاری شنیده نشد و چیزی ذخیره نشد.", saved: "ذخیره شد", refined: "متن یک بار دیگر با کل صدای ضبط‌شده بررسی شد.",
    queued: "در نوبت", running: "در حال تبدیل", refining: "بررسی دوباره", done: "انجام شد", failed: "ناموفق", cancelled: "لغو شد", cancel: "لغو", retry: "تلاش دوباره", clear: "پاک کردن انجام‌شده‌ها", show: "باز کردن",
    today: "امروز", yesterday: "دیروز", earlier: "قبل‌تر", noDocs: "متن‌های شما این‌جا فهرست می‌شوند.", noFound: "چیزی پیدا نشد.",
    copy: "کپی متن", copied: "کپی شد", export: "ذخیره به‌صورت", edit: "ویرایش", doneEdit: "پایان ویرایش", again: "تبدیل دوباره", del: "حذف", deleted: "حذف شد", undo: "برگرداندن", find: "پیدا کردن", replace: "جایگزین با", replaceAll: "جایگزینی همه", replaced: "{n} مورد جایگزین شد", next: "بعدی", close: "بستن",
    showFile: "نمایش فایل", words: "{n} کلمه", sure: "اطمینان از زبان: {n}٪", wrongLang: "زبان اشتباه است؟ زبان درست را از «تبدیل دوباره» انتخاب کنید.", edited: "ویرایش‌شده", empty: "در این صدا گفتاری تشخیص داده نشد.", untitled: "بدون عنوان", title: "عنوان", play: "پخش", speed: "سرعت", position: "موقعیت", noAudio: "فایل صدا دیگر سر جایش نیست و پخش نمی‌شود.", recovered: "این ضبط ناتمام مانده است. آنچه تا آن لحظه شنیده شده این‌جاست.",
    f_txt: "متن", "f_txt-time": "متن با زمان", f_srt: "زیرنویس", f_vtt: "زیرنویس وب", f_docx: "ورد", f_md: "Markdown", f_csv: "جدول", f_json: "همه کلمه‌ها با زمان",
    exported: "در {p} ذخیره شد", packsTitle: "زبان‌ها", packsSub: "هر بسته حدود ۳۵ مگابایت است و پس از دریافت بدون اینترنت کار می‌کند.", needPack: "زبان‌های لازم را انتخاب کنید. این نسخه بدون زبان است؛ نسخه کامل (Full) انگلیسی و فارسی را در خود دارد.",
    builtIn: "داخل برنامه", beside: "از نسخه کامل", installed: "نصب‌شده", download: "دریافت", remove: "حذف", importPack: "افزودن بسته از فایل", findLang: "جستجوی زبان", mb: "{n} مگابایت",
    sLook: "ظاهر", sUi: "زبان برنامه", sTheme: "پوسته", asWindows: "مثل ویندوز", light: "روشن", dark: "تیره", sFont: "اندازه متن", sTop: "پنجره همیشه روی بقیه باشد",
    sRec: "تشخیص گفتار", sBeam: "دقت", fast: "سریع", balanced: "متعادل", careful: "بیشترین دقت", sWords: "نام‌ها و اصطلاح‌ها", sWordsHint: "هر کدام در یک خط. نام‌های خاص و واژه‌های تخصصی این فهرست بهتر تشخیص داده می‌شوند.", sPara: "متن‌های بلند پاراگراف‌بندی شوند", sThreads: "رشته‌های پردازنده", autoN: "خودکار ({n})",
    sLive: "ضبط", sRefine: "پس از پایان ضبط، دوباره تبدیل شود", sRefineHint: "کل صدا یک بار دیگر بررسی می‌شود که از متن زنده دقیق‌تر است.", sKeep: "صدای ضبط‌شده نگه داشته شود", sKey: "کلید میان‌بر برای شروع و پایان در هر برنامه", sKeyName: "کلید میان‌بر", sKeyHint: "روی کادر کلیک کنید و کلیدها را بزنید.", sType: "گفته‌هایم در برنامه‌ای که جلوست تایپ شود", sTypeHint: "وقتی مکان‌نما در سند، گفتگو یا ایمیل است، با کلید میان‌بر شروع کنید.",
    sFiles: "فایل‌ها", sAuto: "کنار هر فایل این خروجی‌ها هم ذخیره شود", sData: "متن‌ها، صداها و زبان‌ها در این پوشه‌اند", openFolder: "باز کردن پوشه", about: "درباره", aboutText: "TinyASR Desktop نسخه {v}. تشخیص گفتار با tinyasr (از dkaraush و تلگرام)، نرم‌افزار آزاد با مجوز GPL-3.0. این برنامه محصول رسمی تلگرام نیست.",
    gone: "برنامه بسته شده است.", goneSub: "برای ادامه، TinyASR را دوباره باز کنید.", keyTaken: "برنامه دیگری از {k} استفاده می‌کند. در تنظیمات کلید دیگری انتخاب کنید.", quit: "بستن TinyASR",
    "no-mic": "میکروفونی پیدا نشد. یکی وصل کنید یا «صدای کامپیوتر» را انتخاب کنید.", "no-output": "خروجی صدایی پیدا نشد.", "mic-denied": "ویندوز اجازه استفاده از میکروفون را نمی‌دهد. در تنظیمات ویندوز، بخش Privacy و سپس Microphone، گزینه «Let desktop apps access your microphone» را روشن کنید.", "device-busy": "برنامه دیگری در حال استفاده از این دستگاه است.", "no-packs": "اول یک زبان اضافه کنید.", "no language pack is installed": "هنوز زبانی اضافه نشده است.", "this file format is not supported": "این قالب فایل پشتیبانی نمی‌شود.", "no audio in this file": "این فایل صدا ندارد.", "the file is empty": "فایل خالی است.", "this file could not be read": "این فایل خوانده نشد.", "damaged Opus audio": "صدای این فایل آسیب دیده است.",
    "audio-gone": "فایل صدا دیگر سر جایش نیست.",
  },
};
let ui = "en";
const t = (k, v) => (T[ui][k] ?? T.en[k] ?? k).replace(/\{(\w)\}/g, (_, n) => v?.[n] ?? "");
const num = (n) => Number(n).toLocaleString(ui === "fa" ? "fa-IR" : "en-US");
const clock = (s) => {
  s = Math.max(0, Math.floor(s || 0));
  const p = (n) => String(n).padStart(2, "0");
  const c = s >= 3600 ? `${Math.floor(s / 3600)}:${p(Math.floor(s / 60) % 60)}:${p(s % 60)}` : `${p(Math.floor(s / 60))}:${p(s % 60)}`;
  return ui === "fa" ? c.replace(/\d/g, (d) => "۰۱۲۳۴۵۶۷۸۹"[d]) : c;
};
/** A language's name in the language of the interface; a variant keeps its tag. */
const langName = (code) => {
  const [base, ...tag] = code.split(/[-_]/);
  let name;
  try { name = new Intl.DisplayNames([ui], { type: "language", fallback: "none" }).of(base); } catch { /* a code it doesn't know */ }
  name ??= S.langs.get(code)?.en ?? code;
  return tag.length ? `${name} (${tag.join("-")})` : name;
};

// ---------------------------------------------------------------- small helpers
const $ = (id) => document.getElementById(id);
const JOIN = "\u2060";
/** h("button.primary", {onclick}, "text", child, ...) */
function h(tag, props, ...kids) {
  const [name, ...cls] = tag.split(".");
  const e = document.createElement(name);
  if (cls.length) e.className = cls.join(" ");
  for (const [k, v] of Object.entries(props ?? {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on") || ["value", "checked", "disabled", "hidden", "selected", "spellcheck"].includes(k)) e[k] = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...kids.flat().filter((k) => k !== null && k !== undefined && k !== false));
  return e;
}
function icon(n) {
  const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const u = document.createElementNS("http://www.w3.org/2000/svg", "use");
  u.setAttribute("href", "#i-" + n);
  s.append(u);
  s.setAttribute("aria-hidden", "true");
  return s;
}
async function api(path, body) {
  const r = await fetch("/api/" + path, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body ?? {}) });
  const v = await r.json();
  if (!r.ok) throw new Error(v.error ?? "error");
  return v;
}
/** Runs a request and says what went wrong, if anything. */
const tell = (e) => toast(t(e.message));
const go = (p, body) => api(p, body).catch((e) => { tell(e); return null; });

function toast(text, action, run) {
  const e = h("div.toast", {}, h("span", {}, text), action && h("button", { onclick: () => { run(); e.remove(); } }, action));
  $("toasts").append(e);
  while ($("toasts").children.length > 3) $("toasts").firstChild.remove();
  setTimeout(() => e.remove(), action ? 9000 : 5000);
}

// ---------------------------------------------------------------- what the program told us
const S = { settings: {}, packs: [], jobs: [], docs: [], langs: new Map(), devices: [], live: null, view: { name: "start" }, doc: null, query: "" };
const live = { segs: [], open: "", tail: "", t: 0, levels: [] };

function setPacks(p) {
  S.packs = p;
  S.langs = new Map(p.flatMap((p) => p.langs.map((l) => [l.code, l])));
}
const usable = () => S.packs.filter((p) => ["built-in", "beside", "installed"].includes(p.state));
/** Languages that can be used now: the window's own and English first. */
function usableLangs() {
  const seen = new Map(usable().flatMap((p) => p.langs.map((l) => [l.code, l])));
  const rank = (c) => (c === ui ? 0 : c === "fa" || c === "en" ? 1 : 2);
  return [...seen.values()].sort((a, b) => rank(a.code) - rank(b.code) || langName(a.code).localeCompare(langName(b.code), ui));
}

function look() {
  const s = S.settings;
  ui = s.ui || (navigator.language.startsWith("fa") ? "fa" : "en");
  const r = document.documentElement;
  r.lang = ui;
  r.dir = ui === "fa" ? "rtl" : "ltr";
  r.dataset.theme = s.theme === "system" ? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light") : s.theme;
  r.style.setProperty("--text", s.font + "px");
  document.querySelectorAll("[data-t]").forEach((e) => (e.textContent = t(e.dataset.t)));
  document.querySelectorAll("[data-ph]").forEach((e) => { e.placeholder = t(e.dataset.ph); e.setAttribute("aria-label", t(e.dataset.ph)); });
}

async function set(change) {
  Object.assign(S.settings, change);
  await go("settings", change);
}

// ---------------------------------------------------------------- side
function drawDocs() {
  const box = $("docs");
  const day = (ms) => new Date(ms).toDateString();
  const today = day(Date.now()), before = day(Date.now() - 864e5);
  let group = "";
  const kids = [];
  for (const d of S.docs) {
    const g = day(d.created) === today ? "today" : day(d.created) === before ? "yesterday" : "earlier";
    if (g !== group) kids.push(h("h3", {}, t((group = g))));
    const when = new Date(d.created).toLocaleString(ui === "fa" ? "fa-IR" : undefined, g === "earlier" ? { dateStyle: "medium" } : { timeStyle: "short" });
    kids.push(h("button.doc", { onclick: () => show({ name: "doc", id: d.id }), "aria-current": S.view.id === d.id ? "true" : null, title: d.preview }, h("b", {}, h("bdi", {}, d.title || t("untitled"))), h("small", {}, `${when} · ${clock(d.duration)}`)));
  }
  if (!kids.length) kids.push(h("p.none", {}, t(S.query ? "noFound" : "noDocs")));
  box.replaceChildren(...kids);
}
async function loadDocs() {
  S.docs = (await go("docs", { q: S.query })) ?? S.docs;
  drawDocs();
}
function drawJobs() {
  // second passes that went well need no line of their own
  const jobs = S.jobs.filter((j) => j.state !== "cancelled" && !(j.refine && j.state === "done"));
  const row = (j) => {
    const busy = j.state === "running" || j.state === "queued";
    const word = j.state === "running" ? `${t(j.refine ? "refining" : "running")} ${num(Math.round(j.progress * 100))}%` : j.state === "failed" ? t(j.error || "failed") : t(j.state);
    const btn = busy ? ["cancel", "x", () => go("job/cancel", { id: j.id })] : j.state === "failed" ? ["retry", "again", () => go("job/retry", { id: j.id })] : ["show", "check", () => show({ name: "doc", id: j.doc })];
    const title = j.refine ? S.docs.find((d) => d.id === j.doc)?.title || t("record") : j.name;
    return h("div.job." + j.state, {}, h("div", {}, h("b", { title }, h("bdi", {}, title)), h("small", {}, word)), h("button.quiet.icon", { title: t(btn[0]), "aria-label": t(btn[0]), onclick: btn[2] }, icon(btn[1])), j.state === "running" && h("i", { style: `width:${j.progress * 100}%` }));
  };
  const over = jobs.some((j) => j.state === "done" || j.state === "failed");
  $("jobs").replaceChildren(...jobs.map(row), ...(over ? [h("button", { onclick: () => go("job/clear") }, t("clear"))] : []));
}
async function openFiles() {
  if (S.windowed) await go("files/pick", { lang: S.settings.lang });
  else $("file").click();
}
async function upload(files) {
  for (const f of files) {
    const r = await fetch(`/api/upload?name=${encodeURIComponent(f.name)}&lang=${encodeURIComponent(S.settings.lang)}`, { method: "POST", body: f }).catch(() => null);
    if (!r?.ok) toast(`${f.name}: ${t("failed")}`);
  }
}

// ---------------------------------------------------------------- views
let leave = null; // what the view on screen wants done before it goes
function show(v) {
  if (leave) { const f = leave; leave = null; f(); }
  if (S.view.name === "doc" && (v.name !== "doc" || v.id !== S.view.id)) stopAudio();
  S.view = v;
  for (const [id, n] of [["nav-langs", "langs"], ["nav-settings", "settings"]]) $(id).setAttribute("aria-current", String(v.name === n));
  drawDocs();
  ({ start: viewStart, live: viewLive, doc: viewDoc, langs: viewLangs, settings: viewSettings })[v.name](v);
}
const draw = (...kids) => $("main").replaceChildren(...kids);

const select = (value, options, onchange, label) => h("select", { onchange: (e) => onchange(e.target.value), "aria-label": label }, options.map(([v, text]) => h("option", { value: v, selected: v === value }, text)));
const seg = (value, options, onpick, label) =>
  h("div.seg", { role: "group", "aria-label": label }, options.map(([v, text]) => h("button", { "aria-pressed": String(v === value), onclick: (e) => { e.currentTarget.parentNode.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(b === e.currentTarget))); onpick(v); } }, text)));
const langSelect = () => {
  const known = usableLangs();
  const now = known.some((l) => l.code === S.settings.lang) ? S.settings.lang : "auto";
  return select(now, [["auto", t("auto")], ...known.map((l) => [l.code, langName(l.code)])], (v) => set({ lang: v }), t("spoken"));
};

function viewStart() {
  if (!usable().length) return viewLangs();
  const s = S.settings;
  const devices = h("div.choices");
  const drawDevices = () => {
    const of = (kind, key, label) => h("label.field", {}, h("span", {}, label), select(S.devices.some((d) => d.id === s[key]) ? s[key] : "", [["", t("defaultDevice")], ...S.devices.filter((d) => d.kind === kind).map((d) => [d.id, d.name])], (v) => set({ [key]: v })));
    devices.replaceChildren(...(s.source !== "system" ? [of("mic", "mic", t("mic"))] : []), ...(s.source !== "mic" ? [of("system", "system", t("system"))] : []));
  };
  drawDevices();
  api("devices").then((d) => { S.devices = d; drawDevices(); }).catch(() => {});
  draw(h("div.page", {}, h("div.start", {},
    h("div", {}, h("h1", {}, t("startTitle")), h("p.soft", {}, t("startSub"))),
    h("div.choices", {},
      h("label.field", {}, h("span", {}, t("spoken")), langSelect()),
      h("div.field", {}, h("span", {}, t("from")), seg(s.source, [["mic", t("mic")], ["system", t("system")], ["both", t("both")]], (v) => { set({ source: v }); drawDevices(); }, t("from")))),
    devices,
    h("div.go", {}, h("button.live", { onclick: record }, icon("mic"), t("startRec")), s.hotkey_on && S.hotkeys && h("span.soft", {}, ...around("orKey", h("kbd", {}, s.hotkey)))),
    h("div.files", {}, h("p", {}, h("b", {}, t("filesTitle")), h("br"), h("span.soft", {}, t("filesSub"))), h("button", { onclick: openFiles }, icon("file"), t("chooseFiles"))))));
}
/** A text with an element where its {k} is. */
function around(key, el) {
  const [a, b] = t(key, { k: "\u0000" }).split("\u0000");
  return [a, el, b];
}

async function record() {
  Object.assign(live, { segs: [], open: "", tail: "", t: 0, levels: [] });
  await go("live/start");
}

// ---- recording
const liveUi = {};
function viewLive() {
  liveUi.dot = h("span.dot");
  liveUi.word = h("b");
  liveUi.lang = h("span");
  liveUi.said = h("div.said", { dir: "auto" });
  liveUi.time = h("span.num");
  liveUi.wave = h("canvas", { id: "wave" });
  liveUi.pause = h("button", { onclick: () => {
    if (!S.live) return;
    const on = S.live.state !== "paused";
    // shown at once: the program may be busy for a moment, and a second click would undo the first
    S.live = { ...S.live, state: on ? "paused" : S.live.lang ? "listening" : "detecting" };
    drawLiveState();
    go("live/pause", { on });
  } });
  liveUi.stop = h("button.live", { onclick: (e) => { e.currentTarget.disabled = true; drawLiveState(); go("live/stop"); } }, icon("stop"), t("stop"));
  liveUi.page = h("div.page", {}, liveUi.said);
  draw(h("div.status", {}, liveUi.dot, liveUi.word, liveUi.lang), liveUi.page, h("div.bar", {}, liveUi.time, liveUi.wave, liveUi.pause, liveUi.stop));
  drawLiveState();
  drawSaid();
  drawLevel();
}
function drawLiveState() {
  if (S.view.name !== "live" || !S.live) return;
  const s = S.live.state, ending = liveUi.stop.disabled;
  liveUi.word.textContent = t(ending ? "finishing" : s);
  liveUi.dot.classList.toggle("wait", s !== "listening");
  liveUi.lang.textContent = S.live.lang ? langName(S.live.lang) : "";
  liveUi.pause.replaceChildren(icon(s === "paused" ? "mic" : "pause"), t(s === "paused" ? "resume" : "pause"));
  liveUi.pause.disabled = s === "starting" || ending;
}
function drawSaid() {
  if (S.view.name !== "live") return;
  const box = liveUi.page;
  const down = box.scrollHeight - box.scrollTop - box.clientHeight < 80;
  const ps = [];
  for (const s of live.segs) {
    if (s.para || !ps.length) ps.push(h("p", { dir: "auto" }, s.text));
    else ps.at(-1).append(" " + s.text);
  }
  if (live.open || live.tail) {
    if (!ps.length) ps.push(h("p", { dir: "auto" }));
    ps.at(-1).append(" ", h("span.open", {}, live.open), " ", h("span.tail", {}, live.tail));
  }
  liveUi.said.replaceChildren(...(ps.length ? ps : [h("p.hint", {}, t("speak"))]));
  if (down) box.scrollTop = box.scrollHeight;
}
function drawLevel() {
  if (S.view.name !== "live") return;
  liveUi.time.textContent = clock(live.t);
  const c = liveUi.wave, k = devicePixelRatio || 1, w = c.clientWidth, H = c.clientHeight;
  if (c.width !== w * k) { c.width = w * k; c.height = H * k; }
  const g = c.getContext("2d");
  g.setTransform(k, 0, 0, k, 0, 0);
  g.clearRect(0, 0, w, H);
  g.fillStyle = getComputedStyle(c).color;
  const n = Math.floor(w / 5);
  live.levels.slice(-n).forEach((v, i, a) => {
    const y = Math.max(2, Math.min(1, Math.sqrt(v) * 1.15) * H);
    const x = w - (a.length - i) * 5;
    g.globalAlpha = 0.35 + 0.65 * ((i + n - a.length) / n);
    g.fillRect(ui === "fa" ? w - x - 3 : x, (H - y) / 2, 3, y);
  });
}

// ---- a transcript
const audio = $("audio");
const D = { words: [], spans: [], now: -1, editing: false };
function stopAudio() {
  audio.pause();
  audio.removeAttribute("src");
  audio.load();
}
async function viewDoc(v) {
  let d;
  try { d = await api("doc", { id: v.id }); } catch (e) { tell(e); return show({ name: "start" }); }
  if (S.view !== v) return;
  if (S.doc?.id !== d.id || !audio.src) {
    stopAudio();
    if (d.there) { audio.src = `/media?id=${d.id}`; audio.dataset.wav = ""; }
  }
  S.doc = d;
  D.editing = v.edit ?? false;
  drawDoc();
}
function plain() {
  const out = [];
  for (const s of S.doc.segments) (s.para || !out.length) ? out.push(s.text) : (out[out.length - 1] += " " + s.text);
  return out.join("\n\n");
}
async function saveDoc(change) {
  const d = await go("doc/save", { id: S.doc.id, ...change });
  if (d && S.doc?.id === d.id) S.doc = d;
  return d;
}
/** A button that opens a list under itself. */
function menu(name, text, items) {
  const box = h("div.menu");
  const close = (e) => { if (!e || !box.contains(e.target) || e.key === "Escape") { box.querySelector("div")?.remove(); btn.setAttribute("aria-expanded", "false"); removeEventListener("pointerdown", close); removeEventListener("keydown", esc); } };
  const esc = (e) => e.key === "Escape" && (close(e), btn.focus());
  const btn = h("button", { "aria-expanded": "false", onclick: () => {
    if (box.querySelector("div")) return close();
    btn.setAttribute("aria-expanded", "true");
    box.append(h("div", {}, items().map(([label, side, run]) => h("button", { onclick: () => { close(); run(); } }, h("span", {}, label), side && h("bdi.soft", { dir: "ltr" }, side)))));
    box.querySelector("div button")?.focus();
    addEventListener("pointerdown", close);
    addEventListener("keydown", esc);
  } }, icon(name), text);
  box.append(btn);
  return box;
}
const FORMATS = ["txt", "docx", "srt", "vtt", "txt-time", "md", "csv", "json"];
async function exportDoc(fmt) {
  if (!S.windowed) return location.assign(`/export?id=${S.doc.id}&fmt=${fmt}`);
  const r = await go("export", { ids: [S.doc.id], fmt });
  if (r?.saved) toast(t("exported", { p: "\u2068" + r.saved + "\u2069" }));
}
async function remove(id) {
  if (!(await go("doc/delete", { id }))) return;
  if (S.view.id === id) show({ name: "start" });
  toast(t("deleted"), t("undo"), async () => { if (await go("doc/restore", { id })) show({ name: "doc", id }); });
}

function drawDoc() {
  const d = S.doc;
  const count = d.segments.reduce((n, s) => n + s.words.length, 0);
  const when = new Date(d.created).toLocaleString(ui === "fa" ? "fa-IR" : undefined, { dateStyle: "medium", timeStyle: "short" });
  const title = h("input.title", { value: d.title, dir: "auto", "aria-label": t("title"), placeholder: t("untitled"), onchange: (e) => saveDoc({ title: e.target.value }), onkeydown: (e) => e.key === "Enter" && e.target.blur() });
  const body = h("div.text", { dir: d.rtl ? "rtl" : "ltr" });
  const find = h("div.find", { hidden: true });
  const page = h("div.page", {},
    d.open && h("p.note", {}, t("recovered")),
    d.sure !== null && d.sure < 0.6 && d.segments.length > 0 && h("p.note", {}, t("wrongLang")),
    !d.there && d.segments.length > 0 && d.audio && h("p.soft", {}, t("noAudio")), body);
  draw(
    h("div.head", {}, title,
      h("div.meta", {}, h("span", {}, when), h("span.num", {}, clock(d.duration)), h("span", {}, langName(d.lang)), d.sure !== null && d.sure > 0 && h("span", {}, t("sure", { n: num(Math.round(d.sure * 100)) })), h("span", {}, t("words", { n: num(count) })), d.edited && h("span", {}, t("edited"))),
      h("div.tools", {},
        h("button.primary", { onclick: () => navigator.clipboard.writeText(plain()).then(() => toast(t("copied")), tell) }, icon("copy"), t("copy")),
        menu("save", t("export"), () => FORMATS.map((f) => [t("f_" + f), "." + (f === "txt-time" ? "txt" : f), () => exportDoc(f)])),
        h("button", { "aria-pressed": String(D.editing), onclick: async () => {
          if (!D.editing) { D.editing = true; return drawDoc(); }
          document.activeElement?.blur();
          await saving;
          viewDoc(S.view); // the words' new times come from there
        } }, icon("edit"), t(D.editing ? "doneEdit" : "edit")),
        h("button", { onclick: () => openFind(find, body) }, icon("search"), t("find")),
        d.there && menu("again", t("again"), () => ["auto", ...usableLangs().map((l) => l.code)].map((c) => [c === "auto" ? t("auto") : langName(c), "", () => go("doc/again", { id: d.id, lang: c })])),
        h("span.grow"),
        S.windowed && d.there && h("button.quiet.icon", { title: t("showFile"), "aria-label": t("showFile"), onclick: () => go("open", { what: "file", id: d.id }) }, icon("file")),
        h("button.quiet.icon", { title: t("del"), "aria-label": t("del"), onclick: () => remove(d.id) }, icon("trash"))),
      find),
    page, d.there ? player() : "");
  D.words = []; D.spans = []; D.now = -1;
  if (!d.segments.length) body.append(h("p.soft", { dir: "auto" }, t("empty")));
  else if (D.editing) drawEdit(body);
  else drawWords(body);
}
function drawWords(body) {
  const d = S.doc;
  let p = null;
  for (const s of d.segments) {
    if (s.para || !p) {
      p = h("p", {}, h("time", {}, clock(s.start)));
      body.append(p);
    }
    for (const [text, a, b] of s.words) {
      const joined = text.startsWith(JOIN);
      if (!joined && p.children.length > 1) p.append(" ");
      const e = h(d.there ? "span.w.hear" : "span.w", {}, joined ? text.slice(1) : text);
      e.dataset.i = D.words.length;
      D.words.push([a, b]);
      D.spans.push(e);
      p.append(e);
    }
  }
  if (d.there) body.onclick = (e) => {
    const i = e.target.closest?.(".w")?.dataset.i;
    if (i === undefined || !getSelection().isCollapsed) return;
    audio.currentTime = D.words[i][0];
    audio.play().catch(() => {});
  };
}
function drawEdit(body) {
  const d = S.doc;
  const grid = h("div.edit");
  d.segments.forEach((s, i) => {
    const box = h("div", { contenteditable: "plaintext-only", role: "textbox", dir: "auto", "aria-label": clock(s.start), spellcheck: true }, s.text);
    box.onkeydown = (e) => {
      if (e.key === "Enter") { e.preventDefault(); const all = [...grid.querySelectorAll("[contenteditable]")]; (all[all.indexOf(box) + 1] ?? box).focus(); }
      if (e.key === "Escape") { box.textContent = d.segments[i].text; box.blur(); }
    };
    box.onblur = () => {
      const text = box.textContent.trim();
      if (text === d.segments[i].text) return;
      d.segments[i].text = text;
      saving = saving.then(() => api("doc/save", { id: d.id, segments: d.segments })).then((n) => { if (S.doc?.id === n.id) S.doc.edited = true; }).catch(tell);
    };
    grid.append(h("button.quiet.num", { title: t("play"), disabled: !d.there, onclick: () => { audio.currentTime = s.start; audio.play().catch(() => {}); } }, clock(s.start)), box);
  });
  body.append(grid);
  leave = () => document.activeElement?.blur();
}
let saving = Promise.resolve();

// ---- find and replace
const same = (s) => s.toLowerCase().replace(/[يى]/g, "ی").replace(/ك/g, "ک");
function openFind(box, body) {
  if (!box.hidden) { box.querySelector("input").focus(); return; }
  let hits = [], at = -1;
  const count = h("span.soft.num");
  const clear = () => { CSS.highlights?.delete("found"); CSS.highlights?.delete("found-now"); };
  const look = () => {
    hits = []; at = -1;
    const q = same(what.value.trim());
    if (q) for (const p of body.querySelectorAll("p, .edit div")) {
      const nodes = [], walk = document.createTreeWalker(p, NodeFilter.SHOW_TEXT, (n) => (n.parentNode.tagName === "TIME" ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT));
      let all = "";
      while (walk.nextNode()) { nodes.push([all.length, walk.currentNode]); all += walk.currentNode.data; }
      const spot = (i, end) => { const k = nodes.findLastIndex(([a]) => (end ? a < i : a <= i)); return [nodes[k][1], i - nodes[k][0]]; };
      const text = same(all);
      for (let i = text.indexOf(q); i >= 0; i = text.indexOf(q, i + q.length)) {
        const r = new Range();
        r.setStart(...spot(i, false)); r.setEnd(...spot(i + q.length, true));
        hits.push(r);
      }
    }
    if (CSS.highlights) CSS.highlights.set("found", new Highlight(...hits));
    step(1);
  };
  const step = (n) => {
    if (hits.length) {
      at = (at + n + hits.length) % hits.length;
      CSS.highlights?.set("found-now", new Highlight(hits[at]));
      hits[at].startContainer.parentElement.scrollIntoView({ block: "center" });
    } else CSS.highlights?.delete("found-now");
    count.textContent = what.value ? `${num(hits.length ? at + 1 : 0)} / ${num(hits.length)}` : "";
  };
  const what = h("input", { type: "search", placeholder: t("find"), "aria-label": t("find"), dir: "auto", oninput: look, onkeydown: (e) => { if (e.key === "Enter") step(e.shiftKey ? -1 : 1); if (e.key === "Escape") shut(); } });
  const by = h("input", { placeholder: t("replace"), "aria-label": t("replace"), dir: "auto" });
  const all = async () => {
    const q = same(what.value.trim());
    if (!q) return;
    let n = 0;
    const segments = S.doc.segments.map((s) => {
      let out = "", rest = s.text;
      for (let i; (i = same(rest).indexOf(q)) >= 0; n++) { out += rest.slice(0, i) + by.value; rest = rest.slice(i + q.length); }
      return { ...s, text: out + rest };
    });
    if (n && (await saveDoc({ segments }))) { shut(); drawDoc(); }
    toast(t("replaced", { n: num(n) }));
  };
  const shut = () => { clear(); box.hidden = true; box.replaceChildren(); };
  box.replaceChildren(what, count, h("button", { onclick: () => step(1) }, t("next")), by, h("button", { onclick: all }, t("replaceAll")), h("button.quiet.icon", { title: t("close"), "aria-label": t("close"), onclick: shut }, icon("x")));
  box.hidden = false;
  what.focus();
  const before = leave;
  leave = () => { clear(); before?.(); };
}

// ---- playing
let P = null;
function player() {
  P = {
    play: h("button.primary.icon", { onclick: () => (audio.paused ? audio.play().catch(() => {}) : audio.pause()) }),
    at: h("span.num"), all: h("span.num"),
    seek: h("input", { type: "range", id: "seek", min: 0, max: 1000, step: 1, value: 0, "aria-label": t("position"), dir: "ltr", oninput: () => (audio.currentTime = (P.seek.value / 1000) * length()) }),
  };
  const rates = [0.75, 1, 1.25, 1.5, 2];
  const bar = h("div.bar", { dir: "ltr" }, P.play, P.at, P.seek, P.all, select(String(audio.playbackRate), rates.map((r) => [String(r), num(r) + "×"]), (v) => (audio.playbackRate = audio.defaultPlaybackRate = +v), t("speed")));
  tick();
  return bar;
}
const length = () => (Number.isFinite(audio.duration) ? audio.duration : S.doc?.duration || 0);
function tick() {
  if (S.view.name !== "doc" || !P) return;
  const does = audio.paused ? "play" : "pause";
  if (P.does !== does) {
    P.does = does;
    P.play.replaceChildren(icon(does));
    P.play.setAttribute("aria-label", t(does));
  }
  P.at.textContent = clock(audio.currentTime);
  P.all.textContent = clock(length());
  if (document.activeElement !== P.seek || !audio.paused) P.seek.value = length() ? (audio.currentTime / length()) * 1000 : 0;
  // the word being said
  const s = audio.currentTime;
  let a = 0, b = D.words.length;
  while (a < b) { const m = (a + b) >> 1; D.words[m][0] <= s + 0.03 ? (a = m + 1) : (b = m); }
  const now = a > 0 && (!audio.paused || s > 0) && s < D.words[a - 1][1] + 0.6 ? a - 1 : -1;
  if (now !== D.now) {
    D.spans[D.now]?.classList.remove("now");
    D.now = now;
    const e = D.spans[now];
    if (e) {
      e.classList.add("now");
      const r = e.getBoundingClientRect(), box = e.closest(".page")?.getBoundingClientRect();
      if (!audio.paused && box && (r.bottom > box.bottom - 20 || r.top < box.top)) e.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  }
}
for (const e of ["play", "pause", "seeked", "loadedmetadata", "ended"]) audio.addEventListener(e, tick);
(function loop() { if (!audio.paused) tick(); requestAnimationFrame(loop); })();
audio.addEventListener("error", () => {
  // a format the page can't play: ask for it converted
  if (audio.dataset.wav || !S.doc?.there || !audio.src) return;
  audio.dataset.wav = "1";
  audio.src = `/media?id=${S.doc.id}&wav=1`;
});

// ---- languages
let packQuery = "";
function viewLangs() {
  const list = h("div.packs");
  const find = h("input", { type: "search", placeholder: t("findLang"), "aria-label": t("findLang"), value: packQuery, oninput: (e) => { packQuery = e.target.value; drawPacks(list); } });
  draw(h("div.page", {}, h("h1", {}, t("packsTitle")), usable().length ? h("p.soft", {}, t("packsSub")) : h("p.note", { style: "margin-top:12px" }, t("needPack")),
    h("div.row", { style: "margin-top:16px" }, find, S.windowed && h("button", { onclick: () => go("pack/import") }, icon("file"), t("importPack"))), list));
  $("main").dataset.packs = "";
  viewLangs.list = list;
  drawPacks(list);
}
function drawPacks(list) {
  const q = packQuery.trim().toLowerCase();
  const rank = (p) => (["built-in", "beside", "installed"].includes(p.state) ? 0 : ["fa", "en-ru-uk"].includes(p.id) ? 1 : 2);
  const names = (p) => p.langs.map((l) => langName(l.code)).join(ui === "fa" ? "، " : ", ");
  const own = (p) => p.langs.map((l) => l.own).filter((n) => !names(p).includes(n)).join(" · ");
  const row = (p) => h("div.pack", {},
    h("div", {}, h("b", {}, names(p)), " ", h("bdi.soft", {}, own(p)), h("br"), h("small.soft", {}, t("mb", { n: num(Math.round(p.size / 1e6)) }))),
    p.state === "loading" ? [h("progress", { max: 1, value: p.progress ?? 0 }), h("button", { onclick: () => go("pack/cancel", { id: p.id }) }, t("cancel"))]
      : p.state === "available" ? h("button" + (rank(p) === 1 ? ".primary" : ""), { onclick: () => go("pack/download", { id: p.id }) }, icon("save"), t("download"))
      : [h("span.is", {}, icon("check"), t({ "built-in": "builtIn", beside: "beside", installed: "installed" }[p.state])), p.state === "installed" && h("button.quiet.icon", { title: t("remove"), "aria-label": t("remove"), onclick: () => go("pack/delete", { id: p.id }) }, icon("trash"))]);
  const hit = (p) => !q || p.langs.some((l) => `${l.en} ${l.own} ${l.code} ${langName(l.code)}`.toLowerCase().includes(q));
  list.replaceChildren(...S.packs.filter(hit).sort((a, b) => rank(a) - rank(b) || names(a).localeCompare(names(b), ui)).map(row));
}

// ---- settings
function viewSettings() {
  const s = S.settings;
  const again = (c) => set(c).then(() => { look(); drawDocs(); drawJobs(); viewSettings(); });
  const check = (key, label, hint) => h("label.check", {}, h("input", { type: "checkbox", checked: s[key], onchange: (e) => set({ [key]: e.target.checked }) }), h("span", {}, label, hint && h("small", {}, h("br"), hint)));
  const field = (label, control, hint) => h("label.field", {}, h("span", {}, label), control, hint && h("small", {}, hint));
  const group = (label, control) => h("div.field", {}, h("span", {}, label), control);
  const words = h("textarea", { dir: "auto", onchange: (e) => set({ words: e.target.value.split(/[\n,،]/).map((w) => w.trim()).filter(Boolean) }) });
  words.value = s.words.join("\n");
  const key = h("input", { value: s.hotkey, dir: "ltr", onkeydown: (e) => {
    if (e.key === "Tab") return;
    e.preventDefault();
    const k = e.code.startsWith("Key") ? e.code.slice(3) : e.code.startsWith("Digit") ? e.code.slice(5) : /^F\d+$/.test(e.code) || e.code === "Space" ? e.code : "";
    const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win"].filter(Boolean);
    if (k && (mods.some((m) => m !== "Shift") || /^F\d+$/.test(k))) { key.value = [...mods, k].join("+"); set({ hotkey: key.value }); }
  } });
  const page = $("main").querySelector(".page"), top = S.view.drawn ? page?.scrollTop : 0;
  S.view.drawn = true;
  draw(h("div.page", {}, h("h1", {}, t("settings")),
    h("section.sect", {}, h("h2", {}, t("sLook")),
      h("div.choices", {},
        field(t("sUi"), select(s.ui, [["", t("asWindows")], ["en", "English"], ["fa", "فارسی"]], (v) => again({ ui: v }))),
        group(t("sTheme"), seg(s.theme, [["system", t("asWindows")], ["light", t("light")], ["dark", t("dark")]], (v) => again({ theme: v }), t("sTheme"))),
        field(t("sFont"), select(String(s.font), [14, 16, 17, 19, 22, 26].map((n) => [String(n), num(n)]), (v) => again({ font: +v })))),
      S.windowed && check("on_top", t("sTop"))),
    h("section.sect", {}, h("h2", {}, t("sRec")),
      h("div.choices", {},
        field(t("spoken"), langSelect()),
        group(t("sBeam"), seg(s.beam <= 1 ? 1 : s.beam <= 4 ? 4 : 8, [[1, t("fast")], [4, t("balanced")], [8, t("careful")]], (v) => set({ beam: v }), t("sBeam"))),
        field(t("sThreads"), select(String(s.threads), [["0", t("autoN", { n: num(S.threads) })], ...Array.from({ length: S.cores }, (_, i) => [String(i + 1), num(i + 1)])], (v) => set({ threads: +v })))),
      check("paragraphs", t("sPara")),
      field(t("sWords"), words, t("sWordsHint"))),
    h("section.sect", {}, h("h2", {}, t("sLive")),
      check("refine", t("sRefine"), t("sRefineHint")), check("keep_audio", t("sKeep")),
      S.hotkeys && [check("hotkey_on", t("sKey")), h("div.choices", {}, field(t("sKeyName"), key, t("sKeyHint"))), check("type_text", t("sType"), t("sTypeHint"))]),
    h("section.sect", {}, h("h2", {}, t("sFiles")),
      S.windowed && group(t("sAuto"), h("div.row", {}, FORMATS.filter((f) => f !== "txt-time").map((f) => h("label.check", { style: "margin-inline-end:14px" }, h("input", { type: "checkbox", checked: s.auto_export.includes(f), onchange: (e) => set({ auto_export: e.target.checked ? [...s.auto_export, f] : s.auto_export.filter((x) => x !== f) }) }), h("bdi", { dir: "ltr" }, "." + f))))),
      h("p", {}, t("sData"), " ", h("span.path.soft", {}, S.data)),
      h("div.row", {}, h("button", { onclick: () => go("open", { what: "data" }) }, icon("file"), t("openFolder")), !S.windowed && h("button", { onclick: () => go("quit") }, t("quit")))),
    h("section.sect", {}, h("h2", {}, t("about")), h("p.soft", {}, t("aboutText", { v: S.version })))));
  $("main").querySelector(".page").scrollTop = top ?? 0;
}

// ---------------------------------------------------------------- news from the program
const on = {
  live(v) {
    const was = S.live;
    if (v.state === "stopped") {
      S.live = null;
      if (v.error) toast(t(v.error));
      else if (!v.doc) toast(t("noSpeech"));
      if (S.view.name === "live") show(v.doc ? { name: "doc", id: v.doc } : { name: "start" });
      $("nav-record").querySelector("span").textContent = t("record");
      return;
    }
    S.live = v;
    if (!was) {
      if (v.state === "starting") Object.assign(live, { segs: [], open: "", tail: "", t: 0, levels: [] });
      $("nav-record").querySelector("span").textContent = t("listening");
      show({ name: "live" });
    } else drawLiveState();
  },
  level(v) { live.t = v.t; live.levels.push(v.v); if (live.levels.length > 600) live.levels.splice(0, 200); drawLevel(); },
  commit(v) { live.segs.splice(v.from, Infinity, ...v.segments); live.open = live.tail = ""; drawSaid(); },
  partial(v) { live.open = v.open; live.tail = v.tail; drawSaid(); },
  jobs(v) {
    // one file alone opens when it is ready
    const fresh = v.filter((j) => j.state === "done" && !j.refine && S.jobs.some((o) => o.id === j.id && o.state !== "done"));
    S.jobs = v;
    drawJobs();
    if (fresh.length === 1 && v.filter((j) => !j.refine).length === 1 && ["start", "doc"].includes(S.view.name) && !D.editing) show({ name: "doc", id: fresh[0].doc });
  },
  doc(v) { if (S.view.name === "doc" && S.view.id === v.id && !D.editing) viewDoc(S.view); },
  docs: loadDocs,
  packs(v) {
    const had = usable().length;
    setPacks(v);
    if (S.view.name === "langs" || (S.view.name === "start" && !had)) (!had && usable().length ? show(S.view) : drawPacks(viewLangs.list));
  },
  problem(v) { toast(t(v.text)); },
  drag(v) { $("drop").hidden = !v; },
  "hotkey-taken"(k) { toast(t("keyTaken", { k })); },
};
// A click is lost when its button is drawn anew between press and release, so news waits until the button is up.
// Not for long: a press on a scroll bar has no release.
let down = 0; // since when, 0: up
addEventListener("pointerdown", () => { down = performance.now(); }, true);
// the click itself comes right after the release
for (const e of ["pointerup", "pointercancel"]) addEventListener(e, () => setTimeout(() => { down = 0; }), true);
async function follow(next) {
  for (let bad = 0; ; ) {
    try {
      const r = await fetch("/api/events?since=" + next);
      if (!r.ok) throw 0;
      const v = await r.json();
      next = v.next;
      bad = 0;
      while (down && performance.now() - down < 1000) await new Promise((r) => setTimeout(r, 15));
      for (const [k, x] of v.events) try { on[k]?.(x); } catch (e) { console.error(k, e); }
    } catch {
      if (++bad > 4) return document.body.replaceChildren(h("div", { style: "grid-column:1/-1;place-self:center;text-align:center" }, h("h1", {}, t("gone")), h("p.soft", {}, t("goneSub"))));
      await new Promise((r) => setTimeout(r, 700));
    }
  }
}

// ---------------------------------------------------------------- start
$("nav-record").onclick = () => show({ name: S.live ? "live" : "start" });
$("nav-files").onclick = openFiles;
$("nav-langs").onclick = () => show({ name: "langs" });
$("nav-settings").onclick = () => show({ name: "settings" });
let typing;
$("search").oninput = (e) => { S.query = e.target.value; clearTimeout(typing); typing = setTimeout(loadDocs, 150); };
$("file").onchange = (e) => { upload([...e.target.files]); e.target.value = ""; };
addEventListener("dragover", (e) => { e.preventDefault(); if (e.dataTransfer?.types.includes("Files")) $("drop").hidden = false; });
addEventListener("dragleave", (e) => { if (!e.relatedTarget) $("drop").hidden = true; });
addEventListener("drop", (e) => { e.preventDefault(); $("drop").hidden = true; if (e.dataTransfer?.files.length) upload([...e.dataTransfer.files]); });
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", look);
addEventListener("keydown", (e) => {
  const busy = e.target.closest?.("input, textarea, select, button, [contenteditable]");
  if (e.ctrlKey && e.code === "KeyO") { e.preventDefault(); openFiles(); }
  else if (e.ctrlKey && e.code === "KeyF") {
    e.preventDefault();
    if (S.view.name === "doc") [...document.querySelectorAll(".tools button")].find((b) => b.textContent === t("find"))?.click();
    else $("search").focus();
  } else if (S.view.name === "doc" && S.doc?.there && !busy) {
    if (e.code === "Space") { e.preventDefault(); audio.paused ? audio.play().catch(() => {}) : audio.pause(); }
    if (e.code === "ArrowLeft") audio.currentTime -= 5;
    if (e.code === "ArrowRight") audio.currentTime += 5;
  }
});
(async () => {
  const s = await api("state");
  Object.assign(S, { settings: s.settings, jobs: s.jobs, docs: s.docs, live: s.live, windowed: s.windowed, version: s.version, data: s.data, threads: s.threads, cores: s.cores, hotkeys: s.hotkeys });
  setPacks(s.packs);
  look();
  drawJobs();
  show({ name: S.live ? "live" : "start" });
  follow(s.next);
})().catch((e) => { document.body.textContent = e.message; });
