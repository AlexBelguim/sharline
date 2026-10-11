# Launcher release identity

The publisher's launcher writes these files with **Publish → Create release key**; commit them.

- `release_pubkey`: the release **public** key (64 hex characters). Every launcher built from this repository
  embeds it and installs only releases signed by the matching private key.
- `bootstrap_peers`: the publisher launcher's endpoint id (one per line). A friend's launcher dials it first.

The **private** key is never here. It lives only on the publisher's PC in `%APPDATA%\SHARDLINE\launcher\release_key`
(and `.gitignore` blocks any file named `release_key`). Back that file up: without it you cannot publish
releases that existing launchers accept.
