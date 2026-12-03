#!/usr/bin/env python3
"""Writes the README artwork: banner-light.svg, banner-dark.svg, banner.svg (follows the viewer's theme) and icon.svg.

    python3 -I -B assets/make_assets.py
    pnpm dlx @resvg/resvg-js-cli --fit-width 1280 assets/banner-dark.svg assets/social-preview.png

VOID's own look: neon magenta and cyan on a night sky, the pixel brain as the mark. Every value is fixed, so two
runs write the same bytes (the stars come from a fixed-seed generator, not randomness).
"""

from pathlib import Path

HERE = Path(__file__).resolve().parent
W, H = 1280, 640

# Night for dark, lavender paper for light; the neon keeps its hue in both.
THEMES = {
    "dark": dict(bg="#07060d", bg2="#120f22", ink="#ecebf5", soft="#a7a3c2", magenta="#d24bff", cyan="#3ff2ff",
                 blue="#4aa8ff", green="#39ff88", card="#120f22", line="#2f2550", star="#ecebf5", grid="#b06bff",
                 glow="url(#glow)"),
    "light": dict(bg="#f6f3fc", bg2="#e9e2f7", ink="#17122b", soft="#57506e", magenta="#a514d6", cyan="#0d8fa3",
                  blue="#1f63c4", green="#0a8445", card="#ffffff", line="#d6cbee", star="#b9addb", grid="#a514d6",
                  glow="none"),
}

MONO = "'JetBrains Mono', 'DejaVu Sans Mono', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
# A monospace glyph's advance, as a fraction of the font size: chips are sized from it.
ADVANCE = 0.61

# The mark: a neon pixel brain, one character per pixel, as VOID.brr draws its logo.
BRAIN_PALETTE = {"c": "#3ff2ff", "k": "#2a0e3e", "m": "#ff3fd8", "p": "#b03cff"}
BRAIN = [
    "....mmmmmm......",
    "..mmppmmppmm....",
    ".mppmmcmmppmmm..",
    "mmpmmmcmmmpmmmm.",
    "mpmmcmmmmcmmppm.",
    "mmmcmmpmmmcmmpmm",
    "mpmmmmpmmmmcmmpm",
    "mmpcmmmpmmmmcpmm",
    ".mmpmmcmmmpmmmm.",
    "..mmmpmmmcmmpm..",
    "...mmmmmmmmmm...",
    ".....kmm.mmk....",
    "......mmmm......",
]

LANGUAGES = [["APL", "Befunge", "Piet", "Forth"], ["Wenyan", "LOLCODE", "INTERCAL", "Malbolge"],
             ["Shakespeare", "Whitespace", "Thue", "+ 9 more"]]
TARGETS = ["HTML + CSS", "behaviour", "SVG", "PNG"]
PROMISES = ["pure: no I/O", "step budgets", "no floats", "same bytes"]
TAGLINE = ["UI components in any language, mixed in one screen,",
           "rendered to HTML, CSS, SVG and PNG. Pure Rust."]
TITLE = "VOID engine"
ALT = "VOID engine: UI components in any language, mixed in one screen, rendered to HTML, CSS, SVG and PNG. Pure Rust."

# A fixed-seed linear congruential generator (Numerical Recipes' constants) places the stars.
SEED, LCG_A, LCG_C, LCG_M = 2026, 1664525, 1013904223, 2**32
STARS = 90


def brain(x: int, y: int, px: int) -> str:
    """The mark, one rectangle per pixel run of a colour."""
    out = []
    for row, line in enumerate(BRAIN):
        col = 0
        while col < len(line):
            ch, start = line[col], col
            while col < len(line) and line[col] == ch:
                col += 1
            if ch != ".":
                out.append(f'<rect x="{x + start * px}" y="{y + row * px}" width="{(col - start) * px}" '
                           f'height="{px}" fill="{BRAIN_PALETTE[ch]}"/>')
    return "".join(out)


def stars() -> str:
    state, out = SEED, []
    for i in range(STARS):
        coords = []
        for _ in range(2):
            state = (LCG_A * state + LCG_C) % LCG_M
            coords.append(state)
        x, y = coords[0] % W, coords[1] % (H // 2 + 60)
        r = 1.6 if i % 7 == 0 else 1
        out.append(f'<circle class="star" cx="{x}" cy="{y}" r="{r}" opacity="{0.35 + (i % 5) * 0.13:.2f}"/>')
    return "".join(out)


def grid() -> str:
    """A neon floor fading into the horizon."""
    horizon, out = 566, []
    for i, y in enumerate((horizon, 578, 594, 614, 638)):
        out.append(f'<line x1="0" y1="{y}" x2="{W}" y2="{y}" opacity="{0.18 + i * 0.08:.2f}"/>')
    for i in range(-10, 11):
        out.append(f'<line x1="{W // 2 + i * 40}" y1="{horizon}" x2="{W // 2 + i * 190}" y2="{H}" opacity="0.28"/>')
    return f'<g class="grid" stroke-width="1.5">{"".join(out)}</g>'


def chip(x: float, y: float, text: str, cls: str, size: int = 17, height: int = 34) -> tuple[str, float]:
    w = 28 + len(text) * size * ADVANCE
    return (f'<rect class="{cls}" x="{x:.0f}" y="{y}" width="{w:.0f}" height="{height}" rx="{height // 2}"/>'
            f'<text class="{cls}-t" x="{x + w / 2:.0f}" y="{y + height * 0.66:.0f}" text-anchor="middle" '
            f'font-size="{size}">{text}</text>', w)


def flow() -> str:
    """Programs in many languages become one IR, which every target draws."""
    out, x0, y0, ir_x, ir_y = [], 96, 408, 760, 458
    for r, row in enumerate(LANGUAGES):
        x, y = x0, y0 + r * 50
        for name in row:
            svg, w = chip(x, y, name, "lang")
            out.append(svg)
            x += w + 12
        out.append(f'<path class="wire" d="M {x - 6:.0f} {y + 17} C {x + 60:.0f} {y + 17}, {ir_x - 110} {ir_y}, '
                   f'{ir_x - 44} {ir_y}"/>')
    out.append(f'<rect class="ir" x="{ir_x - 44}" y="{ir_y - 34}" width="88" height="68" rx="14"/>'
               f'<text class="ir-t" x="{ir_x}" y="{ir_y + 10}" text-anchor="middle" font-size="28" '
               f'font-weight="700">IR</text>')
    tx, ty = 900, 368
    for i, name in enumerate(TARGETS):
        y = ty + i * 46
        out.append(f'<path class="wire" d="M {ir_x + 44} {ir_y} C {ir_x + 90} {ir_y}, {tx - 50} {y + 17}, {tx} {y + 17}"/>')
        out.append(chip(tx, y, name, "target")[0])
    return "".join(out)


def promises() -> str:
    out, x = [], 272
    for text in PROMISES:
        svg, w = chip(x, 316, text, "promise", size=16, height=30)
        out.append(svg)
        x += w + 10
    return "".join(out)


def body() -> str:
    lines = "".join(f'<text class="soft" x="272" y="{238 + i * 36}" font-size="25">{t}</text>'
                    for i, t in enumerate(TAGLINE))
    return f"""
  <defs>
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" class="sky0"/><stop offset="1" class="sky1"/></linearGradient>
    <filter id="glow" x="-20%" y="-40%" width="140%" height="180%"><feGaussianBlur stdDeviation="6" result="b"/>
      <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
  </defs>
  <rect width="{W}" height="{H}" fill="url(#sky)"/>
  {stars()}
  {grid()}
  <g class="glow">{brain(96, 92, 10)}</g>
  <g font-family="{MONO}">
    <text class="title glow" x="272" y="180" font-size="88" font-weight="700" letter-spacing="-2">{TITLE}</text>
    {lines}
    {promises()}
    {flow()}
  </g>
"""


def css(t: dict) -> str:
    return (f".sky0{{stop-color:{t['bg']}}}.sky1{{stop-color:{t['bg2']}}}.star{{fill:{t['star']}}}"
            f".grid{{stroke:{t['grid']}}}.glow{{filter:{t['glow']}}}.title{{fill:{t['magenta']}}}"
            f".soft{{fill:{t['soft']}}}.lang{{fill:{t['card']};stroke:{t['cyan']};stroke-width:1.5}}"
            f".lang-t{{fill:{t['ink']}}}.target{{fill:{t['card']};stroke:{t['green']};stroke-width:1.5}}"
            f".target-t{{fill:{t['green']}}}.promise{{fill:none;stroke:{t['line']};stroke-width:1.5}}"
            f".promise-t{{fill:{t['blue']}}}.wire{{fill:none;stroke:{t['magenta']};stroke-width:2;"
            f"stroke-dasharray:3 6;stroke-linecap:round}}.ir{{fill:{t['card']};stroke:{t['magenta']};stroke-width:3}}"
            f".ir-t{{fill:{t['magenta']}}}")


def banner(style: str) -> str:
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" '
            f'aria-label="{ALT}">\n  <style>{style}</style>{body()}</svg>\n')


def icon() -> str:
    px, size = 3, 64
    x, y = (size - 16 * px) // 2, (size - 13 * px) // 2
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}" '
            f'role="img" aria-label="VOID engine">\n  <rect width="{size}" height="{size}" rx="14" fill="#07060d"/>'
            f'{brain(x, y, px)}</svg>\n')


def main() -> None:
    dark, light = css(THEMES["dark"]), css(THEMES["light"])
    (HERE / "banner-dark.svg").write_text(banner(dark))
    (HERE / "banner-light.svg").write_text(banner(light))
    (HERE / "banner.svg").write_text(banner(f"{light}@media (prefers-color-scheme: dark){{{dark}}}"))
    (HERE / "icon.svg").write_text(icon())


if __name__ == "__main__":
    main()
