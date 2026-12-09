#!/usr/bin/env python3
"""Güncelleme bildirimi (latest.json) — tauri-plugin-updater'ın beklediği biçim.

  parca <platform> <indirme-adresi> <imza-dosyası> <çıktı.json>
      Tek platformun parçası (ör. darwin-x86_64, darwin-aarch64, windows-x86_64).
  birlestir <sürüm> <çıktı.json> <parça.json>...
      Parçalar tek latest.json olur; notlar ve tarih eklenir. Parça yerine tam bir latest.json da
      verilebilir (platformları alınır; ör. sürümde zaten olan Windows parçası korunsun).
"""
import datetime
import json
import sys


def parca(platform, url, sig_path, out):
    with open(sig_path, encoding="utf-8") as f:
        signature = f.read().strip()
    with open(out, "w", encoding="utf-8") as f:
        json.dump({platform: {"signature": signature, "url": url}}, f, indent=2)


def birlestir(version, out, parts):
    platforms = {}
    for path in parts:
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        platforms.update(data.get("platforms", data) if "version" in data else data)
    if not platforms:
        sys.exit("parça yok")
    data = {
        "version": version,
        "notes": "",
        "pub_date": datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z"),
        "platforms": platforms,
    }
    with open(out, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2)


if __name__ == "__main__":
    if len(sys.argv) == 6 and sys.argv[1] == "parca":
        parca(*sys.argv[2:])
    elif len(sys.argv) >= 4 and sys.argv[1] == "birlestir":
        birlestir(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        sys.exit(__doc__)
