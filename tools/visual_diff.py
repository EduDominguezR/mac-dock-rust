#!/usr/bin/env python3
"""Diff por píxel entre capturas BMP 32bpp del original y del Rust.

Uso:
  python tools/visual_diff.py --out docs/img/rust-vs-original \
      --pair reposo:orig.bmp:rust.bmp [--tol 3] [--crop-bottom N]
Imprime por par: % píxeles con algún canal a más de tol, diff medio, y
guarda <nombre>-calor.bmp (mapa de calor) y <nombre>-lado.bmp (original
izquierda, Rust derecha) en el directorio de salida. Sin dependencias.
"""
import argparse
import pathlib
import struct
import sys


def read_bmp32(data: bytes):
    if data[:2] != b"BM":
        raise ValueError("no es BMP")
    off = struct.unpack_from("<I", data, 10)[0]
    w, h = struct.unpack_from("<ii", data, 18)
    top_down = h < 0
    h = abs(h)
    pixels = []
    for y in range(h):
        row = []
        base = off + y * w * 4
        for x in range(w):
            i = base + x * 4
            b, g, r, a = data[i:i + 4]
            row.append((r, g, b))
        pixels.append(row)
    if not top_down:
        pixels.reverse()
    return w, h, pixels


def write_bmp24(path, w, h, rows):
    row_bytes = (w * 3 + 3) & ~3
    img_size = row_bytes * h
    out = bytearray()
    out += b"BM"
    out += struct.pack("<IHHI", 54 + img_size, 0, 0, 54)
    out += struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, img_size, 0, 0, 0, 0)
    pad = b"\x00" * (row_bytes - w * 3)
    for row in reversed(rows):  # bottom-up
        for (r, g, b) in row:
            out += bytes((b, g, r))
        out += pad
    pathlib.Path(path).write_bytes(bytes(out))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--pair", action="append", required=True,
                    help="nombre:original.bmp:rust.bmp[:crop_bottom]")
    ap.add_argument("--tol", type=int, default=3)
    args = ap.parse_args()
    out_dir = pathlib.Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    overall_ok = True
    print("| pieza | % fuera de ±{} | diff medio | estado |".format(args.tol))
    print("|---|---:|---:|---|")
    for spec in args.pair:
        parts = spec.split("|")
        name, orig_path, rust_path = parts[0], parts[1], parts[2]
        crop_bottom = int(parts[3]) if len(parts) > 3 else 0
        wo, ho, po = read_bmp32(pathlib.Path(orig_path).read_bytes())
        wr, hr, pr = read_bmp32(pathlib.Path(rust_path).read_bytes())
        if (wo, ho) != (wr, hr):
            print(f"| {name} | tamaño distinto {wo}x{ho} vs {wr}x{hr} | - | FAIL |")
            overall_ok = False
            continue
        h_cmp = ho - crop_bottom if crop_bottom else ho
        bad = 0
        total = 0
        diff_sum = 0
        heat = [[(0, 0, 0)] * wo for _ in range(ho)]
        side_rows = []
        for y in range(ho):
            row_side = []
            for x in range(wo):
                o = po[y][x]
                r = pr[y][x]
                d = max(abs(o[0] - r[0]), abs(o[1] - r[1]), abs(o[2] - r[2]))
                heat[y][x] = (min(255, d * 8), 0, 0) if d > args.tol else (o[0] // 3, o[1] // 3, o[2] // 3)
                row_side.append(o)
                if y < h_cmp:
                    total += 1
                    diff_sum += d
                    if d > args.tol:
                        bad += 1
            row_side.extend(pr[y])
            side_rows.append(row_side)
        pct = (bad * 100.0 / total) if total else 0.0
        mean = (diff_sum / total) if total else 0.0
        ok = pct <= 1.0
        overall_ok = overall_ok and ok
        print(f"| {name} | {pct:.3f} % | {mean:.3f} | {'OK' if ok else 'FAIL'} |")
        write_bmp24(out_dir / f"{name}-calor.bmp", wo, ho, heat)
        write_bmp24(out_dir / f"{name}-lado.bmp", wo * 2, ho, side_rows)
    print("PUERTA:", "OK" if overall_ok else "FAIL")
    return 0 if overall_ok else 1


if __name__ == "__main__":
    sys.exit(main())
