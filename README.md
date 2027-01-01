# Soulink

A first-person dungeon crawler with real-time fights, a new dungeon every run,
and a great deal of gear to find. It is written in Rust for Windows, on a small
engine built for this one game.

You go down. Floors come in layers, every layer ends in something large, and
between layers there is a town where what you carried out can be put to use.
Death ends the run, unless you say otherwise when you make the character.
There are eight classes, and they do not play alike. There are six races, any
of which may be any class, and the dungeon does not treat them all the same.

The rest is better found out by playing. The dungeon explains very little, so
look closely, try things, and do not trust a room just because it is quiet.

## What it sets out to be

- **Loot drives everything.** Gear is the main reward and the main source of
  power.
- **Exploration pays.** Not everything on a floor is on the way through it.
- **Every run is different.** Floors, enemies and loot come from a seed, and
  the same seed gives the same dungeon again.
- **Grim and readable.** Dark, but never a muddle.

Everything seen and heard is made in code: there is no painted art and no
recorded sound. The look is that of a PC role-playing game from around 2001.

There is no multiplayer, no account and no telemetry. A released build asks
GitHub at the start whether there is a newer one, and nothing else ever goes
over the network. "Check for updates" on the pause screen turns that off.

## Where it stands

It can be played from the first floor down, for as long as you last. It is not
finished: expect rough edges. What is left before 1.0 is mostly testing,
balance and bug fixing.

## Running it

You need 64-bit Windows 10 or 11, a graphics card that supports Direct3D 12,
and [Rust](https://rustup.rs) (stable). From the repository's folder:

```
cargo run -p game
```

Flags go after `--`: for example `cargo run -p game -- --seed 7 --class mage`
starts a mage on a chosen seed, and `--name` and `--race` say who they are.
`--help` lists the rest, and gives a good deal away.

| Key | Action |
|---|---|
| Mouse | Look |
| WASD or arrows, Shift | Move, run |
| Left mouse or F | Attack |
| Right mouse or Q | Guard |
| Space | Dodge |
| E | Use whatever is in front of you |
| Z, X | Skills, once you have them |
| R | Your trait's power, if it has one |
| T, B | Hold for a short rest, or a long one |
| I, C | Inventory, character; Tab turns the page |
| M | Map: at the side, then full, then away |
| L | Put out the light you carry, or light it again |
| 1 to 6 | Use what is on the belt |
| Esc | Pause |
| F11 or Alt+Enter | Fullscreen, and back |

In the inventory, left click picks up and puts down, right click equips or
uses, and Shift + right click (or X) drops. Dragging works too.

## Settings and saves

Both are kept beside the program: `settings.cfg`, and a `saves` folder with a
`.sav` file for each character and a `.run` file for each run that death has
ended. Run with cargo, that is `target/debug` or `target/release`, so
**`cargo clean` deletes your saves**. Copy them out first.

The `.run` files are what the leaderboard lists. They stay on your computer,
and deleting one takes that run off the list.

A game with neither beside it starts with a copy of what an older version kept
in `%APPDATA%\Soulink` or `%APPDATA%\Dungeon Engine`, if there is any, and
leaves the originals alone.

## If you would rather be told

[docs/SPEC.md](docs/SPEC.md) is the whole design, every rule and number in it.
[docs/DESIGN.md](docs/DESIGN.md) is how its systems are meant to link,
[docs/ART.md](docs/ART.md) describes the look, and [CHANGELOG.md](CHANGELOG.md)
says what went in and when. All four spoil things, the spec most of all.

## The code

Three crates: `crates/dungeon` generates floors, `crates/engine` holds the
window, renderer, input and audio, and `crates/game` is the game itself.
`cargo test` runs the tests. Section 6 of the spec says where each kind of
thing lives and what adding one takes.

## Discord

The game shows on your Discord profile what you are playing. The pause screen
turns it off and on. To appear under a Discord application of your own, put its
id in `settings.cfg`, beside the program, as a line
`discord_app_id = <the id>`. The game talks only to the Discord running on the
same machine, and tells it where the character is and what they are at, their
level, trait, race and class, and how long the game has been open. No names, no
seed.
