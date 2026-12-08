import "@fontsource-variable/bricolage-grotesque";
import "./styles.css";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";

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
  lang: "tr" | "en";
  onboarded: boolean;
  login: boolean;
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
  order: ["gemini", "openai", "cloudflare", "huggingface", "local"],
  lang: "tr", onboarded: false, login: false,
};
const settings: Settings = isTauri()
  ? await invoke<Settings>("get_settings")
  : { ...defaults, ...JSON.parse(localStorage.getItem("settings") ?? "{}") };

async function save() {
  if (!isTauri()) {
    localStorage.setItem("settings", JSON.stringify(settings));
    return true;
  }
  try {
    await invoke("save_settings", { settings });
    return true;
  } catch (e) {
    say(`Ayar kaydedilemedi: ${e}`, 3200);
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
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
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
options("keep", [
  [0, "Anında sil"], [5, "5 sn"], [10, "10 sn"], [15, "15 sn"], [20, "20 sn"], [30, "30 sn"],
  [45, "45 sn"], [60, "60 sn"], [180, "3 dk"], [300, "5 dk"], [600, "10 dk"], [-1, "Sonsuz"],
]);

const mac = navigator.userAgent.includes("Mac");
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
  field("theme").value = settings.theme;
  field("resolution").value = String(settings.resolution);
  field("keep").value = String(settings.keep);
  field("lang").value = settings.lang;
  for (const name of ["enrich", "closeOnBlur", "tray", "login"] as const) field<HTMLInputElement>(name).checked = settings[name];
  shortcutButton.textContent = shortcutLabel(settings.shortcut);
}

prefs.addEventListener("submit", (e) => e.preventDefault());
prefs.addEventListener("change", async () => {
  settings.theme = field("theme").value as Settings["theme"];
  settings.resolution = Number(field("resolution").value);
  settings.keep = Number(field("keep").value);
  settings.lang = field("lang").value as Settings["lang"];
  for (const name of ["enrich", "closeOnBlur", "tray", "login"] as const) settings[name] = field<HTMLInputElement>(name).checked;
  applyTheme();
  // Sistemle başlatma reddedilirse anahtar eski yerine döner.
  if (!(await save()) && isTauri()) {
    Object.assign(settings, await invoke<Settings>("get_settings"));
    fillSettings();
  }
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
const gb = (bytes: number) => `${(bytes / 1e9).toLocaleString("tr-TR", { maximumFractionDigits: 1, minimumFractionDigits: 1 })} GB`;
const percent = (m: ModelStatus) => Math.floor((m.done / m.size) * 100);
let engine = { ready: true, downloadable: false };

function drawModel(id: string) {
  const m = models.get(id);
  const button = prefs.querySelector<HTMLButtonElement>(`[data-model="${id}"] .chip`);
  if (!m || !button) return;
  const state = button.dataset.state === "confirm" && m.installed ? "confirm"
    : m.downloading ? "downloading" : m.installed ? "installed" : "absent";
  button.dataset.state = state;
  button.style.setProperty("--p", m.downloading || (!m.installed && m.done) ? `${percent(m)}%` : "0%");
  button.textContent = {
    confirm: "Silinsin mi?",
    downloading: `%${percent(m)} · Durdur`,
    installed: "Sil",
    absent: m.done ? `Sürdür · %${percent(m)}` : `İndir · ${gb(m.size)}`,
  }[state];
  button.title = state === "installed" ? `${gb(m.size)} · diskten siler` : "";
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
    say(id === "tr" || engine.ready ? "Model hazır" : "Model hazır · yerel motor bu Mac'te yok", 3200);
  } catch (e) {
    await refreshModels();
    if (String(e) !== "cancelled") say(`İndirilemedi: ${e}`, 4200);
  }
}

let confirmTimer = 0;
modelRows.forEach((row) => {
  const id = row.dataset.model!;
  const button = row.querySelector<HTMLButtonElement>(".chip")!;
  button.addEventListener("click", async () => {
    const m = models.get(id);
    if (!m) return;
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
      say("Model silindi");
    } catch (e) {
      say(`Silinemedi: ${e}`, 3200);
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
  shortcutButton.textContent = "Tuşlara bas…";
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
      if (!blob) throw new Error("PNG oluşturulamadı");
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
  text.placeholder = "Görseli anlat";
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
  if (!isTauri()) return say("Yalnız uygulamada çalışır");
  busy = true;
  try {
    await run();
  } catch (e) {
    say(`${failed}: ${e}`, 3200);
  } finally {
    busy = false;
  }
}

// Tıklama: panoya kopyala, gizlen, odağı geri ver, yalnızca Cmd+V / Ctrl+V gönder.
const pasteShot = (img: HTMLImageElement) =>
  act(async () => {
    await invoke("copy_image", await pngOf(img));
    if (!(await invoke<boolean>("can_paste")))
      return say("Görsel panoda · otomatik yapıştırma için Erişilebilirlik izni ver", 4200);
    await leave(() => invoke("paste").catch((e) => (text.placeholder = String(e))));
  }, "Yapıştırılamadı");

const copyShot = (img: HTMLImageElement) =>
  act(async () => {
    await invoke("copy_image", await pngOf(img));
    say("Panoya kopyalandı");
  }, "Kopyalanamadı");

const saveShot = (img: HTMLImageElement, i: number) =>
  act(async () => {
    const name = await invoke<string>("save_image", await pngOf(img), { headers: { "x-name": `KIPic-${stamp()}-${i + 1}` } });
    say(`İndirilenler'e kaydedildi · ${name}`, 2600);
  }, "İndirilemedi");

function card(src: string, prompt: string, english: string, source: Source) {
  const el = document.createElement("div");
  el.className = "shot ready";
  el.innerHTML = `
    <button class="paste"><img draggable="false"></button>
    <div class="tools">
      <button class="copy" aria-label="Kopyala" title="Kopyala">${copyIcon}</button>
      <button class="download" aria-label="İndir" title="İndir">${downloadIcon}</button>
    </div>`;
  const img = el.querySelector("img")!;
  img.alt = prompt;
  img.src = src;
  const paste = el.querySelector<HTMLButtonElement>(".paste")!;
  paste.setAttribute("aria-label", "Görseli sohbete yapıştır");
  // İpucunda kaynak ve modele giden İngilizce istem görünür.
  paste.title = `Yapıştır · ${sourceNames[source]} · ${english}`;
  const position = () => [...grid.children].indexOf(el);
  paste.addEventListener("click", () => pasteShot(img));
  el.querySelector(".copy")!.addEventListener("click", () => copyShot(img));
  el.querySelector(".download")!.addEventListener("click", () => saveShot(img, position()));
  return el;
}

// ---- Üretim ----

type Failure = { kind: "key" | "quota" | "network" | "setup" | "other"; message: string };
type Source = "gemini" | "openai" | "cloudflare" | "huggingface" | "large" | "small";
const sourceNames: Record<Source, string> = {
  gemini: "Gemini", openai: "OpenAI", cloudflare: "Cloudflare", huggingface: "Hugging Face",
  large: "büyük yerel", small: "küçük yerel",
};
const failure = (e: unknown): Failure =>
  typeof e === "object" && e !== null && "kind" in e ? (e as Failure) : { kind: "other", message: String(e) };

// Görsel üretilemeyecekse panel titrer ve ayarlar açılır; uyarı işaretleri yol gösterir.
function shake() {
  form.classList.remove("shake");
  void form.offsetWidth; // animasyonu baştan başlat
  form.classList.add("shake");
}
function needSetup(message = "Görsel için bir API anahtarı ya da yerel model gerekli") {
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
type ProviderView = { id: string; name: string; paid: boolean; keys: KeyView[] };

let sources: { slots: Slot[]; configured: boolean } = { slots: [], configured: true };
const orderList = $<HTMLOListElement>("order");
const providersBox = $("providers");

// Tarayıcı önizlemesinde örnek anahtarlar; `?bos` ile hiçbir şey kurulu değilmiş gibi.
const empty = new URLSearchParams(location.search).has("bos");
const providerNames: Record<string, string> = { gemini: "Gemini", openai: "OpenAI", cloudflare: "Cloudflare", huggingface: "Hugging Face" };
const sampleProviders: ProviderView[] = Object.entries(providerNames).map(([id, name]) => ({
  id, name, paid: id !== "cloudflare",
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
      return { id, name: large ? "Büyük yerel" : small ? "Küçük yerel" : "Yerel", paid: false, configured: large || small, ready: large || small };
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
    chip.title = !slot.configured ? `${slot.name} · anahtar ya da model yok, atlanır`
      : slot.ready ? `${slot.name} · hazır` : `${slot.name} · kota dolu, sıradakine geçilir`;
    return chip;
  }));
}

function paidMark() {
  const b = document.createElement("b");
  b.className = "paid";
  b.textContent = "$";
  b.title = "Ücretli";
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
    // Komşunun ortası geçilince yer değişir.
    const mid = (c: HTMLElement) => listLeft() + c.offsetLeft + c.offsetWidth / 2;
    for (;;) {
      const next = chip.nextElementSibling as HTMLElement | null;
      const prev = chip.previousElementSibling as HTMLElement | null;
      if (next && center > mid(next)) reorder(() => next.after(chip), chip);
      else if (prev && center < mid(prev)) reorder(() => prev.before(chip), chip);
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
  const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
  if (!chip || !step) return;
  e.preventDefault();
  const sibling = (step > 0 ? chip.nextElementSibling : chip.previousElementSibling) as HTMLElement | null;
  if (!sibling) return;
  reorder(() => (step > 0 ? sibling.after(chip) : sibling.before(chip)));
  chip.focus();
  saveOrder();
});

// ---- Geliştirici seçenekleri: anahtarlar ----

const plusIcon = icon("M12 5v14M5 12h14");
let providers: ProviderView[] = [];
let resume = false; // anahtar üretim sırasında istendiyse, eklenince üretim sürer

const clock = (until: number) => {
  const d = new Date(until * 1000);
  const time = d.toLocaleTimeString("tr-TR", { hour: "2-digit", minute: "2-digit" });
  return d.toDateString() === new Date().toDateString() ? time : `yarın ${time}`;
};

function keyRow(provider: string, key: KeyView) {
  const li = document.createElement("li");
  li.className = "key";
  const mask = document.createElement("span");
  mask.className = "mask";
  mask.textContent = key.account ? `${key.account.slice(0, 6)}… · •••• ${key.tail}` : `•••• ${key.tail}`;
  const state = document.createElement("span");
  state.className = "state";
  if (key.paused === "quota" && key.until) state.textContent = `kota doldu · ${clock(key.until)}`;
  else if (key.paused === "invalid") state.textContent = "geçersiz";
  state.dataset.paused = key.paused ?? "";
  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "remove";
  remove.setAttribute("aria-label", `•••• ${key.tail} anahtarını sil`);
  remove.innerHTML = `<span>Silinsin mi?</span>${icon("M6 12h12")}`;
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
      <button type="button" class="link where">Nereden alırım?</button>
      <button type="button" class="add" title="Anahtar ekle">${plusIcon}</button>
    </div>
    <ul class="key-list"></ul>
    <div class="new-key" hidden>
      ${p.id === "cloudflare" ? `<input name="account" placeholder="Hesap kimliği" aria-label="Cloudflare hesap kimliği" autocomplete="off" autocapitalize="off" spellcheck="false">` : ""}
      <input name="token" type="password" placeholder="API anahtarı" aria-label="${p.name} API anahtarı" autocomplete="off">
      <button type="button" class="save">Ekle</button>
    </div>`;
  const name = el.querySelector(".prov-name")!;
  name.textContent = p.name;
  if (p.paid) name.append(paidMark());
  const warn = Object.assign(document.createElement("i"), { className: "warn", textContent: "!" });
  warn.title = "Görsel için bir API anahtarı ya da yerel model gerekli";
  name.append(warn);
  el.querySelector(".add")!.setAttribute("aria-label", `${p.name} anahtarı ekle`);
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
  providersBox.querySelectorAll<HTMLElement>(".new-key").forEach((row) => {
    row.hidden = true;
    row.querySelectorAll("input").forEach((i) => (i.value = ""));
  });
  providersBox.querySelectorAll(".add.open").forEach((b) => b.classList.remove("open"));
}

function drawProvider(p: ProviderView) {
  const i = providers.findIndex((x) => x.id === p.id);
  if (i >= 0) providers[i] = p;
  const list = providersBox.querySelector(`[data-provider="${p.id}"] .key-list`);
  list?.replaceChildren(...p.keys.map((k) => keyRow(p.id, k)));
}

async function openDev(prompted = false) {
  resume = prompted;
  if (sheet !== dev) openSheet(dev);
  providers = isTauri() ? await invoke<ProviderView[]>("keys_list").catch((e) => (say(failure(e).message, 4200), [])) : sampleProviders;
  providersBox.replaceChildren(...providers.map(providerBlock));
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
  button.textContent = "Sınanıyor…";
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
    say("Anahtar eklendi");
    if (again) {
      closeSheet();
      void generate(again);
    }
  } catch (e) {
    say(failure(e).message, 4200);
    token.focus();
  } finally {
    button.disabled = false;
    button.textContent = "Ekle";
  }
}

// Silme iki tıklama ister; 3 sn içinde onaylanmazsa vazgeçilir.
let removeTimer = 0;
async function removeKey(provider: string, id: string, button: HTMLButtonElement) {
  if (button.dataset.state !== "confirm") {
    providersBox.querySelectorAll<HTMLElement>(".remove[data-state=confirm]").forEach((b) => (b.dataset.state = ""));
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
    say("Anahtar silindi");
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
  advice: { order: ["cloudflare", "gemini", "openai", "huggingface", "local"], primary: "cloudflare", backup: "small",
    reason: "Intel Mac'te yerel üretim işlemcide ve yavaş: Cloudflare'in ücretsiz katmanı önce." },
};

let scan: Promise<Scan> | null = null;
const scanned = () => (scan ??= isTauri() ? invoke<Scan>("scan_hardware") : wait(900).then(() => sampleScan));

const langGroup = $("lang");
const langs = [...langGroup.querySelectorAll<HTMLButtonElement>("button")];
let welcomeLang: Settings["lang"] = settings.lang;
function pickLang(lang: Settings["lang"]) {
  welcomeLang = lang;
  const at = langs.findIndex((b) => b.dataset.value === lang);
  langGroup.style.setProperty("--at", String(at));
  langs.forEach((b, i) => {
    b.setAttribute("aria-checked", String(i === at));
    b.tabIndex = i === at ? 0 : -1;
  });
}
langs.forEach((b, i) => {
  b.addEventListener("click", () => pickLang(b.dataset.value as Settings["lang"]));
  b.addEventListener("keydown", (e) => {
    if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
    e.preventDefault();
    const next = langs[(i + 1) % langs.length];
    next.focus();
    next.click();
  });
});

const machineLine = (hw: Hardware) => {
  const cpu = hw.cpu.replace(/\((R|TM)\)/gi, "").replace(/\s+CPU\b|\s*@.*$/gi, "").replace(/\s+/g, " ").trim();
  // Apple Silicon'da işlemci ve ekran kartı aynı çip.
  const gpus = hw.gpus.filter((g) => !(hw.appleSilicon && cpu.includes(g.name)) && g.name !== cpu)
    .map((g) => (g.vramGb ? `${g.name} ${Math.round(g.vramGb)} GB` : g.name));
  const ram = hw.ramGb ? `${Math.round(hw.ramGb)} GB RAM` : "";
  return [cpu, ...gpus, ram].filter(Boolean).join(" · ");
};
const choiceNames: Record<string, string> = { cloudflare: "Cloudflare", large: "büyük yerel model", small: "küçük yerel model" };

let advice: Advice | null = null;
async function openWelcome() {
  pickLang(settings.lang);
  const login = welcome.elements.namedItem("login") as HTMLInputElement;
  // İlk açılışta açık önerilir; sonradan açılınca mevcut durum gösterilir.
  login.checked = settings.onboarded ? settings.login : true;
  openSheet(welcome);
  const apply = $<HTMLButtonElement>("apply");
  apply.focus();
  const result = await scanned().catch(() => null);
  if (sheet !== welcome) return;
  const machine = $("machine");
  const adviceBox = $("advice");
  if (!result) {
    machine.textContent = "taranamadı";
    advice = { ...sampleScan.advice, reason: "" };
  } else {
    advice = result.advice;
    machine.textContent = machineLine(result.hardware);
    machine.title = machine.textContent;
  }
  const primary = Object.assign(document.createElement("b"), { textContent: choiceNames[advice.primary] ?? advice.primary });
  adviceBox.replaceChildren(primary);
  if (advice.backup) adviceBox.append(` › ${choiceNames[advice.backup] ?? advice.backup}`);
  adviceBox.title = adviceBox.textContent ?? "";
  $("why").textContent = advice.reason;
  apply.disabled = false;
  fit(stageHeight());
}

// Kur: dil, öncelik ve sistemle başlatma uygulanır; önerilen kaynak kurulu değilse
// kurulacağı yer açılır (anahtar alanı ya da model indirme).
$("apply").addEventListener("click", async () => {
  if (!advice) return;
  settings.lang = welcomeLang;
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
    return say(`Hazır · önce ${choiceNames[advice.primary]}`, 2600);
  }
  if (advice.primary === "cloudflare") {
    await openDev();
    const row = providersBox.querySelector<HTMLElement>('[data-provider="cloudflare"] .new-key');
    if (row) toggleNewKey(row, true);
    return say("Cloudflare anahtarını ekle · ücretsiz", 3200);
  }
  openSettings();
  await refreshModels();
  if (!models.get(advice.primary)?.installed) void download(advice.primary);
});

// Sonra: yalnız dil seçimi kalır; öncelik ve sistemle başlatma değişmez.
$("later").addEventListener("click", () => {
  settings.lang = welcomeLang;
  settings.onboarded = true;
  void save();
  closeSheet();
});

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
  if (!isTauri()) return say("Yalnız uygulamada çalışır");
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
