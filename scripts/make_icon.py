"""Render the GenomePlus crossed-strand mark as local PNG and Windows ICO."""
from pathlib import Path
from struct import pack
from zlib import compress, crc32
import math

destination = Path("apps/desktop/src-tauri/icons")
destination.mkdir(parents=True, exist_ok=True)
size = 64
pixels = bytearray()
for y in range(size):
    pixels.append(0)
    for x in range(size):
        tint = (81, 65, 135, 255)
        if 12 <= x <= 51:
            offset = 12 * math.sin((x - 12) * math.pi / 39)
            if min(abs(y - 32 + offset), abs(y - 32 - offset)) < 2.7:
                tint = (244, 239, 255, 255)
        pixels.extend(tint)

def chunk(kind, data):
    return pack(">I", len(data)) + kind + data + pack(">I", crc32(kind + data))

png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", pack(">2I5B", size, size, 8, 6, 0, 0, 0))
       + chunk(b"IDAT", compress(pixels)) + chunk(b"IEND", b""))
(destination / "icon.png").write_bytes(png)
(destination / "icon.ico").write_bytes(pack("<3H4B2H2I", 0, 1, 1, size, size, 0, 0, 1, 32, len(png), 22) + png)
