#!/usr/bin/env python3
"""The demo the docs' pictures are taken from, filled through its API as a player would fill it.

  seed.py <base url> <password file> <state.json> library <clips.tsv> <clips dir> [name to hold back...]
  seed.py <base url> <password file> <state.json> extras
  seed.py <base url> <password file> <state.json> tidy
  seed.py <base url> <password file> <state.json> idle
  seed.py <base url> <password file> <state.json> import <folder, as the server sees it>

library: one paired device uploads each clip of clips.tsv with its game, title, recording time and
track names, the times shifted by whole days so the newest was recorded at least two hours ago;
then each clip's poster. extras: collections, stars, links with a few visits, a clip with two cuts
and a montage. tidy: the demo back as seeded after a run that changed it (a clip a loop or the
app uploaded, the loop's link, the editor loop's cut), its posters as the pictures want them.
import: every clip file in a folder copied in, as Settings, Imports does. state.json keeps the ids
between the steps.
"""
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timedelta, timezone

BASE, STATE = sys.argv[1].rstrip("/"), sys.argv[3]
PASSWORD = open(sys.argv[2]).read().strip()
SESSION = {}

COLLECTIONS = {
    "Best of the week": ["xon-catharsis-cap", "xon-solarium-run", "xon-afterslime-massacre", "stk-bf-lead", "0ad-battle"],
    "Frag movie": ["xon-afterslime-massacre", "xon-solarium-run", "xon-afterslime-open", "xon-catharsis-cap"],
    "Kart nights": ["stk-bf-start", "stk-bf-lead", "stk-bf-finish"],
    "The Acropolis game": ["0ad-battle", "0ad-city", "0ad-defence", "0ad-push"],
}
STARS = ["xon-catharsis-cap", "xon-afterslime-massacre", "stk-bf-lead", "0ad-battle", "xon-solarium-run"]
SHARES = [
    ("xon-catharsis-cap", "for the clan", "never", True),
    ("xon-afterslime-massacre", "team chat", "7d", True),
    ("stk-bf-lead", "kart group", "30d", False),
    ("0ad-battle", "for the forum thread", "1d", True),
]
CUT = "xon-solarium-run"
MONTAGE = ("This week", [("xon-catharsis-cap", 24.0, 32.0), ("stk-bf-lead", 14.0, 24.0),
                         ("xon-afterslime-massacre", 4.0, 14.0), ("0ad-battle", 12.0, 22.0)])
# the cuts of CUT start at 2 s, so its poster is 2 s earlier than in the clip
POSTERS = {"xon-solarium-run": 11.6, "xon-afterslime-win": 4.5, "xon-solarium-win": 2.0, "stk-bf-lead": 7.0}
# the link the share loop makes, and the clip the editor loop cuts
LOOP_LINK = ("xon-catharsis-cap", "for the squad")
LOOP_CUT = "stk-bf-lead"


def call(method, path, body=None, token=None, raw=None):
    h = {"sec-fetch-site": "same-origin", "origin": BASE}
    data = None
    if raw is not None:
        data, h["content-type"] = raw, "application/octet-stream"
    elif body is not None:
        data, h["content-type"] = json.dumps(body).encode(), "application/json"
    if token:
        h["authorization"] = f"Bearer {token}"
    elif SESSION.get("cookie"):
        h["cookie"] = SESSION["cookie"]
    req = urllib.request.Request(BASE + path, data=data, method=method, headers=h)
    try:
        with urllib.request.urlopen(req) as r:
            text = r.read().decode() or "{}"
    except urllib.error.HTTPError as e:
        raise SystemExit(f"{method} {path}: {e.code} {e.read().decode()[:300]}")
    try:
        return json.loads(text)
    except ValueError:
        return {}


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a, **k):
        return None


def signin():
    """Signs in as sam; the cookie is __Host-reel_session behind an https public URL."""
    data = urllib.parse.urlencode({"name": "sam", "password": PASSWORD, "remember": "on"}).encode()
    req = urllib.request.Request(BASE + "/signin", data=data, method="POST", headers={
        "content-type": "application/x-www-form-urlencoded", "sec-fetch-site": "same-origin", "origin": BASE})
    try:
        urllib.request.build_opener(NoRedirect).open(req)
    except urllib.error.HTTPError as e:
        if e.code != 303:
            raise SystemExit(f"sign in: {e.code}")
        for v in e.headers.get_all("set-cookie") or []:
            if re.match(r"(__Host-)?reel_session=", v):
                SESSION["cookie"] = v.split(";", 1)[0]
    if not SESSION.get("cookie"):
        raise SystemExit("sign in: no session cookie")


def wait_idle(quiet_for=5, limit=1200):
    t, quiet = time.time(), 0
    while time.time() - t < limit:
        c = call("GET", "/api/jobs/counts")
        busy = any(isinstance(c.get(k), int) and c[k] for k in ("queued", "running", "waiting"))
        quiet = 0 if busy else quiet + 1
        if quiet >= quiet_for:
            return
        time.sleep(1)
    print("jobs still busy", c)


def load():
    try:
        return json.load(open(STATE))
    except (OSError, ValueError):
        return {}


def save(state):
    json.dump(state, open(STATE, "w"), indent=1)


def library(tsv, clips, hold):
    call("POST", "/api/setup/done", {})
    code = call("POST", "/api/devices/pair-code")["code"]
    token = call("POST", "/api/device/pair", {"code": code, "name": "GAMING-PC"})["token"]
    rows = [r.rstrip("\n").split("\t") for r in open(tsv) if r.strip() and not r.startswith("#")]
    rows = [r for r in rows if r[3] not in hold]
    stamp = lambda w: datetime.strptime(w, "%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc)
    newest = max(stamp(r[6]) for r in rows)
    shift = timedelta(days=((datetime.now(timezone.utc) - timedelta(hours=2)) - newest).days)
    ids = {}
    for _src, _at, _dur, name, game, title, when, tracks, _poster in rows:
        when = (stamp(when) + shift).strftime("%Y-%m-%dT%H:%M:%S")
        blob = open(os.path.join(clips, name + ".mp4"), "rb").read()
        meta = {"file_name": f"Replay {when.replace('T', ' ').replace(':', '-')}.mp4", "size": len(blob),
                "sha256": hashlib.sha256(blob).hexdigest(), "recorded_at": when + "Z"}
        if game:
            meta["game"] = game
        if title:
            meta["title"] = title
        if tracks == "3":
            meta["audio_names"] = ["Game", "Microphone", "Voice chat"]
        up = call("POST", "/api/device/uploads", meta, token=token)
        uid = up.get("upload_id") or up.get("id")
        step = int(up.get("chunk_bytes") or 8 << 20)
        for off in range(int(up.get("offset") or 0), len(blob), step):
            call("PUT", f"/api/device/uploads/{uid}?offset={off}", raw=blob[off:off + step], token=token)
        ids[name] = call("POST", f"/api/device/uploads/{uid}/finish", {}, token=token).get("clip_id")
        print("uploaded", name)
    save({"ids": ids})
    wait_idle()
    for _src, _at, _dur, name, *_rest, poster in rows:
        call("POST", f"/api/clips/{ids[name]}/poster", {"time": float(poster)})
    wait_idle()
    print("library ready:", len(ids), "clips")


def extras():
    state = load()
    ids = state["ids"]
    have = lambda names: [n for n in names if n in ids]
    made = {}
    for name, members in COLLECTIONS.items():
        c = call("POST", "/api/collections", {"name": name})
        cid = c.get("id") or c.get("collection", {}).get("id")
        made[name] = cid
        for clip in have(members):
            call("PUT", f"/api/collections/{cid}/clips/{ids[clip]}")
    for clip in have(STARS):
        call("PUT", f"/api/clips/{ids[clip]}/star")
    shares = {}
    for clip, label, expires, download in SHARES:
        if clip in ids:
            s = call("POST", f"/api/clips/{ids[clip]}/shares", {"label": label, "expires_in": expires, "allow_download": download})
            shares[clip] = s.get("token") or s.get("share", {}).get("token")
    for token in shares.values():
        for agent, n in [("Mozilla/5.0 (compatible; Discordbot/2.0; +https://discordapp.com)", 1),
                         ("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/130 Safari/537.36", 3)]:
            for _ in range(n):
                urllib.request.urlopen(urllib.request.Request(f"{BASE}/s/{token}", headers={"user-agent": agent})).read()
    if CUT in ids:
        call("POST", f"/api/clips/{ids[CUT]}/cuts", {"start": 2.0, "end": 36.0})
        wait_idle()
        call("POST", f"/api/clips/{ids[CUT]}/cuts", {"start": 2.0, "end": 36.0, "fade_in": 0.5, "fade_out": 1.0,
                                                     "tracks": [{"on": True}, {"on": False}, {"on": True, "gain_db": -6.0}]})
        wait_idle()
    title, parts = MONTAGE
    m = call("POST", "/api/montage", {"parts": [{"clip": ids[c], "start": a, "end": b} for c, a, b in parts if c in ids],
                                      "title": title, "join": "fade", "join_seconds": 0.5})
    wait_idle()
    state.update(collections=made, shares=shares, montage=m.get("clip_id") or m.get("id") or m.get("clip", {}).get("id"))
    save(state)
    print("extras done")


def tidy():
    state = load()
    ids = state["ids"]
    known = set(ids.values()) | {state.get("montage")}
    html = urllib.request.urlopen(urllib.request.Request(BASE + "/", headers={"cookie": SESSION["cookie"]})).read().decode()
    for cid in dict.fromkeys(re.findall(r'href="/clips/([A-Za-z0-9_-]+)"', html)):
        if cid not in known:
            call("DELETE", f"/api/clips/{cid}")
            call("POST", "/api/bulk/purge", {"ids": [cid]})
            print("deleted a clip of a run", cid)
    clip, label = LOOP_LINK
    for s in call("GET", f"/api/clips/{ids[clip]}").get("shares", []):
        if s["label"] == label and not s.get("revoked_at"):
            call("DELETE", f"/api/shares/{s['id']}")
            print("revoked the loop's link")
    c = call("GET", f"/api/clips/{ids[LOOP_CUT]}")
    cuts = [r for r in c["renditions"] if r["kind"] == "cut"]
    if cuts:
        master = [r for r in c["renditions"] if r["kind"] == "master"][0]
        call("POST", f"/api/clips/{ids[LOOP_CUT]}/current", {"rendition_id": master["id"]})
        for r in cuts:
            call("DELETE", f"/api/renditions/{r['id']}")
        print("dropped the editor loop's cut")
    wait_idle()
    for name, t in POSTERS.items():
        if name in ids:
            call("POST", f"/api/clips/{ids[name]}/poster", {"time": t})
    wait_idle(quiet_for=10)
    print("tidy")


def main():
    what = sys.argv[4]
    signin()
    if what == "library":
        library(sys.argv[5], sys.argv[6], set(sys.argv[7:]))
    elif what == "extras":
        extras()
    elif what == "tidy":
        tidy()
    elif what == "idle":
        wait_idle(quiet_for=10)
    elif what == "import":
        call("POST", "/api/setup/done", {})
        print(call("POST", "/api/imports/scan", {"path": sys.argv[5]}))
        wait_idle(quiet_for=10)
    else:
        raise SystemExit(f"unknown step {what}")


if __name__ == "__main__":
    main()
