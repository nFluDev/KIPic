// KIPic sitesi: çok dil (i18n/, kalanı Google Çeviri), son sürümün indirme bağlantıları (GitHub API), hero'daki canlı örnek, deneme durumu.
// Betikler bilerek modül değil: Google Çeviri'nin aracı sayfası modülleri CORS yüzünden yükleyemiyor.
// i18n/en.js ve status.js bundan önce yüklenir; öbür diller istenince eklenir.
(async () => {
const en = window.I18N.en;
const loadLang = (code) => new Promise((resolve, reject) => {
  if (window.I18N[code]) return resolve(window.I18N[code]);
  const script = Object.assign(document.createElement("script"), { src: `/i18n/${code}.js` });
  script.onload = () => resolve(window.I18N[code]);
  script.onerror = () => { script.remove(); reject(new Error(code)); };
  document.head.append(script);
});

const REPO = "nFluDev/KIPic";

// İstem örnekleri: hero'da yazılan ve dil bölümünde listelenen.
const PROMPTS = [
  { lang: "tr", text: "kırmızı çatıda kahve içen gülen bir kedi", scene: "cat" },
  { lang: "ja", text: "夕焼けの波に乗る紙の舟", scene: "boat" },
  { lang: "de", text: "eine lachende Katze trinkt Kaffee auf einem roten Dach", scene: "cat" },
  { lang: "es", text: "un barco de papel sobre una ola al atardecer", scene: "boat" },
  { lang: "ar", text: "قطة تضحك وتشرب القهوة على سطح أحمر", scene: "cat" },
  { lang: "ru", text: "бумажный кораблик на волне на закате", scene: "boat" },
  { lang: "zh", text: "在红色屋顶上喝咖啡的笑猫", scene: "cat" },
  { lang: "en", text: "a paper boat riding a wave at sunset", scene: "boat" },
];

// ---- Dil ----
// Elle çevrilen diller (i18n/<kod>.js), kendi adlarıyla. Yeni dil: dosyasını ekle, buraya yaz.
const LANGS = {
  en: "English", de: "Deutsch", es: "Español", fr: "Français", id: "Bahasa Indonesia", it: "Italiano",
  nl: "Nederlands", pl: "Polski", pt: "Português", sv: "Svenska", vi: "Tiếng Việt", tr: "Türkçe",
  ru: "Русский", uk: "Українська", he: "עברית", ar: "العربية", fa: "فارسی", hi: "हिन्दी",
  ko: "한국어", ja: "日本語", "zh-Hans": "简体中文", "zh-Hant": "繁體中文",
};
const RTL = new Set(["ar", "he", "fa"]);
// Kalan diller Google Çeviri'nin aracı sayfasında açılır; siteye Google betiği girmez, ancak ziyaretçi seçerse gidilir.
const GOOGLE = "af am az be bg bn bs ca cs cy da el et eu fi ga gl gu hr hu hy is ka kk km kn ky lo lt lv mk ml mn mr ms mt my ne no pa ps ro si sk sl so sq sr sw ta te tg th tk tl ug ur uz yi zu".split(" ");
const SITE = "https://kipic.gamehost.dev/";
// Google'ın aracı sayfasındayken metin İngilizce kalmalı ki ondan çevrilsin.
const proxied = location.hostname.endsWith(".translate.goog");

const match = (tag) => {
  const [base, ...rest] = tag.toLowerCase().split("-");
  if (base === "zh") return rest.some((p) => ["hant", "tw", "hk", "mo"].includes(p)) ? "zh-Hant" : "zh-Hans";
  const code = { iw: "he", in: "id", nb: "no", nn: "no", fil: "tl" }[base] ?? base;
  return LANGS[code] ? code : null;
};
const browser = navigator.languages?.length ? navigator.languages : [navigator.language || "en"];
const asked = new URLSearchParams(location.search).get("lang");
let saved = localStorage.getItem("lang");
if (saved === "zh") saved = "zh-Hans";
// Sıra: ?lang= bağlantısı, ziyaretçinin seçimi, tarayıcı dilleri, İngilizce.
const pick = () => [asked, saved].find((l) => LANGS[l]) ?? browser.map(match).find(Boolean) ?? "en";

let lang = "en";
let dict = en;
const t = (k) => dict[k] ?? en[k];

let latest = 0;
async function setLang(code) {
  const turn = ++latest;
  let next = en;
  if (code !== "en") {
    try { next = await loadLang(code); } catch { code = "en"; }
  }
  if (turn !== latest) return; // Bu arada başka dil seçildi.
  lang = code;
  dict = next;
  translate();
}

function translate() {
  document.documentElement.lang = lang;
  document.documentElement.dir = RTL.has(lang) ? "rtl" : "ltr";
  document.title = t("title");
  document.querySelector('meta[name="description"]').content = t("lede");
  for (const el of document.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
  for (const el of document.querySelectorAll("[data-i18n-aria]")) el.setAttribute("aria-label", t(el.dataset.i18nAria));
  prompt.dataset.placeholder = t("placeholder");
  select.value = lang;
  drawDownloads();
  drawStatus();
}

const googleUrl = (to) => `https://translate.google.com/translate?sl=en&tl=${to}&u=${encodeURIComponent(SITE)}`;
const nameOf = (code) => {
  try {
    const name = new Intl.DisplayNames([code], { type: "language" }).of(code);
    return name && name !== code ? name.charAt(0).toLocaleUpperCase(code) + name.slice(1) : new Intl.DisplayNames(["en"], { type: "language" }).of(code);
  } catch { return code; }
};

const select = document.getElementById("lang");
const option = (value, label, code) => Object.assign(document.createElement("option"), { value, textContent: label, lang: code });
const own = document.createElement("optgroup");
own.label = "KIPic";
own.append(...Object.entries(LANGS).map(([code, name]) => option(code, name, code)));
const more = document.createElement("optgroup");
more.label = "Google Translate";
more.append(...GOOGLE.map((code) => [code, nameOf(code)]).sort((a, b) => a[1].localeCompare(b[1])).map(([code, name]) => option(`g:${code}`, name, code)));
select.append(own, more);
select.addEventListener("change", () => {
  const v = select.value;
  if (v.startsWith("g:")) {
    select.value = lang;
    location.href = googleUrl(v.slice(2));
    return;
  }
  localStorage.setItem("lang", v);
  if (proxied) { location.href = `${SITE}?lang=${v}`; return; }
  document.getElementById("offer").hidden = true;
  if (asked) history.replaceState(null, "", location.pathname + location.hash);
  void setLang(v);
});
// Geri tuşuyla dönünce seçici sayfanın dilini göstersin.
addEventListener("pageshow", () => { select.value = lang; });

// Tarayıcının ilk dili elle çevrilmemişse Google Çeviri önerilir (kendiliğinden gidilmez).
function offerGoogle() {
  const [base] = browser[0].toLowerCase().split("-");
  if (proxied || match(browser[0]) || LANGS[asked] || LANGS[saved] || localStorage.getItem("noOffer")) return;
  const code = { nb: "no", nn: "no", fil: "tl" }[base] ?? base;
  if (!GOOGLE.includes(code)) return;
  const box = document.getElementById("offer");
  box.querySelector("p").textContent = en.offer.replace("{lang}", nameOf(code));
  const link = box.querySelector("a");
  link.textContent = en.offerGo;
  link.href = googleUrl(code);
  const close = box.querySelector("button");
  close.setAttribute("aria-label", en.dismiss);
  close.addEventListener("click", () => { localStorage.setItem("noOffer", "1"); box.hidden = true; });
  box.hidden = false;
}

// ---- Deneme durumu ----
const MARKS = {
  ok: '<svg viewBox="0 0 24 24"><path d="m5 12.5 4.5 4.5L19 7.5"/></svg>',
  bad: '<svg viewBox="0 0 24 24"><path d="M7 7l10 10M17 7 7 17"/></svg>',
  none: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="6"/></svg>',
};
function mark(state) {
  const span = document.createElement("span");
  span.className = `mark ${state}`;
  span.innerHTML = MARKS[state];
  span.title = t(state);
  span.append(Object.assign(document.createElement("span"), { className: "sr", textContent: t(state) }));
  return span;
}
function drawStatus() {
  const date = new Intl.DateTimeFormat(lang, { dateStyle: "long" }).format(new Date(`${CHECKED.date}T12:00:00`));
  document.getElementById("st-intro").textContent = t("stIntro").replace("{v}", CHECKED.version).replace("{d}", date);
  document.getElementById("legend").replaceChildren(...["ok", "bad", "none"].map((st) => {
    const li = document.createElement("li");
    li.append(mark(st), Object.assign(document.createElement("span"), { textContent: t(st) }));
    li.querySelector(".mark .sr").remove();
    return li;
  }));
  const body = document.querySelector("#st-table tbody");
  body.replaceChildren(...ROWS.map(([key, intel, arm, win, note]) => {
    const tr = document.createElement("tr");
    const th = document.createElement("th");
    th.scope = "row";
    th.append(Object.assign(document.createElement("span"), { textContent: t(key) }));
    if (note) th.append(Object.assign(document.createElement("small"), { textContent: t(note) }));
    tr.append(th);
    for (const st of [intel, arm, win]) {
      const td = document.createElement("td");
      td.append(mark(st));
      tr.append(td);
    }
    return tr;
  }));
}
// ---- Örnek istemler ----
const samples = document.getElementById("samples");
for (const p of PROMPTS) {
  const li = document.createElement("li");
  const code = Object.assign(document.createElement("b"), { textContent: p.lang });
  const span = Object.assign(document.createElement("span"), { textContent: p.text, lang: p.lang });
  span.dir = "auto";
  li.append(code, span);
  samples.append(li);
}

// ---- İndirme ----
const isWindows = /Windows/i.test(navigator.userAgent);
let release = null; // { version, arm, intel, windows }
let arch = null; // "arm" | "x86" | null (Safari söylemez)

async function loadRelease() {
  try {
    const r = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (!r.ok) return;
    const data = await r.json();
    const find = (re) => data.assets?.find((a) => re.test(a.name))?.browser_download_url ?? null;
    release = { version: String(data.tag_name ?? "").replace(/^v/, ""), arm: find(/_aarch64\.dmg$/), intel: find(/_x64\.dmg$/), windows: find(/-setup\.exe$/) };
    drawDownloads();
  } catch { /* Bağlantılar sürümler sayfasına gider. */ }
}

async function loadArch() {
  try {
    const v = await navigator.userAgentData?.getHighEntropyValues?.(["architecture"]);
    if (v?.architecture) { arch = v.architecture; drawDownloads(); }
  } catch { /* yok */ }
}

const main = document.getElementById("dl-main");
const alt = document.getElementById("dl-alt");
const fine = document.getElementById("fine");
const fallback = `https://github.com/${REPO}/releases/latest`;

function setButton(a, label, note, href, disabled = false) {
  a.replaceChildren(Object.assign(document.createElement("span"), { textContent: label }));
  if (note) a.append(Object.assign(document.createElement("small"), { textContent: note }));
  a.href = href || fallback;
  a.hidden = false;
  if (disabled) a.setAttribute("aria-disabled", "true"); else a.removeAttribute("aria-disabled");
}

function drawDownloads() {
  const v = release?.version ?? "";
  const note = (chip) => [chip, v].filter(Boolean).join(" ");
  if (isWindows) {
    if (release?.windows) setButton(main, t("windows"), v, release.windows);
    else setButton(main, t("windowsSoon"), "", fallback, true);
    setButton(alt, t("macApple"), v, release?.arm);
  } else if (arch === "x86") {
    setButton(main, t("macArm"), note("Intel"), release?.intel);
    setButton(alt, t("macApple"), v, release?.arm);
  } else {
    setButton(main, t("macArm"), note(t("macArmNote")), release?.arm);
    setButton(alt, t("macIntel"), v, release?.intel);
  }
  fine.textContent = t("fine");
}

// Kısayol tuşları Windows'ta Win + Shift + P.
if (isWindows) {
  document.getElementById("keys").innerHTML = "<kbd>Win</kbd><kbd>Shift</kbd><kbd>P</kbd>";
}

// ---- Canlı örnek ----
const stage = document.querySelector(".stage");
const panel = document.getElementById("panel");
const prompt = document.getElementById("prompt");
const shots = [...document.querySelectorAll("#shots .shot")];
const pointer = document.getElementById("pointer");
const chatBody = document.getElementById("chat-body");
const go = panel.querySelector(".go");

const PALETTES = {
  cat: [
    { sky1: "#1d2b5c", sky2: "#5b4a8f", moon: "#ffe7a3", roof: "#d2413a", roof2: "#a92f2c", cat: "#f2a03d", cup: "#ffffff", steam: "#ffe7a3" },
    { sky1: "#ff9a5c", sky2: "#ffd38a", moon: "#fff4d6", roof: "#b93a3a", roof2: "#8e2a2e", cat: "#3b3b46", cup: "#7fd1c4", steam: "#ffffff" },
  ],
  boat: [
    { sky1: "#ff7a59", sky2: "#ffc46b", sun: "#fff0c2", sea1: "#2f5fa8", sea2: "#1c3b73", boat: "#ffffff", boat2: "#dfe6f2" },
    { sky1: "#4b2f7a", sky2: "#e0628a", sun: "#ffd2a1", sea1: "#16486e", sea2: "#0d2d48", boat: "#ffe08a", boat2: "#f2c25a" },
  ],
};

function scene(kind, i) {
  const p = PALETTES[kind][i];
  if (kind === "cat") {
    return `<svg viewBox="0 0 200 200" aria-hidden="true"><defs><linearGradient id="s${kind}${i}" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${p.sky1}"/><stop offset="1" stop-color="${p.sky2}"/></linearGradient></defs>
      <rect width="200" height="200" fill="url(#s${kind}${i})"/><circle cx="${i ? 52 : 150}" cy="48" r="22" fill="${p.moon}"/>
      <path d="M-10 200 L-10 150 L100 112 L210 150 L210 200Z" fill="${p.roof}"/><path d="M-10 150 L100 112 L210 150" fill="none" stroke="${p.roof2}" stroke-width="6"/>
      ${[0, 1, 2, 3].map((n) => `<path d="M${-10 + n * 60} ${172 + 0} q30 -12 60 0" fill="none" stroke="${p.roof2}" stroke-width="3" opacity=".6"/>`).join("")}
      <ellipse cx="96" cy="128" rx="28" ry="22" fill="${p.cat}"/><circle cx="96" cy="96" r="20" fill="${p.cat}"/>
      <path d="M80 84 L84 66 L93 80Z M112 84 L108 66 L99 80Z" fill="${p.cat}"/>
      <path d="M88 94 q2 -3 4 0 M100 94 q2 -3 4 0" stroke="#2a1d10" stroke-width="2.2" fill="none" stroke-linecap="round"/>
      <path d="M89 102 q7 7 14 0" stroke="#2a1d10" stroke-width="2.2" fill="#2a1d10" stroke-linecap="round"/>
      <path d="M122 138 q18 4 16 -14" stroke="${p.cat}" stroke-width="7" fill="none" stroke-linecap="round"/>
      <rect x="112" y="116" width="18" height="16" rx="3" fill="${p.cup}"/><path d="M130 120 q7 0 7 5 t-7 5" stroke="${p.cup}" stroke-width="3" fill="none"/>
      <path d="M117 110 q-4 -6 0 -12 M124 110 q-4 -6 0 -12" stroke="${p.steam}" stroke-width="2.4" fill="none" stroke-linecap="round" opacity=".85"/></svg>`;
  }
  return `<svg viewBox="0 0 200 200" aria-hidden="true"><defs><linearGradient id="s${kind}${i}" x1="0" y1="0" x2="0" y2="1"><stop stop-color="${p.sky1}"/><stop offset="1" stop-color="${p.sky2}"/></linearGradient></defs>
    <rect width="200" height="200" fill="url(#s${kind}${i})"/><circle cx="${i ? 60 : 130}" cy="104" r="34" fill="${p.sun}"/>
    <path d="M0 118 Q25 104 50 118 T100 118 T150 118 T200 118 V200 H0Z" fill="${p.sea1}"/>
    <path d="M70 120 L130 120 L118 138 L82 138Z" fill="${p.boat2}"/><path d="M100 78 L100 120 L74 120Z" fill="${p.boat}"/><path d="M100 84 L100 120 L124 120Z" fill="${p.boat2}"/>
    <path d="M0 140 Q25 126 50 140 T100 140 T150 140 T200 140 V200 H0Z" fill="${p.sea2}"/>
    <path d="M10 160 q12 -6 24 0 M120 170 q12 -6 24 0 M60 184 q12 -6 24 0" stroke="${p.sun}" stroke-width="2" fill="none" opacity=".5" stroke-linecap="round"/></svg>`;
}

const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let visible = true;
new IntersectionObserver(([e]) => { visible = e.isIntersecting; }).observe(stage);
const ready = async () => { while (!visible || document.hidden) await wait(400); };

const initialChat = chatBody.innerHTML;
function pointAt(el, dx = 0.5, dy = 0.55) {
  const s = stage.getBoundingClientRect();
  const r = el.getBoundingClientRect();
  pointer.style.translate = `${r.left - s.left + r.width * dx}px ${r.top - s.top + r.height * dy}px`;
}
async function press() {
  pointer.classList.add("press");
  await wait(140);
  pointer.classList.remove("press");
}

async function round(item) {
  // Başlangıç: sohbet sıfır, panel açılır.
  chatBody.innerHTML = initialChat;
  translateChat();
  shots.forEach((s) => { s.className = "shot"; s.innerHTML = ""; });
  prompt.textContent = "";
  prompt.lang = item.lang;
  prompt.dir = RTL.has(item.lang) ? "rtl" : "ltr";
  panel.classList.remove("grown");
  pointer.style.opacity = "0";
  await wait(500);
  panel.classList.remove("away");
  await wait(450);
  // Yazı.
  prompt.classList.add("typing");
  for (const ch of [...item.text]) {
    prompt.textContent += ch;
    await wait(/^(ja|zh|ko)/.test(item.lang) ? 110 : 42);
  }
  prompt.classList.remove("typing");
  await wait(250);
  // Üret.
  pointAt(go);
  pointer.style.opacity = "1";
  await wait(700);
  await press();
  panel.classList.add("grown");
  shots.forEach((s) => s.classList.add("pending"));
  await wait(1300);
  shots.forEach((s, i) => { s.classList.remove("pending"); s.classList.add("ready"); s.innerHTML = scene(item.scene, i); });
  await wait(1100);
  // Tıkla: yapıştır.
  const chosen = shots[item.lang.charCodeAt(0) % 2];
  pointAt(chosen);
  await wait(800);
  await press();
  chosen.classList.add("chosen");
  await wait(220);
  panel.classList.add("away");
  pointer.style.opacity = "0";
  await wait(260);
  const photo = document.createElement("div");
  photo.className = "photo";
  photo.innerHTML = chosen.innerHTML.replaceAll(`id="s`, `id="p`).replaceAll(`url(#s`, `url(#p`);
  chatBody.append(photo);
  await wait(2600);
}
function translateChat() {
  for (const el of chatBody.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
}

async function loop() {
  // Sayfanın dilindeki örnekle başla; hazır örneği olmayan dil kendi "sample" cümlesini yazar.
  const known = PROMPTS.findIndex((p) => p.lang === (lang === "zh-Hans" ? "zh" : lang));
  const first = known >= 0 ? PROMPTS[known] : { lang, text: t("sample") ?? PROMPTS.at(-1).text, scene: "cat" };
  if (reduced) {
    prompt.textContent = first.text;
    panel.classList.add("grown");
    shots.forEach((s, i) => { s.classList.add("ready"); s.innerHTML = scene(first.scene, i); });
    return;
  }
  await ready();
  await round(first);
  for (let i = known + 1; ; i++) {
    await ready();
    await round(PROMPTS[i % PROMPTS.length]);
  }
}

await setLang(proxied ? "en" : pick());
offerGoogle();
void loadRelease();
void loadArch();
void loop();
})();
