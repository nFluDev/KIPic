// KIPic sitesi: 8 dil, son sürümün indirme bağlantıları (GitHub API), hero'daki canlı örnek, deneme durumu.
import { CHECKED, ROWS, S } from "./status.js";

const REPO = "nFluDev/KIPic";

const T = {
  en: {
    title: "KIPic: describe it, click it, it's in the chat",
    source: "Source code", headline: "Describe it. Click it. It's in the chat.",
    lede: "A small panel that opens with a shortcut. Write a few words in any language, pick one of up to four images, and it lands in the message box you were typing in. KIPic never presses Enter.",
    macArm: "Download for Mac", macArmNote: "Apple chip", macIntel: "Mac with Intel", macApple: "Mac with Apple chip", windows: "Download for Windows", windowsSoon: "Windows: coming soon",
    fine: "Free and open source. macOS 12 or later.", demo: "KIPic pasting an image into a chat",
    chat1: "Poster idea for Saturday?", chat2: "One sec, I'll show you", chatInput: "Message", placeholder: "Describe the image",
    movesTitle: "Three moves", move1: "Open the panel over any app.", move2: "Write what you want to see, in your own words.", move3: "Click an image to paste it, or drag it anywhere.",
    langTitle: "Write the way you talk", langText: "Your prompt's language is detected on your computer and translated before it is sent. Local translation models cover 44 languages and work offline.",
    keysTitle: "Your keys, or none at all", keysText: "Use Gemini, OpenAI, Hugging Face or Cloudflare's free daily tier with your own key, or run a model on your own computer. KIPic tries them in the order you choose and moves on when one runs out.",
    privacyTitle: "Nothing in between", privacyText: "Keys stay in your system keychain and go only to the service they belong to. There is no KIPic account, server or tracking.",
    releases: "All releases", license: "MIT license", language: "Language",
  },
  tr: {
    title: "KIPic: anlat, tıkla, sohbette",
    source: "Kaynak kodu", headline: "Anlat. Tıkla. Sohbette.",
    lede: "Kısayolla açılan küçük bir panel. Herhangi bir dilde birkaç kelime yaz, en çok dört görselden birini seç; yazdığın mesaj kutusuna yapıştırılır. KIPic Enter'a hiç basmaz.",
    macArm: "Mac için indir", macArmNote: "Apple çip", macIntel: "Intel Mac", macApple: "Apple çipli Mac", windows: "Windows için indir", windowsSoon: "Windows: yakında",
    fine: "Ücretsiz ve açık kaynak. macOS 12 ve üstü.", demo: "KIPic bir sohbete görsel yapıştırıyor",
    chat1: "Cumartesi için afiş fikri?", chat2: "Bir saniye, göstereyim", chatInput: "Mesaj", placeholder: "Görseli anlat",
    movesTitle: "Üç hareket", move1: "Paneli her uygulamanın üstünde aç.", move2: "Görmek istediğini kendi sözlerinle yaz.", move3: "Görsele tıkla, yapıştırılsın; ya da istediğin yere sürükle.",
    langTitle: "Nasıl konuşuyorsan öyle yaz", langText: "İsteminin dili bilgisayarında algılanır ve gönderilmeden önce çevrilir. Yerel çeviri modelleri 44 dili kapsar, internetsiz çalışır.",
    keysTitle: "Kendi anahtarın ya da hiç anahtar", keysText: "Gemini, OpenAI, Hugging Face ya da Cloudflare'in günlük ücretsiz katmanını kendi anahtarınla kullan veya modeli kendi bilgisayarında çalıştır. KIPic seçtiğin sırayla dener, biri tükenince sıradakine geçer.",
    privacyTitle: "Arada kimse yok", privacyText: "Anahtarlar sisteminin anahtar zincirinde kalır, yalnız ait oldukları servise gider. KIPic hesabı, sunucusu ya da izleme yok.",
    releases: "Tüm sürümler", license: "MIT lisansı", language: "Dil",
  },
  de: {
    title: "KIPic: beschreiben, klicken, im Chat",
    source: "Quellcode", headline: "Beschreiben. Klicken. Im Chat.",
    lede: "Ein kleines Fenster, das per Tastenkürzel aufgeht. Schreib ein paar Worte in einer beliebigen Sprache, wähle eins von bis zu vier Bildern, und es landet in dem Nachrichtenfeld, in dem du gerade schreibst. KIPic drückt nie Enter.",
    macArm: "Für Mac laden", macArmNote: "Apple-Chip", macIntel: "Mac mit Intel", macApple: "Mac mit Apple-Chip", windows: "Für Windows laden", windowsSoon: "Windows: bald verfügbar",
    fine: "Kostenlos und quelloffen. Ab macOS 12.", demo: "KIPic fügt ein Bild in einen Chat ein",
    chat1: "Plakatidee für Samstag?", chat2: "Moment, ich zeig's dir", chatInput: "Nachricht", placeholder: "Beschreibe das Bild",
    movesTitle: "Drei Handgriffe", move1: "Öffne das Fenster über jeder App.", move2: "Schreib in deinen eigenen Worten, was du sehen willst.", move3: "Klick ein Bild an, um es einzufügen, oder zieh es irgendwohin.",
    langTitle: "Schreib, wie du sprichst", langText: "Die Sprache deines Prompts wird auf deinem Computer erkannt und vor dem Senden übersetzt. Lokale Übersetzungsmodelle decken 44 Sprachen ab und laufen offline.",
    keysTitle: "Deine Schlüssel oder gar keine", keysText: "Nutze Gemini, OpenAI, Hugging Face oder das kostenlose Tageskontingent von Cloudflare mit deinem eigenen Schlüssel, oder lass ein Modell auf deinem Computer laufen. KIPic probiert sie in deiner Reihenfolge und wechselt, wenn eins aufgebraucht ist.",
    privacyTitle: "Niemand dazwischen", privacyText: "Schlüssel bleiben im Schlüsselbund deines Systems und gehen nur an den Dienst, zu dem sie gehören. Es gibt kein KIPic-Konto, keinen Server und kein Tracking.",
    releases: "Alle Versionen", license: "MIT-Lizenz", language: "Sprache",
  },
  es: {
    title: "KIPic: descríbelo, haz clic y está en el chat",
    source: "Código fuente", headline: "Descríbelo. Haz clic. Ya está en el chat.",
    lede: "Un panel pequeño que se abre con un atajo. Escribe unas palabras en cualquier idioma, elige una de hasta cuatro imágenes y aparece en el cuadro de mensaje donde estabas escribiendo. KIPic nunca pulsa Intro.",
    macArm: "Descargar para Mac", macArmNote: "chip de Apple", macIntel: "Mac con Intel", macApple: "Mac con chip de Apple", windows: "Descargar para Windows", windowsSoon: "Windows: muy pronto",
    fine: "Gratis y de código abierto. macOS 12 o posterior.", demo: "KIPic pegando una imagen en un chat",
    chat1: "¿Idea para el cartel del sábado?", chat2: "Un segundo, te enseño", chatInput: "Mensaje", placeholder: "Describe la imagen",
    movesTitle: "Tres pasos", move1: "Abre el panel sobre cualquier aplicación.", move2: "Escribe lo que quieres ver, con tus palabras.", move3: "Haz clic en una imagen para pegarla, o arrástrala a donde quieras.",
    langTitle: "Escribe como hablas", langText: "El idioma de tu texto se detecta en tu ordenador y se traduce antes de enviarse. Los modelos de traducción locales cubren 44 idiomas y funcionan sin conexión.",
    keysTitle: "Tus claves, o ninguna", keysText: "Usa Gemini, OpenAI, Hugging Face o el nivel gratuito diario de Cloudflare con tu propia clave, o ejecuta un modelo en tu ordenador. KIPic los prueba en el orden que elijas y pasa al siguiente cuando uno se agota.",
    privacyTitle: "Nadie en medio", privacyText: "Las claves se quedan en el llavero de tu sistema y solo van al servicio al que pertenecen. No hay cuenta, servidor ni seguimiento de KIPic.",
    releases: "Todas las versiones", license: "Licencia MIT", language: "Idioma",
  },
  ru: {
    title: "KIPic: опиши, нажми — и картинка в чате",
    source: "Исходный код", headline: "Опиши. Нажми. Уже в чате.",
    lede: "Небольшая панель, которая открывается сочетанием клавиш. Напиши несколько слов на любом языке, выбери одну из четырёх картинок — и она окажется в поле сообщения, где ты печатал. KIPic никогда не нажимает Enter.",
    macArm: "Скачать для Mac", macArmNote: "чип Apple", macIntel: "Mac с Intel", macApple: "Mac с чипом Apple", windows: "Скачать для Windows", windowsSoon: "Windows: скоро",
    fine: "Бесплатно и с открытым кодом. macOS 12 и новее.", demo: "KIPic вставляет картинку в чат",
    chat1: "Есть идея для афиши на субботу?", chat2: "Секунду, покажу", chatInput: "Сообщение", placeholder: "Опиши картинку",
    movesTitle: "Три действия", move1: "Открой панель поверх любого приложения.", move2: "Напиши своими словами, что хочешь увидеть.", move3: "Нажми на картинку, чтобы вставить, или перетащи её куда угодно.",
    langTitle: "Пиши так, как говоришь", langText: "Язык запроса определяется на твоём компьютере, и запрос переводится до отправки. Локальные модели перевода знают 44 языка и работают без интернета.",
    keysTitle: "Свои ключи или вообще без них", keysText: "Gemini, OpenAI, Hugging Face или бесплатный дневной лимит Cloudflare с твоим ключом — или модель прямо на компьютере. KIPic пробует их в выбранном порядке и переходит к следующему, когда лимит кончается.",
    privacyTitle: "Никого посередине", privacyText: "Ключи хранятся в системной связке ключей и уходят только в свой сервис. У KIPic нет аккаунтов, сервера и слежки.",
    releases: "Все версии", license: "Лицензия MIT", language: "Язык",
  },
  ja: {
    title: "KIPic：書いて、クリックすれば、もうチャットに",
    source: "ソースコード", headline: "書いて、クリック。もうチャットに。",
    lede: "ショートカットで開く小さなパネル。どの言語でも数語書いて、最大4枚の画像から1枚を選ぶと、入力中のメッセージ欄に貼り付けられます。Enter は押しません。",
    macArm: "Mac 版をダウンロード", macArmNote: "Apple チップ", macIntel: "Intel 搭載 Mac", macApple: "Apple チップ搭載 Mac", windows: "Windows 版をダウンロード", windowsSoon: "Windows 版は準備中",
    fine: "無料・オープンソース。macOS 12 以降。", demo: "KIPic がチャットに画像を貼り付ける様子",
    chat1: "土曜のポスター、何かいい案ある？", chat2: "ちょっと待って、見せるね", chatInput: "メッセージ", placeholder: "画像を説明",
    movesTitle: "3つの操作", move1: "どのアプリの上でもパネルを開く。", move2: "見たいものを自分の言葉で書く。", move3: "画像をクリックして貼り付け、またはどこへでもドラッグ。",
    langTitle: "話すように書く", langText: "入力の言語はお使いのコンピュータ上で判定され、送信前に翻訳されます。ローカル翻訳モデルは44言語に対応し、オフラインで動きます。",
    keysTitle: "自分のキーで、またはキーなしで", keysText: "Gemini、OpenAI、Hugging Face、Cloudflare の無料枠を自分のキーで使うか、モデルを自分のコンピュータで動かせます。選んだ順に試し、上限に達したら次へ移ります。",
    privacyTitle: "間に誰もいない", privacyText: "キーはシステムのキーチェーンに保存され、対応するサービスにだけ送られます。KIPic のアカウント、サーバー、トラッキングはありません。",
    releases: "すべてのリリース", license: "MIT ライセンス", language: "言語",
  },
  zh: {
    title: "KIPic：描述、点击，图片就在聊天里",
    source: "源代码", headline: "描述一下，点一下，就在聊天里。",
    lede: "一个用快捷键打开的小面板。用任何语言写几个词，从最多四张图片中选一张，它就会出现在你正在输入的消息框里。KIPic 从不替你按回车。",
    macArm: "下载 Mac 版", macArmNote: "Apple 芯片", macIntel: "Intel 芯片 Mac", macApple: "Apple 芯片 Mac", windows: "下载 Windows 版", windowsSoon: "Windows 版即将推出",
    fine: "免费开源。需要 macOS 12 或更高版本。", demo: "KIPic 把图片粘贴到聊天中",
    chat1: "周六的海报有想法吗？", chat2: "等一下，给你看", chatInput: "消息", placeholder: "描述图片",
    movesTitle: "三步", move1: "在任何应用上方打开面板。", move2: "用自己的话写下想看到的画面。", move3: "点击图片即可粘贴，也可以拖到任何地方。",
    langTitle: "怎么说就怎么写", langText: "提示词的语言在你的电脑上识别，并在发送前翻译。本地翻译模型支持 44 种语言，可离线使用。",
    keysTitle: "用你自己的密钥，或者不用密钥", keysText: "用你自己的密钥使用 Gemini、OpenAI、Hugging Face 或 Cloudflare 的每日免费额度，也可以在自己的电脑上运行模型。KIPic 按你设定的顺序尝试，额度用完就换下一个。",
    privacyTitle: "中间没有别人", privacyText: "密钥保存在系统钥匙串中，只发送给对应的服务。KIPic 没有账号、服务器或跟踪。",
    releases: "所有版本", license: "MIT 许可证", language: "语言",
  },
  ar: {
    title: "KIPic: صِف، انقر، وتظهر في المحادثة",
    source: "الشيفرة المصدرية", headline: "صِف. انقر. وها هي في المحادثة.",
    lede: "لوحة صغيرة تُفتح باختصار لوحة المفاتيح. اكتب بضع كلمات بأي لغة، واختر صورة من أربع صور كحد أقصى، فتُلصق في مربع الرسالة الذي كنت تكتب فيه. لا يضغط KIPic مفتاح الإدخال أبدًا.",
    macArm: "تنزيل لنظام Mac", macArmNote: "شريحة Apple", macIntel: "Mac بمعالج Intel", macApple: "Mac بشريحة Apple", windows: "تنزيل لنظام Windows", windowsSoon: "Windows: قريبًا",
    fine: "مجاني ومفتوح المصدر. macOS 12 أو أحدث.", demo: "KIPic يلصق صورة في محادثة",
    chat1: "فكرة لملصق يوم السبت؟", chat2: "لحظة، سأريك", chatInput: "رسالة", placeholder: "صِف الصورة",
    movesTitle: "ثلاث خطوات", move1: "افتح اللوحة فوق أي تطبيق.", move2: "اكتب ما تريد رؤيته بكلماتك.", move3: "انقر على صورة لتلصقها، أو اسحبها إلى أي مكان.",
    langTitle: "اكتب كما تتكلم", langText: "تُكتشف لغة طلبك على جهازك ويُترجم قبل إرساله. تغطي نماذج الترجمة المحلية 44 لغة وتعمل دون اتصال.",
    keysTitle: "مفاتيحك، أو بلا مفاتيح", keysText: "استخدم Gemini أو OpenAI أو Hugging Face أو الحصة اليومية المجانية من Cloudflare بمفتاحك، أو شغّل نموذجًا على جهازك. يجربها KIPic بالترتيب الذي تختاره وينتقل إلى التالي حين تنفد حصة أحدها.",
    privacyTitle: "لا أحد في المنتصف", privacyText: "تبقى المفاتيح في سلسلة مفاتيح نظامك ولا تُرسل إلا إلى الخدمة التي تخصها. لا حساب ولا خادم ولا تتبع لدى KIPic.",
    releases: "كل الإصدارات", license: "رخصة MIT", language: "اللغة",
  },
};

for (const l of Object.keys(S)) Object.assign(T[l], S[l]);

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
const supported = Object.keys(T);
const pick = () => {
  const saved = localStorage.getItem("lang");
  if (saved && T[saved]) return saved;
  for (const l of navigator.languages ?? [navigator.language]) {
    const code = l.toLowerCase().split("-")[0];
    if (T[code]) return code;
  }
  return "en";
};
let lang = pick();
const t = (k) => T[lang][k] ?? T.en[k];

function translate() {
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  document.title = t("title");
  for (const el of document.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
  for (const el of document.querySelectorAll("[data-i18n-aria]")) el.setAttribute("aria-label", t(el.dataset.i18nAria));
  prompt.dataset.placeholder = t("placeholder");
  drawDownloads();
  drawStatus();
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
const select = document.getElementById("lang");
select.value = lang;
select.addEventListener("change", () => {
  lang = select.value;
  localStorage.setItem("lang", lang);
  translate();
});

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
  prompt.dir = item.lang === "ar" ? "rtl" : "ltr";
  panel.classList.remove("grown");
  pointer.style.opacity = "0";
  await wait(500);
  panel.classList.remove("away");
  await wait(450);
  // Yazı.
  prompt.classList.add("typing");
  for (const ch of [...item.text]) {
    prompt.textContent += ch;
    await wait(item.lang === "ja" || item.lang === "zh" ? 110 : 42);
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
  if (reduced) {
    prompt.textContent = PROMPTS[0].text;
    panel.classList.add("grown");
    shots.forEach((s, i) => { s.classList.add("ready"); s.innerHTML = scene("cat", i); });
    return;
  }
  // Sayfanın diliyle başla, sonra hepsini dolaş.
  let i = Math.max(0, PROMPTS.findIndex((p) => p.lang === lang));
  for (;;) {
    await ready();
    await round(PROMPTS[i % PROMPTS.length]);
    i++;
  }
}

translate();
void loadRelease();
void loadArch();
void loop();
