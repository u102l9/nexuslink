#!/usr/bin/env python3
"""Checks that every relative android:name in an AndroidManifest resolves to a
class that exists, and that @style references are defined.

Renaming a product is easy to do in XML without renaming the Kotlin class: the
app then dies at handleBindApplication with ClassNotFoundException before any
activity opens. This turns that into a fast, explicit preparation failure."""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ANDROID = os.path.join(ROOT, "android")
NAMESPACE = "app.nexuslink.android"


def declared_classes():
    names = set()
    for path in glob.glob(os.path.join(ANDROID, "**", "*.kt"), recursive=True):
        with open(path, encoding="utf-8", errors="ignore") as f:
            text = f.read()
        names.update(re.findall(r"\b(?:class|object|interface|enum class)\s+([A-Za-z0-9_]+)", text))
    return names


def defined_styles():
    names = set()
    for path in glob.glob(os.path.join(ANDROID, "**", "res", "values*", "*.xml"), recursive=True):
        with open(path, encoding="utf-8", errors="ignore") as f:
            names.update(re.findall(r'<style\s+name="([^"]+)"', f.read()))
    return names


def main():
    classes = declared_classes()
    styles = defined_styles()
    problems = []
    checked = 0
    for path in sorted(glob.glob(os.path.join(ANDROID, "**", "AndroidManifest.xml"), recursive=True)):
        with open(path, encoding="utf-8") as f:
            text = f.read()
        rel = os.path.relpath(path, ROOT)
        for name in re.findall(r'android:name="(\.[A-Za-z0-9_.]+)"', text):
            checked += 1
            full = NAMESPACE + name
            short = full.rsplit(".", 1)[1]
            if short not in classes:
                problems.append(f"{rel}: android:name=\"{name}\" -> {full} has no class")
        for full in re.findall(r'android:name="(app\.nexuslink\.[A-Za-z0-9_.]+)"', text):
            checked += 1
            if full.rsplit(".", 1)[1] not in classes:
                problems.append(f"{rel}: android:name=\"{full}\" has no class")
        for style in set(re.findall(r"@style/([A-Za-z0-9_.]+)", text)):
            checked += 1
            if style not in styles:
                problems.append(f"{rel}: @style/{style} isn't defined")
    for p in problems:
        print("::error::" + p)
    if problems:
        print(f"manifest check failed: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print(f"manifest check ok: {checked} class/style references resolve")
    return 0


if __name__ == "__main__":
    sys.exit(main())
