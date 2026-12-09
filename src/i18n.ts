// Diller: locales/*.json (Rust ile ortak). Yeni dil için yalnız dosya eklemek yeter.
// Sayfadaki sabit metinler data-i18n* öznitelikleriyle, kalanlar t() ile yazılır.

type Table = Record<string, string>;
const files = import.meta.glob<Table>("../locales/*.json", { eager: true, import: "default" });

export const locales: Record<string, Table> = Object.fromEntries(
  Object.entries(files).map(([path, table]) => [path.replace(/^.*\/(\w+)\.json$/, "$1"), table]),
);
// Seçim listelerinde kodla sıralı.
export const codes = Object.keys(locales).sort();

let current = "en";
export const lang = () => current;
export const nameOf = (code: string) => locales[code]?.["meta.name"] ?? code;

export function t(key: string, vars: Record<string, string | number> = {}) {
  const text = locales[current]?.[key] || locales.en?.[key] || key;
  return text.replace(/\{(\w+)\}/g, (all, name: string) => (name in vars ? String(vars[name]) : all));
}

/** "de-AT", "zh-Hans-CN" gibi etiketlerden ilk desteklenen dil; yoksa İngilizce. */
export function match(tags: readonly string[]) {
  for (const tag of tags) {
    const primary = tag.split(/[-_]/)[0].toLowerCase();
    if (locales[primary]) return primary;
  }
  return "en";
}

const attributes = { label: "aria-label", title: "title", placeholder: "placeholder", hint: "data-hint" } as const;

/** Sayfadaki data-i18n (metin) ve data-i18n-label/title/placeholder/hint öznitelikleri. */
export function translatePage(root: ParentNode = document) {
  root.querySelectorAll<HTMLElement>("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n!)));
  for (const [suffix, attribute] of Object.entries(attributes)) {
    const data = `i18n${suffix[0].toUpperCase()}${suffix.slice(1)}`;
    root.querySelectorAll<HTMLElement>(`[data-i18n-${suffix}]`).forEach((el) => el.setAttribute(attribute, t(el.dataset[data]!)));
  }
}

export function setLang(code: string) {
  current = locales[code] ? code : "en";
  const html = document.documentElement;
  html.lang = current;
  html.dir = locales[current]["meta.dir"] === "rtl" ? "rtl" : "ltr";
  translatePage();
}

// Sayılar, birimler ve saatler dilin kendi biçimiyle (Intl).
export const number = (value: number, options: Intl.NumberFormatOptions = {}) =>
  new Intl.NumberFormat(current, options).format(value);
export const gigabytes = (bytes: number) =>
  number(bytes / 1e9, { style: "unit", unit: "gigabyte", minimumFractionDigits: 1, maximumFractionDigits: 1 });
export const percent = (part: number) => number(part, { style: "percent" });
export const duration = (seconds: number) =>
  seconds >= 60
    ? number(seconds / 60, { style: "unit", unit: "minute", unitDisplay: "short" })
    : number(seconds, { style: "unit", unit: "second", unitDisplay: "short" });
export const clockTime = (date: Date) => date.toLocaleTimeString(current, { hour: "2-digit", minute: "2-digit" });
export const megabytes = (bytes: number) =>
  bytes >= 1e9 ? gigabytes(bytes) : number(bytes / 1e6, { style: "unit", unit: "megabyte", maximumFractionDigits: 0 });

/** Dil adı: `inside` dilinde yazılmış `code` dilinin adı (Intl); bilinmezse kod. */
export function languageName(code: string, inside = current) {
  try {
    const name = new Intl.DisplayNames([inside], { type: "language", fallback: "none" }).of(code);
    return name ? name.charAt(0).toLocaleUpperCase(inside) + name.slice(1) : code;
  } catch {
    return code;
  }
}
