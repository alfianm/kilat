#!/usr/bin/env python3
"""Buat ikon Kilat (petir kuning di kotak gelap membulat) tanpa dependency.

Menulis PNG 1024x1024 dengan zlib (stdlib), lalu iconset + .icns lewat
`sips` dan `iconutil` bawaan macOS.

Pemakaian: python3 script/make-icon.py
Hasil: crates/kilat-app/assets/icon.png dan crates/kilat-app/assets/AppIcon.icns
"""

import struct
import subprocess
import tempfile
import zlib
from pathlib import Path

SIZE = 1024
ASSETS = Path(__file__).resolve().parent.parent / "crates" / "kilat-app" / "assets"

BACKGROUND = (0x28, 0x2C, 0x34)
ACCENT = (0xFF, 0xD7, 0x00)
# Petir: poligon dalam koordinat 0..1.
BOLT = [
    (0.58, 0.10), (0.26, 0.56), (0.47, 0.56), (0.40, 0.90),
    (0.74, 0.42), (0.53, 0.42), (0.62, 0.10),
]
RADIUS = 0.22  # sudut membulat (fraksi ukuran)
MARGIN = 0.06


def inside_rounded_rect(x: float, y: float) -> bool:
    lo, hi = MARGIN, 1 - MARGIN
    if not (lo <= x <= hi and lo <= y <= hi):
        return False
    r = RADIUS * (hi - lo)
    cx = min(max(x, lo + r), hi - r)
    cy = min(max(y, lo + r), hi - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def inside_polygon(x: float, y: float, points) -> bool:
    inside = False
    j = len(points) - 1
    for i, (xi, yi) in enumerate(points):
        xj, yj = points[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            inside = not inside
        j = i
    return inside


def pixel(px: int, py: int) -> bytes:
    # Supersampling 2x2 untuk tepi halus.
    covered_bg = covered_bolt = 0
    for sx in (0.25, 0.75):
        for sy in (0.25, 0.75):
            x = (px + sx) / SIZE
            y = (py + sy) / SIZE
            if inside_rounded_rect(x, y):
                covered_bg += 1
                if inside_polygon(x, y, BOLT):
                    covered_bolt += 1
    if covered_bg == 0:
        return bytes((0, 0, 0, 0))
    t = covered_bolt / max(covered_bg, 1)
    rgb = tuple(round(b + (a - b) * t) for a, b in zip(ACCENT, BACKGROUND))
    alpha = round(255 * covered_bg / 4)
    return bytes((*rgb, alpha))


def write_png(path: Path) -> None:
    rows = []
    for py in range(SIZE):
        row = bytearray(b"\x00")
        for px in range(SIZE):
            row += pixel(px, py)
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    png = ASSETS / "icon.png"
    write_png(png)
    with tempfile.TemporaryDirectory() as tmp:
        iconset = Path(tmp) / "AppIcon.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                px = size * scale
                name = f"icon_{size}x{size}{'@2x' if scale == 2 else ''}.png"
                subprocess.run(
                    ["sips", "-z", str(px), str(px), str(png), "--out", str(iconset / name)],
                    check=True,
                    capture_output=True,
                )
        subprocess.run(
            ["iconutil", "-c", "icns", str(iconset), "-o", str(ASSETS / "AppIcon.icns")],
            check=True,
        )
    print(f"ikon ditulis ke {ASSETS}")


if __name__ == "__main__":
    main()
