"""DMG penceresinin arka planı: 540x340 (1x) ve 1080x680 (2x). Yazı yok (8 dilde anlaşılır).

Sarımsı amber zemin (uygulamanın vurgu rengi), beyaz bulanık "bokeh" daireleri, iki simgenin
arkasında yumuşak ışık ve aralarında beyaz noktalı ok.

Finder etiket rengini sistem temasına göre seçer (açıkta siyah, koyuda beyaz) ve değiştirilemez;
zemin etiketlerin durduğu yerde orta tonda (parlaklık ~0,2) tutulur: iki renk de okunur kalır.
"""
import random
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter

W, H = 540, 340
APP_X, APPS_X, ICON_Y = 150, 390, 160
TOP, BOTTOM = (242, 184, 52), (160, 92, 8)


def gradient(w, h):
    """Sol üstten sağ alta çapraz geçiş."""
    base = Image.new("RGB", (256, 256))
    px = base.load()
    for y in range(256):
        for x in range(256):
            t = (0.38 * x + 0.62 * y) / 255
            t = t * t * (3 - 2 * t) * 0.85 + t * 0.15  # yumuşak geçiş
            px[x, y] = tuple(round(a + (b - a) * t) for a, b in zip(TOP, BOTTOM))
    return base.resize((w, h), Image.BICUBIC).convert("RGBA")


def bokeh(w, h, s):
    """Beyaz bulanık daireler; simgelerin ve etiketlerin olduğu yerden uzak."""
    rnd = random.Random(7)
    keep = [(APP_X, ICON_Y, 92), (APPS_X, ICON_Y, 92)]
    # (yarıçap, doluluk, kenar parlaklığı, bulanıklık)
    kinds = [(58, 0.10, 0.10, 7), (40, 0.12, 0.14, 4), (26, 0.14, 0.2, 2.2), (15, 0.17, 0.26, 1.4), (9, 0.2, 0.28, 0.9)]
    layers = {}
    for radius, fill, rim, blur in kinds:
        layer = layers.setdefault(blur, Image.new("RGBA", (w, h), (0, 0, 0, 0)))
        d = ImageDraw.Draw(layer)
        count = {58: 3, 40: 4, 26: 5, 15: 6, 9: 7}[radius]
        placed = 0
        while placed < count:
            x, y = rnd.uniform(-20, W + 20), rnd.uniform(-20, H + 20)
            if any((x - kx) ** 2 + (y - ky) ** 2 < (kr + radius * 0.6) ** 2 for kx, ky, kr in keep):
                continue
            r = radius * rnd.uniform(0.8, 1.2) * s
            a = rnd.uniform(0.7, 1.15)
            d.ellipse((x * s - r, y * s - r, x * s + r, y * s + r),
                      fill=(255, 255, 255, int(255 * fill * a)),
                      outline=(255, 255, 255, int(255 * rim * a)), width=max(1, int(1.6 * s)))
            placed += 1
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    for blur, layer in layers.items():
        out.alpha_composite(layer.filter(ImageFilter.GaussianBlur(blur * s)))
    return out


def render(scale: int) -> Image.Image:
    s = scale * 2  # çizim iki kat büyük, sonra küçültülür (pürüzsüz kenar)
    w, h = W * s, H * s
    img = gradient(w, h)
    img.alpha_composite(bokeh(w, h, s))

    # İki simgenin arkasında yumuşak ışık.
    glow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    for x in (APP_X, APPS_X):
        r = 84 * s
        gd.ellipse((x * s - r, ICON_Y * s - r, x * s + r, ICON_Y * s + r), fill=(255, 244, 214, 70))
    img.alpha_composite(glow.filter(ImageFilter.GaussianBlur(30 * s)))

    # Kenarlara hafif kararma.
    vig = Image.new("L", (w, h), 0)
    ImageDraw.Draw(vig).ellipse((-w * 0.2, -h * 0.4, w * 1.2, h * 1.4), fill=255)
    vig = vig.filter(ImageFilter.GaussianBlur(60 * s))
    dark = Image.new("RGBA", (w, h), (70, 36, 0, 0))
    dark.putalpha(ImageChops.invert(vig).point(lambda v: v * 80 // 255))
    img.alpha_composite(dark)

    # Ok: beyaz noktalı yay + uç.
    x0, x1 = (APP_X + 74) * s, (APPS_X - 74) * s
    y = ICON_Y * s
    arrow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    ad = ImageDraw.Draw(arrow)
    white = (255, 255, 255, 255)
    n, dot = 6, 3.4 * s
    for i in range(n):
        t = i / (n - 1)
        cx = x0 + (x1 - 34 * s - x0) * t
        cy = y - 2 * s - 12 * s * (1 - (2 * t - 1) ** 2)
        ad.ellipse((cx - dot, cy - dot, cx + dot, cy + dot), fill=white)
    tip = x1
    head = [(tip - 22 * s, y - 21 * s), (tip, y - 2 * s), (tip - 22 * s, y + 17 * s)]
    ad.line(head, fill=white, width=int(7 * s), joint="curve")
    for px, py in (head[0], head[1], head[2]):
        ad.ellipse((px - 3.5 * s, py - 3.5 * s, px + 3.5 * s, py + 3.5 * s), fill=white)
    shadow = Image.new("RGBA", (w, h), (90, 46, 0, 0))
    shadow.putalpha(arrow.getchannel("A").point(lambda v: v * 95 // 255))
    shadow = ImageChops.offset(shadow, 0, int(2.5 * s)).filter(ImageFilter.GaussianBlur(4 * s))
    img.alpha_composite(shadow)
    img.alpha_composite(arrow)
    return img.resize((W * scale, H * scale), Image.LANCZOS).convert("RGB")


if __name__ == "__main__":
    out = sys.argv[1]
    render(1).save(f"{out}/arkaplan.png", dpi=(72, 72))
    render(2).save(f"{out}/arkaplan@2x.png", dpi=(144, 144))
