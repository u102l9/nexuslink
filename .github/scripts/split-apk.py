#!/usr/bin/env python3
"""Splits one unsigned universal APK into per-ABI and universal APKs.

The Gradle build compiles the Rust core for both ABIs once; copying the APK and
dropping the other ABI's lib/<abi>/ entries is equivalent to a separate build
but costs seconds instead of another full Rust compile. Nothing is signed yet:
the caller zipaligns and signs each result.

    split-apk.py <input.apk> <output.apk> <armv7|armv8|universal>
"""
import sys
import zipfile

KEEP = {
    "armv7": "armeabi-v7a",
    "armv8": "arm64-v8a",
    "universal": None,
}


def main(src, dst, variant):
    if variant not in KEEP:
        raise SystemExit(f"unknown variant {variant}; use armv7, armv8 or universal")
    abi = KEEP[variant]
    removed = 0
    with zipfile.ZipFile(src, "r") as zin, zipfile.ZipFile(dst, "w") as zout:
        for item in zin.infolist():
            name = item.filename
            if name.startswith("lib/") and abi is not None:
                parts = name.split("/")
                if len(parts) >= 2 and parts[1] and parts[1] != abi:
                    removed += 1
                    continue
            # Preserve the original compression and attributes; zipalign fixes
            # the alignment of uncompressed entries afterwards.
            zout.writestr(item, zin.read(item))
    if abi is not None and removed == 0:
        raise SystemExit(f"{src} has no lib/ entries for other ABIs: is it universal?")
    libs = []
    with zipfile.ZipFile(dst) as z:
        libs = sorted({n.split("/")[1] for n in z.namelist() if n.startswith("lib/") and "/" in n[4:]})
    print(f"{dst}: ABIs {libs or '(none)'} ({removed} entries dropped)")


if __name__ == "__main__":
    main(*sys.argv[1:])
