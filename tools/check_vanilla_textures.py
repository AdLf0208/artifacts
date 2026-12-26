#!/usr/bin/env python3
"""Scan artifacts' carried textures for any that are derived from Minecraft's textures.

Review of #4154 found `item/everlasting_beef.png` / `item/eternal_steak.png` were
Minecraft's own `item/beef.png` / `item/cooked_beef.png` with a gold outline added.
This scanner checks every texture in the tree (or in the built `.hmod`) against the
prepared Minecraft 26.4.1 texture tree for the same classes of derivation:

  * exact RGBA / RGB matches, and non-trivial alpha-mask matches;
  * palette recolours: a one-to-one colour mapping preserving the spatial colour-class
    pattern, under the 8 dihedral transforms and (for 16x16) every cyclic shift;
  * crops: every 16x16 window of a larger vanilla texture (all 8 dihedral orientations
    of the artifacts texture), when `--crops` is given;
  * partial recolours / overlays: a functional vanilla-colour -> own-colour mapping
    covering at least 80% of pixels with adjusted accuracy >= 0.75, for textures with
    2..64 colours, under the 8 dihedral transforms.  (The old everlasting beef and
    eternal steak score 1.00 / 0.97-ish partial overlap against vanilla beef and
    cooked beef; the highest unrelated structural match scores well below the
    threshold.)

    python3 tools/check_vanilla_textures.py --vanilla <26.4.1 assets/minecraft/textures> \
        [--textures assets/artifacts/textures] [--package artifacts.hmod] [--crops-all]

Exit 0 only when no texture is flagged.  The tool uses Pillow and numpy; it is a port
tool, not shipped in the package.
"""
from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import sys
import zipfile

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]


def load_tree(root: Path) -> dict[str, np.ndarray]:
    out = {}
    for dirpath, _, files in os.walk(root):
        for name in sorted(files):
            if name.endswith(".png"):
                path = Path(dirpath) / name
                out[path.relative_to(root).as_posix()] = np.array(
                    Image.open(path).convert("RGBA"), dtype=np.uint8)
    return out


def load_package(package: Path) -> dict[str, np.ndarray]:
    out = {}
    with zipfile.ZipFile(package) as z:
        for name in sorted(z.namelist()):
            if name.startswith("assets/artifacts/textures/") and name.endswith(".png"):
                import io
                out[name.removeprefix("assets/artifacts/textures/")] = np.array(
                    Image.open(io.BytesIO(z.read(name))).convert("RGBA"), dtype=np.uint8)
    return out


def pack(a: np.ndarray) -> np.ndarray:
    return ((a[..., 0].astype(np.uint32) << 24)
            | (a[..., 1].astype(np.uint32) << 16)
            | (a[..., 2].astype(np.uint32) << 8)
            | a[..., 3].astype(np.uint32))


def canon(a: np.ndarray) -> bytes:
    flat = pack(a).reshape(-1)
    _, idx, inv = np.unique(flat, return_index=True, return_inverse=True)
    order = np.argsort(idx)
    remap = np.empty(len(order), dtype=np.uint16)
    remap[order] = np.arange(len(order), dtype=np.uint16)
    return remap[inv].astype(np.uint8).tobytes()


def dihedral(a: np.ndarray):
    for k in range(4):
        r = np.rot90(a, k)
        yield r
        yield np.fliplr(r)


def wrap_mask_hist(a: np.ndarray) -> bytes:
    """Histogram of 3x3 equality masks with wrap: invariant under recolour + shift + dihedral."""
    p = pack(a)
    h, w = p.shape
    bits = np.zeros((h, w), dtype=np.uint16)
    idx = 0
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            shifted = np.roll(np.roll(p, dy, axis=0), dx, axis=1)
            bits |= (shifted == p).astype(np.uint16) << idx
            idx += 1
    return np.bincount(bits.ravel(), minlength=512).astype(np.int32).tobytes()


def labels(a: np.ndarray) -> tuple[np.ndarray, int, int]:
    u, inv = np.unique(pack(a).reshape(-1), return_inverse=True)
    counts = np.bincount(inv)
    return inv.astype(np.int32), len(u), int(counts.max())


def edges(lab: np.ndarray, h: int = 16, w: int = 16) -> np.ndarray:
    l = lab.reshape(h, w)
    return np.concatenate([(l[:, 1:] != l[:, :-1]).ravel(),
                           (l[1:, :] != l[:-1, :]).ravel()])


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--vanilla", type=Path, required=True,
                    help="the prepared Minecraft assets/minecraft/textures directory")
    ap.add_argument("--textures", type=Path, default=ROOT / "assets/artifacts/textures")
    ap.add_argument("--package", type=Path, default=None,
                    help="also verify the package's textures equal the tree and scan them")
    ap.add_argument("--crops", action="store_true",
                    help="scan every 16x16 window of larger vanilla block/ and item/ textures")
    ap.add_argument("--crops-all", action="store_true",
                    help="also scan larger vanilla textures outside block/ and item/ (slow)")
    args = ap.parse_args()

    vanilla = load_tree(args.vanilla)
    own = load_tree(args.textures)
    print(f"vanilla textures: {len(vanilla)}   artifacts textures: {len(own)}", flush=True)

    if args.package is not None:
        packed = load_package(args.package)
        if set(packed) != set(own):
            print(f"PACKAGE/TREE TEXTURE SET DIFFERS: only-tree={sorted(set(own)-set(packed))[:5]} "
                  f"only-package={sorted(set(packed)-set(own))[:5]}")
            return 1
        diffs = [rel for rel in own
                 if hashlib.sha256(own[rel].tobytes()).digest()
                 != hashlib.sha256(packed[rel].tobytes()).digest()]
        if diffs:
            print(f"PACKAGE/TREE TEXTURE BYTES DIFFER: {diffs[:10]}")
            return 1
        print(f"package {args.package.name}: {len(packed)} textures byte-identical to the tree")

    findings: list[tuple[str, str, str]] = []

    # 1) exact RGBA / RGB and non-trivial alpha masks
    exact_rgba, exact_rgb, alpha = {}, {}, {}
    for rel, a in vanilla.items():
        exact_rgba.setdefault(hashlib.sha256(a.tobytes()).hexdigest(), []).append(rel)
        exact_rgb.setdefault(hashlib.sha256(a[..., :3].tobytes()).hexdigest(), []).append(rel)
        if len(np.unique(a[..., 3])) > 1:
            alpha.setdefault(hashlib.sha256(a[..., 3].tobytes()).hexdigest(), []).append(rel)
    alpha_notes = []
    for rel, a in own.items():
        h = hashlib.sha256(a.tobytes()).hexdigest()
        if h in exact_rgba:
            findings.append((rel, "exact_rgba", exact_rgba[h][0]))
        h = hashlib.sha256(a[..., :3].tobytes()).hexdigest()
        if h in exact_rgb:
            findings.append((rel, "exact_rgb", exact_rgb[h][0]))
        if len(np.unique(a[..., 3])) > 1:
            h = hashlib.sha256(a[..., 3].tobytes()).hexdigest()
            for hit in alpha.get(h, []):
                # A shared alpha shape (e.g. a 2px frame) is not a copied texture unless the
                # RGB content also follows it: require >=80% functional colour mapping.
                cl, ck, cm = labels(a)
                vl, vk, _ = labels(vanilla[hit])
                if a.shape == vanilla[hit].shape and a.ndim == 3 and a.shape[2] == 4:
                    if a.shape[:2] == (16, 16):
                        table = np.bincount(vl * ck + cl, minlength=vk * ck).reshape(vk, ck)
                        acc = table.max(axis=1).sum() / 256.0
                        if acc >= 0.80:
                            findings.append((rel, f"alpha_mask+rgb(acc={acc:.3f})", hit))
                        else:
                            alpha_notes.append((rel, hit, float(acc)))
                    else:
                        alpha_notes.append((rel, hit, -1.0))
    print(f"exact RGBA/RGB matches: {sum(1 for f in findings if f[1].startswith('exact_'))}; "
          f"alpha-mask-only shape coincidences (RGB unrelated): {len(alpha_notes)}")
    for rel, hit, acc in alpha_notes:
        print(f"  info alpha shape {rel} ~ {hit} (rgb map acc={acc:.3f})")

    # 2) palette bijection under dihedral transforms (all sizes) and cyclic shifts (16x16)
    van_canon: dict[bytes, str] = {}
    for rel, a in vanilla.items():
        for t in dihedral(a):
            van_canon.setdefault(canon(np.ascontiguousarray(t)), rel)
    bijection = []
    for rel, a in own.items():
        for t in dihedral(a):
            hit = van_canon.get(canon(np.ascontiguousarray(t)))
            if hit is not None:
                bijection.append((rel, hit))
                break
    print(f"palette-bijection / dihedral recolour matches: {len(bijection)}")
    for rel, hit in bijection:
        findings.append((rel, "palette_bijection", hit))

    van_hist: dict[bytes, list[str]] = {}
    for rel, a in vanilla.items():
        if a.shape == (16, 16, 4):
            van_hist.setdefault(wrap_mask_hist(a), []).append(rel)
    shift_candidates = 0
    shift_hits = []
    for rel, a in own.items():
        if a.shape != (16, 16, 4):
            continue
        for hit in van_hist.get(wrap_mask_hist(a), []):
            shift_candidates += 1
            va = vanilla[hit]
            target = canon(a)
            for t in dihedral(va):
                t = np.ascontiguousarray(t)
                for dy in range(16):
                    for dx in range(16):
                        if canon(np.roll(np.roll(t, dy, axis=0), dx, axis=1)) == target:
                            shift_hits.append((rel, hit))
                            break
                    else:
                        continue
                    break
                else:
                    continue
                break
    print(f"16x16 recolour+cyclic-shift/dihedral: {shift_candidates} candidates -> "
          f"{len(shift_hits)} matches")
    for rel, hit in shift_hits:
        findings.append((rel, "recolour_shift", hit))

    # 3) partial recolour / overlay under dihedral transforms (16x16, 2..64 colours)
    v16 = {rel: labels(a) for rel, a in vanilla.items() if a.shape == (16, 16, 4)}
    c16 = {rel: labels(a) for rel, a in own.items() if a.shape == (16, 16, 4)}
    v16 = {rel: x for rel, x in v16.items() if 2 <= x[1] <= 64}
    c16 = {rel: x for rel, x in c16.items() if 2 <= x[1] <= 64}
    vn = list(v16)
    V = np.stack([edges(v16[r][0]) for r in vn])
    Vc = V.sum(axis=1)
    overlay_hits = []
    for rel, a in own.items():
        if rel not in c16:
            continue
        cl, ck, cm = c16[rel]
        chance = cm / 256.0
        for t in dihedral(a):
            ce = edges(labels(np.ascontiguousarray(t))[0])
            cc = ce.sum()
            if cc > 420 or cc < 8:
                continue
            inter = (V & ce).sum(axis=1)
            union = (V | ce).sum(axis=1)
            union[union == 0] = 1
            jac = inter / union
            for j in np.where((jac >= 0.50) & (Vc >= 8) & (Vc <= 420))[0]:
                vl, vk, _ = v16[vn[j]]
                table = np.bincount(vl * ck + cl, minlength=vk * ck).reshape(vk, ck)
                acc = table.max(axis=1).sum() / 256.0
                adj = (acc - chance) / (1.0 - chance) if chance < 1 else 0.0
                if acc >= 0.80 and adj >= 0.75:
                    overlay_hits.append((rel, vn[j], float(acc), float(adj)))
                    break
    # de-duplicate per texture
    seen = set()
    overlay_unique = []
    for rel, hit, acc, adj in overlay_hits:
        if rel not in seen:
            seen.add(rel)
            overlay_unique.append((rel, hit, acc, adj))
    print(f"partial recolour / overlay (dihedral, acc>=0.80, adj>=0.75): "
          f"{len(overlay_unique)} matches")
    for rel, hit, acc, adj in overlay_unique:
        findings.append((rel, f"overlay(acc={acc:.3f},adj={adj:.3f})", hit))

    # 4) crops from larger vanilla textures
    if args.crops or args.crops_all:
        ch_canon = set()
        for rel, a in own.items():
            if a.shape == (16, 16, 4):
                for t in dihedral(a):
                    ch_canon.add(canon(np.ascontiguousarray(t)))
        windows = 0
        crop_hits = []
        for rel, a in vanilla.items():
            H, W, _ = a.shape
            if H < 16 or W < 16 or (H == 16 and W == 16):
                continue
            if not args.crops_all and not (rel.startswith("block/") or rel.startswith("item/")):
                continue
            for y in range(0, H - 15):
                for x in range(0, W - 15):
                    windows += 1
                    if canon(a[y:y + 16, x:x + 16]) in ch_canon:
                        crop_hits.append((rel, x, y))
        scope = "all vanilla dirs" if args.crops_all else "vanilla block/ and item/"
        print(f"crops ({scope}): {windows} 16x16 windows -> {len(crop_hits)} matches", flush=True)
        for rel, x, y in crop_hits:
            findings.append((rel, f"crop({x},{y})", "artifacts texture"))
    else:
        print("crops: skipped (pass --crops for the 16x16-window scan)")

    if findings:
        print(f"FAIL: {len(findings)} vanilla-derived texture(s) found")
        for rel, kind, hit in findings:
            print(f"  {rel}  {kind}  <- {hit}")
        return 1
    print("PASS: zero vanilla-derived textures (exact, recolour, shift, overlay"
          + (", crop" if (args.crops or args.crops_all) else "") + ")")
    return 0


if __name__ == "__main__":
    sys.exit(main())
