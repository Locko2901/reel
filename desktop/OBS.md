# What reel uses of OBS, and what checks it

The list a new OBS is held against: every part of OBS reel relies on, and what checks it. A pull
request that moves the pin in `desktop/obs/pinned.json` runs every desktop job
(`desktop/ci/changes.sh`), and its description lists the hand tests at the end of this page.

"Linux" is `obs-e2e.sh` (`make
desktop-obs-e2e`, the pinned OBS's own Ubuntu package under Xvfb), "Wine" is
`check-obs-start.sh` (`make desktop-obs-start-check`, the OBS inside reel's installer, the
package with OBS), and "else" names the unit tests, the other checks, a test by hand, or why
nothing here can.

| What | Linux | Wine | Else |
|---|---|---|---|
| WebSocket: Hello, Identify with the password, `GetVersion` | connects with the password; the version logged | connects; the version is the pin's | the authentication string against the protocol's (`obs.rs`) |
| The 28 request types of the code | each in `availableRequests` | each in `availableRequests` | `obs-requests.sh --check` in `make desktop-check` |
| WebSocket settings: port 4466, a password, no alerts | `config.json` checked | the app connects with them | `bundled.rs` |
| `--multi`, its own settings folder | beside the user's OBS, whose files stay the same to the byte | | |
| `--portable`, `portable_mode.txt` | | the install's layout; the app finds its OBS | `check-installers.sh` |
| `--startreplaybuffer`, `StartReplayBuffer`, `RecRB` | the buffer fills; Simple mode has it turned on | `Replay Buffer Start` in OBS's log | |
| `--profile`, `--collection`, `--scene`, `--disable-updater`, `--disable-missing-files-check`, `--minimize-to-tray` | started with them, no window | started with them | `bundled.rs` (the arguments) |
| `--only-bundled-plugins` (the copy for games run as administrator) | | | `check-elevate.sh` (the arguments, a stand-in OBS); by hand |
| `global.ini` and `user.ini`: no wizard, no updater, no question on exit, the tray | no OBS window, wizard or dialog | | `bundled.rs`; `check-obs-window.sh` (the window hidden, shown, closed, the real OBS under Wine) |
| The profile: video, audio, the replay buffer's time, size and folder, the format, tracks and their names | written and read back; changed in OBS and kept; Simple mode stands | an update keeps it | `bundled.rs`, `readback.rs` |
| `SaveReplayBuffer`, `ReplayBufferSaved` | the Save hotkey saves, the path arrives, the clip is 15 to 25 s | | by hand, a game's clip |
| A setting changed in the app: the bundled OBS started again on its files; the user's own OBS told over the WebSocket (`SetProfileParameter`, `SetRecordDirectory`, `StopReplayBuffer`, `StartReplayBuffer`) | the bundled: `--format` and `--clip-length` reach the next replay, in Simple mode too | | the user's own: `obs.rs` (`apply` over a profile, the folder's fallback) |
| The user's own OBS (its WebSocket on 4455, its profile's name with `GetProfileList`, its files never written) | | | `e2e.sh`, `check-standalone.sh` (reel light's setup, with a password and a profile) and the other checks against the stand-in OBS; by hand |
| Formats: mkv, hybrid MP4 | both saved and read | | |
| x264 | the replays above | | |
| NVENC, AMF, Quick Sync, VAAPI | | | no GPU on a runner: by hand |
| The screen: `xshm_input`; PipeWire on Wayland; `monitor_capture` on Windows | X11: in the scene, frames recorded | | `check-appimage-arch.sh` (PipeWire's source written); Windows': by hand |
| Game capture (`game_capture`, `vkcapture-source`) and the game's name (`GetCurrentProgramScene`, `GetSceneItemList`, `GetInputSettings`) | | | no game here: `obs.rs` (the window's name), `e2e.sh` (the stand-in's game); by hand |
| Desktop audio and the microphone (PulseAudio, WASAPI), the device lists (`GetInputPropertiesListPropertyItems`) | a tone at its level in the full mix and on its track, the microphone silent; Desktop audio's devices listed, Microphone's list answered (the image has no microphone) | | WASAPI's: by hand |
| Application audio (Game audio, Discord) | | | no game or Discord here: `bundled.rs` (the kinds and the window); by hand |
| The tracks: mixers, `RecTracks`, the names | Full mix, Microphone, Desktop in the replay and on the server | | Game and Discord's: by hand |
| Volumes and mute (`SetInputVolume`, `GetInputVolume`, `GetInputMute`) | changed in OBS, read back, kept | | |
| The microphone's filters: RNNoise, Speex, the gate (`CreateSourceFilter`, `RemoveSourceFilter`, `GetSourceFilterList`) | from the scene file; then the app's own requests set Speex, none, RNNoise and the gate | | `bundled.rs` (`SetSourceFilterEnabled`, the order); NVIDIA's (an RTX card): by hand |
| The kinds probed (`GetSourceFilterKindList`, `GetInputKindList`) | the probe runs | | `runtime.rs` |
| A session recording: `StartRecord`, `StopRecord`, `GetRecordStatus`; `RecordStateChanged` with its file at the start and at the stop; `RecordFileChanged` when OBS splits it | started from the command line beside the running replay buffer, on its encoder (OBS starts no second one), a replay saved during it, the reminder at the minute the setting asks for, stopped by the hotkey: the file taken as a recording, as long as it ran; OBS killed mid recording: the file kept and taken; Quit while recording: stopped first, the file whole; `StartRecord` and `StopRecord` in OBS by hand: followed as a session recording started in OBS | | `obs.rs` (the events as OBS 33 sends them), `session.rs` (the reminders, a start's rules, the disk's room), `check-standalone.sh` (Record in the window, the tray, the hotkey, a start OBS refuses, against the stand-in OBS); a split recording and the user's own OBS: by hand |
| A scene, an input or a scene item changed (the game read again) | | | `obs.rs` (the subscription) |
| The meters (`InputVolumeMeters`, while a page shows them) | | | `obs.rs` (the levels in dB); by hand, that they move |
| reel's hotkeys | Alt+F10 saves | | `check-standalone.sh` (a key changed); Windows': by hand |
| OBS's own Save hotkey, when OBS runs elevated | | | `bundled.rs` (the key written); by hand |
| Capture games that run as administrator: the copy, the task | | on without the copy: OBS runs without the rights, the app says why | `check-elevate.sh`; by hand |
| No safe mode question after a crash (`.sentinel`) | killed, started again, no question | the first start after an update ended to skip Wine's warning | by hand, after Quit and an update |
| Started again after a crash, as it was | killed while the buffer runs: it runs again; killed while paused: started without `--startreplaybuffer`, the buffer stays stopped; the end of OBS's log in reel's | | `obsbox.rs` (the stops in a row, Start OBS again, a hang or a WebSocket gone ended) |
| A crash loop after an encoder change goes back to the encoder of the last replay | an OBS started with SVT-AV1 killed 2 s in: x264 in reel's settings and OBS's, SVT-AV1 refused, the buffer runs, the notification and the tray's line say so | | `obsbox.rs` (the rule, a stand-in OBS that crashes with AMF); a real crashing encoder: by hand |
| How reel stops OBS: SIGTERM; WM_CLOSE, the task, `reel-stop` | SIGTERM, and an installer's quit stops it for good | | `check-obs-window.sh` (WM_CLOSE), `check-install-stop.sh` (a stand-in) |
| OBS only while something needs it (the replay buffer while a game runs): closed as at Quit, started again on its files | `obs-on-demand.sh`: no OBS with no game, the Save hotkey refused; a game starts it with `--startreplaybuffer`, a clip saved; closed by SIGTERM once the grace period passed, exit code 0, no crash said, not started again; started for a session recording and closed after it; a change made meanwhile at its next start; OBS's window open keeps it; Quit while closed; what idle reel costs with OBS and without | a stand-in game starts it, its replay buffer runs, it closes by WM_CLOSE with exit code 0 after the grace period (`check-obs-start.sh`); started again after a close through the second task, hidden, no safe mode question (`check-obs-window.sh`) | `obsbox.rs` (closed, started, its window, a change meanwhile, Hold and Quit while closed, no count of stops), `detect.rs` and `programs.rs` (what needs it, a program not sorted yet out of full screen and back within the grace period or out for good, two at once, the words); Open OBS, the copy and fullscreen programs: by hand (Wine's `SHQueryUserNotificationState` never says full screen) |
| An update of reel, the package with OBS | | the newest older release, then this one: OBS's settings kept, the app and OBS back | |

## What to test on Windows for a bump

By hand, with reel (the package with OBS) from the pull
request's artifact: a game in fullscreen, saved with the hotkey (the clip, its game's name, its
audio on Game and Discord on its own track); the screen without a game, and the desktop audio
and the microphone from the setup's lists; the microphone's noise suppression (RNNoise, Speex,
and NVIDIA's on an RTX card) and the gate; each GPU encoder the setup offers on that PC, its
test and a saved clip; Capture games that run as administrator (the copy, the task, OBS's own
Save hotkey); a session recording in a game, started and stopped with its hotkey, its reminder
heard in full screen; OBS hidden, Show OBS and Hide OBS, and no question about safe mode after Quit, an
update or OBS ended. With the replay buffer while a game runs: OBS gone from Task Manager while no
game runs, back with a game and its first clip, gone again after the grace period, and the same
with Capture games that run as administrator (the copy's OBS closed and started through its
tasks, OBS's own Save hotkey in a game run as administrator). A program not sorted yet in full
screen starts it too: alt+tab out and back within the grace period, and OBS and its buffer go on;
out for longer, OBS is gone after the grace period.
