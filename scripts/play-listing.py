#!/usr/bin/env python3
"""Publish the Google Play store listing (texts + graphics) from store/play/.

Usage:
  python3 -m venv .venv-play && .venv-play/bin/pip install google-auth requests
  .venv-play/bin/python scripts/play-listing.py path/to/service-account.json [--dry-run]

Reads, for every locale directory in store/play/listing/<locale>/:
  title.txt, short_description.txt, full_description.txt
and, when present, store/play/graphics/<locale>/:
  phone-*.png|jpg (phone screenshots, replaced as a set), feature-graphic.png|jpg
plus store/play/graphics/icon-512.png (shared icon, uploaded for every locale).

The service account needs the Play Console permission "Manage store presence"
on the app. Changes are made in one edit and committed at the end; on a draft
app nothing is published to users.
"""
import pathlib
import sys

import requests
from google.auth.transport.requests import Request
from google.oauth2 import service_account

PACKAGE = "com.barracudapps.pocket_pharma"
DEFAULT_LANGUAGE = "fr-FR"
# Public store contact details (same publisher details as store/legal)
CONTACT = {
    "contactEmail": "contact@barracudapps.com",
    "contactWebsite": "https://barracudapps.github.io/PocketPharma/",
}
ROOT = pathlib.Path(__file__).resolve().parent.parent
LISTING = ROOT / "store/play/listing"
GRAPHICS = ROOT / "store/play/graphics"
API = f"https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{PACKAGE}"
UPLOAD = f"https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{PACKAGE}"
LIMITS = {"title": 30, "shortDescription": 80, "fullDescription": 4000}


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8").strip()


def mime(path: pathlib.Path) -> str:
    return "image/png" if path.suffix.lower() == ".png" else "image/jpeg"


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    key, dry = sys.argv[1], "--dry-run" in sys.argv

    locales = sorted(p.name for p in LISTING.iterdir() if p.is_dir())
    listings = {}
    for loc in locales:
        d = LISTING / loc
        body = {
            "language": loc,
            "title": read(d / "title.txt"),
            "shortDescription": read(d / "short_description.txt"),
            "fullDescription": read(d / "full_description.txt"),
        }
        for field, limit in LIMITS.items():
            if len(body[field]) > limit:
                sys.exit(f"{loc}: {field} is {len(body[field])} chars (max {limit})")
        listings[loc] = body
    icon = next((p for p in [GRAPHICS / "icon-512.png"] if p.exists()), None)

    for loc in locales:
        g = GRAPHICS / loc
        shots = sorted(g.glob("phone-*.*")) if g.exists() else []
        feature = next(iter(sorted(g.glob("feature-graphic.*"))), None) if g.exists() else None
        print(f"{loc}: title={listings[loc]['title']!r} screenshots={len(shots)} feature={'yes' if feature else 'no'}")
    print(f"icon: {'yes' if icon else 'no'}")
    if dry:
        return

    creds = service_account.Credentials.from_service_account_file(
        key, scopes=["https://www.googleapis.com/auth/androidpublisher"])
    creds.refresh(Request())
    s = requests.Session()
    s.headers["Authorization"] = f"Bearer {creds.token}"

    def ok(r):
        if r.status_code >= 400:
            sys.exit(f"{r.request.method} {r.url} -> {r.status_code}\n{r.text}")
        return r

    edit = ok(s.post(f"{API}/edits")).json()["id"]
    e = f"{API}/edits/{edit}"
    ok(s.patch(f"{e}/details", json={"defaultLanguage": DEFAULT_LANGUAGE, **CONTACT}))

    def upload(loc, kind, path):
        with open(path, "rb") as f:
            ok(s.post(f"{UPLOAD}/edits/{edit}/listings/{loc}/{kind}?uploadType=media",
                      headers={"Content-Type": mime(path)}, data=f))

    for loc in locales:
        ok(s.put(f"{e}/listings/{loc}", json=listings[loc]))
        g = GRAPHICS / loc
        if g.exists():
            shots = sorted(g.glob("phone-*.*"))
            if shots:
                ok(s.delete(f"{e}/listings/{loc}/phoneScreenshots"))
                for p in shots:
                    upload(loc, "phoneScreenshots", p)
            for p in sorted(g.glob("feature-graphic.*"))[:1]:
                ok(s.delete(f"{e}/listings/{loc}/featureGraphic"))
                upload(loc, "featureGraphic", p)
        if icon:
            ok(s.delete(f"{e}/listings/{loc}/icon"))
            upload(loc, "icon", icon)
        print(f"{loc}: done")

    ok(s.post(f"{e}:commit"))
    print("committed")


if __name__ == "__main__":
    main()
