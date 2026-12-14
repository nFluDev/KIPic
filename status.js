// Deneme durumu: docs/PLAN.md'deki deneme kayıtlarından (main dalı). Güncellerken tarih ve sürümü de değiştir.
// ok = denendi, çalışıyor · bad = denendi, çalışmıyor · none = denenmedi. Sütunlar: Intel Mac, Apple çipli Mac, Windows.
export const CHECKED = { date: "2026-12-14", version: "0.2.2" };

export const ROWS = [
  ["open", "ok", "none", "none"],
  ["copy", "ok", "none", "none"],
  ["drag", "none", "none", "none"],
  ["pin", "none", "none", "none"],
  ["cf", "ok", "none", "none"],
  ["keys", "none", "none", "none"],
  ["local", "ok", "none", "none", "cpu"],
  ["gpu", "bad", "none", "none", "amd"],
  ["large", "none", "none", "none"],
  ["online", "ok", "none", "none"],
  ["offline", "ok", "none", "none", "checked"],
  ["deepl", "none", "none", "none"],
  ["ui", "ok", "none", "none"],
  ["login", "ok", "none", "none"],
  ["install", "ok", "none", "none", "openAnyway"],
  ["updCheck", "ok", "none", "none"],
  ["updInstall", "none", "none", "none"],
  ["history", "none", "none", "none"],
];
