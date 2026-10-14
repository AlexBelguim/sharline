# SHARD/LINE launcher

A small Windows app that keeps everyone's copy of the game up to date and starts it. There is no server:
launchers send the game to each other directly (peer to peer), starting from yours. Any friend whose
launcher is open can pass the newest release on, so friends can update even while your PC is off.

It is one exe with two modes:

- **Publisher** (only your PC): builds the game from this repo, signs the release with your private key,
  and shares it.
- **Player** (your friends): downloads signed releases from you or any other open launcher, checks every
  file, installs, and has a big PLAY button.

A launcher is in publisher mode only when the release **private key** is on that PC
(`%APPDATA%\SHARDLINE\launcher\release_key`). Friends' launchers never contain or show it.

## First-time setup (you, once)

1. Double-click **`Launcher - publisher.cmd`** (in the repo's main folder). It builds the launcher, installs it in
   `%LOCALAPPDATA%\SHARDLINE\publisher`, makes a Desktop and Start Menu shortcut "SHARD∕LINE Launcher (publisher)",
   and opens it on the PUBLISH page. From then on the shortcut (or `Launcher.cmd`) starts it; run
   `Launcher - publisher.cmd` again after the launcher's own code changed. PUBLISH also has **CREATE SHORTCUTS**.
2. Check the **Repository** path (it defaults to this checkout) and press **Create release key**.
   - The private key is saved in `%APPDATA%\SHARDLINE\launcher\release_key`. **Back this file up**
     (a USB stick or a password manager). Without it you cannot publish releases that your friends'
     launchers accept; they would all need a new launcher.
   - The launcher also writes two files into the repo: `game\crates\vetf_launcher\release\release_pubkey`
     (your public key) and `release\bootstrap_peers` (your launcher's address). **Commit both.** Every
     launcher built from the repo then trusts your key and knows where to find you first.
3. Press **Build friend launcher**. It builds the player launcher with your key and address inside and puts
   `dist\SHARDLINE-Launcher.zip` in the repo folder (**Open folder** shows it).
4. Send that zip to each friend **once** (Discord, email, a USB stick). From then on everything updates
   through the launcher, the launcher itself included.

## Publishing a release

1. Start the publisher from its shortcut or `Launcher.cmd` (or keep it open).
2. On the **PUBLISH** page, check **Next version** (one up from the last release; edit it if you like) and
   write the **Release notes**.
3. Press **BUILD & PUBLISH**. The launcher:
   - runs `cargo build --release -p val_etf` (and builds the launcher, so friends get launcher updates too);
   - copies exactly what the game needs into a new version folder: the exe as `SHARDLINE.exe`, `version.txt`
     (the release version, which the game's main menu shows: "v0.1.5 · Bevy 0.19 · lightyear 0.30"), and
     `game\assets` without local test props, thumbnail caches, raw sources and notes (folders starting with
     `_`, `test_props.ron`, `*.md`, `.blend`, `.psd`, `.py`, ...);
   - refuses to publish if an asset is still a Git LFS pointer (run `git lfs pull` first);
   - hashes every file, writes the manifest (version, notes, git commit, every file with its hash and size,
     the minimum launcher version and the new launcher), signs it, and starts sharing it.
4. **Leave the launcher open** until a friend or two has the release. They then share it further.

Your own PC also installs the release (`%LOCALAPPDATA%\SHARDLINE`), so PLAY on the PLAY page runs exactly
what friends get.

## What friends do

1. Unzip `SHARDLINE-Launcher.zip` anywhere (Downloads is fine).
2. Start **SHARDLINE Launcher.exe**. The first time, Windows SmartScreen says "Windows protected your PC"
   because the exe is not code-signed: click **More info**, then **Run anyway**. Once.
3. The launcher offers **INSTALL**: it copies itself to `%LOCALAPPDATA%\SHARDLINE\launcher`, makes a Start Menu
   shortcut "SHARD∕LINE" (and a Desktop one, ticked by default) with its icon, and restarts from there. It keeps
   updating itself there. Only for that user: no admin rights, nothing machine-wide. **Run without installing**
   keeps it running from the zip (PLAY > This PC can install it later). The same window shows the **Game folder**,
   with the free space on that drive against the game's size: **CHANGE…** picks another folder (another drive when
   the main one is full; picking `D:\Games` makes `D:\Games\SHARDLINE`).
4. If Windows Firewall asks, click **Allow** (private networks are enough).
5. The launcher finds you (or any friend with the launcher open), downloads the game and installs it.
   Then **PLAY**. The first download waits until the player has chosen the folder (INSTALL, RUN WITHOUT INSTALLING,
   or PLAY's "Where the game goes" card with **DOWNLOAD HERE**); an installed game updates as before.

PLAY > This PC shows the install, with **CREATE SHORTCUTS** (to make them again) and **UNINSTALL** (removes the
shortcuts and the installed launcher, exactly what INSTALL made, listed in `install.json`). The game and the account
stay; ACCOUNT > Delete my data removes those (with a box for the installed game). The shortcut names use "∕" (a
division slash) because a file name can't hold "/".

The game installs to `%LOCALAPPDATA%\SHARDLINE\versions\<version>\`, or to the game folder the player chose
(`game_dir` in the launcher's `settings.json`; the launcher itself stays in `%LOCALAPPDATA%\SHARDLINE\launcher`).
**PLAY > This PC > MOVE…** moves an installed game to another folder: a rename on the same drive, else a copy, the
switch, and then the old copy is deleted, so a failed copy leaves the game where it was. A folder that already holds a
SHARD/LINE game is used as it is (**USE IT**). The game's own settings stay in `%APPDATA%\shardline` as before. When
the game is started with PLAY, its console output goes to `game.log` in the game folder instead of a console window;
ask friends for that file after a crash.

## The window

A header (the SHARD/LINE mark, your account, the game's version), a rail on the left with the pages (PLAY, NEWS,
ACCOUNT, NETWORK, LOG, and PUBLISH on the publisher's PC), and a status bar. The look is the launcher's own, not the
game's menus (DIRECTION_LOG 39): graphite surfaces, one ember accent, Windows' Segoe UI. Pictures of every page:
`design/ui/launcher/` (made with `--shots`, below).

## PLAY

- The installed version, a status line, the big **PLAY**, and the release notes ("What's new"). NEWS has every
  release's notes, newest first: each manifest carries the earlier releases' notes (`history`, up to 100), so a
  friend sees them all from the newest release alone.
- **UPDATE** installs the newest release. With **Update automatically** on (the default), the launcher does
  this by itself as soon as a release appears and some open launcher has it.
- While updating: a progress bar, downloaded / total size, download speed, **ETA**, and **seeds** and
  **peers**, the torrent way:
  - **seeds**: open launchers that have the whole release;
  - **peers**: open launchers that are still downloading it.
- **PLAY** starts the installed version (with its own folder as working folder, so it finds its assets).
  It never starts a half-downloaded version.
- **Share the game with friends while open** (on by default) lets other launchers download from you; under it
  are your upload speed and how much you have sent this session.
- **Roll back to <version>** switches to the previous version (kept on disk). Automatic updates then pause
  until you press UPDATE.
- The bar at the bottom always shows the same counters in one line, e.g.
  `Down 12.40 MB/s · 120.3 MB / 260.1 MB · ETA 11 s · 3 seeds · 1 peers · Up 0.85 MB/s · 210.4 MB sent`.
  When the window is made small, the launcher shows only the version, progress, UPDATE and PLAY, plus that
  line. Speeds are averaged over about 4 seconds, so they do not flicker; "—" means nothing is moving (or
  the ETA is unknown).

## ACCOUNT

Your SHARD/LINE account, with no server (`design/systems/ACCOUNTS.md`):

- **Name and player ID.** Change your display name (friends see it the next time they see you online); copy your
  friend code. The ID never changes.
- **Signed in.** Only one PC is signed in at a time: the newest sign-in wins. When another PC signs in, this one
  shows "Signed in on another PC" and **SIGN IN HERE** takes it back.
- **Move your account to another PC.** **SEND** on the old PC shows a code (`K7Q2-M9XD-4RPA`, ten minutes, one use);
  type it under **RECEIVE** on the new PC. Or **EXPORT BACKUP** to a password-locked `.slbackup` file and
  **IMPORT BACKUP** it there (or drop the file on the window). The new PC becomes the active one.
- **Your data.** Every file the game and the launcher keep about you, with sizes and summaries (VIEW shows one; your
  secret key is never shown), what is shared with whom, and what is not collected at all.
- **Delete my data.** Asks every player whose game knows you to forget you, then wipes the game's config folder, the
  launcher's personal files and the install folder's log and caches. The installed game and the publisher's
  release key stay.

The game must be closed for anything that changes your account here (the game holds `game.lock` while it runs).

## NETWORK (and PUBLISH)

Every launcher you have met: name (your display name by default; change it on NETWORK) and short ID,
the newest version it has, how far it is with the current release (**seed 100%** or a progress bar), and
the speed **from them** and **to them** with the totals for this session. The PUBLISH page shows the same
list under "Seeding", with your upload speed, total uploaded, and the seeds/peers counts.

## Trying a friend launcher on your own PC

Run the launcher with a profile to get separate folders:
`"SHARDLINE Launcher.exe" --profile friend1`. It has no release key, so it behaves exactly like a friend's
launcher and downloads from your publisher launcher. Its game also gets its own config folder
(`%APPDATA%\shardline-friend1`, passed as `VETF_CONFIG_DIR`), so it is a second "PC" for moving an account too.

## Firewall, SmartScreen, antivirus

- **SmartScreen**: the exe is not code-signed, so Windows warns once per new exe (More info, Run anyway).
  Launcher self-updates replace the exe in place, so friends may see the warning again after a launcher
  update.
- **Firewall**: the launcher talks over UDP (QUIC, the same networking as the game's Host and Join). If
  inbound connections are blocked it still works through hole punching or the free n0 relay servers, only
  sometimes slower.
- Some antivirus tools dislike unsigned exes that download things. If one quarantines the launcher, allow it.
- Like any peer-to-peer game, launchers that meet see each other's IP addresses.

## How it stays safe

- Only you can make releases. Each release has a manifest listing every file with its BLAKE3 hash and size,
  signed with your ed25519 private key. Launchers have your public key built in and install only manifests
  that verify against it. Any other launcher can pass data on, but cannot forge a release: a changed
  manifest fails the signature, a changed file fails its hash.
- Every file is checked against its hash before the new version is switched to. The new version is put
  together in a hidden folder and renamed into place in one step; `current.json` is then replaced in one
  step, so a crash or a pulled cable never leaves a broken install.
- Launchers refuse older releases (a peer replaying an old manifest) unless you pick one yourself (Roll back).
- The private key never goes into the repo (`.gitignore` blocks any file named `release_key`).

## How it works (short)

- **Network**: iroh 1.3, the same peer-to-peer QUIC stack the game uses for Host and Join (NAT traversal,
  n0 relays as fallback). Each launcher has a permanent identity in `%APPDATA%\SHARDLINE\launcher\identity_key`.
- **Finding each other**: a launcher dials your launcher first (its address is built in), plus every launcher
  it met before (`peers.json`). Launchers swap status and the addresses of the launchers they know every few
  seconds, so meeting one launcher is enough to meet them all, and friends find each other again even while
  you are offline. Launchers of a different game key ignore each other.
- **Transfer**: a small protocol of its own (ALPN `shardline/launcher/1`): ask for the newest signed
  manifest, then ask for files by hash from an offset. Files come from several launchers at once, the ones
  with the whole release first. Only files whose hash changed are downloaded (everything else is copied
  from the installed version), identical files are fetched once, and an interrupted download resumes where
  it stopped (also after closing the launcher).
- **Launcher self-update**: each release carries the launcher built from the same commit. A friend's
  launcher downloads it, checks its hash, renames itself to `SHARDLINE Launcher.old.exe` and puts the new
  one in place; the new one runs from the next start ("Restart launcher").

## Where things are

| What | Where |
|---|---|
| The game folder (default; PLAY > This PC shows the one in use) | `%LOCALAPPDATA%\SHARDLINE\` |
| Installed game versions (current + previous) | `%LOCALAPPDATA%\SHARDLINE\versions\` |
| Which version is current | `%LOCALAPPDATA%\SHARDLINE\current.json` |
| Unfinished downloads (resume) | `%LOCALAPPDATA%\SHARDLINE\downloads\` |
| The last game run's output | `%LOCALAPPDATA%\SHARDLINE\game.log` |
| Launcher settings, identity, known launchers, log | `%APPDATA%\SHARDLINE\launcher\` |
| Your account, friends, history, game settings | `%APPDATA%\shardline\` (ACCOUNT lists every file) |
| Release private key (publisher only) | `%APPDATA%\SHARDLINE\launcher\release_key` |
| The running publisher launcher | `%LOCALAPPDATA%\SHARDLINE\publisher\` |
| A friend's installed launcher, its icon and `install.json` | `%LOCALAPPDATA%\SHARDLINE\launcher\` |
| The shortcuts | the user's own Start Menu (`%APPDATA%\Microsoft\Windows\Start Menu\Programs`) and Desktop |

## For developers

- `cargo test -p vetf_launcher` runs the unit tests and a headless test with three launcher cores on
  localhost (publisher, A, B: A pulls from the publisher, the publisher goes offline, B pulls from A). The
  launcher is not in the workspace's default members, so a bare `cargo build`/`cargo test` skips it.
- `cargo test -p vetf_launcher -- --ignored` also runs an opt-in test over the internet (n0 relays).
- `shardline_launcher --shots <folder>` saves a PNG of every page with made-up data and closes (no network, no files
  read or written but the PNGs). The account logic itself is tested in `vetf_account` (`cargo test -p vetf_account`).
- Bump `version` in this crate's `Cargo.toml` when the launcher changes. Raise `MIN_LAUNCHER_FOR_RELEASES`
  (`src/core.rs`) only when older launchers would install new releases wrongly; they then update themselves
  first.
