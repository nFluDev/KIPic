"""DMG penceresinin arka planı: 540x340 (1x) ve 1080x680 (2x). Yazı yok (8 dilde de anlaşılır):
yalnız iki simgenin arkasında yumuşak ışık ve aralarında amber ok.

Finder etiket rengini sistem temasına göre seçer (açıkta siyah, koyuda beyaz) ve değiştirilemez;
bu yüzden arka plan orta tonda tutulur: iki renk de okunur kalır.
"""
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter

W, H = 540, 340
APP_X, APPS_X, ICON_Y = 150, 390, 160
AMBER = (255, 178, 36)


def render(scale: int) -> Image.Image:
    s = scale * 2  # çizim iki kat büyük, sonra küçültülür (pürüzsüz kenar)
    w, h = W * s, H * s
    top, bottom = (143, 150, 163), (111, 118, 131)
    col = Image.new("RGB", (1, h))
    for y in range(h):
        t = y / (h - 1)
        col.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    img = col.resize((w, h)).convert("RGBA")

    # İki simgenin arkasında yumuşak beyaz ışık.
    glow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    for x in (APP_X, APPS_X):
        r = 92 * s
        gd.ellipse((x * s - r, ICON_Y * s - r, x * s + r, ICON_Y * s + r), fill=(255, 255, 255, 46))
    img.alpha_composite(glow.filter(ImageFilter.GaussianBlur(34 * s)))

    # Kenarlara hafif kararma.
    vig = Image.new("L", (w, h), 0)
    ImageDraw.Draw(vig).ellipse((-w * 0.18, -h * 0.35, w * 1.18, h * 1.35), fill=255)
    vig = vig.filter(ImageFilter.GaussianBlur(60 * s))
    dark = Image.new("RGBA", (w, h), (20, 24, 32, 70))
    dark.putalpha(ImageChops.invert(vig).point(lambda v: v * 70 // 255))
    img.alpha_composite(dark)

    # Ok: noktalı yay + uç. Simgelerin ortasından değil, aralarından geçer.
    x0, x1 = (APP_X + 74) * s, (APPS_X - 74) * s
    y = ICON_Y * s
    arrow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    ad = ImageDraw.Draw(arrow)
    n, dot = 6, 3.4 * s
    for i in range(n):
        t = i / (n - 1)
        cx = x0 + (x1 - 34 * s - x0) * t
        cy = y - 2 * s - 12 * s * (1 - (2 * t - 1) ** 2)
        ad.ellipse((cx - dot, cy - dot, cx + dot, cy + dot), fill=AMBER + (255,))
    # Ok ucu (yuvarlak köşeli ">")
    tip = x1
    head = [(tip - 22 * s, y - 21 * s), (tip, y - 2 * s), (tip - 22 * s, y + 17 * s)]
    ad.line(head, fill=AMBER + (255,), width=int(7 * s), joint="curve")
    for px, py in (head[0], head[2]):
        ad.ellipse((px - 3.5 * s, py - 3.5 * s, px + 3.5 * s, py + 3.5 * s), fill=AMBER + (255,))
    ad.ellipse((tip - 3.5 * s, y - 2 * s - 3.5 * s, tip + 3.5 * s, y - 2 * s + 3.5 * s), fill=AMBER + (255,))
    halo = arrow.filter(ImageFilter.GaussianBlur(7 * s))
    halo.putalpha(halo.getchannel("A").point(lambda v: min(255, v * 2 // 3)))
    img.alpha_composite(halo)
    img.alpha_composite(arrow)
    return img.resize((W * scale, H * scale), Image.LANCZOS).convert("RGB")


if __name__ == "__main__":
    out = sys.argv[1]
    render(1).save(f"{out}/arkaplan.png", dpi=(72, 72))
    render(2).save(f"{out}/arkaplan@2x.png", dpi=(144, 144))
