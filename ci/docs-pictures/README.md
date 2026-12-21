# The docs' pictures

Every picture and loop of the docs and the README is taken by the scripts in this folder, from
this checkout: the server's pages from a demo filled with the sample library (clips of three open
source games, `library/`), the app's pages from the real Linux app under Xvfb, and the pages
in Windows' words from the app's own pages in Chromium with a stand-in for its shell. Each lands
at its place under `docs/`, under the name it has there, in 256 colours as the docs keep them.

They live under `ci/` beside `ci/browser/`, whose browser and sign-in helpers they share, and
`ci/docs/`, which builds the site the pictures are for: tools of the repository, run by hand,
not part of what reel ships.

## What it needs

- Docker, with the check image and the desktop image (`make check-image`, `make desktop-image`)
  and the cargo volumes `make check` and `make desktop-linux` use.
- Node with Playwright and its Chromium and WebKit: `PLAYWRIGHT` names Playwright's
  `index.mjs` when `playwright` is not where Node finds it, and `NODE` the node binary.
- python3 and curl.
- The sample library's clips (1.8 GB) in a folder named by `DOCS_PICTURES_CLIPS`, which are not
  in the repository. `library/fetch.sh` downloads them from this repository's pre-release
  [`sample-library`](https://github.com/Locko2901/reel/releases/tag/sample-library), the Xonotic
  demos and the logs of their recordings with them into `XONOTIC_DEMOS`, each file checked against
  the release's `SHA256SUMS`; it keeps a file already there with its SHA-256. Without the release,
  `library/rebuild.sh` makes the clips again from the games' downloads, as far as
  `library/SOURCES.md` says, which also says where each came from.
- About 5 GB of disk: the builds, the demo with the library (2.3 GB), the shots.

Everything runs in `DOCS_PICTURES_WORK` (default `target/docs-pictures`). The servers and the app
run in a Docker network of their own: a container named `reel-docs-pictures` holds it and
publishes the demo on `127.0.0.1:8790` and a second server on the next port
(`DOCS_PICTURES_PORT`, `DOCS_PICTURES_NET` change them), so a run keeps clear of another Xvfb,
OBS stand-in or demo on the same machine. `CHECK_IMAGE`, `DESKTOP_IMAGE` and `FFMPEG` (the one
that brings the shots to 256 colours; the app's own after `build.sh`) can be set too.

## The entry points

| Script | What it makes | Time |
|---|---|---|
| `all.sh` | everything below, in this order, after `build.sh` and `demo.sh seed` (`--no-build`, `--no-seed` skip them) | about 35 min |
| `build.sh [server] [app]` | the server as the release builds it (with its commit and date, for Status), the Linux app and the stand-in OBS (`make desktop-linux`), copied to `$DOCS_PICTURES_WORK/bin` | 5 min |
| `demo.sh seed` | the demo: the sample library uploaded as a paired app uploads, then collections, stars, links, two cuts and a montage. `demo.sh up [http]`, `tidy`, `down` | 11 min |
| `browser.sh` | the server's pages in Chromium: the library, `hero.png`, a clip's editor, Send, links, collections, Shares, Select, the montage editor, Status, Upload, and a fresh server's first run | 2 min |
| `social.sh` | `docs/assets/social-preview.png`, from `hero.png` | seconds |
| `phone.sh` | the library and Upload on an iPhone (WebKit), the share sheet sending a clip on an Android phone (Chromium) | 1 min |
| `app.sh` | the app's window on the library, paired with the demo and standalone with eight clips imported | 5 min |
| `settings.sh` | the app's Settings (the first page, Hotkeys, Capture, Connection, Status and its Log, Settings beside the library) in the real app; the first page, Hotkeys, Updates and both setups' steps in Windows' words; the server's Pair a device | 1 min |
| `loops.sh [save] [editor] [share]` | the loops: `save.mp4`, `save.webp` (the README), `editor.mp4`, `share.mp4`, each with its still | 3 min |
| `installer.sh` | the Windows installers' pages under Wine, from installers built by `make desktop-windows` or downloaded from the version's release | 6 min |
| `status.sh` | only the two pictures of the app's Status page (`app-status.png`, `app-log.png`) | 20 s after a build |

Each of browser, phone, app, settings and installer takes picture names to take only those:
`browser.sh select-bar.png` or `settings.sh setup/img/app-settings.png` (a file name alone takes
every picture of that name). `git status docs README.md` then shows what changed.

The times are on a 12 core machine with no graphics card (the jobs and the app draw on the CPU).

## Which picture comes from where

| Pictures | Script |
|---|---|
| `img/hero.png`, `collection-link`, `editor-audio-tracks`, `editor-picture`, `editor-trim`, `editor-versions`, `montage-editor`, `select-bar`, `send-panel`, `share-dialog`, `share-page`, `shares-page`; `setup/img/library`, `clip-new-link`, `server-status`, `upload`, `server-first-admin`, `server-setup-1-welcome`, `-2-folders`, `-3-hardware`, `-6-done` | `browser.sh` (`web.mjs`) |
| `assets/social-preview.png` | `social.sh` |
| `setup/img/phone-library`, `phone-upload`, `phone-share-sending` | `phone.sh` (`phone.mjs`) |
| `setup/img/app-library`, `app-standalone-library` | `app.sh` (`app-library.sh`) |
| `img/app-settings-beside`, `setup/img/app-settings`, `app-hotkeys-linux`, `app-settings-capture`, `app-settings-connection` | `settings.sh` (`app-settings.sh`, the real app) |
| `img/app-status`, `app-log` | `status.sh` (`app-settings.sh`) |
| `img/app-settings`, `app-hotkeys`, `app-updates`; `setup/img/app-setup-*`, `app-light-*`, `app-linux-choice`; `server-pair-a-device` | `settings.sh` (`app-pages.mjs`, Windows' words) |
| `img/save.mp4`, `save.webp`, `save.png`, `editor.mp4`, `editor.png`, `share.mp4`, `share.png` | `loops.sh` (`loops.mjs`) |
| `setup/img/installer-*`, `update-small` | `installer.sh` |

## How a shot becomes a picture

Each tool writes the shot as taken under `$DOCS_PICTURES_WORK/raw/<group>/`, at its path under
`docs/`. `put` (`lib.sh`) brings it to 256 colours with ffmpeg's palettegen and paletteuse into
`docs/`: dithered for the pictures with game footage in them, flat for the app's pages and the
installers, whose flat colours dithering would only make larger. It says where a picture's size
differs from the one it replaces.

The loops are recorded with Playwright's video at 1280x800 and cut at the marks the recording
prints, so the waits (the upload, the preview being made, the link page loading) are left out:
a steady 25 fps, the last 0.6 s fading back to the first frame, muted H.264 for the site
(`<video autoplay muted loop playsinline>` with the still as its poster) and an animated WebP at
960 px and 15 fps for the README, where GitHub plays no video.

## What the pictures show

- The demo is a server named `clips.example.com` with sam's library: fifteen clips of the sample
  library, recorded at the times `library/clips.tsv` gives, moved by whole days so the newest is
  two hours old. Two clips are kept out: the save loop uploads one, Upload sends the other.
  `demo.sh tidy` deletes what a run added (a clip, the share loop's link, the editor loop's cut).
- The app is GAMING-PC of a made-up user, `/home/sam` on Linux, `C:\Users\sam` in Windows' words,
  with the stand-in OBS (`fake_obs`) and Save a clip on Alt+F10.
- The pages in Windows' words show this checkout's version and the OBS it pins
  (`desktop/obs/pinned.json`); an update offers the next patch version.
- WebKit (the phone, the app's window) keeps the session cookie of an https name over https
  alone, so those run against the demo on its http address.
