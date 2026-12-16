#!/usr/bin/env python3
"""Count strongly red pixels in a PNG screenshot (stdlib only).

The dyed source's emitter strip is its greyscale texture multiplied by the
red dye diffuse colour (0xB02E26), so a correctly tinted frame carries red
pixels a white-dyed (colour 0) frame does not. Prints the count.
"""

import struct
import sys
import zlib


def read_png(path):
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos = 8
    idat = b""
    width = height = bit_depth = color_type = None
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            width, height, bit_depth, color_type = struct.unpack(">IIBB", chunk[:10])
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    if bit_depth != 8 or color_type not in (2, 6):
        raise ValueError(f"unsupported PNG: bit_depth={bit_depth} color_type={color_type}")
    channels = 4 if color_type == 6 else 3
    raw = zlib.decompress(idat)
    stride = width * channels
    out = bytearray()
    prev = bytearray(stride)
    i = 0
    for _y in range(height):
        filt = raw[i]
        i += 1
        line = bytearray(raw[i : i + stride])
        i += stride
        if filt == 1:
            for x in range(channels, stride):
                line[x] = (line[x] + line[x - channels]) & 0xFF
        elif filt == 2:
            for x in range(stride):
                line[x] = (line[x] + prev[x]) & 0xFF
        elif filt == 3:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                line[x] = (line[x] + ((left + prev[x]) >> 1)) & 0xFF
        elif filt == 4:
            for x in range(stride):
                a = line[x - channels] if x >= channels else 0
                b = prev[x]
                c = prev[x - channels] if x >= channels else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[x] = (line[x] + pred) & 0xFF
        elif filt != 0:
            raise ValueError(f"unknown PNG filter {filt}")
        out += line
        prev = line
    return width, height, channels, out


def main():
    width, height, channels, px = read_png(sys.argv[1])
    # Centre crop only: the hotbar's dye icons and the boss bar also carry
    # red/magenta pixels and must not count toward the block's tint.
    x0, x1 = width // 4, 3 * width // 4
    y0, y1 = height // 5, 4 * height // 5
    red = 0
    for y in range(y0, y1):
        row = y * width * channels
        for x in range(x0, x1):
            p = row + x * channels
            r, g, b = px[p], px[p + 1], px[p + 2]
            if r > 60 and g < 140 and b < 140 and r > g + 35 and r > b + 35:
                red += 1
    print(red)


if __name__ == "__main__":
    main()
