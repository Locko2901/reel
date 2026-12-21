# The sample library: where it came from

The clips reel's docs and README show. Every one was recorded on 2026-11-03 from open source
games, on a PC's CPU with no graphics card, with bots or the game's own AI only; the player is
`sam`. Nothing in it was made by AI: no generated pictures, voices, music or footage.

- The clips (1.8 GB, not in the repository): the clips as a player's recorder would save them
  (1920x1080 H.264, 60 fps, a keyframe every 2 s, AAC 48 kHz; one audio track, or three named
  Game, Microphone, Voice chat). `rebuild.sh` makes them again (below).
- `clips.tsv`: each clip's recording, start, length, name, game, title (empty: reel's automatic
  name), the time it was "recorded" for the demo library, its tracks and its poster second.
- `recordings.tsv`: how each recording is made again.
- The Xonotic demos the clips were played from, with the recording client's console logs that
  `xonotic/events.py` reads (29 MB, not in the repository).
- The scripts that made them, in this folder (below).

Where to get it: this repository's pre-release
[`sample-library`](https://github.com/Locko2901/reel/releases/tag/sample-library) holds the
clips, the demos and their logs, and `SHA256SUMS`; `fetch.sh` downloads them into the folders
`DOCS_PICTURES_CLIPS` and `XONOTIC_DEMOS` name, each checked against `SHA256SUMS`, and keeps a file
already there with its SHA-256. Without the release, `rebuild.sh` makes the clips again from the
games' downloads, as far as "Made again" (below) says.

## The games

### Xonotic 0.8.6

- **Where from**: `https://dl.xonotic.org/xonotic-0.8.6.zip`, its sha512 checked against
  `xonotic-0.8.6.sha512` on the same server.
- **Licence**: the whole release is GPL 3 or later (`COPYING`: "All source files ... are under
  the GPL version 3 or any later version"); the engine, DarkPlaces, GPL 2 or later. Maps, models,
  textures, sound and music are part of the release under the same terms.
- **Credit**: Xonotic, by Team Xonotic, https://xonotic.org, GPL 3 or later.
- **How it was recorded** (`xonotic/`): a dedicated server with bots only
  (`server.cfg`, `sam-bots.txt`: sam is a bot with the game's own bot names around it, skill 6
  plus sam's own offsets); a client named `spec` records a demo while it follows sam
  (`record.sh`, `record.cfg`); `events.py` lists sam's frags with their times; `demo_mark.py`
  copies the demo with console commands at chosen server times (fast forward at 25x, slow down
  8 s before, capture on, capture off and quit); `capture.sh` plays that copy at 1920x1080 with
  the "high" effects into the game's own frame by frame capture (Ogg Theora quality 63, Vorbis,
  the game's sound), with no chat panel, pressed keys panel, spectator lines, console notices or
  stats question.
  The cut (`cut.sh`) makes the H.264 clip.

| Clip | Match | Window | What happens |
|---|---|---|---|
| `xon-solarium-run` | deathmatch, Solarium, 6 bots, 6 min (`dm-solarium.dem`) | server time 274.35 to 313.35 | sam goes from 11 frags (4th) to 20 (1st), the frags between 2.5 and 35.5 s, a triple frag among them |
| `xon-catharsis-cap` | capture the flag, Catharsis, 4 against 4 (`ctf-catharsis.dem`) | 370.2 to 407.2 | sam carries the blue flag through a fight, drops from 90 health to 1 (13 to 18.5 s), frags Dominator at 1 health, picks up health and caps it (29 s; 22.00 s with the flag, the match's best, said only in the game's console) |
| `xon-catharsis-return` | the same match | 267.2 to 287.2 | sam frags their carrier at the door of their own base and returns red's flag |
| `xon-afterslime-massacre` | instagib deathmatch, Afterslime, 6 bots, 5 min (`insta-afterslime.dem`) | 142.83 to 181.83 | 18 frags in 39 s (18 to 36), a massacre and two triple frags |
| `xon-afterslime-win` | the same match | 183.83 to 205.5 | the last frags and the win, 40 to 30 |
| `xon-afterslime-open` | the same match | 33.83 to 60.83 | the match begins ("Begin!", 5:00); sam has 7 frags by 26 s |
| `xon-catharsis-run` | the Catharsis match | 43.2 to 68.2 | sam takes the blue flag in their base at 12 s and is fragged by Hellfire at 22 s |
| `xon-solarium-win` | the Solarium match | 373.35 to 400.5 | the last frags and the win, 27 to 19 |
| `xon-solarium-triple` | the Solarium match | 146.35 to 181.35 | 6 to 9 frags; uploaded through the web page in the Upload picture, under an OBS replay's file name |
| `xon-afterslime-five` | the instagib match | 63.83 to 81.83 | the clip the save animation uploads |

### SuperTuxKart 1.4

- **Where from**: Ubuntu 24.04's `supertuxkart` and `supertuxkart-data` 1.4+dfsg-3ubuntu1, in
  the games image (`games.Dockerfile`).
- **Licence**: code GPL 3 or later; art, sound and music per file, mostly CC BY-SA 3.0 and 4.0,
  also CC BY 3.0, CC0 and public domain (`/usr/share/doc/supertuxkart-data/copyright`, which names
  each author). Black Forest: Sven Andreas Belting (CC BY-SA 3.0 and 4.0), with textures and
  models by others under CC BY-SA 3.0, CC BY 3.0 and CC0. The Tux kart: Julian Schönbächler
  (CC BY-SA 3.0).
- **Credit**: SuperTuxKart, by the SuperTuxKart Team, https://supertuxkart.net; the track's and
  the karts' authors as above.
- **How it was recorded** (`stk/race.sh`, `stepclock.c`): the game's demo mode
  (the menu left idle for a second, then a race of AI karts only, the camera on the last kart of
  the grid, the default kart Tux, the player profile `sam`), 1920x1080 at 60 fps under stepclock,
  the game's sound from OpenAL Soft's wave writer on the same clock (`mux.sh` lines them
  up). Effects: glow, bloom, dynamic lights, light scattering; no shadows, light shafts, MLAA or
  SSAO. Internet off in the game's config, `--network none` anyway.
  The race clips start after the game's music credit (it names a musician) and end before its
  result table.

| Clip | Window (s of the race recording) | What happens |
|---|---|---|
| `stk-bf-start` | 14.8 to 38.0 | Tux, last of 7 off the grid, is 3rd by 30.0 s (race 0:24) |
| `stk-bf-lead` | 96 to 118 | nitro at 1:34.98 from 2nd, 1st from 1:35.98 to 1:41.98, then down to 4th |
| `stk-bf-finish` | 112 to 127.5 | a hit at 1:48, down to 6th, across the line 6th at 1:58.3 |

### 0 A.D. Alpha 26

- **Where from**: Ubuntu 24.04's `0ad` 0.0.26-6ubuntu0.24.04.1 and `0ad-data` 0.0.26-1.
- **Licence**: code GPL 2 or later; art and sound CC BY-SA 3.0 (`LICENSE.txt`: "include attribution
  to Wildfire Games"; `/usr/share/doc/0ad-data/copyright`).
- **Credit**: 0 A.D., by Wildfire Games, https://play0ad.com, art CC BY-SA 3.0.
- **How it was recorded** (`0ad/`): a skirmish on Greek Acropolis (2 players), sam
  (Athenians, player 1, whose screen it is) played by the Petra AI at "very hard", against Petra
  at "medium" (Spartans), map and AI seeds 1. `scout.sh` plays it first without graphics, with the
  `samscout` trigger logging every ten game seconds each side's units fighting and where; the
  game is deterministic, so the visual run (`play.sh`, under stepclock at 1920x1080, 60 fps, the
  sound from OpenAL's wave writer) plays the same game. The `samcam` GUI mod fast forwards to the
  moment (25 to 50 times speed, the camera parked on an empty corner), then plays at speed with
  the camera panning across the town or following one of sam's fighting units, hides the top
  panel's version label and the chat lines (the AIs' messages to their allies, with their
  names), and quits at the end.

| Clip | Window (game time) | What happens |
|---|---|---|
| `0ad-battle` | 545 to 581 s | sam's soldiers cross into the enemy's territory and take the tower at the edge of their town (its banners turn blue at 10 s) |
| `0ad-city` | 1187 to 1216 s | a slow pan across sam's town: the civic centre, a field, houses, towers; population 131/140 |
| `0ad-defence` | 1273 to 1290 s | the camp, then the big fight on the road at sam's border as the enemy attacks (69 of sam's soldiers fighting at 1290 s) |
| `0ad-push` | 1437 to 1471 s | sam's army up on the enemy's hill, a tower of theirs flying sam's banners, their town down to its last buildings |

## The voices and the room

On the clips with three tracks: **Game** is the game's own sound. **Microphone** is quiet room
tone, pink noise at about -56 dBFS through a 2.5 kHz low pass, made by ffmpeg's `anoisesrc`
(a noise generator, not AI). **Voice chat** is speech from LibriVox's recording of Oscar Wilde's
*The Importance of Being Earnest* (2012 dramatic reading, act I,
https://archive.org/details/importanceofbeingearnest_2012_librivox, public domain: LibriVox
dedicates its recordings to the public domain), from past the introduction so no reader's name
is heard, band limited to 300 to 3400 Hz like a headset and heard in bursts of 4.5 s out of 11.

## Made again

`rebuild.sh <clips folder> [clip ...]` makes the clips again from the games' official downloads,
in the games image with no network: Xonotic's zip from dl.xonotic.org (its SHA-512 as
`xonotic-0.8.6.sha512` there gives it), SuperTuxKart and 0 A.D. from Ubuntu 24.04 at the versions
above, LibriVox's act I from archive.org (its SHA-256 pinned); the Xonotic clips need the demos
too, in the folder `XONOTIC_DEMOS` names (`fetch.sh` puts them there). `recordings.tsv` gives
each recording's arguments; `cut.sh` cuts the clips at `clips.tsv`'s windows. About 2 GB for the
games and their image's 8 GB, and 150 MB a minute of recording.

How far each game makes the same clips again (tried on 2026-12-21, one clip each):

- **Xonotic: the same clips.** A demo plays back what was recorded, so a capture of the same
  server times gives the same moments: `xon-solarium-run` made again shows the same frags,
  scores, health, ammunition and kill feed in every frame as the clip, but for the game's own
  random effects (blood decals) and a fraction of a frame of view in fast turns; its three tracks
  match (the loudness over time of Voice chat and Microphone correlates 1.000 with the clip's,
  of Game 0.98). It needs the three demos, which are not in the repository. A 39 s clip took
  about 8 minutes of capture on 12 CPU cores, the download and the cut about 3 more.
- **0 A.D.: the same game, the camera a little apart.** The game is deterministic: with the
  civilisations and seeds above, `0ad-battle` made again shows the same soldiers taking the same
  tower at the same game times. The camera follows a soldier it picks again every four game
  seconds from where the run starts, so it frames them a little differently. Where each window
  starts in a recording depends on that start, so `recordings.tsv` gives the shift once a
  recording has been looked at: only `battle.mkv`'s is known. `city.mkv` (a pan across the town
  whose coordinates were not kept), `defence.mkv` and `push.mkv` are not in `recordings.tsv`:
  each takes one run of `0ad/play.sh` and a look at its frames for its shift. The battle's 48
  game seconds took 12 minutes.
- **SuperTuxKart: a race of the same kind, not the same race.** The sample library's race was
  recorded with a seed and settings that were not written down. The recipe here (Black Forest,
  one lap, seven karts, seed 1, the effects above, no Christmas hats) makes a race cut at the
  same race times, but with other karts in other places, so `clips.tsv`'s titles do not fit its
  clips; `rebuild.sh` says so. A 40 s race took 11 minutes.

## The pictures made from it

`../README.md` says how the docs' pictures are taken from this library.
