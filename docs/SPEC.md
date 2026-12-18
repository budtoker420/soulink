# Dungeon Engine: game and engine spec

Working name: **Dungeon Engine**. This document is the source of truth for what
we are building and in what order. Items marked **(proposed)** were recommended
during planning and stand until overruled; everything else was decided outright.

## 1. The game in one paragraph

A real-time, first-person 3D roguelike dungeon crawler with RPG elements and a
heavy emphasis on looting gear. The player descends through procedurally
generated floors of a grim, gothic-fantasy dungeon: fighting enemies, looting
them and the rooms they guard, hunting for secret rooms, and growing their
character's power through levels and better equipment.

## 2. Pillars

1. **Loot drives everything.** Gear is the main reward and the main source of
   power. Every fight and every secret room should be able to pay out something
   worth comparing against what the player is wearing.
2. **Exploration pays.** Floors hide secret rooms. Finding them is a skill the
   player gets better at, and they hold the best rewards.
3. **Every run is different.** Floors, enemies and loot are generated from a
   seed. No hand-built levels.
4. **Grim and readable.** Gothic mood, but the player can always tell what is a
   wall, a door, an enemy and a pickup.

## 3. Minute-to-minute loop

1. Enter a floor at its entrance.
2. Explore rooms and corridors in first person, in real time.
3. Fight the enemies found there.
4. Loot drops, chests and secret rooms; compare and equip gear.
5. Gain experience, level up, grow stats.
6. Find the stairs and descend to a harder floor.

## 4. Game systems

### 4.1 Dungeon generation
- Grid-based floors generated from a 64-bit seed; the same seed and parameters
  always give the same floor.
- Rooms joined by corridors, with doors between them. Every ordinary room is
  reachable from the entrance.
- **Secret rooms**: rooms attached to the layout through a hidden door that
  looks like a wall until found.
- Each floor has an entrance and stairs down. Depth raises difficulty and loot
  quality.

### 4.1a Run structure
- Floors come in **layers of five**.
- Floors 2 and 4 of a layer each hold a guaranteed **sub-boss** somewhere on
  the floor.
- Floor 5 of a layer is a **boss** floor. Killing the boss opens the way down
  to the next layer and its five floors.
- Layers are **endless**: there is no final layer. Each one is harder than the
  last.
- **Permadeath**: death ends the run for good. The character, gear and levels
  are lost.
- **Carry-over**: 5% of the currency held at death passes to the next run.
  Nothing else does.

### 4.2 Player
- First-person camera, mouse look, keyboard movement, collision against the
  floor grid.
- Health, and the stats that gear and levels modify.

### 4.3 Combat
- Real-time. The player attacks with their equipped weapon; enemies attack back.
- Damage, health, death for both sides.
- Three kinds of attack: **melee, ranged and magic**.

### 4.4 Enemies
- Placed by the generator according to depth.
- Simple state-driven behaviour: idle, notice the player, chase, attack.
- Sub-bosses and bosses are placed by the run structure (section 4.1a).

### 4.5 Loot and gear
- Items drop from enemies and sit in chests and secret rooms.
- Gear goes into equipment slots (weapon, armour pieces, trinkets) and changes
  the player's stats.
- Items are generated: a base type, a rarity tier and rolled bonus properties,
  scaled by floor depth.
- Inventory screen to compare, equip and drop.
- **Currency** is found during a run. What it buys is open (section 9).

### 4.6 Character growth
- Experience from kills, levels from experience, stat growth from levels.
- Power comes from both level and gear, with gear the larger share.
- **Classes**: the player picks a class at the start of a run. A class sets
  the character's base attributes and grants its own perks and skills as the
  character levels up.
- Three classes at 1.0: **Barbarian, Ranger, Mage**. **(proposed)** One per
  attack kind: Barbarian for melee, Ranger for ranged, Mage for magic.

### 4.7 Saves
- Required. The run in progress can be saved and resumed: floor seed and state,
  player, inventory, depth.
- **(proposed)** Save on exit and on descending a floor.
- **(proposed)** Because of permadeath, the save is a suspended run, not a
  checkpoint: it is deleted when the character dies, so a death cannot be
  undone by reloading.

### 4.8 Presentation
- **Assets are generated in code**: procedural textures, low-poly meshes built
  in code, synthesised sound effects. A chunky retro-3D look that suits the
  gothic mood. No painted art, no recorded music.
- HUD: health, equipped weapon, floor depth. Screens: inventory, pause, death.

## 5. The engine's job

The engine exists for this one game. It is not a general-purpose engine and has
no editor. It provides:

- A window, input handling and a fixed-timestep game loop.
- A 3D renderer for grid-based dungeons, enemies, items and UI.
- Audio playback for synthesised sounds.
- Save and load.

## 6. Tech

- **Language**: Rust (stable toolchain).
- **Platform**: Windows.
- **Graphics**: wgpu (Direct3D 12 on Windows).
- **Borrowed libraries**: thin ones for plumbing only: window and input,
  graphics API, audio output, maths, serialisation.
- **Ours**: renderer, dungeon generator, combat, enemies, loot, character
  growth, saves.

### Layout

| Crate | Kind | Job |
|---|---|---|
| `crates/dungeon` | library | Floor generation. Pure logic, no graphics, fully testable. |
| `crates/engine` | library | Window, input, game loop, renderer, audio. |
| `crates/game` | binary | The game itself, built on the two above. |

Rules that keep it testable:

- Game logic never depends on the renderer. Anything that decides an outcome
  (generation, combat, loot rolls) runs without a window and has tests.
- All randomness comes from seeded generators, so runs can be reproduced.
- The game can render a frame to an image file and exit, so the look can be
  checked without a person at the keyboard.

## 7. Never **(proposed)**

- Multiplayer or any netcode.
- Accounts, telemetry or anything that contacts a server.
- Hand-built levels.
- A mod or scripting API before 1.0.
- General-purpose engine features this game does not use.

## 8. What 1.0 means

Stated goal: every system works alongside the others successfully.

**(proposed)** Testable form, given that layers are endless: with each of the
three classes, a run plays through the whole first layer, beats its boss and
carries on into the second layer with no known crashes. Along the way floors
generate, the player fights, loots, levels up, finds secret rooms, descends,
and can save and resume at any point. Dying ends the run and passes 5% of the
currency to the next one.

## 9. Open questions

- What does currency buy, and where: a shop during the run, something before
  a run starts, or both?
- Can each class use every attack kind, or only its own?
- The game's real name. "Dungeon Engine" stays as the working name for now.

## 10. Build order

| Milestone | Delivers |
|---|---|
| M0 Foundations | Workspace, window, renderer, walking through a generated floor in first person. |
| M1 Dungeon | Doors, secret rooms that can be found, stairs, multiple floors with depth. |
| M2 Combat | Melee, ranged and magic attacks, enemies with behaviour, health, death and permadeath. |
| M3 Loot | Generated items, equipment slots, inventory screen. |
| M4 Growth | Experience, levels, stats, classes with their perks and skills. |
| M5 Run structure and saves | Endless layers of five floors, sub-bosses, bosses, currency and its carry-over; save and resume a run. |
| M6 Look and sound | Procedural textures, lighting, synthesised sound, HUD polish. |
| M7 Hardening | Full-run testing, balance, bug fixing toward 1.0. |
