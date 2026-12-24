#!/usr/bin/env python3
"""Writes the desktop widgets' own words (their names in macOS's gallery, and what they say
while Nimbra is closed) from locales/<id>/widgets.ftl, as the .strings files macOS reads.

    scripts/widget-strings.py <the widgets' Resources folder>

Only the messages macOS or the widget itself says: the rest of what a widget shows is in the
app's answer. A message a language lacks is written in English.
"""

import re
import sys
from pathlib import Path

LOCALES = Path(__file__).resolve().parent.parent / "locales"
ENGLISH = "en-US"
MESSAGE = re.compile(r"^(widgets-(?:gallery-[a-z-]+|closed)) = (.+)$", re.M)


def messages(locale):
    path = LOCALES / locale / "widgets.ftl"
    return dict(MESSAGE.findall(path.read_text("utf-8"))) if path.exists() else {}


def main():
    resources = Path(sys.argv[1])
    english = messages(ENGLISH)
    for locale in sorted(folder.name for folder in LOCALES.iterdir() if folder.is_dir()):
        said = english | messages(locale)
        folder = resources / f"{'en' if locale == ENGLISH else locale}.lproj"
        folder.mkdir(parents=True, exist_ok=True)
        lines = []
        for key, text in said.items():
            if "{" in text:
                sys.exit(f"{locale}/widgets.ftl: {key} must be plain text")
            text = text.replace("\\", "\\\\").replace('"', '\\"')
            lines.append(f'"{key}" = "{text}";\n')
        (folder / "Localizable.strings").write_text("".join(lines), "utf-8")


main()
