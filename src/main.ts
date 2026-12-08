import "@fontsource-variable/bricolage-grotesque";
import "./styles.css";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";

type Theme = "auto" | "light" | "dark";
type Settings = { theme: Theme; count: number; shortcut: string };

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const panel = $("panel");
const form = $<HTMLFormElement>("form");
const text = $<HTMLTextAreaElement>("text");
const stage = $("stage");
const grid = $("grid");
const toast = $("toast");
const themeButton = $<HTMLButtonElement>("theme");
const go = form.querySelector<HTMLButtonElement>(".go")!;
const WIDTH = 520;

// Tarayıcıda önizlerken Rust yok; ayarlar localStorage'da tutulur.
const defaults: Settings = { theme: "auto", count: 2, shortcut: "" };
const settings: Settings = isTauri()
  ? await invoke<Settings>("get_settings")
  : { ...defaults, ...JSON.parse(localStorage.getItem("settings") ?? "{}") };

async function save() {
  if (!isTauri()) return localStorage.setItem("settings", JSON.stringify(settings));
  await invoke("save_settings", { settings }).catch((e) => say(`Ayar kaydedilemedi: ${e}`));
}

let toastTimer = 0;
function hush() {
  clearTimeout(toastTimer);
  toast.classList.remove("on");
}
function say(message: string, ms = 1800) {
  // Görsel yokken bildirim tek satırın üstünde görünür; panel büyümez.
  toast.classList.toggle("solo", !shown || !keys.hidden);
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
function fit(stageHeight: number) {
  const height = form.offsetHeight + stageHeight;
  stage.style.height = `${stageHeight}px`;
  if (!isTauri()) return;
  clearTimeout(shrinkTimer);
  const resize = () => {
    windowHeight = height;
    const win = getCurrentWindow();
    void win.setSize(new LogicalSize(WIDTH, height)).then(() => keepOnScreen(height));
  };
  if (height > windowHeight) resize();
  else shrinkTimer = window.setTimeout(resize, 450);
}

// Kareler boş hücre bırakmaz: 1 tam, 2 ve 3 tek sıra, 4 iki sıra.
const stageHeightFor = (n: number) => Math.round(n === 2 ? WIDTH / 2 : n === 3 ? WIDTH / 3 : WIDTH);
let shown = 0;

const keys = $<HTMLFormElement>("keys");
const keysOpen = () => !keys.hidden && !keys.inert;
const stageHeight = () => (keysOpen() ? keys.offsetHeight : shown ? stageHeightFor(shown) : 0);

function autosize() {
  text.style.height = "auto";
  text.style.height = `${text.scrollHeight}px`;
  fit(stageHeight());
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

const icon = (d: string) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
const themes: Record<Theme, [string, string]> = {
  auto: ["Tema: otomatik", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zm0 0v18M12 7l5 0M12 12h9M12 17h5"],
  light: ["Tema: açık", "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M19 5l-1.5 1.5m-11 11L5 19"],
  dark: ["Tema: koyu", "M20 15A9 9 0 0 1 9 4a9 9 0 1 0 11 11z"],
};
function applyTheme() {
  const [label, path] = themes[settings.theme];
  document.documentElement.dataset.theme = settings.theme;
  themeButton.title = label;
  themeButton.setAttribute("aria-label", label);
  themeButton.innerHTML = icon(path);
}
themeButton.addEventListener("click", () => {
  const order: Theme[] = ["auto", "light", "dark"];
  settings.theme = order[(order.indexOf(settings.theme) + 1) % 3];
  applyTheme();
  void save();
});
applyTheme();

const copyIcon = icon("M9 9h11v11H9zM5 15H4V4h11v1");
const downloadIcon = icon("M12 4v11m-5-5 5 5 5-5M5 20h14");

// Pano her yerde PNG ister; SVG ve diğer biçimler tuvalde PNG'ye çevrilir.
const pngs = new WeakMap<HTMLImageElement, Promise<Uint8Array>>();
function pngOf(img: HTMLImageElement) {
  let png = pngs.get(img);
  if (!png) {
    png = (async () => {
      await img.decode();
      const raster = img.naturalWidth >= 512;
      const w = raster ? img.naturalWidth : 1024;
      const h = raster ? img.naturalHeight : Math.round(w * (img.naturalHeight / img.naturalWidth || 1));
      const canvas = Object.assign(document.createElement("canvas"), { width: w, height: h });
      canvas.getContext("2d")!.drawImage(img, 0, 0, w, h);
      const blob = await new Promise<Blob | null>((ok) => canvas.toBlob(ok, "image/png"));
      if (!blob) throw new Error("PNG oluşturulamadı");
      return new Uint8Array(await blob.arrayBuffer());
    })();
    pngs.set(img, png);
  }
  return png;
}

const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
const wait = (ms: number) => new Promise((ok) => setTimeout(ok, still() ? 0 : ms));

// Kapanış animasyonu oynar, sonra Rust paneli gizler ve odağı geri verir.
let leaving = false;
async function leave(hide: () => Promise<unknown>) {
  if (leaving) return;
  leaving = true;
  panel.classList.add("leave");
  await wait(140);
  try {
    await hide();
  } finally {
    panel.classList.remove("leave");
    leaving = false;
  }
}
const dismiss = () => leave(() => invoke("hide_panel"));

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

function card(i: number, src: string, prompt: string, english: string) {
  const el = document.createElement("div");
  el.className = "shot ready";
  el.style.setProperty("--i", String(i));
  el.innerHTML = `
    <button class="paste" aria-label="${i + 1}. görseli sohbete yapıştır"><img></button>
    <div class="tools">
      <button class="copy" aria-label="Kopyala" title="Kopyala">${copyIcon}</button>
      <button class="download" aria-label="İndir" title="İndir">${downloadIcon}</button>
    </div>`;
  const img = el.querySelector("img")!;
  img.alt = prompt;
  img.src = src;
  // İpucunda modele giden İngilizce çeviri görünür.
  el.querySelector<HTMLButtonElement>(".paste")!.title = `Yapıştır · ${english}`;
  el.querySelector(".paste")!.addEventListener("click", () => pasteShot(img));
  el.querySelector(".copy")!.addEventListener("click", () => copyShot(img));
  el.querySelector(".download")!.addEventListener("click", () => saveShot(img, i));
  return el;
}

type Failure = { kind: "key" | "quota" | "network" | "other"; message: string };
const failure = (e: unknown): Failure =>
  typeof e === "object" && e !== null && "kind" in e ? (e as Failure) : { kind: "other", message: String(e) };

function report(error: Failure, prompted: boolean) {
  if (error.kind === "key") void openKeys(prompted);
  say(error.message, 4200);
}

function setShown(n: number) {
  shown = n;
  if (n) grid.dataset.count = String(n);
  fit(stageHeight());
}

// Önce istem İngilizceye çevrilir; kareler aynı anda istenir, gelen hemen açılır.
async function generate(prompt: string) {
  go.disabled = true;
  hush();
  const slots = Array.from({ length: settings.count }, () => {
    const el = document.createElement("div");
    el.className = "shot pending";
    return el;
  });
  grid.replaceChildren(...slots);
  setShown(slots.length);
  try {
    const english = await invoke<string>("translate", { prompt });
    const results = await Promise.allSettled(
      slots.map(async (slot, i) => {
        const shot = card(i, await invoke<string>("generate", { prompt: english }), prompt, english);
        await shot.querySelector("img")!.decode();
        slot.replaceWith(shot);
      }),
    );
    const failed = results.filter((r) => r.status === "rejected");
    if (failed.length) throw failed[0].reason;
  } catch (e) {
    grid.querySelectorAll(".pending").forEach((slot) => slot.remove());
    setShown(grid.childElementCount);
    report(failure(e), true);
  } finally {
    go.disabled = false;
  }
}

// Anahtar sihirbazı görsellerin yerinde açılır; kapanınca görseller geri gelir.
const account = $<HTMLInputElement>("account");
const token = $<HTMLInputElement>("token");
const forget = $<HTMLButtonElement>("forget");
const saveButton = keys.querySelector<HTMLButtonElement>(".save")!;
let resume = false; // anahtar üretim sırasında istendiyse, kaydedince üretim sürer

async function openKeys(prompted = false) {
  resume = prompted;
  if (keysOpen()) return;
  keys.hidden = false;
  keys.inert = false;
  grid.hidden = true;
  fit(stageHeight());
  const saved = await invoke<string | null>("key_account").catch(() => null);
  account.value ||= saved ?? "";
  forget.hidden = !saved;
  (account.value ? token : account).focus();
}

function closeKeys() {
  keys.inert = true;
  token.value = "";
  resume = false;
  const done = () => {
    if (!keys.inert) return;
    keys.hidden = true;
    grid.hidden = false;
  };
  // Görsel varsa hemen yerine döner; yoksa panel kapanana kadar sihirbaz görünür.
  if (shown) done();
  else void wait(420).then(done);
  fit(stageHeight());
  text.focus();
}

keys.addEventListener("submit", async (e) => {
  e.preventDefault();
  if (saveButton.disabled) return;
  saveButton.disabled = true;
  say("Anahtar sınanıyor…", 60_000);
  try {
    await invoke("save_key", { account: account.value, token: token.value });
    const again = resume && text.value.trim();
    closeKeys();
    say("Anahtar kaydedildi");
    if (again) void generate(again);
  } catch (e) {
    say(failure(e).message, 4200);
  } finally {
    saveButton.disabled = false;
  }
});
forget.addEventListener("click", async () => {
  try {
    await invoke("delete_key");
    account.value = token.value = "";
    closeKeys();
    say("Anahtar silindi");
  } catch (e) {
    say(failure(e).message, 4200);
  }
});
$("where").addEventListener("click", () => {
  void invoke("open_dashboard").catch((e) => say(failure(e).message, 4200));
});

form.addEventListener("submit", (e) => {
  e.preventDefault();
  if (go.disabled) return;
  const prompt = text.value.trim();
  if (!prompt) {
    form.classList.remove("shake");
    void form.offsetWidth; // animasyonu baştan başlat
    form.classList.add("shake");
    return text.focus();
  }
  if (!isTauri()) return say("Yalnız uygulamada çalışır");
  if (keysOpen()) closeKeys();
  void generate(prompt);
});

text.addEventListener("input", () => { hush(); autosize(); });
text.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); form.requestSubmit(); }
});

// Esc: önce sihirbazı ya da görselleri kapatır, sonra pencereyi gizler.
window.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if (keysOpen()) {
    hush();
    closeKeys();
  } else if (shown && !go.disabled) {
    hush();
    setShown(0);
  } else if (isTauri()) {
    void dismiss();
  }
});
// Kısayol panel açıkken basılırsa Rust kapanışı buraya bırakır.
if (isTauri()) {
  void listen("dismiss", dismiss);
  void listen("keys", () => void openKeys());
}
window.addEventListener("focus", () => {
  panel.classList.remove("leave");
  panel.classList.add("enter");
  // Tarayıcıdan anahtar kopyalayıp dönünce imleç sihirbazda kalır.
  if (!keysOpen()) text.focus();
});
panel.addEventListener("animationend", (e) => {
  if (e.animationName === "enter") panel.classList.remove("enter");
});

await document.fonts.ready;
autosize();
text.focus();
