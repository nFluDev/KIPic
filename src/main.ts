import "@fontsource-variable/bricolage-grotesque";
import "./styles.css";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { clockTime, codes, duration, gigabytes, languageName, match, megabytes, nameOf, number, percent as percentOf, setLang, t, translatePage } from "./i18n";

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
  /** Yapıştırınca panel gizlensin mi. */
  hideOnPaste: boolean;
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const icon = (d: string) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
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
const langs = $<HTMLFormElement>("langs");
const langSearch = $<HTMLInputElement>("langSearch");
const go = form.querySelector<HTMLButtonElement>(".go")!;
const WIDTH = 520;
const TEXT_MAX = 136; // altı satır; sonrası kayar

// Tarayıcıda önizlerken Rust yok; ayarlar localStorage'da tutulur.
const defaults: Settings = {
  theme: "auto", count: 1, shortcut: "Super+Shift+P", resolution: 512,
  keep: 5, enrich: true, closeOnBlur: false, tray: true,
  order: ["gemini", "openai", "huggingface", "cloudflare", "local"],
  ui: "", onboarded: false, login: false, freeTranslate: true, hideOnPaste: true,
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
const toastText = toast.querySelector("span")!;
const toastAction = toast.querySelector<HTMLButtonElement>(".toast-action")!;
let toastRun: (() => void) | null = null;
function hush() {
  clearTimeout(toastTimer);
  toast.classList.remove("on");
  toastRun = null;
}
/** Bildirim; `action` verilirse yanında tek düğme (ör. "Anahtarı gir"). */
function say(message: string, ms = 1800, action?: { label: string; run: () => void }) {
  // Görsel yokken bildirim tek satırın üstünde görünür; panel büyümez.
  toast.classList.toggle("solo", !shown || sheet !== null);
  toastText.textContent = message;
  toastAction.hidden = !action;
  toastAction.textContent = action?.label ?? "";
  toastRun = action?.run ?? null;
  toast.classList.toggle("actionable", !!action);
  toast.classList.add("on");
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(hush, ms);
}
toastAction.addEventListener("click", () => {
  const run = toastRun;
  hush();
  run?.();
});
// Üzerindeyken kaybolmaz.
toast.addEventListener("pointerenter", () => clearTimeout(toastTimer));
toast.addEventListener("pointerleave", () => toast.classList.contains("on") && (toastTimer = window.setTimeout(hush, 1800)));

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
  gear.setAttribute("aria-expanded", String(next === prefs || next === dev || next === langs));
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
  if (old === langs) langSearch.value = "";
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

const switches = ["enrich", "closeOnBlur", "hideOnPaste", "tray", "login"] as const;
function fillSettings() {
  fillChoices();
  field("ui").value = codes.includes(settings.ui) ? settings.ui : "";
  field("theme").value = settings.theme;
  field("resolution").value = String(settings.resolution);
  field("keep").value = String(settings.keep);
  for (const name of switches) field<HTMLInputElement>(name).checked = settings[name];
  shortcutButton.textContent = shortcutLabel(settings.shortcut);
}

prefs.addEventListener("submit", (e) => e.preventDefault());
prefs.addEventListener("change", async () => {
  settings.theme = field("theme").value as Settings["theme"];
  settings.resolution = Number(field("resolution").value);
  settings.keep = Number(field("keep").value);
  const languageChanged = settings.ui !== field("ui").value;
  const keepWas = settings.keep;
  settings.ui = field("ui").value;
  for (const name of switches) settings[name] = field<HTMLInputElement>(name).checked;
  applyTheme();
  // Sistemle başlatma reddedilirse anahtar eski yerine döner.
  if (!(await save()) && isTauri()) {
    Object.assign(settings, await invoke<Settings>("get_settings"));
    fillSettings();
  }
  if (languageChanged) relabel();
  // "Anında sil": istem geçmişi de tutulmaz.
  if (settings.keep === 0 && keepWas !== 0) promptHistory.length = 0;
});

function openSettings() {
  fillSettings();
  void refreshModels();
  openSheet(prefs);
}

// ---- Yerel modeller ----

type Kind = "own" | "group" | "multi";
type ModelStatus = { id: string; size: number; installed: boolean; downloading: boolean; done: number; langs: string[]; kind: Kind | null };
const modelRows = [...prefs.querySelectorAll<HTMLElement>("[data-model]")];
const models = new Map<string, ModelStatus>();
const percent = (m: ModelStatus) => percentOf(Math.floor((m.done / m.size) * 100) / 100);
const isTranslation = (id: string) => models.get(id)?.kind != null;
let engine = { ready: true, downloadable: false };

/** Bütün baytlar geldi ama doğrulama/açma sürüyor: durdurulamaz, "Kuruluyor…". */
const modelState = (m: ModelStatus) =>
  m.downloading && m.done >= m.size ? "installing" : m.downloading ? "downloading" : m.installed ? "installed" : "absent";
const fill = (m: ModelStatus) => (m.downloading || (!m.installed && m.done) ? `${Math.floor((m.done / m.size) * 100)}%` : "0%");

function drawModel(id: string) {
  const m = models.get(id);
  if (m?.kind) return patchLang(m);
  const button = prefs.querySelector<HTMLButtonElement>(`[data-model="${id}"] .chip`);
  if (!m || !button) return;
  const state = button.dataset.state === "confirm" && m.installed ? "confirm" : modelState(m);
  button.dataset.state = state;
  button.style.setProperty("--p", fill(m));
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
  { id: "large", size: 5_207_178_964, installed: false, downloading: false, done: 0, langs: [], kind: null },
  { id: "small", size: 2_033_538_668, installed: true, downloading: false, done: 2_033_538_668, langs: [], kind: null },
  ...([
    ["mt-tr", 308_000_000, ["tr"], "own", 1], ["mt-de", 298_000_000, ["de"], "own", 0], ["mt-ar", 305_000_000, ["ar"], "own", 0.45],
    ["mt-ja", 305_000_000, ["ja"], "own", 0], ["mt-zh", 310_000_000, ["zh"], "own", 0], ["mt-ru", 306_000_000, ["ru"], "own", 0],
    ["mt-es", 312_000_000, ["es"], "own", 1], ["mt-fr", 298_000_000, ["fr"], "own", 0], ["mt-uk", 305_000_000, ["uk"], "own", 0],
    ["mt-gmq", 298_000_000, ["no", "da", "sv"], "group", 0], ["mt-romance", 314_000_000, ["pt", "ro", "ca", "es", "it", "fr"], "group", 0],
    ["mt-zls", 479_000_000, ["sl", "hr", "sr", "bg", "mk"], "group", 0], ["mt-mul", 312_000_000, ["mul"], "multi", 0],
  ] as const).map(([id, size, langs, kind, part]): ModelStatus => ({
    id, size, langs: [...langs], kind, installed: part === 1, downloading: part > 0 && part < 1, done: Math.round(size * part),
  })),
];

async function refreshModels() {
  const [list, state] = isTauri()
    ? await Promise.all([invoke<ModelStatus[]>("models_status"), invoke<typeof engine>("engine_state")])
    : [sampleModels, engine];
  engine = state;
  for (const m of list) models.set(m.id, m);
  modelRows.forEach((row) => drawModel(row.dataset.model!));
  drawLangs();
}

async function download(id: string) {
  const m = models.get(id)!;
  m.downloading = true;
  drawModel(id);
  if (!isTauri()) return;
  try {
    // Windows ve Apple Silicon'da motor ilk görsel modeliyle birlikte iner.
    const translation = isTranslation(id);
    if (!translation && !engine.ready && engine.downloadable) await invoke("download_model", { id: "engine" });
    await invoke("download_model", { id });
    await refreshModels();
    void refreshSources();
    say(translation || engine.ready ? t("model.ready") : t("model.readyNoEngine"), 3200);
  } catch (e) {
    await refreshModels();
    if (String(e) !== "cancelled") say(t("model.downloadFailed", { error: String(e) }), 4200);
  }
}

async function removeModel(id: string) {
  try {
    if (isTauri()) await invoke("delete_model", { id });
    else Object.assign(models.get(id)!, { installed: false, done: 0 });
    say(t("model.deleted"));
  } catch (e) {
    say(t("model.deleteFailed", { error: String(e) }), 3200);
  }
  await refreshModels();
  void refreshSources();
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
    await removeModel(id);
  });
});

// ---- Yerel çeviri: dil başına bir satır ----
// Her dil kendi modeline (yoksa grup modeline) bağlanır; çok dilli model ayrı satırdır.

const langsButton = $<HTMLButtonElement>("langsButton");
const langList = $<HTMLUListElement>("langList");
const langNone = $("langNone");
const translations = () => [...models.values()].filter((m) => m.kind);
const multiModel = () => translations().find((m) => m.kind === "multi");

/** Dil → en iyi model (kendi modeli gruptan önce). */
function languageModels() {
  const map = new Map<string, ModelStatus>();
  for (const kind of ["own", "group"] as const) {
    for (const m of translations().filter((m) => m.kind === kind)) {
      for (const code of m.langs) if (!map.has(code)) map.set(code, m);
    }
  }
  return map;
}

const downIcon = icon("M12 4v12m-5-5 5 5 5-5M6 20h12");
const stopIcon = '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="7" y="7" width="10" height="10" rx="2" fill="currentColor" stroke="none"/></svg>';
const checkIcon = icon("m5 12.5 4.5 4.5L19 7.5");
const trashIcon = icon("M4 7h16M10 11v6m4-6v6M6 7l1 13h10l1-13M9 7V4h6v3");

// Arama aksanı ve büyük/küçük harfi önemsemez.
const fold = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase();

let langConfirm: string | null = null;
let langConfirmTimer = 0;

function drawLangs() {
  drawLangsButton();
  if (sheet !== langs) return;
  const ui = uiLang();
  const byLang = languageModels();
  const query = fold(langSearch.value.trim());
  const rows = [...byLang.entries()].map(([code, m]) => {
    const own = languageName(code, code);
    const local = languageName(code, ui);
    return { code, m, own, local, haystack: fold(`${own} ${local} ${languageName(code, "en")} ${code}`) };
  });
  // Kurulu olanlar ve arayüz dili üstte; kalanlar arayüz dilinde ada göre.
  const rank = (r: (typeof rows)[number]) => (r.m.installed || r.m.downloading ? 0 : r.code === ui ? 1 : 2);
  rows.sort((a, b) => rank(a) - rank(b) || a.local.localeCompare(b.local, ui));
  const shown = rows.filter((r) => !query || r.haystack.includes(query));
  const items = shown.map((r) => {
    const others = r.m.kind === "group" ? r.m.langs.filter((c) => c !== r.code && byLang.get(c) === r.m).map((c) => languageName(c, ui)) : [];
    const note = [r.local !== r.own ? r.local : "", megabytes(r.m.size), others.length ? t("lt.shared", { names: others.join(", ") }) : ""];
    return langRow(r.m, r.own, note.filter(Boolean).join(" · "), r.code, r.code === ui && !r.m.installed && !r.m.downloading);
  });
  const multi = multiModel();
  const multiLabel = t("lt.multi");
  if (multi && (!query || !shown.length || fold(multiLabel).includes(query))) {
    items.push(langRow(multi, multiLabel, `${t("lt.multiHint")} · ${megabytes(multi.size)}`, "", false));
  }
  langNone.hidden = shown.length > 0 || !query;
  langList.replaceChildren(...items);
  fit(stageHeight());
}

function langRow(m: ModelStatus, title: string, note: string, code: string, suggested: boolean) {
  const li = document.createElement("li");
  li.className = "lang";
  li.dataset.id = m.id;
  const state = modelState(m);
  li.dataset.state = state;
  const names = document.createElement("span");
  names.className = "names";
  const b = document.createElement("b");
  b.textContent = title;
  if (code) b.lang = code;
  b.dir = "auto";
  const small = document.createElement("small");
  small.textContent = note;
  names.append(b, small);
  if (suggested) {
    const tag = Object.assign(document.createElement("em"), { className: "suggest", textContent: t("lt.suggested") });
    b.append(tag);
  }
  const get = document.createElement("button");
  get.type = "button";
  get.className = "get";
  get.style.setProperty("--p", state === "installing" || state === "installed" ? "100%" : fill(m));
  get.innerHTML = state === "downloading" ? stopIcon : state === "installed" ? checkIcon : downIcon;
  const label = {
    absent: m.done ? t("model.resume", { percent: percent(m) }) : t("model.download", { size: megabytes(m.size) }),
    downloading: t("model.stop", { percent: percent(m) }),
    installing: t("model.installing"),
    installed: t("lt.installed"),
  }[state];
  get.setAttribute("aria-label", `${title} · ${label}`);
  get.title = label;
  get.disabled = state === "installed";
  get.addEventListener("click", () => {
    const now = models.get(m.id)!;
    const s = modelState(now);
    if (s === "installing" || s === "installed") return;
    if (s === "downloading") return isTauri() ? void invoke("cancel_download", { id: m.id }) : undefined;
    void download(m.id);
  });
  li.append(names, get);
  if (m.installed) {
    const trash = document.createElement("button");
    trash.type = "button";
    trash.className = "trash";
    trash.innerHTML = trashIcon;
    const confirming = langConfirm === m.id;
    trash.dataset.state = confirming ? "confirm" : "";
    const text = confirming ? t("model.confirm") : t("model.deleteHint", { size: megabytes(m.size) });
    trash.setAttribute("aria-label", `${title} · ${text}`);
    trash.title = text;
    trash.addEventListener("click", () => {
      clearTimeout(langConfirmTimer);
      if (langConfirm !== m.id) {
        langConfirm = m.id;
        langConfirmTimer = window.setTimeout(() => { langConfirm = null; drawLangs(); }, 3000);
        drawLangs();
        langList.querySelector<HTMLElement>(`[data-id="${m.id}"] .trash`)?.focus();
        return;
      }
      langConfirm = null;
      void removeModel(m.id);
    });
    li.append(trash);
  }
  return li;
}

/** İlerleme gelince satır yerinde güncellenir (odak ve kaydırma korunur); durum değiştiyse yeniden çizilir. */
function patchLang(m: ModelStatus) {
  drawLangsButton();
  if (sheet !== langs) return;
  const rows = [...langList.querySelectorAll<HTMLElement>(`[data-id="${m.id}"]`)];
  if (rows.some((li) => li.dataset.state !== modelState(m))) return drawLangs();
  for (const li of rows) {
    const get = li.querySelector<HTMLButtonElement>(".get")!;
    get.style.setProperty("--p", fill(m));
    const label = m.downloading ? t("model.stop", { percent: percent(m) }) : get.title;
    get.title = label;
    get.setAttribute("aria-label", `${li.querySelector("b")!.firstChild?.textContent ?? ""} · ${label}`);
  }
}

/** Ayarlardaki satır yalnız özet: "3 dil · 0,9 GB" (diskte kapladığı); indirme sürerken ilerleme dolgusu. */
function drawLangsButton() {
  const list = translations();
  const covered = [...languageModels().entries()].filter(([, m]) => m.installed).length;
  const multi = multiModel()?.installed;
  const disk = list.filter((m) => m.installed).reduce((sum, m) => sum + m.size, 0);
  const summary = covered
    ? multi ? t("lt.summaryMulti", { count: number(covered) }) : t("lt.summary", { count: number(covered) })
    : multi ? t("lt.multiOnly") : t("lt.choose");
  langsButton.textContent = disk ? `${summary} · ${gigabytes(disk)}` : summary;
  const active = list.find((m) => m.downloading);
  langsButton.style.setProperty("--p", active ? fill(active) : "0%");
  langsButton.dataset.state = active ? "downloading" : "";
}

function openLangs() {
  openSheet(langs);
  drawLangs();
  langSearch.focus();
}
langsButton.addEventListener("click", openLangs);
$("langsBack").addEventListener("click", openSettings);
langSearch.addEventListener("input", drawLangs);
langSearch.addEventListener("keydown", (e) => {
  // Esc önce aramayı temizler.
  if (e.key === "Escape" && langSearch.value) {
    e.stopPropagation();
    langSearch.value = "";
    drawLangs();
  }
});
langs.addEventListener("submit", (e) => e.preventDefault());

if (isTauri()) {
  void listen<{ id: string; done: number; total: number }>("model-progress", ({ payload }) => {
    const m = models.get(payload.id);
    if (!m) return;
    m.done = payload.done;
    drawModel(payload.id);
  });
}
gear.addEventListener("click", () => (sheet === prefs || sheet === dev || sheet === langs ? closeSheet() : openSettings()));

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

const copyIcon = icon("M9 9h11v11H9zM5 15H4V4h11v1");
const downloadIcon = icon("M12 4v11m-5-5 5 5 5-5M5 20h14");
const moreIcon = icon("M10 3.5 11.6 8 16 9.5l-4.4 1.6L10 15.5l-1.6-4.4L4 9.5 8.4 8zM17.5 14l.9 2.1 2.1.9-2.1.9-.9 2.1-.9-2.1-2.1-.9 2.1-.9z");
const pinIcon = icon("M9 3.5h6l-1 5.5 3.5 3.5h-11L10 9zM12 12.5V20");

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
  void announceUpdate();
}

// Yeni sürüm bulunduysa panel açılınca bir kez bildirilir; ayrıntı menü çubuğundaki satırda.
// Tarayıcı önizlemesi: ?guncelleme
let announced = "";
async function announceUpdate() {
  const version = isTauri()
    ? await invoke<string | null>("update_pending").catch(() => null)
    : new URLSearchParams(location.search).has("guncelleme") ? "0.2.2" : null;
  if (!version || version === announced) return;
  announced = version;
  say(t("update.available", { version }), 8000, {
    label: t("update.install"),
    run: () => {
      say(t("update.installing"), 8000);
      if (isTauri()) void invoke("install_update");
    },
  });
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
    if (settings.hideOnPaste) return void (await leave(() => invoke("paste", { hide: true }).catch((e) => (text.placeholder = String(e)))));
    // Panel açık kalır; odak hedef uygulamaya geçer, görsel kısa bir nabızla onaylanır.
    await invoke("paste", { hide: false });
    pulse(img.closest<HTMLElement>(".shot")!);
  }, "shot.pasteFailed");

function pulse(el: HTMLElement) {
  el.classList.remove("pasted");
  void el.offsetWidth;
  el.classList.add("pasted");
}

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
    <button class="pin" aria-pressed="false">${pinIcon}</button>
    <div class="tools">
      <button class="more" data-i18n-label="shot.more" data-i18n-title="shot.more">${moreIcon}</button>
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
  // İlk belirme animasyonu bir kez: kart yer değiştirince yeniden oynamasın.
  img.addEventListener("animationend", () => el.classList.add("settled"), { once: true });
  paste.addEventListener("click", () => {
    // Dışarı sürüklendiyse tıklama sayılmaz.
    if (el.dataset.dragged) return void delete el.dataset.dragged;
    void pasteShot(img);
  });
  dragOut(el, paste, img, position);
  const pin = el.querySelector<HTMLButtonElement>(".pin")!;
  labelPin(pin, false);
  pin.addEventListener("click", () => {
    const on = !el.classList.contains("pinned");
    el.classList.toggle("pinned", on);
    labelPin(pin, on);
  });
  el.querySelector(".more")!.addEventListener("click", () => void more(el));
  el.querySelector(".copy")!.addEventListener("click", () => copyShot(img));
  el.querySelector(".download")!.addEventListener("click", () => saveShot(img, position()));
  return el;
}

function labelPin(pin: HTMLButtonElement, on: boolean) {
  pin.setAttribute("aria-pressed", String(on));
  pin.setAttribute("aria-label", t(on ? "shot.unpin" : "shot.pin"));
  pin.title = t(on ? "shot.unpin" : "shot.pin");
}

// Görseli panelden dışarı sürükleme: 6 pikselden kısa hareket tıklamadır. Eşik aşılınca
// sürüklemeyi işletim sistemi devralır (Finder'a bırakınca dosya, sohbete bırakınca fotoğraf).
const DRAG_THRESHOLD = 6;
function dragOut(el: HTMLElement, paste: HTMLElement, img: HTMLImageElement, position: () => number) {
  paste.addEventListener("pointerdown", (e) => {
    delete el.dataset.dragged;
    if (e.button !== 0 || !isTauri()) return;
    const png = pngOf(img); // eşik aşılana kadar hazır olsun
    let down = true;
    const move = (m: PointerEvent) => {
      if (Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) < DRAG_THRESHOLD) return;
      stop();
      el.dataset.dragged = "1";
      void png.then((bytes) => {
        if (!down) return;
        return invoke("drag_image", bytes, { headers: { "x-name": `KIPic-${stamp()}-${position() + 1}` } });
      }).catch((err) => say(t("shot.dragFailed", { error: String(err) }), 3200));
    };
    const stop = () => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", up);
      removeEventListener("pointercancel", up);
    };
    const up = () => { down = false; stop(); };
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
    addEventListener("pointercancel", up);
  });
}

// ---- Üretim ----

type Failure = { kind: "key" | "quota" | "network" | "setup" | "other"; message: string; provider?: string };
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
  // Anahtar sorunu: bildirimdeki düğme o sağlayıcının anahtar alanını açar.
  if (error.kind === "key") {
    return say(error.message, 7000, { label: t("keys.enter"), run: () => void openDev(true, error.provider) });
  }
  say(error.message, 4200);
}

const pendingSlot = () => Object.assign(document.createElement("div"), { className: "shot pending" });
const pinnedShots = () => [...grid.querySelectorAll<HTMLElement>(".shot.pinned")];

// Kalan kartlar yeni yerlerine kayar (FLIP); stage yüksekliği değişse de konum farkı oynar.
function flip(change: () => void) {
  const before = new Map([...grid.querySelectorAll<HTMLElement>(".shot.ready")].map((el) => [el, el.getBoundingClientRect()]));
  change();
  if (still()) return;
  for (const [el, from] of before) {
    if (!el.isConnected || !from.width) continue;
    const to = el.getBoundingClientRect();
    const dx = from.left - to.left;
    const dy = from.top - to.top;
    if (!dx && !dy && from.width === to.width) continue;
    el.animate(
      [{ transform: `translate(${dx}px, ${dy}px) scale(${from.width / to.width}, ${from.height / to.height})`, transformOrigin: "0 0" },
       { transform: "none", transformOrigin: "0 0" }],
      { duration: 420, easing: "cubic-bezier(0.22, 1, 0.36, 1)" },
    );
  }
}

/** `n` kare kurar: `first` başa, sabitlenenler yerinde kalır, boşlar bekleyen kare olur. */
function arrange(n: number, first?: HTMLElement) {
  const old = [...grid.children] as HTMLElement[];
  const slots: (HTMLElement | null)[] = Array(n).fill(null);
  if (first) slots[0] = first;
  const later: HTMLElement[] = [];
  for (const el of pinnedShots().filter((el) => el !== first)) {
    const i = old.indexOf(el);
    if (i >= 0 && i < n && !slots[i]) slots[i] = el;
    else later.push(el);
  }
  for (const el of later) {
    const i = slots.indexOf(null);
    if (i >= 0) slots[i] = el;
  }
  flip(() => {
    grid.replaceChildren(...slots.map((el) => el ?? pendingSlot()));
    setShown(n);
  });
  return grid.querySelectorAll(".pending").length;
}

/** Bekleyen kareler sırayla dolar: gelen görsel her zaman ilk boş kareye. */
async function fillPending(produce: () => Promise<{ data: string; source: Source }>, prompt: string, english: string) {
  const size = settings.resolution;
  const pending = [...grid.querySelectorAll(".pending")];
  const results = await Promise.allSettled(
    pending.map(async () => {
      const image = await produce();
      const shot = card(await resized(image.data, size), prompt, english, image.source);
      await shot.querySelector("img")!.decode();
      grid.querySelector(".pending")?.replaceWith(shot);
      countUse(image.source);
    }),
  );
  const failed = results.filter((r) => r.status === "rejected");
  if (failed.length) throw failed[0].reason;
}

async function produceInto(run: () => Promise<void>) {
  go.disabled = true;
  hush();
  try {
    await run();
  } catch (e) {
    grid.querySelectorAll(".pending").forEach((slot) => slot.remove());
    setShown(grid.childElementCount);
    report(failure(e));
  } finally {
    go.disabled = false;
    if (away) countDown();
  }
}

// Kareler aynı anda istenir; sabitlenen görseller yerinde kalır.
async function generate(prompt: string) {
  const size = settings.resolution;
  const n = Math.min(4, Math.max(settings.count, pinnedShots().length));
  if (!arrange(n)) return say(t("shot.allPinned"), 2600);
  await produceInto(async () => {
    const { english, source } = await invoke<{ english: string; source: Source }>("translate", {
      prompt, enrich: settings.enrich,
    });
    // Yerel motor görselleri sırayla üretir; kareler geldikçe dolar.
    await fillPending(() => invoke("generate", { prompt: english, size, source }), prompt, english);
  });
}

// "Bunun gibi daha fazla": görsel sol üste geçer, kalan kareler ondan çeşitleme olur.
// Kaynak görsel girdisini desteklemiyorsa aynı istem yeni tohumla (Rust karar verir).
async function more(el: HTMLElement) {
  if (go.disabled) return;
  const img = el.querySelector("img")!;
  const paste = el.querySelector<HTMLElement>(".paste")!;
  const english = paste.dataset.english ?? "";
  const source = paste.dataset.source as Source;
  const kept = pinnedShots().filter((p) => p !== el).length;
  const n = Math.min(4, Math.max(settings.count, 2, kept + 2));
  if (!arrange(n, el)) return say(t("shot.allPinned"), 2600);
  const size = settings.resolution;
  await produceInto(() =>
    fillPending(() => (isTauri() ? invoke("vary", { image: img.src, prompt: english, size, source }) : sampleImage()), img.alt, english));
}

// Tarayıcı önizlemesi: `?gorsel=3` ile örnek görseller (kart düğmeleri ve geçişler denensin).
let sampleHue = 20;
function sampleImage() {
  const c = Object.assign(document.createElement("canvas"), { width: 256, height: 256 });
  const g = c.getContext("2d")!;
  const hue = (sampleHue += 47) % 360;
  const grad = g.createLinearGradient(0, 0, 256, 256);
  grad.addColorStop(0, `hsl(${hue} 70% 60%)`);
  grad.addColorStop(1, `hsl(${(hue + 60) % 360} 70% 35%)`);
  g.fillStyle = grad;
  g.fillRect(0, 0, 256, 256);
  g.fillStyle = "rgb(255 255 255 / 0.8)";
  g.beginPath();
  g.arc(128 + Math.sin(hue) * 40, 118, 46, 0, Math.PI * 2);
  g.fill();
  return wait(600 + Math.random() * 600).then(() => ({ data: c.toDataURL("image/png"), source: "small" as Source }));
}
const sampleShots = Number(new URLSearchParams(location.search).get("gorsel") ?? 0);
if (!isTauri() && sampleShots > 0) {
  settings.count = Math.min(4, sampleShots);
  arrange(settings.count);
  void fillPending(sampleImage, "kırmızı bir evin çatısında kahve içen gülen kedi", "a laughing cat drinking coffee on a red roof");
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

// ---- Bugünkü kullanım ----
// Sağlayıcılar kalan kotayı çoğunlukla bildirmez; uydurma sayı yerine yalnız bu bilgisayarın
// bugün (yerel gün) saydığı görsel sayısı ve belgelenmiş ücretsiz sınırlar gösterilir.

const today = () => {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
};
let usage: Record<string, number> = {};
const sampleUsage: Record<string, number> = empty ? {} : { gemini: 7, cloudflare: 23 };
function countUse(source: string) {
  usage[source] = (usage[source] ?? 0) + 1;
  if (isTauri()) void invoke("usage_add", { day: today(), source }).catch(() => {});
}
async function refreshUsage() {
  usage = isTauri() ? await invoke<Record<string, number>>("usage_today", { day: today() }).catch(() => ({})) : { ...sampleUsage };
}
// Belgelenmiş ücretsiz kullanım (ipucunda); diğer sağlayıcılar sabit bir ücretsiz sınır yayımlamıyor.
const freeLimits: Record<string, string> = { cloudflare: "quota.free.cloudflare" };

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
      <span class="usage" hidden></span>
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
  drawUsage(el, p);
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

function drawUsage(el: HTMLElement, p: ProviderView) {
  const box = el.querySelector<HTMLElement>(".usage")!;
  const count = usage[p.id] ?? 0;
  // Yalnız görsel sağlayıcılarında ve anahtarı varken.
  box.hidden = p.translator || !p.keys.length;
  box.textContent = t("quota.today", { count: number(count) });
  box.title = [t("quota.todayHint"), freeLimits[p.id] ? t(freeLimits[p.id]) : ""].filter(Boolean).join("\n");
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
  const block = dev.querySelector<HTMLElement>(`[data-provider="${p.id}"]`);
  block?.querySelector(".key-list")?.replaceChildren(...p.keys.map((k) => keyRow(p.id, k)));
  if (block) drawUsage(block, p);
}

/** `provider` verilirse o sağlayıcının yeni anahtar alanı açılır ve odaklanır. */
async function openDev(prompted = false, provider?: string) {
  resume = prompted;
  if (sheet !== dev) openSheet(dev);
  const [list] = await Promise.all([
    isTauri() ? invoke<ProviderView[]>("keys_list").catch((e) => (say(failure(e).message, 4200), [])) : Promise.resolve(sampleProviders),
    refreshUsage(),
  ]);
  providers = list;
  drawProviders();
  await refreshSources();
  fit(stageHeight());
  const row = provider ? dev.querySelector<HTMLElement>(`[data-provider="${provider}"] .new-key`) : null;
  if (row) {
    toggleNewKey(row, true);
    row.scrollIntoView({ block: "nearest", behavior: still() ? "auto" : "smooth" });
  } else if (prompted) providersBox.querySelector<HTMLElement>(".add")?.focus();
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
  grid.querySelectorAll<HTMLButtonElement>(".pin").forEach((pin) => labelPin(pin, pin.getAttribute("aria-pressed") === "true"));
  if (sheet === langs) drawLangs();
  else drawLangsButton();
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
  remember(prompt);
  if (!isTauri()) return say(t("panel.appOnly"));
  closeSheet();
  void generate(prompt);
});

// ---- İstem geçmişi: ↑/↓ ----
// Yalnız bellekte, en çok 20; "Anında sil" seçiliyse hiç tutulmaz. Diske yazılmaz.
const HISTORY_MAX = 20;
const promptHistory: string[] = [];
let historyAt = -1; // -1: geçmişte değil
let draft = "";
function remember(prompt: string) {
  historyAt = -1;
  if (settings.keep === 0) return;
  const i = promptHistory.indexOf(prompt);
  if (i >= 0) promptHistory.splice(i, 1);
  promptHistory.unshift(prompt);
  promptHistory.length = Math.min(promptHistory.length, HISTORY_MAX);
}
function recall(step: 1 | -1) {
  const next = historyAt + step;
  if (next < -1 || next >= promptHistory.length) return false;
  if (historyAt === -1) draft = text.value;
  historyAt = next;
  text.value = next === -1 ? draft : promptHistory[next];
  autosize();
  text.setSelectionRange(text.value.length, text.value.length);
  return true;
}

text.addEventListener("input", () => { hush(); historyAt = -1; autosize(); });
text.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); form.requestSubmit(); }
  // Çok satırlı metinde ok tuşları önce satırlar arasında gezer.
  if ((e.key === "ArrowUp" || e.key === "ArrowDown") && !e.shiftKey && !e.altKey && !e.metaKey && !e.ctrlKey && !e.isComposing) {
    const atStart = !text.value.slice(0, text.selectionStart).includes("\n");
    const atEnd = !text.value.slice(text.selectionEnd).includes("\n");
    if (e.key === "ArrowUp" ? atStart : atEnd) {
      if (recall(e.key === "ArrowUp" ? 1 : -1)) e.preventDefault();
    }
  }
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
  // Görseller kendi sürüklemesiyle panelden dışarı taşınır.
  if (target.closest("input, select, .order, .shot, .lang-list") || (target === text && text.value)) return;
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
  // Rust'tan gelen kısa bildirimler (ör. güncelleme kurulamadı).
  void listen<string>("notice", ({ payload }) => say(payload, 4200));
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
