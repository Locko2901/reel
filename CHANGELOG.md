# Changelog

## [1.24.2](https://github.com/Locko2901/reel/compare/v1.24.1...v1.24.2) (2026-12-27)


### Bug Fixes

* **desktop:** the setup's encoder test no longer refuses every graphics card encoder while no game runs ([9069c73](https://github.com/Locko2901/reel/commit/9069c7333b13ea53a24a0ec118ae630cb818d4d3))

## [1.24.1](https://github.com/Locko2901/reel/compare/v1.24.0...v1.24.1) (2026-12-21)


### Bug Fixes

* **desktop:** a failed clip of the library's run keeps its row in the Queue after a restart ([128ed29](https://github.com/Locko2901/reel/commit/128ed293571fc0cca1e3743d09f330c34c0799db))
* **desktop:** the Status page's Queue counts its failed clips apart from those that wait ([7c16296](https://github.com/Locko2901/reel/commit/7c162966dc9cf592d24d03a67302aaef84a0168c))
* **desktop:** the Status page's Queue keeps a clip sent from the library until the server has made its edits ([dde5325](https://github.com/Locko2901/reel/commit/dde532520485b7befbed0acafdc39025a26eabc0))

## [1.24.0](https://github.com/Locko2901/reel/compare/v1.23.0...v1.24.0) (2026-12-17)


### Features

* **desktop:** pairing a standalone app offers to send its library to the server, with its edits ([874ebca](https://github.com/Locko2901/reel/commit/874ebcabbec7b85ea2a4ddb2fdd317c54ab64e8c))
* **desktop:** Run the setup again on the Status page and in the tray menu ([26bf7b6](https://github.com/Locko2901/reel/commit/26bf7b66e6a1469952c5f783fbc0890f439a2602))
* Run the setup again in the menu of the bar at the window's foot ([646fd15](https://github.com/Locko2901/reel/commit/646fd15a42c5be2ae0dca24da1be841da43208ff))
* **server:** a clip sent from the app's library keeps its description, star, collections and edits ([73f91c7](https://github.com/Locko2901/reel/commit/73f91c75348e96328d14316fb84745b255b70c1a))


### Bug Fixes

* an upload in the browser and a folder scan date a clip by its file's time ([209f126](https://github.com/Locko2901/reel/commit/209f126cebf011e0889fb5ba2dde680e86320a9f))
* clips from reel's own library files are titled by their moment, not "master" ([5db3b0e](https://github.com/Locko2901/reel/commit/5db3b0edf4b49510a8095862d3a069a117b4e282))
* **desktop:** a clip that does not reach the server says what happened and what to do ([49afeec](https://github.com/Locko2901/reel/commit/49afeec430978d4530b7bce968e5dc71aef48aec))
* **desktop:** Retry on the Status page sends a clip of the library again in its run ([2911923](https://github.com/Locko2901/reel/commit/29119234fbc2e764e053e4bc249ff0b609b70ffa))
* **desktop:** Run the setup again from Settings shows the setup at once ([132437d](https://github.com/Locko2901/reel/commit/132437dfe20800c803843d813ab71d7d680ca1b2))
* **desktop:** the library's wizard takes the whole window, and each run lists its own clips ([900f992](https://github.com/Locko2901/reel/commit/900f992512fecbd3bea4c3a1e7e30955d0bb9a59))
* **desktop:** the Status page names a clip of the library by its title, not its file ([6e4e846](https://github.com/Locko2901/reel/commit/6e4e846fb881780856b3c2a79c6e035624614dff))
* **desktop:** the tables on the app's own pages line up their header with their rows ([a215f09](https://github.com/Locko2901/reel/commit/a215f09114902a0f7091036795e00c784ef5d7f4))


### Refactor

* **desktop:** one module for the cards that pick a value and one for a wizard's steps ([1f02aae](https://github.com/Locko2901/reel/commit/1f02aae00fe2ceb47adf8f77c3734e867690752d))

## [1.23.0](https://github.com/Locko2901/reel/compare/v1.22.0...v1.23.0) (2026-12-11)


### Features

* every group on a Settings page has its question mark, with a line of words and a link to the docs ([0ce0f4a](https://github.com/Locko2901/reel/commit/0ce0f4a59f480a9cee8555537a574b429b95b45f))
* every group on the app's own Settings pages has its question mark too, with a line of words and a link to the docs ([8654b4c](https://github.com/Locko2901/reel/commit/8654b4c61b3a302c490a88b8240de3f09ee7857a))


### Bug Fixes

* a cut on a keyframe starts on that keyframe at any frame rate ([131f08a](https://github.com/Locko2901/reel/commit/131f08a10e71ac84d2c2e2b63b4cf8dbfdac4a2a))
* Settings, Ingest shows each of its groups once ([017e0e5](https://github.com/Locko2901/reel/commit/017e0e50ab8291dc6e265ef62e6b470077979c9a))
* the editor's playhead, clicks on the filmstrip, i and o follow the cut that plays ([5be860a](https://github.com/Locko2901/reel/commit/5be860a324552b16aa59da70e436bbb52bda725a))
* the Linux app's Status page names the ffmpeg build it carries, not the Windows one ([f6d14a7](https://github.com/Locko2901/reel/commit/f6d14a7f8e1a4b9b0bf2c0af2c877f99f8caf018))
* use this frame as poster takes the frame shown while another version plays ([d146c04](https://github.com/Locko2901/reel/commit/d146c04c030cd82399b144fe1cde30c24fd7bc84))

## [1.22.0](https://github.com/Locko2901/reel/compare/v1.21.0...v1.22.0) (2026-12-04)


### Features

* **desktop:** alt+tab out of a program not sorted yet and back within the grace period keeps the replay buffer and OBS ([d2547a8](https://github.com/Locko2901/reel/commit/d2547a884051e3f9f2b0c4b4621a448e79032cdc))
* **desktop:** with the replay buffer only while a game runs, reel's own OBS runs only while something needs it ([1a38f94](https://github.com/Locko2901/reel/commit/1a38f94e3fc8efc9d3b20b05e54c1b7c863d243b))
* every page, in the app and in the browser, is set in Atkinson Hyperlegible Next, a typeface made to be easy to read ([51a9d74](https://github.com/Locko2901/reel/commit/51a9d74a71ae54aaa5467942dfe4a18c48377ce1))
* Settings opens as a sheet over the page you were on, its nav with icons, a gear by your initial ([174b188](https://github.com/Locko2901/reel/commit/174b188a73467e2c0b867c0877bd84eed85c3cef))
* the gear is the one way to Settings by pointer, its key in its tooltip ([47b2fc0](https://github.com/Locko2901/reel/commit/47b2fc05f20c468455199550ac66deb80b936581))
* while reel on this PC starts, the window shows the library's layout for the library to fill in ([f897eb3](https://github.com/Locko2901/reel/commit/f897eb35d7ad6fcaa40de62f8b8c6ae4d3821b1b))


### Bug Fixes

* a start in standalone shows the library's page, not Settings, while reel on this PC starts ([9a97ff8](https://github.com/Locko2901/reel/commit/9a97ff818a9062f322d98f9015dadfd47dcf4e48))
* **ci:** the real OBS check waits for Settings' Capture page, not the old window view ([63f7844](https://github.com/Locko2901/reel/commit/63f784443f9b0877c43072ea559b0c66dc2b5584))
* **deps:** cookie 0.18.3 (GHSA-8wcq-xq25-7fhm) ([093df9a](https://github.com/Locko2901/reel/commit/093df9abfc6bb8d35fd40e4853a032a2ef4a0bec))
* on Windows the sheet's content keeps its size between pages on a wide window ([4fcfdc0](https://github.com/Locko2901/reel/commit/4fcfdc0ab225d0ea09bb69deeac648434eef5981))
* on Windows the sheet's page waits for its zoom between the app's pages and the server's ([f7f3a03](https://github.com/Locko2901/reel/commit/f7f3a0351c80e41a9c1c2072ba5e13e31fb596b5))
* the library comes into the window over the page it waited on, without a blank moment ([bd70490](https://github.com/Locko2901/reel/commit/bd704907489864d857180dee91a57c17ba812c02))
* the rail's counts sit on their tiles, and its scrollbar stays out of the page ([638f46e](https://github.com/Locko2901/reel/commit/638f46e69f59a5cd02c32e4c155afd36f7ee9c47))
* the window no longer hangs on Windows when Settings opens ([5dfed67](https://github.com/Locko2901/reel/commit/5dfed6791609551f0559a0bde68cf7ee1e3b1b35))

## [1.21.0](https://github.com/Locko2901/reel/compare/v1.20.0...v1.21.0) (2026-11-26)


### Features

* Settings ends with About, for anyone signed in: the version and its build, the links, reel's licence and the credits of what it ships ([45f9c89](https://github.com/Locko2901/reel/commit/45f9c89e49f31060d43658ae9f14e597b601ccb2))
* the licence text of every crate reel is built from, at /licences on the server and beside the app, and About links to it ([a99997e](https://github.com/Locko2901/reel/commit/a99997edd1b0530bbaeeb022d60e79c02e016155))


### Bug Fixes

* Settings history fits its panel, and side by side panels start on one line ([b1bcd27](https://github.com/Locko2901/reel/commit/b1bcd2717cb4e2b5f052018b84659066c65fe79e))
* Settings history names was and now in its stacked rows ([900da54](https://github.com/Locko2901/reel/commit/900da5483648d694672cd99577d8892d502f8160))
* the installer checks read the licence page whole, so 7z no longer ends them with SIGPIPE ([8ce16bb](https://github.com/Locko2901/reel/commit/8ce16bbde28069ba696959170a832e5a27f23b5d))

## [1.20.0](https://github.com/Locko2901/reel/compare/v1.19.0...v1.20.0) (2026-11-24)


### Features

* Settings has one nav on every page, the app's and the server's, opening on Essentials, and a Hotkeys page with every key ([dea980d](https://github.com/Locko2901/reel/commit/dea980debb0895207a3d3e6c31679b0e32b3dc8a))
* Settings history in the app's window lists this PC's own changes too, and Revert puts one back ([c0dc2a8](https://github.com/Locko2901/reel/commit/c0dc2a83b6b057752cafd1374d323d87eed24ae0))
* Settings in a wide browser window puts its nav at the edge and its groups side by side ([4d74966](https://github.com/Locko2901/reel/commit/4d74966bc1cd14e5fcc4ca57a8895845c6ae9e31))
* Settings in the app shows each setting's name and control too, with its explanation behind a question mark and a link to the docs ([7383e8b](https://github.com/Locko2901/reel/commit/7383e8b2940a648e4ee0cd17f8c832737bfcdb67))
* Settings on the server shows each setting's name and control, its explanation behind a question mark with a link to the docs ([b2a3389](https://github.com/Locko2901/reel/commit/b2a3389651e5b7b91eefb343e2e27ada5162034a))
* Settings opens beside the page you were on, docked on the left of a wide window ([354e4d5](https://github.com/Locko2901/reel/commit/354e4d538ab4067acb1c5186ff539485f6d47c8f))
* Settings opens on what is set and the few things most people change, each with what it costs, and every other page is one row further ([0b1eac6](https://github.com/Locko2901/reel/commit/0b1eac62deab6cd5521f72adf766c03bfb281565))


### Bug Fixes

* a value set outside Settings shows a padlock, not an empty box ([7d4ff2b](https://github.com/Locko2901/reel/commit/7d4ff2bdde06bc70e92c2c7f07d8819d8814c064))
* **desktop:** bundle OBS 33.0.3 ([121ffe4](https://github.com/Locko2901/reel/commit/121ffe4b762f2666369debc76a11292fad9a4f7b))
* Settings keeps your place: Back, Forward and the crumb come back where you were, a page opened from its link starts at its top, and the log stays where you read it ([cb12fb2](https://github.com/Locko2901/reel/commit/cb12fb2285e4b8fd19aed9f3bc1dbe7185388fa3))
* Settings opened on a narrow window moves beside the page once the window is wide ([9c26b73](https://github.com/Locko2901/reel/commit/9c26b734b7239a8675b3931d1bac3ed79a263742))
* the app's own Settings pages keep their tips' look when the server they are paired with has none ([c2ebc62](https://github.com/Locko2901/reel/commit/c2ebc62849f16483a5801057e2448bde6ed5406c))
* the Windows example's lane program takes where a save came from too ([4bdabc8](https://github.com/Locko2901/reel/commit/4bdabc8994e96cc0ff4b07de75a6fa542d775a9b))

## [1.19.0](https://github.com/Locko2901/reel/compare/v1.18.0...v1.19.0) (2026-11-22)


### Features

* after a game closes, the bar counts down its grace period to what then stops, and the menu and the tray say it too ([231ed06](https://github.com/Locko2901/reel/commit/231ed06d3fbbcef8dbda56782319a50f209e6f45))
* Discord can show your friends the game you clip or record (off unless you turn it on) ([e68186e](https://github.com/Locko2901/reel/commit/e68186e3585ff7aeeb7cf7b33455681545b7d963))
* Discord shows the game's own picture, Clipping with reel or Recording with reel, and the clips you saved this session ([45c6345](https://github.com/Locko2901/reel/commit/45c63454f9f6342b4fc2a94d092c0c2ea683144b))
* games start and stop the replay buffer and session recordings, and the bar names the game that runs ([9310124](https://github.com/Locko2901/reel/commit/9310124a98f7c1b116fab3feba0f39da0788ec33))


### Bug Fixes

* Record in reel's window no longer freezes the window for good on Windows ([8269533](https://github.com/Locko2901/reel/commit/8269533afed6a0f816b3d01f91769aef380e3040))
* with the external storage on, the app no longer waits for good for the preview of a clip sent without a link ([9d578f6](https://github.com/Locko2901/reel/commit/9d578f6e503e41834f8699f096411691c3868354))

## [1.18.0](https://github.com/Locko2901/reel/compare/v1.17.0...v1.18.0) (2026-11-20)


### Features

* Settings, Games and apps lists the games and programs reel has seen, with Steam's games, and clips take the names given there ([6c52543](https://github.com/Locko2901/reel/commit/6c52543fee3781478bd38aa0719b38f2ad008602))


### Bug Fixes

* Games and apps shows in the Settings nav of the server's pages too, with its count, also when the server is older than the app ([c5cb6b5](https://github.com/Locko2901/reel/commit/c5cb6b59a9752f9c8c4c37471f55ea26ec9265ea))

## [1.17.0](https://github.com/Locko2901/reel/compare/v1.16.0...v1.17.0) (2026-11-13)


### Features

* a bar at the foot of the app's window says what it does, holds Record and one menu, and the header is the same everywhere ([1a7ca7f](https://github.com/Locko2901/reel/commit/1a7ca7f3027dcde3646322109f97bab733ef2b1f))

## [1.16.0](https://github.com/Locko2901/reel/compare/v1.15.0...v1.16.0) (2026-11-12)


### Features

* record a whole session from the window, the tray or Alt+F9, with a reminder every 30 minutes ([dd697c8](https://github.com/Locko2901/reel/commit/dd697c80161804be0dc8d9fbad30ca157b76ea10))
* reel light has a setup for your own OBS, opened on a new install and from Settings, OBS ([93e708c](https://github.com/Locko2901/reel/commit/93e708c664db14f1a3f0ee24fe050c8fe1bf7425))
* the replay buffer's pause is called Pause clips, so it is not taken for a session recording ([fe215ba](https://github.com/Locko2901/reel/commit/fe215ba4b379c427a8edc16ac3a5364c39f97ed1))


### Bug Fixes

* a video of hours is no longer cut off by the job timeout, and its upload's last step survives a proxy's timeout ([ef08b47](https://github.com/Locko2901/reel/commit/ef08b47f135ef24499555ff20f449578d5fac88f))
* moving between the app's settings and the server's no longer flashes a half drawn or white page ([fe8517c](https://github.com/Locko2901/reel/commit/fe8517caa27b2cc10c26f565aa1cc6ff0610e887))

## [1.15.0](https://github.com/Locko2901/reel/compare/v1.14.0...v1.15.0) (2026-11-11)


### Features

* a new version asks to be installed, with Install now and Later on its notification and at the top of the window ([21d7775](https://github.com/Locko2901/reel/commit/21d77752dd79c8608879bd6e34f2a1061c5084c3))
* the library of a paired server asks to install a new version too, with Install now and Later ([69b8103](https://github.com/Locko2901/reel/commit/69b81037f18217e83dedc9b49e83019a35680ec1))
* the standalone setup asks whether to look for new versions on GitHub, on unless switched off ([cd367f1](https://github.com/Locko2901/reel/commit/cd367f1601597d97acc9801b324b08ab0d151560))


### Bug Fixes

* a standalone app with Check for updates on hears of a new release within hours, also after the PC slept ([a3ae5fa](https://github.com/Locko2901/reel/commit/a3ae5fac3ab9b3b4173a33b626ae289381eae229))

## [1.14.0](https://github.com/Locko2901/reel/compare/v1.13.1...v1.14.0) (2026-11-10)


### Features

* a Light quality records at 1080p and 30 frames a second, and a first setup picks it on a PC with 4 logical processors or fewer ([bee8a1e](https://github.com/Locko2901/reel/commit/bee8a1ee6fdb870f9c79135bf83a9f6cfb3f9041))
* in standalone, a clip's file opens on this PC or shows in its folder instead of downloading ([6d61700](https://github.com/Locko2901/reel/commit/6d61700afeb30a755afbf03f5277157c213b7cce))


### Bug Fixes

* the standalone app's window goes to the library once reel on this PC is up, instead of staying on Settings, Status ([d0abf15](https://github.com/Locko2901/reel/commit/d0abf15ac80d885ef447e5d123a7f7ee660a42d3))

## [1.13.1](https://github.com/Locko2901/reel/compare/v1.13.0...v1.13.1) (2026-11-09)


### Bug Fixes

* a clip too quiet to measure opens its editor and says so ([32318db](https://github.com/Locko2901/reel/commit/32318db30246ff6b2610fb65e041afb9fa7f722e))
* a part of a page that fails no longer stops the rest of the page ([7abe9f1](https://github.com/Locko2901/reel/commit/7abe9f1de65691f51eb8d2e48185e9c71a5902eb))
* a settings file written by a newer version of the desktop app still loads ([7fc45c1](https://github.com/Locko2901/reel/commit/7fc45c17a0a568f8fc33d205ebdde6b7bb94f3c8))
* errors on the library's pages go to the desktop app's Log ([842dcff](https://github.com/Locko2901/reel/commit/842dcff8d9e1aabe092042ba5942af07a6d46010))

## [1.13.0](https://github.com/Locko2901/reel/compare/v1.12.2...v1.13.0) (2026-11-08)


### Features

* pause recording, in the tray and the window, stops OBS's replay buffer until you resume ([2240d6c](https://github.com/Locko2901/reel/commit/2240d6ce9b0d7631cdab4110655013ad68ebfc19))
* the setup's encoder test shows each encoder as it is tested, and says in plain words why one is not here ([c61ebd9](https://github.com/Locko2901/reel/commit/c61ebd9a936d23e754bcae509ae2ec0a97c77773))
* the sign-in button names the identity provider as you call it, such as Sign in with Authentik ([3a2e30c](https://github.com/Locko2901/reel/commit/3a2e30c9ce4ee91913a7b1e3086fbb7307470d6b))


### Bug Fixes

* a change of encoder that stops the recording is taken back ([d940554](https://github.com/Locko2901/reel/commit/d940554c229ab9ca1f8d8760534cfa71dd267df9))
* a clip in the trash plays and downloads only for who may edit it ([f873859](https://github.com/Locko2901/reel/commit/f8738595ce5bd2a14207d645e2805844e83fab92))
* a collection's link serves only the clips its maker may share, and a montage of someone else's footage gets a link from an admin only ([b3622b3](https://github.com/Locko2901/reel/commit/b3622b3fa78b5d8ac5d4b0a3a4a1dbb1ecb8fbda))
* a crash loop no longer changes back the encoder the last replay was saved with ([1b89341](https://github.com/Locko2901/reel/commit/1b89341cfdfab68656ea530a2415b0db5a7fe8ea))
* a library folder that just went away is never taken as there while an earlier check is still under way ([a992e88](https://github.com/Locko2901/reel/commit/a992e889d5ebb45a82edca39ef2a94edba595b16))
* a name added to Admins under Settings counts at the next sign-in through the identity provider, without a restart ([fc619b7](https://github.com/Locko2901/reel/commit/fc619b75d5b90ca58142f402d1d33c9308901132))
* a new ntfy server address clears the ntfy token, so the token never goes to another server ([25608d4](https://github.com/Locko2901/reel/commit/25608d4946092dfbf3219d827ffc6c4ee42331ce))
* a page that stopped answering in the Linux app loads again where it was, not on the front page ([ca04e8d](https://github.com/Locko2901/reel/commit/ca04e8d7862e0546577cd7872d18527ab0672f18))
* Admins counts a person only by exactly what reel gets for them, the subject behind an identity provider ([4681488](https://github.com/Locko2901/reel/commit/46814887588d7112a6b2db69bd735632f98cd92b))
* an audio track's name from an uploaded file shows as text on the clip page and never runs ([5d08898](https://github.com/Locko2901/reel/commit/5d0889867742af44e0a2b5b50af5d20c567659c2))
* an empty Admin value is refused while a role claim is set ([60181e8](https://github.com/Locko2901/reel/commit/60181e83de276bd5e5040c2d88b550ad696cc2a1))
* an encoder changed back after OBS stopped says OBS stopped right after it started with it ([d410d1f](https://github.com/Locko2901/reel/commit/d410d1f31961282e4bc05e0a6214212fdc08753b))
* an OBS that crashes again right after it starts gets its encoder changed back ([4244d2f](https://github.com/Locko2901/reel/commit/4244d2fdc2a27815127515084c04a3a7f76a7d7e))
* an upload sent without its length stops at the upload size limit ([d2559f9](https://github.com/Locko2901/reel/commit/d2559f9dd642db95714f738cb505b6f34ef29995))
* Back from Settings or Status keeps the page live, so it is not reloaded ten seconds later ([0798927](https://github.com/Locko2901/reel/commit/079892707791ad283c5988e93bd634a5eb653ffc))
* behind a proxy, a name that differs from a user's only in case is refused instead of let in as that user ([0b8f8ba](https://github.com/Locko2901/reel/commit/0b8f8baac0b704324b96e6a69065f8e71cb48293))
* behind an identity provider a session lasts 7 days without use and 30 at most, and a session in use is kept ([6744511](https://github.com/Locko2901/reel/commit/6744511ed52e2441294e732a3e4f902eb44e17d8))
* behind an identity provider the first sign-in makes an admin only with the setup code, Admins or the admin value ([6fec2af](https://github.com/Locko2901/reel/commit/6fec2af87c30fa1de5b2e01511acd589931bc0f9))
* Check now on Status is an admin's, and with the update check off reel asks GitHub nothing ([20f3a54](https://github.com/Locko2901/reel/commit/20f3a541d00ec98e43b029e60df297b3716922ea))
* on https the session cookie is bound to reel's own host, and every sign-in gets a new session id ([a9eacaa](https://github.com/Locko2901/reel/commit/a9eacaa305e59958887c4195255fe269ec30038c))
* Quick Sync is found and used on Windows ([a531395](https://github.com/Locko2901/reel/commit/a53139568d9c569a8f9703c8af05e38d1aa15dda))
* Quick Sync records at its highest bitrate instead of one that wraps around to far less ([7da87a8](https://github.com/Locko2901/reel/commit/7da87a84012970e638df3b6c78b1aa924890bbcf))
* reel notices an OBS that crashed and waits on its crash dialog, ends it and starts it again ([b8da72f](https://github.com/Locko2901/reel/commit/b8da72f38bd180fc8de6362b13dd05fca13d3537))
* reel notices when its OBS hangs or stops answering, ends it and starts it again ([a39123b](https://github.com/Locko2901/reel/commit/a39123bd2f1376c659cc64bfae614315543091cc))
* reel says what it waits for when it cannot start OBS, and connects once OBS is back ([cf16112](https://github.com/Locko2901/reel/commit/cf161125368eb2b784513338dce67d4b9db52656))
* reel tries a few times to start a crashing OBS, then stops and says why, with Start OBS again ([77d5147](https://github.com/Locko2901/reel/commit/77d5147b631e4648b8bfc18b6e5eb6f57bb1694f))
* reel without sign-in answers only at its own address ([90d97d3](https://github.com/Locko2901/reel/commit/90d97d397d95d7bafd0c65cbaced7f68efe742f5))
* reel's pages run only reel's own scripts and cannot be shown in another site's frame ([ab6899b](https://github.com/Locko2901/reel/commit/ab6899bb997b45641e6e9fb88d587607155370c5))
* sign-in through the identity provider recovers by itself when the provider did not answer at start ([ef8e752](https://github.com/Locko2901/reel/commit/ef8e7522d8997d68ef03089475e00c2fe73ebe64))
* sign-in, setup code and pairing requests larger than a form are refused before they are read ([1d119eb](https://github.com/Locko2901/reel/commit/1d119eb941c27cfd06c85099afe09c2770bf344e))
* starting a sign-in through the identity provider no longer cuts a signed-in session to ten minutes ([a1cdea4](https://github.com/Locko2901/reel/commit/a1cdea4137ab4a9c53fb09f8b2c463b3b24bb27b))
* the app installs an update only as the version its signature names, never an older one ([938080a](https://github.com/Locko2901/reel/commit/938080affb123e8471d098a19f251c92b7611a3c))
* the desktop app's library lets in the app alone, not any program on the PC ([48c1a7d](https://github.com/Locko2901/reel/commit/48c1a7df90f8076b3d485b3a57f1a5d287a3e972))
* the desktop app's log gives the right number of commands a server's pages may call ([ff6c464](https://github.com/Locko2901/reel/commit/ff6c464729358ebe16824af2b623b6ee6b7b449d))
* the health check tells the internet whether reel is ok and nothing more ([cd098d6](https://github.com/Locko2901/reel/commit/cd098d6d70917f10993da7d04cd53e4f8dc43db2))
* the jobs API names the server's folders instead of showing their paths ([b187434](https://github.com/Locko2901/reel/commit/b18743408e633b566087ffa70cbc3aac681ab1bf))
* the name claim, role claim and admin value saved under Settings count from the next sign-in, without a restart ([9f24756](https://github.com/Locko2901/reel/commit/9f247567dc49772d360ebfdeedb8006ae981f1a9))
* the setup offers an encoder only once OBS itself recorded with it ([add6e67](https://github.com/Locko2901/reel/commit/add6e6790aac5e527975f6eb053d8b78ce8e4b75))
* the setup's encoder test waits 10 seconds for an encoder that does not answer, not a minute ([1463726](https://github.com/Locko2901/reel/commit/146372697461314a128d0c09b5126b1736f19827))
* the sign-in page shows only reel's own words, and a provider's error counts only with the browser's state ([4325c2e](https://github.com/Locko2901/reel/commit/4325c2ed1c50afe3268fc4cc51cf2f4354ccd34b))
* the switches in the window's status popover turn on and off again, Pause uploads among them ([b7c5abc](https://github.com/Locko2901/reel/commit/b7c5abc06ef97e2a2c1b6bb4eceef7bcf9c0e7c7))
* the tray on Linux no longer crashes the app while OBS's state changes several times a second ([e353e41](https://github.com/Locko2901/reel/commit/e353e4151fb2e791b8a576ffc67b9397e46ad8b1))
* the way back after a sign-in always stays on this site ([ee9a0a7](https://github.com/Locko2901/reel/commit/ee9a0a7119204667005b4597586cf3abd0e70b77))
* videos reel makes carry none of the uploaded file's tags, such as the place a phone recorded ([600ae72](https://github.com/Locko2901/reel/commit/600ae72d3c1d4c6424ed9dace687b5ad6a2abf45))
* when OBS stops by itself, reel's log has the end of OBS's own log and its crash report ([96c2d36](https://github.com/Locko2901/reel/commit/96c2d36f8d20014a16be3dd78b3cdf18c465f66d))
* when the replay buffer does not start or a save fails, reel's log has OBS's own words ([d0d4b61](https://github.com/Locko2901/reel/commit/d0d4b6165c9051f4a8263d991f07a7268c577b74))
* with recording paused, the App line of the status popover fits and its switches stay where they were ([ca63675](https://github.com/Locko2901/reel/commit/ca63675573bbc868434326361790bc1900d4d159))
* wrong passwords from strangers no longer hold the right one out of a name ([6c289ed](https://github.com/Locko2901/reel/commit/6c289edec07440d64b1bdf960aae56acd0bd5557))

## [1.12.2](https://github.com/Locko2901/reel/compare/v1.12.1...v1.12.2) (2026-11-05)


### Bug Fixes

* reel finds an identity provider whose issuer ends in a slash, such as Authentik's ([feb6f1c](https://github.com/Locko2901/reel/commit/feb6f1c91452a5e328651e34ab9c2ba52b20e13a))
* switching the sign-in method keeps a server's people ([1d68c29](https://github.com/Locko2901/reel/commit/1d68c29e3beae34890eb9c0845e25f55872ce95f))
* the settings are grouped by what you do ([40e8757](https://github.com/Locko2901/reel/commit/40e87570a69c9cd4750ac743ba18bc367f37d004))

## [1.12.1](https://github.com/Locko2901/reel/compare/v1.12.0...v1.12.1) (2026-11-05)


### Bug Fixes

* a server keeps only its own version's installers for the apps ([e56ecac](https://github.com/Locko2901/reel/commit/e56ecac72fcec8d585bd15789598d470d9ee4c9d))
* an update waits for a library move or copy to finish ([da39157](https://github.com/Locko2901/reel/commit/da3915713465f045bbc672c0d7902c5dd29d4b0e))

## [1.12.0](https://github.com/Locko2901/reel/compare/v1.11.2...v1.12.0) (2026-11-05)


### Features

* a copy of the library, its clips with it ([58091e0](https://github.com/Locko2901/reel/commit/58091e031d747bad9b4958ed8e73157a172ac0e3))
* standalone apps install their own updates ([#19](https://github.com/Locko2901/reel/issues/19)) ([777fd33](https://github.com/Locko2901/reel/commit/777fd33bef7eb825436c309e6a96339a8202699f))
* the library can live on another drive, and the app moves it there ([d831e0c](https://github.com/Locko2901/reel/commit/d831e0cebb85fab42fc22581cb8fbad420df66b5))


### Bug Fixes

* files in the incoming folder are no longer left waiting ([#20](https://github.com/Locko2901/reel/issues/20)) ([7282bea](https://github.com/Locko2901/reel/commit/7282bea79d4590cce37b806721a7a30a108a32f6))

## 1.11.2 (2026-11-04)

### Bug Fixes

* the app's updater opens downloaded updates with zip 9.3.0, past three security advisories in zip 4 (one of them critical)
* the server and the app use rustls 0.23.46, past five security advisories

## 1.11.1 (2026-11-04)

### Bug Fixes

* an app paired again gets the clip the server already has, and its link, instead of "not found"
* an app is never handed another user's clip of the same file; the upload is refused
* the image's Status says the date it was built from
* a chosen poster stays when a cut or another version becomes current, as long as its frame is in that version
* a card's line on a phone shows whole items, the time first
* the changelog on Status shows code as code, and no marks

## 1.11.0 (2026-11-03)

### Features

* **desktop:** the Windows downloads are reel, with OBS, and reel light, for a PC with OBS already; either one updates or replaces the other, and its installer says Switch to reel or Switch to reel light

### Bug Fixes

* **desktop:** a recording stopped in OBS is taken as a clip, and a scene item turned on or off reaches the app (OBS 5's own events)
* **desktop:** Save a clip's hotkey can be changed
* **desktop:** reel's notifications make no sound of their own; reel's cues are the sound
* **desktop:** the app on Linux leaves out what only Windows does, and offers VAAPI
* **desktop:** a new OBS from the weekly bump is released by itself
* a link whose preview is still being made says so, not that it was retired
* `c` and Send to an app take the clip's newest live link
* Make a montage takes the picked clips in the order picked
* the live updates ask a proxy not to buffer them
* the standalone Storage line says where the library is
* the server's version and the newest release show in the header's menu in a browser too
* THIRD_PARTY.md names the OBS the pin names

## 1.10.0 (2026-11-03)

### Features

* **desktop:** the Windows installers in a light window: one page with Install, the progress, and Open reel at the end
* **desktop:** an update you can see: the app says what happens before it does, the installer shows a small window, and reel opens again by itself where you left it
* **desktop:** an update that does not install starts the reel you had again and says why

### Changes

* the server image's clock is UTC unless you set `TZ`

## 1.9.1 (2026-11-02)

### Bug Fixes

* standalone has nothing of a server's, and is a new install's default

## 1.9.0 (2026-11-02)

### Features

* Download in the Select bar, the picked clips as one zip
* keyframe snapping in the montage editor's trimmer
* the animated pictures made of a clip, under Send

### Bug Fixes

* Make and download never downloads when the job's event is missed

## 1.8.0 (2026-11-01)

### Features

* a cut fades in from black and out to it, picture and sound
* a cut framed tall (9:16) or square at a window of the picture you place, for a phone's short
* montages with crossfades or fades through black, in a tall or square frame, filled or with bars, at one loudness or each clip's own
* the montage editor: each clip's part and volume, a preview of the whole montage, and a montage opened again to change or replace it

### Bug Fixes

* **web:** Render the montage opens the new clip, also in the app (no reload of the montage page)

## 1.7.0 (2026-11-01)

### Features

* a clip or a part of it as a GIF or WebP
* a montage of several clips in one new clip
* **desktop:** Copy link and Open on the "Clip uploaded" notification
* favourites: star clips and filter the library to the starred ones
* select several clips and delete, restore, star, copy links or add them to a collection at once
* the Stats page: clips by game and by month
* upload an image as a clip's poster

### Bug Fixes

* a way back from the clip page
* limits from the round's security review (poster image size, picks, montage length, the Stats months)
* the clip page's back button names the Stats page
* the library cap acts on a server's clips, spares starred and collected ones, and waits after the update until an admin saves it

## 1.6.0 (2026-10-31)

### Features

* **desktop:** Open next to Copy link in the tray's last clips

## 1.5.0 (2026-10-30)

### Features

* **desktop:** a version pill, and an updater that says what it found

### Bug Fixes

* **desktop:** an update refreshes the copy of OBS for games that run as administrator by itself
* **desktop:** the app's own pages follow the server's stylesheet

## 1.4.2 (2026-10-30)

### Bug Fixes

* **desktop:** reel with OBS starts its OBS without its admin copy; plain reel asks before removing OBS

## 1.4.1 (2026-10-29)

### Bug Fixes

* **web:** one width for every page

## 1.4.0 (2026-10-29)

### Features

* **library:** a menu on each clip, and a page for the trash
* **storage:** the library on a storage of its own (REEL_LIBRARY_DIR)
* **web:** the pages of clips use the window's width

## 1.3.3 (2026-10-29)

### Bug Fixes

* **pipeline:** a clip moves to the trash and back across filesystems

## 1.3.2 (2026-10-27)

### Bug Fixes

* **desktop:** ship OBS 33 to the desktop's users

## 1.3.1 (2026-10-19)

### Bug Fixes

* **desktop:** no WebSocket to an OBS reel asked to close; a starting OBS is asked again
* **desktop:** the copy's OBS starts without its tray icon whatever wrote it before
* **desktop:** the lane takes waiting requests as one, decides in their turn, checks once idle

## 1.3.0 (2026-10-18)

### Features

* **desktop:** a panic, on any thread, written into the day's log before the app ends
* **desktop:** a switch for where WebView2 plays the window's sound
* **desktop:** OBS with the rights without its tray icon, opened and hidden through a second task
* **desktop:** quit at once, OBS stopped behind the window, each step timed in the log
* **desktop:** the window's sound plays from WebView2's browser process
* **web:** one set of keys for every player

### Bug Fixes

* **ci:** the installers' check reads each file list whole
* **desktop:** a test build never downloads or installs the release by itself
* **desktop:** OBS held stopped while a step in Program Files runs
* **desktop:** one step in Program Files at a time, the admin capture switch survives hammering
* **desktop:** Open OBS and Hide OBS through OBS's own minimize and restore
* **desktop:** Task Scheduler asked on a thread of its own, the window before OBS

## 1.2.0 (2026-10-15)

### Features

* **audio:** each source on a track of its own, named, and the editor's rows by those names
* **collections:** a game is a collection by itself, and a Collections tab
* **desktop:** a clip hears the sources chosen, each once in the full mix
* **desktop:** a download in the window says so in the page
* **desktop:** a volume per source before recording
* **desktop:** clips up to 30 minutes, with what a long one costs said
* **desktop:** Edit in OBS on every OBS setting, and what is changed in OBS read back
* **desktop:** hotkeys are recorded, not typed
* **desktop:** Inno Setup installers in place of NSIS
* **desktop:** keep the last seconds of each clip
* **desktop:** Linux, the AppImage and the .deb beside it
* **desktop:** noise suppression for the microphone, with OBS's own filters
* **desktop:** presses in a row copy the newest clip's link
* **desktop:** reel's own OBS on Linux, the installed OBS run a second time
* **desktop:** Save clip and Save and share as buttons, in the tray and the app's pages
* **desktop:** Save clip and Save and share on the server's pages too, at every width
* **desktop:** save the replay and share it with one key
* **desktop:** set it up myself in OBS, and Edit in OBS
* **desktop:** the bundled OBS runs with the app, hidden, and comes back after a crash
* **desktop:** the installers in reel's look, with as few pages as there can be
* **desktop:** the OBS for games that run as administrator runs from Program Files
* **desktop:** the setup of the OBS that came with the app
* **desktop:** the styled NSIS installers again, with the uninstaller's choices
* **desktop:** updates through the paired server, signed with the release key
* **device:** the paired app's updates come from its server
* **edit:** a volume for cuts, previewed live and rendered with the video copied
* **edit:** per-track audio, mixed into the one track a version plays
* **edit:** quick trims, and a replay published with its last seconds current
* Fold, reel's mark, everywhere at the sizes drawn for it
* **ingest:** normalise new clips, in the same cut as the last seconds
* **library:** game picks and collections with a page and a link
* **library:** the top is one toolbar line with a Filter
* **phone:** a tab bar at the bottom under 600 px
* **phone:** reel installs as a web app and takes videos shared to it
* **player:** the volume and the mute are kept per browser
* **settings:** link previews from external storage as settings under one switch, with a Test
* **share:** a link's page plays a sharper web copy
* **sharing:** a copy under Discord's 20 MB by default
* **sharing:** a link knows when it was posted and how often it was opened
* **sharing:** a link posted before an edit offers its link for this version
* **sharing:** an S3 client of reel's own for link previews in external storage
* **sharing:** link previews go to the external storage before a link is handed out
* **sharing:** previews made ahead, what the storage holds, and its alarms
* **sharing:** Shares keeps a row to one line at desktop widths
* **sharing:** the cleanup revokes links never shared, N days after they were made
* **style:** one on and off control, the switch, on every page
* **updates:** each install keeps its installer, and the server offers both
* **upload:** the browser uploads in pieces, resumable, under the session

### Bug Fixes

* **desktop:** pairing in the setup leaves you in the setup
* **assets:** a page never runs modules of another build
* **build:** a dev version whose short hash is all digits
* **cards:** each thing once, two collections to a row, no app in a title
* **ci:** the installer reaches the release through a pinned action, not gh on the runner
* **copies:** both passes of a copy under a size take the same frames
* **desktop:** a key that types nothing is a hotkey alone
* **desktop:** a Save and share upload goes at once, past the queue and the pause
* **desktop:** a silent install no longer starts reel
* **desktop:** a window closed to the tray lets its WebView go
* **desktop:** an update that brings another OBS installs it fresh
* **desktop:** Edit in OBS is a labeled link that opens OBS's dialog in front
* **desktop:** links into OBS only for its dialogs, in a slot; a bar while OBS is open
* **desktop:** Linux children leave the AppImage's environment; OBS stops on a SIGTERM
* **desktop:** no console window from any child process, and no schtasks at start
* **desktop:** no links into OBS's settings, one Open OBS with Hide OBS beside it
* **desktop:** no verbatim path reaches OBS, and an OBS that does not answer is said
* **desktop:** nothing of reel's runs when an installer touches its folder
* **desktop:** notifications on Linux from a thread of their own, no longer a panic
* **desktop:** OBS gets the rights for games run as administrator, never the app
* **desktop:** reel's OBS on Linux finds its muxer again, and a save that gives no replay says so
* **desktop:** reel's OBS runs under a name of its own, so Discord keeps out of Streamer Mode
* **desktop:** Show OBS and Edit in OBS show OBS's main window, and nothing else
* **desktop:** the AppImage carries GStreamer's GL plugin, so video goes to the screen without a copy
* **desktop:** the desktop entry the shortcuts portal knows reel by
* **desktop:** the elevated step is reel-elevate.exe, no PowerShell
* **desktop:** the elevated step takes no file of the user's
* **desktop:** the installers audited at 100, 125 and 150 %
* **desktop:** the Linux window plays clips, and never freezes on media
* **desktop:** the page watch's two methods are Linux's only, so Windows builds without a warning
* **desktop:** the save's sound as OBS takes the save
* **desktop:** the screen's restore token survives the setup written whole
* **desktop:** the setup lists the audio devices from Windows
* **desktop:** the uninstaller offers the clips folder only when it is a plain folder of its own
* **desktop:** Uninstall reel and This app, OBS's first read have their permissions
* **desktop:** what does not apply stays hidden when a section opens
* **editor:** with a cut current, the editor opens on that cut's range and sound
* **events:** a tab signed out backs off and says so
* **focus:** no ring on a pick when the Filter opens by a tap
* **games:** an app that is no game names no game
* **header:** the right group keeps its place on every page
* **library:** the Filter on an iPhone
* **pipeline:** a background ffmpeg's timeout counts only the time it ran
* **player:** one play button where the browser draws its own
* **server:** the storage line names kept originals as the setting does
* **settings:** a saved secret's field says it is set without a reload
* **settings:** a setting of several options is a row with a switch for each
* **settings:** the cleanup revokes links never shared, N days after they were made
* **sharing:** a link waiting for a preview copy raises it, and the web waits for the server's
* **sharing:** a preview deleted with its link stays at most a day in a CDN's cache
* **sharing:** a revoked or expired link's preview leaves the storage, even when made ahead
* **sharing:** an app's own browser and a phone named CUBOT count as people opening a link
* **sharing:** keep last makes no storage copy of the original
* **sharing:** og:video is reel's own address again, sending the chat app on to the storage
* **sharing:** one press makes one link, and the buttons say what they wait for
* **sharing:** the storage line names its one reason plainly, and says "for n" only among several
* **status:** the app update line names both installers
* **style:** one vertical rhythm on every page, measured by the style guard
* **style:** the responsive audit, every page on phones, tablets and Safari
* **style:** the switch takes a 44 px target on a phone
* the share pages show the site name, and words that were wrong
* titles made from a recording time say the pages' wall clock, the UTC ones made again once
* **web:** hover loops come round whole in WebKitGTK, starting again on their own end

### Performance

* **pipeline:** a lane for the jobs someone waits for
* **pipeline:** with keep last, the link's work first and the whole clip's after

## 1.1.0 (2026-10-09)

### Features

* **desktop:** one header, reel's pages carry the app's parts
* **desktop:** the app's settings are nine pages under a This app group in reel's Settings nav
* **desktop:** This app is a Settings section of reel's shape, one webview, Back across the switch
* **library:** the open library shows a new clip without a reload
* **polish:** titles from the recording time, posters that skip black frames, one name per thing
* **style:** jobs, shares, status, upload, the sign-in and the first run on the system
* **style:** the app's pages on the system, the after screenshots, the guard on every page
* **style:** the library, the clip page and the share page on the system
* **style:** the Settings page's action panels as rows of the grid, badges and danger buttons
* **style:** the visual system in one stylesheet, the header's status chip and avatar, the settings row grid

### Bug Fixes

* **ci:** the installer's out directory exists before Docker mounts it, and a manual way into the release job
* **desktop:** every This app entry opens its page from the app's own pages, and Back walks them
* **desktop:** the app's settings always reachable, its own page when the server is out of reach
* **pipeline:** the update test takes the next major as newer, not a fixed tag
* **polish:** the sweep reads a ShadowPlay name without its recorder tail
* **polish:** the title sweep keeps the game, names the year, and only renames what the name can date
* **style:** controls that sit on a line together share one height, and the guard measures it
* **style:** plain text never reacts to the pointer, and the guard checks hover and the pointer cursor
* **style:** the guard reads a token inline as the system's own, the disk line says originals

## 1.0.0 (2026-10-09)

### Features

* ingest, edits, share links with Discord embeds, file sending, the demo and the tests
* **accounts:** built-in accounts next to the proxy and single modes over one user table: sign-in with argon2id passwords and hashed session cookies, the first admin made at the sign-in page, members who see everything and edit what they uploaded, admin-only settings and users, sessions and sign-in attempts under Access, a lockout after five failures, cross-site changes refused
* **clip:** one Download row with a quality select
* **clip:** the editor previews the cut: with a trim selection the player starts at the in point, stops or loops at the out point, pulls seeks back inside, and a readout runs from zero to the cut length; a toggle shows the whole clip, clearing or rendering ends the preview
* **desktop-core:** the GUI-free core: settings, the token store, the device API client, the uploader, the watcher, the OBS client, the cache rules, the ledger, the cues and the log
* **desktop:** OBS's recording settings on the OBS page, the clips folder follows OBS
* **desktop:** one window on the library, the strip and the gear
* **desktop:** the window keeps its section nav at its own width, a --section argument opens a page
* **desktop:** standalone mode, reel inside the app on the loopback
* **desktop:** the settings window page, its script and styles on reel's tokens, the end to end driver and the README
* **desktop:** the shell: the runtime (found, upload, confirm, cache, the link), the tray, the hotkeys, the settings window's commands, autostart and the elevated task, the library window
* **desktop:** the Tauri 2 shell scaffold with the tray, the plugins and the icons
* every version plays, downloads and shares on its own; links follow or pin; cuts as new clips; one download on the share page; no drag handle
* **imports:** a folder scan under Imports
* **ingest:** every raw file is hashed before the probe, a file the library has is one clip, unfinished device uploads expire
* **jobs:** a Jobs tab with the queue, running jobs with progress and the route taken, failed jobs with their reason, Retry and Dismiss, the last 100 finished; Cancel kills the encode and leaves the raw file for the next poll; the tab carries a live count
* **jobs:** discard a failed ingest with its parked file and clip
* **library:** recording time from more file names, the container stamp, then the file time marked as such, shown apart from the arrival
* **library:** day dividers for date sorts and a disk line with refresh
* **library:** the search filters live in the browser
* **media:** downscales keep the best audio and the best video the size allows, audio first
* **media:** the embed copy takes a rung from 0.06 bits per pixel
* **notify:** notifications to an ntfy topic or a webhook
* **server:** the device API, bearer token only, scoped to the device's owner and its own clips
* **settings:** a Settings tab with every setting as a row: the catalog of keys with their environment names, the config built in layers (defaults, the table, config.toml, the environment) and swapped live, per-key saves with validation, history and undo, locked rows for what the environment sets
* **settings:** Devices next to Access, Pair a device with a ten-minute code, the list with Revoke
* **settings:** storage actions, the browser's own appearance choices, and Advanced
* **setup:** the first run, six steps over the settings, gated for admins
* share page player with loop, half speed, frame steps, timestamp links, keys, expiry notice, viewport stage with a flat poster tint
* **status:** a health dot in the header opens Status
* **status:** a Status page with the build (commit, date, compiler), the daily update check against the repository's releases with Check now, the changelog embedded at build time, and doctor's checks with a re-probe; the build script stamps the commit, the image takes it as a build argument
* **store:** devices, pairing codes, device uploads and the source hash of a clip (migration 0013)

### Bug Fixes

* **accounts:** bind identities by subject, sync the role, cap the pending session, keep the first admin's write in a transaction
* **assets:** every stylesheet and script URL carries the build's mark and a bare URL is never cached, so no proxy or browser serves an older build's stylesheet to a new page; a guard fails on any class a built page uses that the product stylesheet lacks; screenshots of every Settings section and Jobs view come from the running demo
* cover the native video overlay until playback starts
* **clip:** the player starts on a click or tap anywhere, the cover carries the play ring and never blocks the native controls once playback has begun
* **desktop:** a backlog clip carries no recording time of its own; the server reads it from the name
* **desktop:** build the library window off the main thread
* **desktop:** one tray icon, built in code, not a second one from the config
* **desktop:** the e2e driver names the container format, accepts the deleted state as confirmed; the watcher logs its folder
* **desktop:** the OBS test result under its row, in plain words
* **desktop:** the strip keeps 44 px on Linux; the library reloads on a local publish
* **imports:** the folder scan copies by default, skips what it took before, and moves only on request
* **ingest:** keep quality: remux H.264 up to 1440p and 50 Mbit/s with AAC copied, normalisation off by default, AAC 320 kbit/s or the source rate when re-encoding
* **library:** the disk line leads with what the clips take, summed from the library's versions; free space, caches and originals move into the tooltip
* **media:** the Windows constants above the derive, not between it and the struct
* **pipeline:** cancellation is cooperative and a state is written after its file work: a running job's ffmpeg watches the job's token and the job unwinds through its own cleanup before the worker marks it cancelled; a failing ingest parks the raw file before the clip reads failed
* **pipeline:** queue the embed copy before the publish; hold heavy jobs
* **player:** hovering the play ring no longer paints the player grey; the poster stays until playback starts
* publish a clip after its poster, and show the server's phases in the app
* **send:** Send to an app shares the link; Send the file is its own button that names the copy under the limit before making it, shows the progress and sends on the next tap
* **server:** the device middleware and the pair limiter run on their routes only, not the fallback; the log test reads the whole ring
* **settings:** the action panels pass the style guard and the filter
* **share:** keep the play overlay hidden while stepping frames or seeking by keys; it returns when paused by the play control or at the end
* **share:** the Discord preview size is 20 MB and the tags point at the copy whenever one exists
* **ui:** every page on a phone: 44 px controls on a coarse pointer or under 600 px, a wrapping top bar with the search on the library only, share cards under 960 px, 44 px trim handles, the disk detail on a tap, landscape players sized by the height; the hidden attribute wins over the button rule
* **ui:** hide the browser's spin buttons on number inputs
* **wording:** the file the link previews play is the preview video, not Discord's

### Performance

* full hardware route for re-encodes (GPU decode, vpp scale, GPU encode) with a per-clip fallback ladder to software decode and libx264; doctor probes hardware decode per codec
