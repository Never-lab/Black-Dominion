#!/usr/bin/env python3
"""Valida le skill di progetto in docs/skills/ (usato in CI, job agent-assets).

Regole:
- ogni cartella in docs/skills/ contiene SKILL.md;
- il frontmatter YAML ha 'name' (uguale al nome cartella) e 'description' non vuota;
- nessun placeholder "TODO" nel frontmatter.
Esce con codice 1 se trova errori.
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / "docs" / "skills"


def parse_frontmatter(text: str) -> dict[str, str] | None:
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    fields: dict[str, str] = {}
    for line in lines[1:]:
        if line.strip() == "---":
            return fields
        if ":" in line:
            key, _, value = line.partition(":")
            fields[key.strip()] = value.strip().strip('"')
    return None


def main() -> int:
    errors: list[str] = []
    if not SKILLS.is_dir():
        print(f"ERRORE: {SKILLS} non esiste")
        return 1

    folders = sorted(p for p in SKILLS.iterdir() if p.is_dir())
    if not folders:
        errors.append("nessuna skill in docs/skills/")

    for folder in folders:
        skill_file = folder / "SKILL.md"
        if not skill_file.is_file():
            errors.append(f"{folder.name}: manca SKILL.md")
            continue
        fm = parse_frontmatter(skill_file.read_text(encoding="utf-8"))
        if fm is None:
            errors.append(f"{folder.name}: frontmatter assente o non chiuso")
            continue
        if fm.get("name") != folder.name:
            errors.append(f"{folder.name}: 'name' nel frontmatter non coincide con la cartella")
        if not fm.get("description"):
            errors.append(f"{folder.name}: 'description' vuota")
        if "TODO" in fm.get("description", ""):
            errors.append(f"{folder.name}: 'description' contiene TODO")

    if errors:
        print("Validazione fallita:")
        for err in errors:
            print(f"  - {err}")
        return 1

    print(f"OK: {len(folders)} skill valide")
    return 0


if __name__ == "__main__":
    sys.exit(main())
