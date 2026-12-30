# StaffTools

Moderation plugin for Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`).

**Status: not yet compiled or run.** It was written against the source of that release.

## Commands (op level 2 and above, and the console)

| Command | What it does |
|---|---|
| `/freeze <players>`, `/unfreeze <players>` | No moving, building, attacking, commands or item handling; no damage taken |
| `/invsee <player>` | Read-only snapshot of inventory, armor and off hand |
| `/endersee <player>` | Read-only snapshot of the ender chest |
| `/invlock <players>`, `/invunlock <players>` | No clicking, dragging, dropping or picking up items |
| `/mute <players>`, `/unmute <players>` | No chat, `/msg`, `/me` and similar |
| `/vanish [players]` | Toggle invisibility and tab list hiding |
| `/god [players]`, `/fly [players]` | Toggle |
| `/heal [players]`, `/feed [players]` | Restore |

Permission nodes are `stafftools:<command>`.

## Build

Needs Rust 1.97 or newer.

    rustup target add wasm32-wasip2
    cargo build --release

Copy `target/wasm32-wasip2/release/stafftools.wasm` into the server's `plugins/` folder and restart.

No Rust installed? Push this folder to a GitHub repository. The included workflow builds the
`.wasm` and attaches it to the run, under the Actions tab.

## Limits

- Invlock does not stop the off-hand swap key or creative mode item placement. Pumpkin sends
  plugins no event for them.
- Vanish leaves armor, held items and join/leave messages visible.
- invsee and endersee do not update live and cannot edit items.
- Freezes, mutes and the rest are forgotten when the server restarts.
- A player frozen in mid-air stays there.
