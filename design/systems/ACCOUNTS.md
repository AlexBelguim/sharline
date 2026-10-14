# Accounts (serverless)

DIRECTION_LOG 39. The user asked for an account page where players can see and delete their data, changeable
names, moving an account to another PC, and one sign-in at a time. Their answers:

- **IDs plus a changeable display name**, as today.
- **Newest sign-in wins.** When one account is on two PCs, the older PC is told it was signed in elsewhere and
  goes offline.
- **Move an account** with a pairing code over an encrypted link, or with a password-encrypted backup file.
- **Delete my data** wipes everything on the PC and asks every friend's game to forget the player. It is best
  effort, and the page says so.
- **Stay serverless.** No SHARD/LINE server, no email, no password on a server.
- An **account page** shows the player all their data.

The code lives in `game/crates/vetf_account` (shared by the game and the launcher), `val_etf/src/social/`
(the game side) and `vetf_launcher/src/gui.rs` (the ACCOUNT page).

## 1. Terms

| Term | What it is |
|---|---|
| **Account key** | An ed25519 key pair. The secret half is in `identity.ron`. Whoever holds it *is* the account. |
| **Player ID** | The account key's public half (also the Iroh endpoint id friends dial). It never changes. |
| **Friend code** | The player ID in copyable form: `SLF-` + 54 Crockford base-32 characters (the 32 key bytes and a 10-bit check). |
| **Short ID** | `SLF-7Q3M…K2PD`: the first and last four characters, shown next to names. |
| **Display name** | The callsign in `profile.ron`: 3–16 characters, upper case. It is not unique and can change at any time. |
| **Device** | One PC's copy of the account. It has a random **device id** (16 bytes, `device.ron`) that is never copied to another PC, and a label such as `PC-4F2A`. |
| **Sign-in record** | A small record signed by the account key: "device D signed in, order number N". |
| **Beacon** | A record on the n0 discovery service (pkarr) under a key only account holders can derive. It holds the newest sign-in record. |

## 2. ID and display name

- **The ID is the key, and it is permanent.** Friends, friend requests, blocks and match history all store the
  ID. Nothing ever keys on the name.
- **The display name can change at any time:** in the game (COMMS › PROFILE, or EDIT NAME on the main menu) and
  in the launcher (ACCOUNT › NAME). The rules are the same everywhere (`first_run::validate_name`): 3–16
  characters, letters, digits, space, `-`, `_` and `.`, upper case.
- **Friends see the new name** on their next presence poll (at most `online_poll_s` = 20 s while you are both
  online). Their friends list updates and is saved. Players in your next match see it at once. Old match history
  keeps the name you had then, because that is what the scoreboard said.
- **The short ID is shown next to names where two players could share a name:**
  - friend requests (the toast and FRIENDS › REQUESTS);
  - every row of the friends and blocked lists;
  - ADD FRIEND from a match's history;
  - the launcher's ACCOUNT page (your own).

  In-match screens (kill feed, scoreboard) show names only.
- **The default name stays `UNKNOWN`.** Nothing ever reads the operating system's user name, in the game or in
  the launcher.

## 3. Where the account lives

| Folder | File | Holds |
|---|---|---|
| Game config, `%APPDATA%\shardline\` (`VETF_CONFIG_DIR` overrides it) | `identity.ron` | The account key (secret). Never shown and never sent anywhere, except inside your own backup or transfer. |
| | `device.ron` | This PC's device id and label. Never copied. |
| | `account.ron` | Sign-in state: this PC's last sign-in record, the newest record seen for the account, and whether this PC was signed out (and why). |
| | `profile.ron` | Your display name. |
| | `friends.ron` | Friends, requests both ways and blocked players (their IDs and names), and the ONLINE switch. |
| | `history.ron` | Your last 200 matches: mode, map, time, result, the scoreboard (names and IDs of the players). |
| | `settings.ron` | Video, audio, controls and gameplay settings. |
| | `loadouts.ron`, `recent.ron`, `builder_hotbar.ron` | Loadout presets, games you joined (codes or addresses), the map builder's hotbar. |
| Launcher data, `%APPDATA%\SHARDLINE\launcher\` | `settings.json` | Launcher settings and the name other launchers see. |
| | `identity_key` | The launcher's own network key (for sharing game files; not your account). |
| | `peers.json` | Launchers met before: their ids, names and addresses. |
| | `launcher.log` | The launcher's log. |
| | `release_key` | Publisher's PC only: the key that signs releases. |
| Install, `%LOCALAPPDATA%\SHARDLINE\` (or the game folder the player chose, DIRECTION_LOG 44) | `current.json`, `versions\`, `blobs\`, `downloads\` | The installed game and download caches. |
| | `game.log` | The last game run's console output. |

The launcher's ACCOUNT page lists these file by file, with sizes and a plain summary (for example
"4 friends, 1 request, 0 blocked"). VIEW opens any file except `identity.ron`, whose secret is never shown.

## 4. Newest sign-in wins

### 4.1 What counts as a sign-in

A sign-in happens:

- when the game starts;
- when the player presses **SIGN IN HERE** on a PC that was signed out;
- when a transfer or a backup import finishes on the new PC.

Turning ONLINE off and on again, or losing and regaining the network, is **not** a sign-in. The PC keeps its
record.

### 4.2 The sign-in record

```
SignIn { account: [u8; 32], device: [u8; 16], seq: u64, issued_ms: u64, sig: [u8; 64] }
sig = ed25519(account key, "shardline/sign-in/1" || account || device || seq || issued_ms)
```

- **Order.** Records of one account are compared by `seq`, then `issued_ms`, then `device` (bytes). Every PC and
  every friend applies the same rule, so all of them agree on one winner.
- **`seq` is a hybrid logical clock:** `seq = max(newest seq known + 1, now in milliseconds)`.
  - When the new PC knows the newest record (from the beacon, its own file or a friend), its sign-in is always
    larger, whatever the clocks say.
  - When it knows nothing, the wall clock still puts a later sign-in ahead, as long as the clocks are roughly
    right.
- **Validity.** A record counts only if its signature checks against its account key. A record that names this
  PC's own device id never signs this PC out.

### 4.3 Where records travel

**1. The beacon.** This is a pkarr record on the n0 discovery service, the same service the game already uses so
friends can dial it.

- **Key.** It is published under a beacon key derived from the account secret:
  `blake3::derive_key("shardline account beacon v1", secret)`. Only holders of the account key can find it or
  write it. Friends and strangers can't see when you switch PCs.
- **Contents.** One TXT record `_shardline` = `s1.` + base64url(device, seq, issued_ms, signature).
- **Writing.**
  - The running game publishes it at each sign-in and every `beacon_republish_s` (30 min) while it is the active
    PC.
  - Before writing, it reads the beacon. If the stored record is newer, it is signed out instead of writing.
  - The pkarr timestamp is `max(now, stored timestamp + 1 µs)`, so a PC whose clock runs behind can still
    replace the record.
- **Reading.** The running game reads it every `beacon_poll_s` (60 s).

**2. Friends' games.** The friends protocol carries records between friends.

- A presence request carries the asker's own record (`sign_in`), and the newest record the asker holds for the
  player it asks (`yours`).
- A presence answer carries the answering PC's record (`sign_in`). When the answering game holds a newer record
  for the asker's account, it adds that too (`yours`).
- A friend's game keeps the newest valid record per friend in memory (it is not saved). It drops the record 30
  days after it last heard it, measured by its own clock, never by the record's.
- Any game can pass a record on, because the signature proves it. A forged record fails the check and is
  ignored.

### 4.4 What the old PC does

When the old PC sees a valid record from another device that orders above its own, it:

1. saves `signed_out: OtherDevice { device label, when }` in `account.ron`;
2. stops the presence endpoint, so friends reach the new PC from then on;
3. shows a toast, "SIGNED IN ON ANOTHER DEVICE", and in COMMS › PROFILE a status line with a **SIGN IN HERE**
   button.

**A match in progress is not touched.** The match link uses its own per-session keys, not the account endpoint,
so the old PC plays on and its own hosted game keeps running. After the match the PC stays offline for friends.
Range, LAN and DIRECT IP games still work.

The old PC never signs back in by itself. Starting the game again or pressing SIGN IN HERE is a new sign-in, and
then the newest sign-in wins again.

### 4.5 Both PCs share one network ID

Both PCs run their presence endpoint with the account key, so friends keep dialling the one ID they know. No
lookup step is needed, and friends' games from before this change keep working.

- **Relays.** When a second connection with the same ID arrives, the Iroh relay makes the newest one active and
  marks the older one inactive (`iroh-relay` `Clients::register`). New dials from friends therefore reach the
  new PC.
- **Direct connections.** A connection a friend already holds to the old PC keeps working until the old PC goes
  offline (within the window below).
- **Requests during the window.** Both PCs are the same player, so a request that reaches the old PC during the
  window is not a leak. It is a slightly stale answer at worst.

### 4.6 Hard cases

- **Both PCs offline.** There is no conflict while nothing runs. The next PC to start signs in: it reads the
  beacon (if reachable) and its own `account.ron`, then picks a `seq` above everything it knows. The other PC
  learns when it next starts or goes online:
  - if its game is started, that is a sign-in, and it takes the account back (newest wins);
  - if its game was already running offline and the network returns, it reads the beacon or hears from a friend,
    sees the newer record and signs out.
- **Clock skew.**
  - Order uses `seq` first, and `seq` is at least one above every record the PC knows, so a later sign-in that
    knows the earlier one always wins.
  - Clocks matter only when the new PC knows nothing (no beacon, no common friend online). Then a PC whose clock
    is behind can lose to an earlier sign-in from a PC whose clock is ahead. The loser shows "signed in on another
    device" with the other PC's label. SIGN IN HERE (which now knows the record) wins.
  - A PC whose clock is far ahead can't lock others out: `known + 1` always beats it.
  - Expiry is measured by the receiver's own clock, so skew never makes a fresh record look old.
- **The window between takeover and the old PC noticing.** The old PC hears of the takeover through whichever
  path comes first:
  - **immediately** for a pairing-code transfer: the old PC is part of it and signs itself out;
  - within one presence poll (≤ 20 s) when a friend you share is online. The new PC asks all its friends at
    sign-in, so they hold the new record;
  - within one beacon poll (≤ 60 s) otherwise;
  - not at all while the old PC has no network. It then can't reach anyone anyway.

  During the window both PCs answer friends. An invite may land on the old PC. Nothing breaks, because both are
  the same account.
- **Same millisecond, no knowledge.** The tie is broken by `issued_ms`, then by device id. The rule is
  deterministic, so every node picks the same winner.
- **Game builds from before accounts** neither send nor read records. They can't be signed out, but they keep
  working with the same ID. The launcher updates everyone to a build that can.

## 5. Moving an account

The bundle that moves holds:

- the account key;
- `profile.ron`, `friends.ron`, `history.ron`, `settings.ron`, `loadouts.ron`, `recent.ron` and
  `builder_hotbar.ron`;
- the newest sign-in record.

It does **not** hold `device.ron`, the launcher's files, logs or the installed game. The game must be closed on
the PC that receives the account, so it can't overwrite the imported files. The launcher checks the game's lock
file, `game.lock` in the config folder, which the game holds while it runs.

### 5.1 Pairing code (TRANSFER)

1. On the **old PC**: launcher › ACCOUNT › MOVE TO ANOTHER PC › **SEND**. It shows a code such as
   `K7Q2-M9XD-4RPA`. The code is 12 Crockford characters: 50 random bits and a 10-bit check. It is valid for 10
   minutes and works once.
2. On the **new PC**: launcher › ACCOUNT › MOVE TO ANOTHER PC › **RECEIVE**. Type the code. The check catches
   typos at once.
3. **Rendezvous.** Both PCs derive a rendezvous key from the code with Argon2id (salt
   `"shardline transfer v1"`). The old PC listens as that key on ALPN `shardline/transfer/1` (n0 relays and
   discovery). The new PC dials it. Iroh's QUIC TLS proves the new PC reached the holder of the code-derived key.
4. **Proof.** The new PC sends `blake3::keyed_hash(proof key, "proof" || its endpoint id)`, where the proof key is
   derived from the code. Someone who only saw the rendezvous ID (a relay) can't produce it. A wrong proof ends
   the transfer: one try per code.
5. **Bundle.** The old PC sends the bundle sealed with XChaCha20-Poly1305 under a key derived from the code. This
   is on top of QUIC's TLS.
6. **Import.** The new PC opens the bundle and writes the files. It then signs in: a fresh record with
   `seq > bundle's`, published to the beacon. It replies OK.
7. **Old PC signs out.** On OK, the old PC marks itself `signed_out: Moved { to: "PC-…" }`. Its data stays until
   the player deletes it, and the page says so.

Brute force is out of reach. To find the rendezvous key, an attacker must guess 50 bits through Argon2id
(19 MiB, 2 passes) within 10 minutes.

### 5.2 Backup file (EXPORT / IMPORT)

- **EXPORT BACKUP.** Type a password twice (at least 8 characters). The launcher writes
  `SHARDLINE-backup-<short id>-<date>.slbackup` to the folder you pick (Documents by default).
- **Format:**
  - one header line of JSON: `{"format":"shardline-backup","v":1,"kdf":"argon2id","m_kib":65536,"t":3,"p":1,
    "salt":…,"nonce":…}`;
  - then the ciphertext: XChaCha20-Poly1305 (crate `chacha20poly1305`) under the Argon2id key (crate `argon2`),
    with the header line as associated data.
- **IMPORT BACKUP.** Pick the file and type the password.
  - A wrong password or an edited file gives "Wrong password, or the file is damaged", and nothing changes.
  - If another account is on this PC, the launcher names it and suggests exporting it first.
  - Import replaces the account files, then signs in. This PC becomes the active one.
- A backup is a full copy of the account key. Anyone with the file and the password *is* you. The page says
  that.

## 6. Delete my data

ACCOUNT › **DELETE MY DATA** opens a confirm that lists exactly what goes. You type `DELETE` to go on.

### 6.1 Tell friends

The launcher sends a signed **Forget** to every player whose game holds your data:

- your friends;
- requests, either way;
- the players in your match history who have an ID.

```
Forget { account: [u8; 32], issued_ms: u64, sig: [u8; 64] }
sig = ed25519(account key, "shardline/forget/1" || account || issued_ms)
```

It travels as the friends-protocol request `{"kind":"forget", …}`. It tries for up to 20 s, then reports, for
example: "Told 4 of 6 players. 2 were offline: their games keep your name and ID."

A friend's game honours a Forget only if the signature checks and the connection comes from that account. It
then:

- removes you from friends and from requests both ways;
- keeps a block it had on you, but erases the name (so the block still works if the key ever comes back from a
  backup);
- in match history, replaces your name with `FORGOTTEN` and removes your ID.

It answers Ok to anyone, so the answer leaks nothing.

### 6.2 Wipe this PC

These go:

- the whole game config folder: every file in it (section 3), not only the known ones;
- the launcher's personal files: `settings.json`, `identity_key`, `peers.json`, `launcher.log`;
- the install folder's `game.log`, `downloads\` and staging folders.

These stay:

- the installed game, which is not personal data. The page offers to open the folder.
- the publisher's `release_key`. It signs releases, not you, and losing it would strand every friend's launcher.

After the wipe the launcher closes. The next start is a new player, `UNKNOWN`, with a new ID.

### 6.3 What can't be forced (the page says it plainly)

> Copies on other PCs can't be forced. Friends who were offline, players on old game builds, and anyone who
> copied a file or took a screenshot keep what they have. A backup you exported is not touched. Delete it
> yourself.

## 7. The account page

**Launcher › ACCOUNT**, top to bottom:

1. **Identity.**
   - Display name (edit and SAVE) and short ID (COPY FRIEND CODE).
   - Sign-in status: "Active on this PC (PC-4F2A) since 14:02", or "Signed in on another device (PC-91C0) at
     14:10", with SIGN IN HERE.
2. **Move to another PC.** SEND (shows a pairing code), RECEIVE (type a code), EXPORT BACKUP and IMPORT BACKUP.
3. **Your data.**
   - *Stored on this PC*: the table in section 3, file by file, with sizes, summaries, VIEW and OPEN FOLDER.
   - *Shared with others*:
     - your ID and display name go to friends, players you send requests to, and players in your matches;
     - presence (menu, lobby or match, with map and mode) goes to friends only;
     - match results go to the players in that match, who keep them in their own history;
     - your ID (never your name) goes to the n0 discovery service so friends can dial you;
     - IP addresses are seen by the players and relays you connect to;
     - the launcher's name and its download progress go to other launchers.
   - *Not collected at all*: no SHARD/LINE server or database, no email or password, no analytics or telemetry,
     no crash reports sent anywhere, no Windows user name, no hardware IDs, no payment data.
4. **Delete my data** (section 6).

**In the game: COMMS › PROFILE › ACCOUNT.** It shows the sign-in status, SIGN IN HERE when signed out, the device
label, and the line "Data, backups, moving and deleting: SHARD/LINE launcher › ACCOUNT".

Paths on the page show the player's own folders as `%APPDATA%`, `%LOCALAPPDATA%` or `%USERPROFILE%`, so the Windows
user name never appears on screen or in a screenshot someone shares.

**Trying it on one PC.** A launcher started with `--profile <name>` has its own launcher, install and game config
folders (`%APPDATA%\shardline-<name>`, passed to the game as `VETF_CONFIG_DIR`), so it acts as a second PC for
SEND/RECEIVE, backups and the takeover.

## 8. Migration

**Existing players keep their ID.** Today's `identity.ron` *is* the account key, so the ID and friend code don't
change and there is nothing to convert. On the first start of the new build:

- `device.ron` is created with a random device id;
- `account.ron` is created, and the first sign-in record is made.

Friends' games that are not updated yet keep working: they ignore the new fields, and they answer the new
`forget` request with `bad` instead of crashing.

## 9. Protocol and versions

- **Friends protocol** (ALPN `shardline/friends/1`, JSON). It gets new optional fields:
  - `Presence { sign_in, yours }`;
  - `Status { …, sign_in, yours }`.

  Both are skipped when empty, so old builds see exactly the old messages. Old builds ignore unknown fields, and
  the tests check both directions. The new request kind `forget` makes an old build answer `bad`. The ALPN is
  unchanged.
- **New ALPN** `shardline/transfer/1` for the pairing-code link. It runs only while a transfer is open.
- **The game's match protocol** (`PROTOCOL_VERSION`) is unchanged.

## 10. Limits of serverless

These can't be guaranteed without a server:

- **No recovery.** A lost account key with no backup can't be recovered. Nobody can reset it.
- **No revocation.** A stolen key (or a stolen backup and its password) is the account. "Newest sign-in wins"
  lets the owner take it back for a while, but the thief can sign in again. The only fix is a new account.
- **"One sign-in at a time" is eventual, not instant.** Two PCs can both be online for up to a minute after a
  takeover (section 4.6). A PC with no network is never told. It simply can't reach anyone.
- **The beacon depends on the n0 discovery service.** If it is down, takeovers still spread through friends but
  not to a PC with no friends online.
- **Forgetting is best effort.** Offline friends, old builds and copies made outside the game keep their data.
- **Names are not unique.** Two players can have the same name. The short ID tells them apart.
- **Data on two PCs drifts apart.** Friends added on one PC aren't on the other until you move the account again.
  The two PCs are not kept in sync.

## 11. Tests

| What | Where |
|---|---|
| Backup round trip; a wrong password and an edited file fail | `vetf_account::backup` |
| Pairing code: format, check, typos refused; transfer over a local loopback link; a wrong code gets nothing | `vetf_account::transfer` |
| Takeover rule: a newer seq wins, an older or forged record is ignored, the HLC beats skewed clocks when it knows | `vetf_account::signin` |
| Beacon record encoding; publishing keeps the timestamp above the stored one | `vetf_account::beacon` |
| Forget: signature, wrong account refused; a friend's game forgets (book, blocked name, history) | `vetf_account::forget`, `val_etf::social` |
| Wipe completeness: every listed file is gone; the release key and the installed game stay | `vetf_account::wipe` |
| Old and new friends messages decode both ways | `val_etf::social::wire` |
| The old device goes offline when a friend passes it a newer record (two local endpoints) | `val_etf::social::service` |
