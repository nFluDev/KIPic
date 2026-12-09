import "@fontsource-variable/bricolage-grotesque";
import "./styles.css";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { clockTime, codes, duration, gigabytes, match, nameOf, percent as percentOf, setLang, t, translatePage } from "./i18n";

type Settings = {
  theme: "auto" | "light" | "dark";
  count: number;
  shortcut: string;
  resolution: number;
  keep: number;
  enrich: boolean;
  closeOnBlur: boolean;
  tray: boolean;
  order: string[];
  /** Arayüz dili; boşsa sistem dili. */
  ui: string;
  onboarded: boolean;
  login: boolean;
  /** Başka çevirmen yoksa anahtarsız MyMemory. */
  freeTranslate: boolean;
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const panel = $("panel");
const form = $<HTMLFormElement>("form");
const text = $<HTMLTextAreaElement>("text");
const stage = $("stage");
const grid = $("grid");
const toast = $("toast");
const dev = $<HTMLFormElement>("dev");
const prefs = $<HTMLFormElement>("prefs");
const gear = $<HTMLButtonElement>("gear");
const welcome = $<HTMLFormElement>("welcome");
const go = form.querySelector<HTMLButtonElement>(".go")!;
const WIDTH = 520;
const TEXT_MAX = 136; // altı satır; sonrası kayar

// Tarayıcıda önizlerken Rust yok; ayarlar localStorage'da tutulur.
const defaults: Settings = {
  theme: "auto", count: 1, shortcut: "Super+Shift+P", resolution: 512,
  keep: 5, enrich: true, closeOnBlur: false, tray: true,
  order: ["gemini", "openai", "huggingface", "cloudflare", "local"],
  ui: "", onboarded: false, login: false, freeTranslate: true,
};
const settings: Settings = isTauri()
  ? await invoke<Settings>("get_settings")
  : { ...defaults, ...JSON.parse(localStorage.getItem("settings") ?? "{}") };

// Dil seçilmemişse sistemin desteklenen ilk dili, o da yoksa İngilizce.
// Önizlemede `?lang=ar` ile dil denenir.
const systemLang = isTauri() ? await invoke<string>("system_language") : match(navigator.languages);
const previewLang = new URLSearchParams(location.search).get("lang");
if (previewLang && !isTauri()) settings.ui = previewLang;
const uiLang = () => (codes.includes(settings.ui) ? settings.ui : systemLang);
setLang(uiLang());

async function save() {
  if (!isTauri()) {
    localStorage.setItem("settings", JSON.stringify(settings));
    return true;
  }
  try {
    await invoke("save_settings", { settings });
    return true;
  } catch (e) {
    say(t("prefs.saveFailed", { error: String(e) }), 3200);
    return false;
  }
}

let toastTimer = 0;
function hush() {
  clearTimeout(toastTimer);
  toast.classList.remove("on");
}
function say(message: string, ms = 1800) {
  // Görsel yokken bildirim tek satırın üstünde görünür; panel büyümez.
  toast.classList.toggle("solo", !shown || sheet !== null);
  toast.textContent = message;
  toast.classList.add("on");
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(hush, ms);
}

// Büyüyen panel ekranın altından taşarsa yukarı kayar; küçülünce yerine döner.
let homeY: number | null = null;
async function keepOnScreen(height: number) {
  const win = getCurrentWindow();
  const [pos, monitor] = await Promise.all([win.outerPosition(), currentMonitor()]);
  if (!monitor) return;
  const { position: top, size } = monitor.workArea;
  const tall = height * monitor.scaleFactor;
  const bottom = top.y + size.height;
  const y = homeY ?? pos.y;
  const wanted = Math.max(top.y, Math.min(y, bottom - tall));
  if (wanted !== pos.y) await win.setPosition(new PhysicalPosition(pos.x, wanted));
  homeY = wanted === y ? null : y;
}

// Pencere panel kadardır: büyürken önce pencere, küçülürken önce panel değişir.
let shrinkTimer = 0;
let windowHeight = 0;
function fit(stageHeight: number, instant = false) {
  const height = form.offsetHeight + stageHeight;
  stage.style.height = `${stageHeight}px`;
  if (!isTauri()) return;
  clearTimeout(shrinkTimer);
  const resize = () => {
    windowHeight = height;
    const win = getCurrentWindow();
    void win.setSize(new LogicalSize(WIDTH, height)).then(() => keepOnScreen(height));
  };
  if (instant || height > windowHeight) resize();
  else shrinkTimer = window.setTimeout(resize, 450);
}

// Kareler boş hücre bırakmaz: 1 tam, 2 ve 3 tek sıra, 4 iki sıra.
const stageHeightFor = (n: number) => Math.round(n === 2 ? WIDTH / 2 : n === 3 ? WIDTH / 3 : WIDTH);
let shown = 0;
// Görsellerin yerinde açılan sayfa: ayarlar ya da geliştirici seçenekleri.
let sheet: HTMLFormElement | null = null;
const stageHeight = () => (sheet ? sheet.offsetHeight : shown ? stageHeightFor(shown) : 0);

// Metin kutusu aşağı doğru uzar; düğmeler ve logo yukarıda kalır.
function autosize(instant = false) {
  text.style.height = "auto";
  const full = text.scrollHeight;
  text.style.height = `${Math.min(full, TEXT_MAX)}px`;
  text.style.overflowY = full > TEXT_MAX ? "auto" : "hidden";
  if (full <= TEXT_MAX) text.scrollTop = 0;
  fit(stageHeight(), instant);
}

function setShown(n: number) {
  shown = n;
  if (n) grid.dataset.count = String(n);
  fit(stageHeight());
}

const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
const wait = (ms: number) => new Promise((ok) => setTimeout(ok, still() ? 0 : ms));

// İlk açılış sayfası nasıl kapanırsa kapansın bir daha kendiliğinden açılmaz.
function leaveWelcome() {
  panel.classList.remove("welcoming");
  if (settings.onboarded) return;
  settings.onboarded = true;
  void save();
}

function openSheet(next: HTMLFormElement) {
  stopRecording();
  if (sheet === welcome && next !== welcome) leaveWelcome();
  panel.classList.toggle("welcoming", next === welcome);
  if (sheet && sheet !== next) sheet.hidden = true;
  sheet = next;
  next.hidden = false;
  next.inert = false;
  grid.hidden = true;
  gear.setAttribute("aria-expanded", String(next === prefs || next === dev));
  hush();
  fit(stageHeight());
}

function closeSheet(instant = false) {
  const old = sheet;
  if (!old) return;
  stopRecording();
  sheet = null;
  old.inert = true;
  gear.setAttribute("aria-expanded", "false");
  if (old === dev) {
    resetNewKeys();
    resume = false;
  }
  if (old === welcome) leaveWelcome();
  const done = () => {
    if (sheet === old) return;
    old.hidden = true;
    if (!sheet) grid.hidden = false;
  };
  // Görsel varsa hemen yerine döner; yoksa panel kapanana kadar sayfa görünür.
  if (shown || instant) done();
  else void wait(420).then(done);
  fit(stageHeight(), instant);
  text.focus();
}

const countGroup = $("count");
const counts = [...countGroup.querySelectorAll<HTMLButtonElement>("button")];
function pickCount(n: number) {
  settings.count = n;
  countGroup.style.setProperty("--at", String(n - 1));
  counts.forEach((b, i) => {
    b.setAttribute("aria-checked", String(i === n - 1));
    b.tabIndex = i === n - 1 ? 0 : -1;
  });
}
counts.forEach((b, i) => {
  b.addEventListener("click", () => { pickCount(i + 1); void save(); });
  b.addEventListener("keydown", (e) => {
    const rtl = document.documentElement.dir === "rtl" ? -1 : 1;
    const step = e.key === "ArrowRight" ? rtl : e.key === "ArrowLeft" ? -rtl : 0;
    if (!step) return;
    e.preventDefault();
    const next = counts[(i + step + 4) % 4];
    next.focus();
    next.click();
  });
});
pickCount(settings.count);

const applyTheme = () => (document.documentElement.dataset.theme = settings.theme);
applyTheme();

// ---- Ayarlar ----

const field = <T extends HTMLInputElement | HTMLSelectElement>(name: string) => prefs.elements.namedItem(name) as T;
const options = (name: string, list: [number, string][]) =>
  field<HTMLSelectElement>(name).append(...list.map(([value, label]) => new Option(label, String(value))));
options("resolution", [64, 128, 256, 360, 480, 512, 720, 960, 1024].map((p) => [p, `${p}p`]));
const keepChoices = [0, 5, 10, 15, 20, 30, 45, 60, 180, 300, 600, -1];
// Dile bağlı seçenekler: dil değişince yeniden yazılır.
function fillChoices() {
  const keep = field<HTMLSelectElement>("keep");
  keep.replaceChildren();
  options("keep", keepChoices.map((s) => [s, s === 0 ? t("prefs.keepNever") : s < 0 ? t("prefs.keepForever") : duration(s)]));
  const languages = codes.map((code) => new Option(nameOf(code), code));
  for (const select of [field<HTMLSelectElement>("ui"), welcome.elements.namedItem("ui") as HTMLSelectElement]) {
    select.replaceChildren(...languages.map((o) => o.cloneNode(true) as HTMLOptionElement));
  }
  field<HTMLSelectElement>("ui").prepend(new Option(t("prefs.uiSystem", { name: nameOf(systemLang) }), ""));
}

const mac = navigator.userAgent.includes("Mac");

// ---- Bilgi ipuçları ----
// Her ayar satırının solundaki (i) simgesi; üzerine gelince o ayarın ne yaptığı ve kapalıyken ne değiştiği.
const tipBox = $("tip");
function drawTips() {
  document.querySelectorAll<HTMLElement>("[data-tip]").forEach((row) => {
    const key = row.dataset.tip === "tip.tray" ? (mac ? "tip.trayMac" : "tip.trayWin") : row.dataset.tip!;
    const text = t(key);
    row.querySelector<HTMLElement>(".info")!.dataset.text = text;
    // Ekran okuyucu için açıklama denetimin kendisinde.
    row.querySelector("select, input, .chip")?.setAttribute("aria-description", text);
  });
}
function showTip(icon: HTMLElement) {
  tipBox.textContent = icon.dataset.text ?? "";
  tipBox.dir = document.documentElement.dir;
  tipBox.style.left = tipBox.style.top = "0px";
  const at = icon.getBoundingClientRect();
  const w = tipBox.offsetWidth;
  const h = tipBox.offsetHeight;
  const gap = 8;
  const left = Math.min(Math.max(at.left + at.width / 2 - w / 2, gap), window.innerWidth - w - gap);
  // Aşağıya sığmıyorsa simgenin üstüne.
  const below = at.bottom + gap + h <= window.innerHeight;
  tipBox.style.left = `${left}px`;
  tipBox.style.top = `${below ? at.bottom + gap : Math.max(gap, at.top - gap - h)}px`;
  tipBox.classList.add("on");
}
const hideTip = () => tipBox.classList.remove("on");
const infoOf = (target: EventTarget | null) => (target as HTMLElement | null)?.closest?.<HTMLElement>(".info") ?? null;
document.addEventListener("pointerover", (e) => {
  const icon = infoOf(e.target);
  if (icon) showTip(icon);
});
document.addEventListener("pointerout", (e) => infoOf(e.target) && hideTip());
// Klavyeyle satırın denetimine gelince de görünür.
document.addEventListener("focusin", (e) => {
  const target = e.target as HTMLElement;
  const icon = target.matches?.(":focus-visible") ? target.closest("[data-tip]")?.querySelector<HTMLElement>(".info") : null;
  if (icon) showTip(icon);
});
document.addEventListener("focusout", hideTip);
document.addEventListener("keydown", hideTip, true);
document.addEventListener("pointerdown", hideTip, true);

const trayLabel = $("trayLabel");
trayLabel.dataset.i18n = mac ? "prefs.trayMac" : "prefs.trayWin";
trayLabel.textContent = t(trayLabel.dataset.i18n);
drawTips();
const shortcutButton = $<HTMLButtonElement>("shortcut");
function shortcutLabel(shortcut: string) {
  const names: Record<string, string> = mac
    ? { Control: "⌃", Alt: "⌥", Shift: "⇧", Super: "⌘" }
    : { Control: "Ctrl", Super: "Win" };
  const order = ["Control", "Alt", "Shift", "Super"];
  const rank = (part: string) => (order.includes(part) ? order.indexOf(part) : order.length);
  return shortcut
    .split("+")
    .sort((a, b) => rank(a) - rank(b))
    .map((part) => names[part] ?? part.replace(/^(Key|Digit)/, ""))
    .join(mac ? " " : "+");
}

function fillSettings() {
  fillChoices();
  field("ui").value = codes.includes(settings.ui) ? settings.ui : "";
  field("theme").value = settings.theme;
  field("resolution").value = String(settings.resolution);
  field("keep").value = String(settings.keep);
  for (const name of ["enrich", "closeOnBlur", "tray", "login"] as const) field<HTMLInputElement>(name).checked = settings[name];
  shortcutButton.textContent = shortcutLabel(settings.shortcut);
}

prefs.addEventListener("submit", (e) => e.preventDefault());
prefs.addEventListener("change", async () => {
  settings.theme = field("theme").value as Settings["theme"];
  settings.resolution = Number(field("resolution").value);
  settings.keep = Number(field("keep").value);
  const languageChanged = settings.ui !== field("ui").value;
  settings.ui = field("ui").value;
  for (const name of ["enrich", "closeOnBlur", "tray", "login"] as const) settings[name] = field<HTMLInputElement>(name).checked;
  applyTheme();
  // Sistemle başlatma reddedilirse anahtar eski yerine döner.
  if (!(await save()) && isTauri()) {
    Object.assign(settings, await invoke<Settings>("get_settings"));
    fillSettings();
  }
  if (languageChanged) relabel();
});

function openSettings() {
  fillSettings();
  void refreshModels();
  openSheet(prefs);
}

// ---- Yerel modeller ----

type ModelStatus = { id: string; size: number; installed: boolean; downloading: boolean; done: number };
const modelRows = [...prefs.querySelectorAll<HTMLElement>("[data-model]")];
const models = new Map<string, ModelStatus>();
const percent = (m: ModelStatus) => percentOf(Math.floor((m.done / m.size) * 100) / 100);
let engine = { ready: true, downloadable: false };

function drawModel(id: string) {
  const m = models.get(id);
  const button = prefs.querySelector<HTMLButtonElement>(`[data-model="${id}"] .chip`);
  if (!m || !button) return;
  // Bütün baytlar geldi ama doğrulama/açma sürüyor: durdurulamaz, "Kuruluyor…" yazar.
  const state = button.dataset.state === "confirm" && m.installed ? "confirm"
    : m.downloading && m.done >= m.size ? "installing"
    : m.downloading ? "downloading" : m.installed ? "installed" : "absent";
  button.dataset.state = state;
  button.style.setProperty("--p", m.downloading || (!m.installed && m.done) ? `${Math.floor((m.done / m.size) * 100)}%` : "0%");
  button.textContent = {
    confirm: t("model.confirm"),
    downloading: t("model.stop", { percent: percent(m) }),
    installing: t("model.installing"),
    installed: t("model.delete"),
    absent: m.done ? t("model.resume", { percent: percent(m) }) : t("model.download", { size: gigabytes(m.size) }),
  }[state];
  button.title = state === "installed" ? t("model.deleteHint", { size: gigabytes(m.size) }) : "";
}

// Tarayıcı önizlemesinde örnek durum: düzen uygulamasız da görülebilsin.
const sampleModels: ModelStatus[] = [
  { id: "large", size: 5_207_178_964, installed: false, downloading: false, done: 0 },
  { id: "small", size: 2_033_538_668, installed: true, downloading: false, done: 2_033_538_668 },
  { id: "tr", size: 309_107_739, installed: false, downloading: true, done: 140_000_000 },
];

async function refreshModels() {
  const [list, state] = isTauri()
    ? await Promise.all([invoke<ModelStatus[]>("models_status"), invoke<typeof engine>("engine_state")])
    : [sampleModels, engine];
  engine = state;
  for (const m of list) models.set(m.id, m);
  modelRows.forEach((row) => drawModel(row.dataset.model!));
}

async function download(id: string) {
  const m = models.get(id)!;
  m.downloading = true;
  drawModel(id);
  try {
    // Windows ve Apple Silicon'da motor ilk modelle birlikte iner.
    if (id !== "tr" && !engine.ready && engine.downloadable) await invoke("download_model", { id: "engine" });
    await invoke("download_model", { id });
    await refreshModels();
    void refreshSources();
    say(id === "tr" || engine.ready ? t("model.ready") : t("model.readyNoEngine"), 3200);
  } catch (e) {
    await refreshModels();
    if (String(e) !== "cancelled") say(t("model.downloadFailed", { error: String(e) }), 4200);
  }
}

let confirmTimer = 0;
modelRows.forEach((row) => {
  const id = row.dataset.model!;
  const button = row.querySelector<HTMLButtonElement>(".chip")!;
  button.addEventListener("click", async () => {
    const m = models.get(id);
    if (!m) return;
    if (button.dataset.state === "installing") return;
    if (m.downloading) return void invoke("cancel_download", { id });
    if (!m.installed) return void download(id);
    // Silme iki tıklama ister; 3 sn içinde onaylanmazsa vazgeçilir.
    if (button.dataset.state !== "confirm") {
      button.dataset.state = "confirm";
      drawModel(id);
      clearTimeout(confirmTimer);
      confirmTimer = window.setTimeout(() => { button.dataset.state = ""; drawModel(id); }, 3000);
      return;
    }
    clearTimeout(confirmTimer);
    button.dataset.state = "";
    try {
      await invoke("delete_model", { id });
      say(t("model.deleted"));
    } catch (e) {
      say(t("model.deleteFailed", { error: String(e) }), 3200);
    }
    await refreshModels();
    void refreshSources();
  });
});

if (isTauri()) {
  void listen<{ id: string; done: number; total: number }>("model-progress", ({ payload }) => {
    const m = models.get(payload.id);
    if (!m) return;
    m.done = payload.done;
    drawModel(payload.id);
  });
}
gear.addEventListener("click", () => (sheet === prefs || sheet === dev ? closeSheet() : openSettings()));

let recording = false;
function stopRecording() {
  if (!recording) return;
  recording = false;
  shortcutButton.textContent = shortcutLabel(settings.shortcut);
  if (isTauri()) void invoke("pause_shortcut", { paused: false });
}
shortcutButton.addEventListener("click", () => {
  if (recording) return stopRecording();
  recording = true;
  shortcutButton.textContent = t("prefs.shortcutRecording");
  if (isTauri()) void invoke("pause_shortcut", { paused: true });
});
shortcutButton.addEventListener("blur", stopRecording);
window.addEventListener(
  "keydown",
  (e) => {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return stopRecording();
    if (["Meta", "Control", "Shift", "Alt"].includes(e.key)) return;
    const parts = [e.ctrlKey && "Control", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super", e.code];
    const old = settings.shortcut;
    recording = false;
    void (async () => {
      // Eskisi geri kaydedilir; yenisi kabul edilirse Rust onunla değiştirir.
      if (isTauri()) await invoke("pause_shortcut", { paused: false });
      settings.shortcut = parts.filter(Boolean).join("+");
      if (!(await save())) settings.shortcut = old;
      shortcutButton.textContent = shortcutLabel(settings.shortcut);
    })();
  },
  true,
);

$("quit").addEventListener("click", () => void invoke("quit"));
$("devButton").addEventListener("click", () => void openDev());
$("devBack").addEventListener("click", openSettings);
$("welcomeButton").addEventListener("click", () => void openWelcome());

// ---- Görsel kartları ----

const icon = (d: string) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
const copyIcon = icon("M9 9h11v11H9zM5 15H4V4h11v1");
const downloadIcon = icon("M12 4v11m-5-5 5 5 5-5M5 20h14");

function canvasOf(img: HTMLImageElement, w: number, h: number) {
  const canvas = Object.assign(document.createElement("canvas"), { width: w, height: h });
  const context = canvas.getContext("2d")!;
  context.imageSmoothingQuality = "high";
  context.drawImage(img, 0, 0, w, h);
  return canvas;
}

// Model 256'dan küçük ve 16'nın katı olmayan boyut vermez; seçilen boyuta küçültülür.
async function resized(src: string, size: number) {
  const img = new Image();
  img.src = src;
  await img.decode();
  if (img.naturalWidth === size) return src;
  return canvasOf(img, size, Math.round((size * img.naturalHeight) / img.naturalWidth)).toDataURL("image/png");
}

// Pano her yerde PNG ister; diğer biçimler tuvalde PNG'ye çevrilir.
const pngs = new WeakMap<HTMLImageElement, Promise<Uint8Array>>();
function pngOf(img: HTMLImageElement) {
  let png = pngs.get(img);
  if (!png) {
    png = (async () => {
      await img.decode();
      const canvas = canvasOf(img, img.naturalWidth, img.naturalHeight);
      const blob = await new Promise<Blob | null>((ok) => canvas.toBlob(ok, "image/png"));
      if (!blob) throw new Error(t("shot.pngFailed"));
      return new Uint8Array(await blob.arrayBuffer());
    })();
    pngs.set(img, png);
  }
  return png;
}

// Kapanış animasyonu oynar, panel saydam bırakılır, sonra Rust pencereyi gizler.
let leaving = false;
let away = false; // panel gizli mi
async function leave(hide: () => Promise<unknown>) {
  if (leaving) return;
  leaving = true;
  stopRecording();
  panel.classList.add("leave");
  await wait(140);
  panel.classList.add("away");
  panel.classList.remove("leave", "enter");
  // Saydam kare ekrana çizilsin; yeniden açılışta eski görüntü parlamasın.
  await new Promise((ok) => setTimeout(ok, 40));
  try {
    await hide();
    away = true;
    countDown();
  } catch (e) {
    panel.classList.remove("away");
    throw e;
  } finally {
    leaving = false;
  }
}
const dismiss = () => leave(() => invoke("hide_panel"));

// Panel kapalıyken ayarlanan süre dolunca metin ve görseller silinir.
let clearTimer = 0;
let clearAt = 0;
function clear() {
  clearTimeout(clearTimer);
  clearAt = 0;
  panel.classList.add("instant");
  if (sheet === prefs) closeSheet(true);
  hush();
  text.value = "";
  text.placeholder = t("panel.prompt");
  shown = 0;
  grid.replaceChildren();
  autosize(true);
  setTimeout(() => panel.classList.remove("instant"), 50);
}
function countDown() {
  clearTimeout(clearTimer);
  clearAt = 0;
  // Üretim sürerken sayılmaz; bitince yeniden başlar.
  if (go.disabled || settings.keep < 0) return;
  if (!settings.keep) return clear();
  clearAt = Date.now() + settings.keep * 1000;
  clearTimer = window.setTimeout(clear, settings.keep * 1000);
}

// Yalnız kapalıyken açıldığında: süre dolduysa temizle, açılış animasyonunu oynat.
function appear() {
  away = false;
  clearTimeout(clearTimer);
  if (clearAt && Date.now() >= clearAt) clear();
  clearAt = 0;
  homeY = null;
  if (panel.classList.contains("away")) {
    panel.classList.remove("away");
    panel.classList.add("enter");
  }
  if (!sheet) text.focus();
  if (isTauri() && windowHeight) void keepOnScreen(windowHeight);
}

const stamp = () => {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}${p(d.getMonth() + 1)}${p(d.getDate())}-${p(d.getHours())}${p(d.getMinutes())}${p(d.getSeconds())}`;
};

let busy = false;
async function act(run: () => Promise<void>, failed: string) {
  if (busy) return;
  if (!isTauri()) return say(t("panel.appOnly"));
  busy = true;
  try {
    await run();
  } catch (e) {
    say(t(failed, { error: String(e) }), 3200);
  } finally {
    busy = false;
  }
}

// Tıklama: panoya kopyala, gizlen, odağı geri ver, yalnızca Cmd+V / Ctrl+V gönder.
const pasteShot = (img: HTMLImageElement) =>
  act(async () => {
    await invoke("copy_image", await pngOf(img));
    if (!(await invoke<boolean>("can_paste")))
      return say(t("shot.needAccess"), 4200);
    await leave(() => invoke("paste").catch((e) => (text.placeholder = String(e))));
  }, "shot.pasteFailed");

const copyShot = (img: HTMLImageElement) =>
  act(async () => {
    await invoke("copy_image", await pngOf(img));
    say(t("shot.copied"));
  }, "shot.copyFailed");

const saveShot = (img: HTMLImageElement, i: number) =>
  act(async () => {
    const name = await invoke<string>("save_image", await pngOf(img), { headers: { "x-name": `KIPic-${stamp()}-${i + 1}` } });
    say(t("shot.saved", { name }), 2600);
  }, "shot.saveFailed");

function card(src: string, prompt: string, english: string, source: Source) {
  const el = document.createElement("div");
  el.className = "shot ready";
  el.innerHTML = `
    <button class="paste"><img draggable="false"></button>
    <div class="tools">
      <button class="copy" data-i18n-label="shot.copy" data-i18n-title="shot.copy">${copyIcon}</button>
      <button class="download" data-i18n-label="shot.download" data-i18n-title="shot.download">${downloadIcon}</button>
    </div>`;
  const img = el.querySelector("img")!;
  img.alt = prompt;
  img.src = src;
  const paste = el.querySelector<HTMLButtonElement>(".paste")!;
  paste.dataset.i18nLabel = "shot.paste";
  paste.dataset.source = source;
  paste.dataset.english = english;
  titleShot(paste);
  translatePage(el);
  const position = () => [...grid.children].indexOf(el);
  paste.addEventListener("click", () => pasteShot(img));
  el.querySelector(".copy")!.addEventListener("click", () => copyShot(img));
  el.querySelector(".download")!.addEventListener("click", () => saveShot(img, position()));
  return el;
}

// ---- Üretim ----

type Failure = { kind: "key" | "quota" | "network" | "setup" | "other"; message: string };
type Source = "gemini" | "openai" | "cloudflare" | "huggingface" | "large" | "small";
const brands: Record<string, string> = { gemini: "Gemini", openai: "OpenAI", cloudflare: "Cloudflare", huggingface: "Hugging Face" };
const sourceName = (source: Source) => brands[source] ?? t(`source.${source}`);
// İpucunda kaynak ve modele giden İngilizce istem görünür.
function titleShot(paste: HTMLElement) {
  paste.title = t("shot.pasteHint", { source: sourceName(paste.dataset.source as Source), prompt: paste.dataset.english ?? "" });
}
const failure = (e: unknown): Failure =>
  typeof e === "object" && e !== null && "kind" in e ? (e as Failure) : { kind: "other", message: String(e) };

// Görsel üretilemeyecekse panel titrer ve ayarlar açılır; uyarı işaretleri yol gösterir.
function shake() {
  form.classList.remove("shake");
  void form.offsetWidth; // animasyonu baştan başlat
  form.classList.add("shake");
}
function needSetup(message = t("error.setup")) {
  shake();
  if (sheet !== prefs && sheet !== dev) openSettings();
  say(message, 4200);
}

function report(error: Failure) {
  void refreshSources();
  if (error.kind === "setup") return needSetup(error.message);
  if (error.kind === "key") void openDev(true);
  say(error.message, 4200);
}

// Kareler aynı anda istenir; gelen görsel sıradaki boş kareye yerleşir,
// böylece her zaman soldan sağa, yukarıdan aşağıya dolar.
async function generate(prompt: string) {
  go.disabled = true;
  hush();
  const size = settings.resolution;
  const slots = Array.from({ length: settings.count }, () => {
    const el = document.createElement("div");
    el.className = "shot pending";
    return el;
  });
  grid.replaceChildren(...slots);
  setShown(slots.length);
  try {
    const { english, source } = await invoke<{ english: string; source: Source }>("translate", {
      prompt, enrich: settings.enrich,
    });
    // Yerel motor görselleri sırayla üretir; kareler geldikçe dolar.
    const results = await Promise.allSettled(
      slots.map(async () => {
        const image = await invoke<{ data: string; source: Source }>("generate", { prompt: english, size, source });
        const shot = card(await resized(image.data, size), prompt, english, image.source);
        await shot.querySelector("img")!.decode();
        grid.querySelector(".pending")?.replaceWith(shot);
      }),
    );
    const failed = results.filter((r) => r.status === "rejected");
    if (failed.length) throw failed[0].reason;
  } catch (e) {
    grid.querySelectorAll(".pending").forEach((slot) => slot.remove());
    setShown(grid.childElementCount);
    report(failure(e));
  } finally {
    go.disabled = false;
    if (away) countDown();
  }
}

// ---- Kaynaklar: öncelik çipleri ve uyarı işaretleri ----

type Slot = { id: string; name: string; paid: boolean; configured: boolean; ready: boolean };
type KeyView = { id: string; tail: string; account: string | null; paused: "quota" | "invalid" | null; until: number | null };
type ProviderView = { id: string; name: string; paid: boolean; translator: boolean; keys: KeyView[] };

let sources: { slots: Slot[]; configured: boolean } = { slots: [], configured: true };
const orderList = $<HTMLOListElement>("order");
const providersBox = $("providers");
const translatorsBox = $("translators");
const freeSwitch = dev.elements.namedItem("freeTranslate") as HTMLInputElement;
freeSwitch.addEventListener("change", () => {
  settings.freeTranslate = freeSwitch.checked;
  void save();
});

// Tarayıcı önizlemesinde örnek anahtarlar; `?bos` ile hiçbir şey kurulu değilmiş gibi.
const empty = new URLSearchParams(location.search).has("bos");
const providerNames: Record<string, string> = { gemini: "Gemini", openai: "OpenAI", cloudflare: "Cloudflare", huggingface: "Hugging Face", deepl: "DeepL" };
const sampleProviders: ProviderView[] = Object.entries(providerNames).map(([id, name]) => ({
  id, name, paid: id !== "cloudflare" && id !== "deepl", translator: id === "deepl",
  keys: empty ? [] : id === "gemini"
    ? [{ id: "a1", tail: "Q7xk", account: null, paused: "quota", until: Date.now() / 1000 + 5 * 3600 },
       { id: "a2", tail: "m2Pa", account: null, paused: null, until: null }]
    : id === "cloudflare" ? [{ id: "c1", tail: "9fQe", account: "0123456789abcdef0123456789abcdef", paused: null, until: null }] : [],
}));
if (empty) sampleModels.forEach((m) => { m.installed = false; m.downloading = false; m.done = 0; });

function previewSources() {
  const slots = settings.order.map((id): Slot => {
    if (id === "local") {
      const large = sampleModels.find((m) => m.id === "large")!.installed;
      const small = sampleModels.find((m) => m.id === "small")!.installed;
      return { id, name: t(large ? "source.largeTitle" : small ? "source.smallTitle" : "source.local"), paid: false, configured: large || small, ready: large || small };
    }
    const p = sampleProviders.find((p) => p.id === id)!;
    return { id, name: p.name, paid: p.paid, configured: p.keys.length > 0, ready: p.keys.some((k) => !k.paused) };
  });
  return { slots, configured: slots.some((s) => s.configured) };
}

async function refreshSources() {
  sources = isTauri() ? await invoke<typeof sources>("sources_state").catch(() => sources) : previewSources();
  // Hiçbir kaynak yoksa ilgili yerlerde turuncu ünlem; biri kurulunca kaybolur.
  panel.classList.toggle("needs", !sources.configured);
  drawOrder();
}

function drawOrder() {
  if (dragging) return;
  orderList.replaceChildren(...sources.slots.map((slot) => {
    const chip = document.createElement("li");
    chip.className = "src";
    chip.tabIndex = 0;
    chip.dataset.id = slot.id;
    chip.classList.toggle("off", !slot.configured);
    chip.classList.toggle("paused", slot.configured && !slot.ready);
    chip.textContent = slot.name;
    if (slot.paid) chip.append(paidMark());
    chip.title = t(!slot.configured ? "source.missing" : slot.ready ? "source.ready" : "source.paused", { name: slot.name });
    return chip;
  }));
}

function paidMark() {
  const b = document.createElement("b");
  b.className = "paid";
  b.title = t("source.paid");
  // Çizim tam ortalı; yazı karakteri satır kutusunda yukarı kayıyordu.
  b.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M16.5 7.5c-.6-1.5-2.4-2.5-4.5-2.5-2.5 0-4.5 1.3-4.5 3.2 0 4.8 9.3 2.2 9.3 6.8 0 1.9-2 3.5-4.8 3.5-2.2 0-4-.9-4.8-2.6"/></svg>';
  return b;
}

const chips = () => [...orderList.children] as HTMLElement[];
function saveOrder() {
  settings.order = chips().map((c) => c.dataset.id!);
  void save();
}

// Diğer çipler eski yerlerinden yenisine kayar (FLIP).
function reorder(change: () => void, except?: HTMLElement) {
  const others = chips().filter((c) => c !== except);
  const before = new Map(others.map((c) => [c, c.getBoundingClientRect().left]));
  change();
  for (const c of others) {
    const dx = before.get(c)! - c.getBoundingClientRect().left;
    if (!dx) continue;
    c.style.transition = "none";
    c.style.translate = `${dx}px 0`;
    void c.offsetWidth;
    c.style.transition = "";
    c.style.translate = "";
  }
}

let dragging: HTMLElement | null = null;
orderList.addEventListener("pointerdown", (e) => {
  const chip = (e.target as Element).closest<HTMLElement>(".src");
  if (!chip || e.button !== 0) return;
  e.preventDefault();
  chip.focus();
  const grab = e.clientX - chip.getBoundingClientRect().left;
  const listLeft = () => orderList.getBoundingClientRect().left;
  let moved = false;
  // Dinleyiciler pencerede: çip DOM'da yer değiştirince işaretçi yakalaması düşer.
  const move = (m: PointerEvent) => {
    if (!moved && Math.abs(m.clientX - e.clientX) < 3) return;
    if (!moved) {
      moved = true;
      dragging = chip;
      chip.classList.add("lifted");
    }
    const width = chip.offsetWidth;
    const min = listLeft();
    const max = min + orderList.clientWidth - width;
    const left = Math.max(min, Math.min(max, m.clientX - grab));
    const center = left + width / 2;
    // Komşunun ortası geçilince yer değişir; sağdan sola dillerde sıradaki soldadır.
    const mid = (c: HTMLElement) => listLeft() + c.offsetLeft + c.offsetWidth / 2;
    const rtl = document.documentElement.dir === "rtl";
    const beyond = (c: HTMLElement) => (rtl ? center < mid(c) : center > mid(c));
    for (;;) {
      const next = chip.nextElementSibling as HTMLElement | null;
      const prev = chip.previousElementSibling as HTMLElement | null;
      if (next && beyond(next)) reorder(() => next.after(chip), chip);
      else if (prev && !beyond(prev)) reorder(() => prev.before(chip), chip);
      else break;
    }
    chip.style.translate = `${left - (listLeft() + chip.offsetLeft)}px 0`;
  };
  const up = () => {
    removeEventListener("pointermove", move);
    removeEventListener("pointerup", up);
    removeEventListener("pointercancel", up);
    if (!moved) return;
    chip.classList.remove("lifted");
    chip.style.translate = "";
    dragging = null;
    saveOrder();
  };
  addEventListener("pointermove", move);
  addEventListener("pointerup", up);
  addEventListener("pointercancel", up);
});
orderList.addEventListener("keydown", (e) => {
  const chip = (e.target as Element).closest<HTMLElement>(".src");
  const forward = document.documentElement.dir === "rtl" ? "ArrowLeft" : "ArrowRight";
  const backward = forward === "ArrowLeft" ? "ArrowRight" : "ArrowLeft";
  const step = e.key === forward ? 1 : e.key === backward ? -1 : 0;
  if (!chip || !step) return;
  e.preventDefault();
  const sibling = (step > 0 ? chip.nextElementSibling : chip.previousElementSibling) as HTMLElement | null;
  if (!sibling) return;
  reorder(() => (step > 0 ? sibling.after(chip) : sibling.before(chip)));
  chip.focus();
  saveOrder();
});

// ---- Geliştirici seçenekleri: anahtarlar ----

function drawProviders() {
  providersBox.replaceChildren(...providers.filter((p) => !p.translator).map(providerBlock));
  translatorsBox.replaceChildren(...providers.filter((p) => p.translator).map(providerBlock));
  freeSwitch.checked = settings.freeTranslate;
}

const plusIcon = icon("M12 5v14M5 12h14");
let providers: ProviderView[] = [];
let resume = false; // anahtar üretim sırasında istendiyse, eklenince üretim sürer

const clock = (until: number) => {
  const d = new Date(until * 1000);
  const time = clockTime(d);
  return d.toDateString() === new Date().toDateString() ? time : t("keys.tomorrow", { time });
};

function keyRow(provider: string, key: KeyView) {
  const li = document.createElement("li");
  li.className = "key";
  const mask = document.createElement("span");
  mask.className = "mask";
  mask.textContent = key.account ? `${key.account.slice(0, 6)}… · •••• ${key.tail}` : `•••• ${key.tail}`;
  const state = document.createElement("span");
  state.className = "state";
  if (key.paused === "quota" && key.until) state.textContent = t("keys.quota", { time: clock(key.until) });
  else if (key.paused === "invalid") state.textContent = t("keys.invalid");
  state.dataset.paused = key.paused ?? "";
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "remove";
  remove.setAttribute("aria-label", t("keys.remove", { tail: key.tail }));
  remove.innerHTML = `<span>${t("keys.confirm")}</span>${icon("M6 12h12")}`;
  remove.addEventListener("click", () => void removeKey(provider, key.id, remove));
  li.append(mask, state, remove);
  return li;
}

function providerBlock(p: ProviderView) {
  const el = document.createElement("section");
  el.className = "prov";
  el.dataset.provider = p.id;
  el.innerHTML = `
    <div class="prov-head">
      <span class="prov-name"></span>
      <button type="button" class="link where" data-i18n="keys.where"></button>
      <button type="button" class="add" data-i18n-title="keys.add">${plusIcon}</button>
    </div>
    <ul class="key-list"></ul>
    <div class="new-key" hidden>
      ${p.id === "cloudflare" ? `<input name="account" dir="ltr" data-i18n-placeholder="keys.account" data-i18n-label="keys.accountLabel" autocomplete="off" autocapitalize="off" spellcheck="false">` : ""}
      <input name="token" type="password" dir="ltr" data-i18n-placeholder="keys.token" autocomplete="off">
      <button type="button" class="save" data-i18n="keys.save"></button>
    </div>`;
  translatePage(el);
  el.querySelector("[name=token]")!.setAttribute("aria-label", t("keys.tokenLabel", { name: p.name }));
  const name = el.querySelector(".prov-name")!;
  name.textContent = p.name;
  if (p.paid) name.append(paidMark());
  // Çevirmen görsel kaynağı değil: kurulum uyarısı onda çıkmaz.
  if (!p.translator) {
    const warn = Object.assign(document.createElement("i"), { className: "warn", textContent: "!" });
    warn.title = t("error.setup");
    name.append(warn);
  }
  el.querySelector(".add")!.setAttribute("aria-label", t("keys.addFor", { name: p.name }));
  el.querySelector(".key-list")!.append(...p.keys.map((k) => keyRow(p.id, k)));
  const row = el.querySelector<HTMLElement>(".new-key")!;
  el.querySelector(".add")!.addEventListener("click", () => toggleNewKey(row));
  el.querySelector(".where")!.addEventListener("click", () => {
    if (isTauri()) void invoke("open_key_page", { provider: p.id }).catch((e) => say(failure(e).message, 4200));
  });
  row.querySelector(".save")!.addEventListener("click", () => void addKey(p.id, row));
  row.querySelectorAll("input").forEach((input) =>
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") { e.preventDefault(); void addKey(p.id, row); }
    }));
  return el;
}

function toggleNewKey(row: HTMLElement, open = row.hidden === true) {
  row.hidden = !open;
  row.closest(".prov")!.querySelector(".add")!.classList.toggle("open", open);
  if (open) row.querySelector("input")!.focus();
  fit(stageHeight());
}

function resetNewKeys() {
  dev.querySelectorAll<HTMLElement>(".new-key").forEach((row) => {
    row.hidden = true;
    row.querySelectorAll("input").forEach((i) => (i.value = ""));
  });
  dev.querySelectorAll(".add.open").forEach((b) => b.classList.remove("open"));
}

function drawProvider(p: ProviderView) {
  const i = providers.findIndex((x) => x.id === p.id);
  if (i >= 0) providers[i] = p;
  const list = dev.querySelector(`[data-provider="${p.id}"] .key-list`);
  list?.replaceChildren(...p.keys.map((k) => keyRow(p.id, k)));
}

async function openDev(prompted = false) {
  resume = prompted;
  if (sheet !== dev) openSheet(dev);
  providers = isTauri() ? await invoke<ProviderView[]>("keys_list").catch((e) => (say(failure(e).message, 4200), [])) : sampleProviders;
  drawProviders();
  await refreshSources();
  fit(stageHeight());
  if (prompted) providersBox.querySelector<HTMLElement>(".add")?.focus();
}

async function addKey(provider: string, row: HTMLElement) {
  const button = row.querySelector<HTMLButtonElement>(".save")!;
  if (button.disabled) return;
  const token = row.querySelector<HTMLInputElement>("[name=token]")!;
  const account = row.querySelector<HTMLInputElement>("[name=account]");
  button.disabled = true;
  button.textContent = t("keys.testing");
  try {
    const view = isTauri()
      ? await invoke<ProviderView>("key_add", { provider, token: token.value, account: account?.value ?? null })
      : (() => {
          const p = sampleProviders.find((x) => x.id === provider)!;
          p.keys.push({ id: String(Math.random()), tail: token.value.trim().slice(-4) || "abcd", account: account?.value || null, paused: null, until: null });
          return p;
        })();
    drawProvider(view);
    toggleNewKey(row, false);
    row.querySelectorAll("input").forEach((i) => (i.value = ""));
    await refreshSources();
    const again = resume && text.value.trim();
    say(t("keys.added"));
    if (again) {
      closeSheet();
      void generate(again);
    }
  } catch (e) {
    say(failure(e).message, 4200);
    token.focus();
  } finally {
    button.disabled = false;
    button.textContent = t("keys.save");
  }
}

// Silme iki tıklama ister; 3 sn içinde onaylanmazsa vazgeçilir.
let removeTimer = 0;
async function removeKey(provider: string, id: string, button: HTMLButtonElement) {
  if (button.dataset.state !== "confirm") {
    dev.querySelectorAll<HTMLElement>(".remove[data-state=confirm]").forEach((b) => (b.dataset.state = ""));
    button.dataset.state = "confirm";
    clearTimeout(removeTimer);
    removeTimer = window.setTimeout(() => (button.dataset.state = ""), 3000);
    return;
  }
  clearTimeout(removeTimer);
  try {
    const view = isTauri()
      ? await invoke<ProviderView>("key_remove", { provider, id })
      : (() => {
          const p = sampleProviders.find((x) => x.id === provider)!;
          p.keys = p.keys.filter((k) => k.id !== id);
          return p;
        })();
    drawProvider(view);
    fit(stageHeight());
    await refreshSources();
    say(t("keys.removed"));
  } catch (e) {
    say(failure(e).message, 4200);
  }
}

// ---- İlk açılış: dil, donanım taraması, öneri ----

type Gpu = { name: string; vendor: string; vramGb: number | null };
type Hardware = { os: string; appleSilicon: boolean; cpu: string; ramGb: number; gpus: Gpu[] };
type Advice = { order: string[]; primary: "cloudflare" | "large" | "small"; backup: string | null; reason: string };
type Scan = { hardware: Hardware; advice: Advice };

// Tarayıcı önizlemesinde bu Mac'in taraması.
const sampleScan: Scan = {
  hardware: { os: "macos", appleSilicon: false, cpu: "Intel(R) Core(TM) i5-9400F CPU @ 2.90GHz", ramGb: 16,
    gpus: [{ name: "AMD Radeon RX 580", vendor: "amd", vramGb: 8 }] },
  advice: { order: ["gemini", "openai", "huggingface", "cloudflare", "local"], primary: "cloudflare", backup: "small",
    reason: "advice.intelMac" },
};

let scan: Promise<Scan> | null = null;
const scanned = () => (scan ??= isTauri() ? invoke<Scan>("scan_hardware") : wait(900).then(() => sampleScan));

const welcomeLanguage = welcome.elements.namedItem("ui") as HTMLSelectElement;
// Dil seçilince arayüz hemen o dile geçer.
welcomeLanguage.addEventListener("change", () => {
  settings.ui = welcomeLanguage.value;
  void save().then(relabel);
});

const machineLine = (hw: Hardware) => {
  const cpu = hw.cpu.replace(/\((R|TM)\)/gi, "").replace(/\s+CPU\b|\s*@.*$/gi, "").replace(/\s+/g, " ").trim();
  // Donanım adları Latin harfli; birim de öyle kalır ki sağdan sola dillerde satır karışmasın.
  const gb = (n: number) => `${Math.round(n)} GB`;
  // Apple Silicon'da işlemci ve ekran kartı aynı çip.
  const gpus = hw.gpus.filter((g) => !(hw.appleSilicon && cpu.includes(g.name)) && g.name !== cpu)
    .map((g) => (g.vramGb ? `${g.name} ${gb(g.vramGb)}` : g.name));
  const ram = hw.ramGb ? `${gb(hw.ramGb)} RAM` : "";
  return [cpu, ...gpus, ram].filter(Boolean).join(" · ");
};
const choiceName = (id: string) => t(`welcome.${id}`);

let advice: Advice | null = null;
let hardware: Hardware | null = null;
function drawAdvice() {
  if (!advice) return;
  const machine = $("machine");
  machine.textContent = hardware ? machineLine(hardware) : t("welcome.scanFailed");
  machine.title = machine.textContent;
  const adviceBox = $("advice");
  const primary = Object.assign(document.createElement("b"), { textContent: choiceName(advice.primary) });
  adviceBox.replaceChildren(primary);
  if (advice.backup) adviceBox.append(` › ${choiceName(advice.backup)}`);
  adviceBox.title = adviceBox.textContent ?? "";
  $("why").textContent = advice.reason ? t(advice.reason) : "";
}

async function openWelcome() {
  fillChoices();
  welcomeLanguage.value = uiLang();
  const login = welcome.elements.namedItem("login") as HTMLInputElement;
  // İlk açılışta açık önerilir; sonradan açılınca mevcut durum gösterilir.
  login.checked = settings.onboarded ? settings.login : true;
  openSheet(welcome);
  const apply = $<HTMLButtonElement>("apply");
  apply.focus();
  const result = await scanned().catch(() => null);
  if (sheet !== welcome) return;
  hardware = result?.hardware ?? null;
  advice = result?.advice ?? { ...sampleScan.advice, reason: "" };
  drawAdvice();
  apply.disabled = false;
  fit(stageHeight());
}

// Kur: öncelik ve sistemle başlatma uygulanır (dil seçilince zaten uygulandı); önerilen
// kaynak kurulu değilse kurulacağı yer açılır (anahtar alanı ya da model indirme).
$("apply").addEventListener("click", async () => {
  if (!advice) return;
  settings.order = advice.order;
  settings.login = (welcome.elements.namedItem("login") as HTMLInputElement).checked;
  settings.onboarded = true;
  if (!(await save()) && isTauri()) Object.assign(settings, await invoke<Settings>("get_settings"));
  await Promise.all([refreshSources(), refreshModels()]);
  const ready = advice.primary === "cloudflare"
    ? sources.slots.some((s) => s.id === "cloudflare" && s.configured)
    : models.get(advice.primary)?.installed === true;
  if (ready) {
    closeSheet();
    return say(t("welcome.ready", { source: choiceName(advice.primary) }), 2600);
  }
  if (advice.primary === "cloudflare") {
    await openDev();
    const row = providersBox.querySelector<HTMLElement>('[data-provider="cloudflare"] .new-key');
    if (row) toggleNewKey(row, true);
    return say(t("welcome.addCloudflare"), 3200);
  }
  openSettings();
  await refreshModels();
  if (!models.get(advice.primary)?.installed) void download(advice.primary);
});

// Sonra: yalnız dil seçimi kalır; öncelik ve sistemle başlatma değişmez.
$("later").addEventListener("click", () => {
  settings.onboarded = true;
  void save();
  closeSheet();
});

// ---- Dil değişimi: sabit metinler, seçenekler ve çizilmiş parçalar yeniden yazılır ----

function relabel() {
  setLang(uiLang());
  fillSettings();
  welcomeLanguage.value = uiLang();
  drawTips();
  modelRows.forEach((row) => drawModel(row.dataset.model!));
  grid.querySelectorAll<HTMLElement>(".paste").forEach(titleShot);
  if (providers.length) drawProviders();
  drawAdvice();
  void refreshSources();
  fit(stageHeight());
}

// ---- Panel ----

form.addEventListener("submit", (e) => {
  e.preventDefault();
  if (go.disabled) return;
  const prompt = text.value.trim();
  if (!prompt) {
    shake();
    return text.focus();
  }
  if (!sources.configured) return needSetup();
  if (!isTauri()) return say(t("panel.appOnly"));
  closeSheet();
  void generate(prompt);
});

text.addEventListener("input", () => { hush(); autosize(); });
text.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); form.requestSubmit(); }
});

// Esc: önce açık sayfayı ya da görselleri kapatır, sonra pencereyi gizler.
window.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if (sheet) {
    hush();
    closeSheet();
  } else if (shown && !go.disabled) {
    hush();
    setShown(0);
  } else if (isTauri()) {
    void dismiss();
  }
});

// Panel neresinden tutulursa tutulsun sürüklenir; kısa tıklama yine tıklamadır.
let dragged = false;
panel.addEventListener("mousedown", (e) => {
  dragged = false;
  if (e.button !== 0 || !isTauri()) return;
  const target = e.target as Element;
  // Alanlarda ve yazılı metinde sürükleme, metin seçmek içindir.
  if (target.closest("input, select, .order") || (target === text && text.value)) return;
  const move = (m: MouseEvent) => {
    if (Math.hypot(m.screenX - e.screenX, m.screenY - e.screenY) < 4) return;
    stop();
    dragged = true;
    homeY = null;
    void getCurrentWindow().startDragging();
  };
  const stop = () => {
    removeEventListener("mousemove", move);
    removeEventListener("mouseup", stop);
  };
  addEventListener("mousemove", move);
  addEventListener("mouseup", stop);
});
panel.addEventListener("click", (e) => {
  if (!dragged) return;
  dragged = false;
  e.preventDefault();
  e.stopPropagation();
}, true);

if (isTauri()) {
  // Kısayol panel açıkken basılırsa Rust kapanışı buraya bırakır.
  void listen("dismiss", dismiss);
  void listen("shown", appear);
  void listen("settings", openSettings);
  void getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    // Güvence: odaktaki panel saydam kalmasın.
    if (focused && !leaving && panel.classList.contains("away")) appear();
    // Geliştirici seçenekleri açıkken kapanmaz: anahtar tarayıcıdan kopyalanacak.
    if (!focused && settings.closeOnBlur && !away && !busy && !recording && sheet !== dev) void dismiss();
  });
}
panel.addEventListener("animationend", (e) => {
  if (e.target === panel && e.animationName === "enter") panel.classList.remove("enter");
});

await document.fonts.ready;
// Anahtar zinciri yavaş ya da izin bekliyor olabilir: panel onu beklemeden açılır.
void refreshSources();
autosize();
appear();
if (!settings.onboarded) void openWelcome();
