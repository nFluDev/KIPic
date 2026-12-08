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
function say(message: string, ms = 1800) {
  // Kapalı panelde bildirime yer yok; ipucu metninde gösterilir.
  if (!stage.offsetHeight) return void (text.placeholder = message);
  toast.textContent = message;
  toast.classList.add("on");
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => toast.classList.remove("on"), ms);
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

function autosize() {
  text.style.height = "auto";
  text.style.height = `${text.scrollHeight}px`;
  fit(shown ? stageHeightFor(shown) : 0);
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

function sample(i: number) {
  const hue = [152, 212, 28, 330][i];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 480"><rect width="480" height="480" fill="hsl(${hue} 45% 62%)"/><circle cx="240" cy="270" r="130" fill="hsl(${hue} 40% 34%)"/><circle cx="320" cy="150" r="62" fill="hsl(${hue} 50% 80%)"/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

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

function card(i: number) {
  const el = document.createElement("div");
  el.className = "shot ready";
  el.style.setProperty("--i", String(i));
  el.innerHTML = `
    <button class="paste" aria-label="${i + 1}. görseli sohbete yapıştır"><img alt="Örnek görsel ${i + 1}" src="${sample(i)}"></button>
    <div class="tools">
      <button class="copy" aria-label="Kopyala" title="Kopyala">${copyIcon}</button>
      <button class="download" aria-label="İndir" title="İndir">${downloadIcon}</button>
    </div>`;
  const img = el.querySelector("img")!;
  el.querySelector(".paste")!.addEventListener("click", () => pasteShot(img));
  el.querySelector(".copy")!.addEventListener("click", () => copyShot(img));
  el.querySelector(".download")!.addEventListener("click", () => saveShot(img, i));
  return el;
}

form.addEventListener("submit", (e) => {
  e.preventDefault();
  if (go.disabled) return;
  if (!text.value.trim()) {
    form.classList.remove("shake");
    void form.offsetWidth; // animasyonu baştan başlat
    form.classList.add("shake");
    return text.focus();
  }
  go.disabled = true;
  shown = settings.count;
  grid.dataset.count = String(shown);
  const slots = Array.from({ length: shown }, () => {
    const el = document.createElement("div");
    el.className = "shot pending";
    return el;
  });
  grid.replaceChildren(...slots);
  fit(stageHeightFor(shown));
  setTimeout(() => {
    slots.forEach((slot, i) => slot.replaceWith(card(i)));
    say("Örnek görseller: model henüz bağlı değil");
    go.disabled = false;
  }, 900);
});

text.addEventListener("input", autosize);
text.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); form.requestSubmit(); }
});

// Esc: önce görselleri kapatır, sonra pencereyi gizler.
window.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if (shown && !go.disabled) {
    shown = 0;
    toast.classList.remove("on");
    fit(0);
  } else if (isTauri()) {
    void dismiss();
  }
});
// Kısayol panel açıkken basılırsa Rust kapanışı buraya bırakır.
if (isTauri()) void listen("dismiss", dismiss);
window.addEventListener("focus", () => {
  panel.classList.remove("leave");
  panel.classList.add("enter");
  text.focus();
});
panel.addEventListener("animationend", (e) => {
  if (e.animationName === "enter") panel.classList.remove("enter");
});

await document.fonts.ready;
autosize();
text.focus();
