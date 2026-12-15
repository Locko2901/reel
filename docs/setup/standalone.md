# Standalone: the library on your PC

A new install of the app is reel by itself. It keeps your library on the gaming PC and shows it in
its window, with the same pages a server has: the editor, montages, collections, favourites, and
copies under a size for chats with an upload limit. Nothing leaves the PC, and there is no server
to run and no account to make.

To send a clip, you drag its file into the chat: **Show in folder** has it selected, or a copy under
the chat's upload limit downloads. Share links need a server, which you can
[add at any time](#add-a-server-later).

## 1. Install the app

Follow the guide for your PC: [All in one](all-in-one.md) or [Your own OBS](own-obs.md) on
Windows, [Linux](linux.md) for the AppImage or the `.deb`. Every installer carries what standalone
needs, ffmpeg included.

## 2. Check that it is standalone

A new install starts standalone, so there is usually nothing to do:

- **reel** on Windows, and **Set it up for me** on Linux: the setup's last step, **Where clips
  go**, has **This PC only** chosen already. Press **Next**, then **Finish**.
- **reel light**, or your own OBS on Linux: the setup for your own OBS has **This PC only** chosen
  on its **Where clips go** too ([Your own OBS](own-obs.md#2-the-setup)). Press **Next** to
  **Done**, then **Finish**.
- An app that was paired with a server keeps that through an update. To switch it, open Settings,
  [**Connection**](../settings/connection.md#mode) and set **Mode** to **standalone**.

When it worked, **Mode** says "reel runs on this PC", and the window shows the library.

![The library in standalone mode](img/app-standalone-library.png)

The library lives in `%LOCALAPPDATA%\reel\library` on Windows and `~/.local/share/reel/library` on
Linux, until you [move it to another drive](#the-library-on-another-drive). The menu of the bar at the
foot of the window has a **Library** line: on this PC, where it lives, and whether reel on this PC
runs.

The library opens in the app's window alone, not in a browser: reel on this PC lets in only the
app, with a key that changes at each start ([Privacy](../privacy.md#the-library-on-this-pc)).

## 3. The first clip

1. Play a game and press **Save a clip**: Alt+F10 after the setup of reel's own OBS. With your own
   OBS, set a key under Settings, **Save a clip**, or use OBS's own **Save Replay** hotkey. The "clip
   captured" sound plays.
2. A second or two later the notification "Clip in the library" appears. Click **Open**.
3. On the clip's page, under **Send**, press **Show in folder**: the folder opens with the file
   selected. Drag it into the chat.
4. For a chat with a lower upload limit, pick a size under it in the list instead and press
   **Download**. A note at the bottom of the page says where the copy went, with **Show in folder**.

A clip OBS saves in H.264 with AAC sound, up to 1440p and 50 Mbit/s, goes into the library as it
is, never encoded again.

In standalone, the tray and the window offer **Save clip** and **Record a session**, and the
hotkeys **Save a clip** and **Record a session**, alone.
Save and share, Share the last clip and Copy link make links, and links need a server.

### The files are on this PC

A clip's files are in the library already, so the window opens them where they are instead of
downloading a copy:

- **Open** plays the file in the PC's own player. **Show in folder** opens its folder with the file
  selected: Explorer on Windows, your file manager on Linux (or the folder alone, where the file
  manager cannot select a file).
- They are under **Send** for the version as it is, on each row under **Versions**, in **Details**
  for the raw file reel kept, and in a clip's menu in the library (**Open the file**). `d` on a
  clip's page opens its current version.
- A copy under a size, an animated GIF or WebP and the zip of picked clips are made to be sent:
  they download to your Downloads folder, as on a server.
- A file moved or deleted outside reel does not open, and the page says so. Move it back, or delete
  the clip.

## How it treats the PC while you play

- **Low priority.** Every ffmpeg runs at the lowest priority: Windows' idle class, `nice 10` on
  Linux.
- **Heavy work can wait for the game.** On Windows, with Settings, Encoding, **Encoding waits
  while a game has the screen** on, a re-encode, the hover loop and the filmstrip, and the copies
  under a size wait while a game has the screen, and run when it lets go. It is off unless you
  turn it on, for every game or for one game alone ([Games and apps](../games-and-apps.md#the-waits)).
- **The graphics card where it can.** When it starts, reel tests the encoders with a short encode
  and takes the first that works: on Windows NVIDIA NVENC, AMD AMF, then Intel Quick Sync; on
  Linux Intel Quick Sync, then VAAPI; else the CPU. Settings, **Encoding** shows which one, and its
  **GPU encoder** picks another; Settings, **Status** names the ffmpeg that came with the app, with
  its licence.
- **A cap on its size.** **Library cap** (Settings, Library folder, 100 GB to start with) moves
  the oldest clips to the trash when the library grows past it, as on a server
  ([The library cap](../sharing.md#the-library-cap)). A starred clip or one in a collection never
  goes, and neither does a clip that is on no server, unless you turn **The cap spares unsent
  clips** off. The line under the cap says what it would move at the size you type.

## The library on another drive

The library holds every clip with its versions, their database and the raw files reel kept, and it
grows with your clips. To put it on a bigger drive:

1. Open Settings, **Library folder**. Under **Library**, **Library folder** says where the library
   is, how much it takes, and how much is free on its drive.
2. Press **Move** and pick a folder on the other drive. An empty folder takes the library itself; a
   folder with other things in it, such as `D:\`, gets a new folder `reel library` inside it.
3. The panel says how much moves and how much is free there. Press **Move**.

While it moves, reel on this PC stops and the panel shows how far it is. Every file is copied, then
read back and checked; only then does reel start again from the new folder, and the old one is
removed. Clips you save meanwhile wait in the clips folder and go into the library once it is back.
**Stop** leaves the library where it was. On the same drive the folder is just renamed, at once.

If the app or the PC stops halfway, the next start rolls the move back, or finishes it once every
file was checked. The library is always whole in one of the two places, and the panel says which.

A drive you unplug, such as a USB drive, works too. While it is away, reel on this PC waits: **Save
clip** still saves, the clips wait in the clips folder, and reel starts again by itself within ten
seconds of the drive coming back. If Windows gives the drive another letter, press **Move** and pick
the library's folder at its new letter: a folder that holds a reel library is taken up as it is.

A folder on the network is refused, because reel's database needs a drive of this PC. For a library
on a NAS, [run reel as a server](server.md).

## A copy of the library

Settings, **Library folder**, **Make a copy** puts the whole library (the database,
every clip with its versions, the trash and the raw files reel kept) into a new folder named like
`reel copy 2026-11-04 2130`, in a folder you pick: a backup drive, or a USB drive to take to another
PC. reel goes on while it copies, and every file is read back and checked before the folder gets
its name. The copies under a size are left out; reel makes them again when they are asked for.

A copy is good for two things:

- **Keeping it.** If the drive with the library dies, the copy has every clip as it was when you
  made it. Each copy is a folder of its own; delete the old ones you no longer need.
- **Another PC.** Take the copy along, install reel there, and use it.

To use a copy, on this PC or another one: Settings, **Library folder**,
**Move**, and pick the copy's folder. reel takes up the library in it as it is and works in that
folder from then on; the library it used before stays where it was, and picking that folder again
goes back. To keep the copy itself as it is, copy its folder to where the library should live
first, and pick that one. The copy's `README.txt` says the same.

## New versions

Under Settings, **App**, **Updates**, **Check now** asks GitHub for the newest release.
Settings, **App**, **Look for new versions on GitHub** asks by itself while it is on: a minute after the
start, then every six hours by the clock (once a day with **New versions** off). The setup's
**Look for new versions on GitHub**, on its **New versions** step (reel light's setup has it too), is
the same switch, on unless you switch it off there; with the setup skipped, or on an app set up
before the setup asked, it is off until you turn it on. When a
newer reel is out, **Install reel** and the release's notes appear there and in the tray menu. The
app takes the installer of its own package from the release (reel, reel light or the AppImage),
checks its signature, and puts it in place; your settings and your library stay. On Windows, reel
closes, its installer shows its progress in a small window, and reel opens again by itself
([Updates](../desktop-app.md#updates) has every step).

A standalone app of 1.11 or earlier cannot install an update itself: install the new version by
hand once, from the releases page (**Open the releases** opens it), the same way as the first.
The `.deb` never updates itself.

## Add a server later

A server of your own adds share links that play in the chat
([The server](server.md) sets one up).

1. On the server, open Settings, Devices and press **Pair a device**. A code appears, good for ten
   minutes and one use.
2. In the app, open Settings, **Connection**. Under **A server, later**, enter the **Server
   URL** (`https://clips.example.com`).
3. Under **Pairing**, enter the **Pairing code** and press **Pair**. When it worked, **Pairing**
   says "paired".
4. When the library on this PC holds clips, a short wizard opens. Its first page says how many
   clips there are, how much room they take, and where the library's folder is, with **Open
   folder**: pairing moves nothing, and OBS's clips folder looks empty because the library takes
   each clip in as it is saved. Then:
   - **Which clips**: all of them, or a pick. **Pick in the library** opens the library with its
     Select bar: pick the clips there and press **Upload to the server**, which brings you back.
   - **Afterwards, on this PC**: **Keep the copies here**, or **Remove each from this PC**.
     Nothing is removed before the server has checked the whole file and made the clip's edits;
     then the clip goes to the library's trash here, which keeps it for its days
     ([Trash](../settings/storage.md#share-trash-days)), where **Restore** brings it back.
   - **New clips**: **To the server** sets **Mode** to connected now, so each new clip goes up and
     the window shows the server's library; **Into the library on this PC** keeps it standalone.
   - **To the server**: every clip with how far it is, sent one at a time after any new clip. It
     goes on where it stopped after the app quits or the PC restarts. A clip that failed says
     what happened and what to do, with **Retry**; while the server does not answer, the clip's
     row says so, and the run goes on by itself once it does.
5. **Not now** closes the wizard. Settings, **Connection**, **The library on this PC** opens it
   again, and **Upload to the server** on Settings, **Status** or in the library's Select bar
   sends a clip or a pick the same way, the copies here kept.

A clip the server has already is never sent twice: running the wizard again sends only what is
missing. Clips you did not send stay in the library on this PC; while **Mode** is connected, set
it back to **standalone** to see them.

### What goes with each clip {#what-goes-with-each-clip}

Its original, checked by its size and SHA-256 when it arrives, and with it the title, the
description, the recorded time and where that time came from, the game (a game's collection
follows from it), whether it is a session recording, the poster's frame, whether it holds
another person's footage, your star, the collections you put it in, and its edits.

The edits go as their recipes: the server makes each one again from the original, in the same
order, and the one that was current here is current there. A recipe is a few lines where a cut
file is a second copy of the video to send, and the server makes its own previews and copies
from each version anyway. A version made again by another encoder can differ from the one here
by a frame at a cut.

What stays here: a poster image you uploaded (the server shows the frame chosen before it),
the library's own previews and copies under a size, which the server makes itself, and the
trash. A part of a clip saved as a clip of its own goes as a clip of its own, without its tie to
the clip it came from.

A clip the server had before keeps its title, its poster and its versions; it takes the edits it
lacks, your star, the collections, and the description when it has none. An older server keeps
the file, the title, the game and the recorded time, nothing more: the wizard says so, and keeps
the copies here.
