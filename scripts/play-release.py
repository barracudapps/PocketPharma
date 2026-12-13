#!/usr/bin/env python3
"""Upload a signed AAB to a Google Play track with the release notes of store/play/whatsnew/.

Usage: python scripts/play-release.py <service-account.json> <app.aab> [--track production] [--draft] [--dry-run]
Needs: pip install google-auth requests
The release replaces what is on the track (e.g. a version still in review).
"""
import argparse
import glob
import os
import re
import sys

import requests
from google.oauth2 import service_account
from google.auth.transport.requests import Request

PACKAGE = "com.barracudapps.pocket_pharma"
API = f"https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{PACKAGE}"
UPLOAD = f"https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{PACKAGE}"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def notes():
    out = []
    for f in sorted(glob.glob(os.path.join(ROOT, "store/play/whatsnew/whatsnew-*"))):
        lang = os.path.basename(f).removeprefix("whatsnew-")
        text = open(f, encoding="utf-8").read().strip()
        if len(text) > 500:
            sys.exit(f"{f}: {len(text)} characters (max 500)")
        out.append({"language": lang, "text": text})
    return out


def version_name():
    conf = open(os.path.join(ROOT, "src-tauri/tauri.conf.json"), encoding="utf-8").read()
    return re.search(r'"version"\s*:\s*"([^"]+)"', conf).group(1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("key")
    ap.add_argument("aab")
    ap.add_argument("--track", default="production")
    ap.add_argument("--draft", action="store_true", help="draft release (required for draft apps)")
    ap.add_argument("--dry-run", action="store_true", help="validate the edit, then delete it (nothing is published)")
    a = ap.parse_args()

    creds = service_account.Credentials.from_service_account_file(
        a.key, scopes=["https://www.googleapis.com/auth/androidpublisher"])
    creds.refresh(Request())
    s = requests.Session()
    s.headers["Authorization"] = f"Bearer {creds.token}"

    def ok(r):
        if r.status_code >= 300:
            sys.exit(f"HTTP {r.status_code}: {r.text}")
        return r.json() if r.text else {}

    edit = ok(s.post(f"{API}/edits"))["id"]
    print("edit", edit)
    with open(a.aab, "rb") as f:
        b = ok(s.post(f"{UPLOAD}/edits/{edit}/bundles?uploadType=media",
                      data=f, headers={"Content-Type": "application/octet-stream"}, timeout=600))
    code = b["versionCode"]
    print("uploaded versionCode", code)
    release = {
        "name": version_name(),
        "versionCodes": [str(code)],
        "status": "draft" if a.draft else "completed",
        "releaseNotes": notes(),
    }
    ok(s.put(f"{API}/edits/{edit}/tracks/{a.track}", json={"track": a.track, "releases": [release]}))
    print("track", a.track, "->", release["name"], release["status"])
    if a.dry_run:
        v = s.post(f"{API}/edits/{edit}:validate")
        s.delete(f"{API}/edits/{edit}")
        ok(v)
        print("dry run: edit validated, then deleted (nothing published)")
        return
    r = s.post(f"{API}/edits/{edit}:commit")
    if r.status_code >= 300 and "changesNotSentForReview" in r.text:
        print("Google asks to send the changes for review from the console; committing without sending.")
        r = s.post(f"{API}/edits/{edit}:commit?changesNotSentForReview=true")
        ok(r)
        print("committed (not sent for review): open Play Console > Publishing overview > Send for review")
        return
    ok(r)
    print("committed and sent for review")


if __name__ == "__main__":
    main()
