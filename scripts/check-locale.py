#!/usr/bin/env python3
"""Validate a locale file against the English reference: same keys, same {placeholders}, no empty strings.
Usage: scripts/check-locale.py fr"""
import json, re, sys
ref = json.load(open("crates/pp-core/locales/en.json"))
lang = sys.argv[1]
tr = json.load(open(f"crates/pp-core/locales/{lang}.json"))
errors = []
for k in ref:
    if k not in tr: errors.append(f"missing {k}"); continue
    if not str(tr[k]).strip(): errors.append(f"empty {k}")
    for p in set(re.findall(r"\{[a-z_]+\}", ref[k])):
        if p not in tr[k]: errors.append(f"{k}: placeholder {p} missing")
for k in tr:
    if k not in ref: errors.append(f"extra {k}")
same = [k for k in ref if lang != "en" and tr.get(k) == ref[k] and len(ref[k]) > 12 and not k.startswith("app.name")]
print(f"{lang}: {len(tr)} keys, {len(errors)} errors, {len(same)} strings identical to English")
for e in errors[:50]: print("  ", e)
if same: print("   identical:", same[:30])
sys.exit(1 if errors else 0)
