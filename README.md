# Dungeon Engine

A real-time, first-person 3D roguelike dungeon crawler with RPG elements and a
heavy emphasis on looting gear, together with the small engine built for it.
"Dungeon Engine" is a working name. It is written in Rust for Windows and draws
with wgpu.

The full design is in [docs/SPEC.md](docs/SPEC.md) and the look is described in
[docs/ART.md](docs/ART.md). This page is the short version, and
[CHANGELOG.md](CHANGELOG.md) says what went in and when.

## Goals

- **Loot drives everything.** Gear is the main reward and the main source of
  power.
- **Exploration pays.** Floors hide secret rooms, and those hold the best
  rewards.
- **Every run is different.** Floors, enemies and loot come from a seed. There
  are no hand-built levels.
- **Grim and readable.** The mood is gothic, but a wall, a door, an enemy and a
  pickup can always be told apart.

A run goes down through endless layers of five floors, with sub-bosses on the
way and a boss on the fifth. Beating the boss opens a portal to a town where the
player trains and trades before the next layer. Death ends the run, and a small
share of its currency passes to the next one. There are eight classes to
play: the Barbarian, the Ranger and the Mage, planned for 1.0, and beside them
the Monk, the Apprentice, the Necromancer, the Swashbuckler and the Rogue.

Everything seen and heard is generated in code: textures, models and sounds.
There is no painted art and no recorded audio. The look aims at a PC
role-playing game from around 2001.

The engine exists for this one game. It has no editor, no multiplayer, no
accounts or telemetry, and nothing that contacts a server.

**1.0** means every system works alongside the others: each class can play
through the first layer, beat its boss, visit the town, carry on into the second
layer, and save and resume at any point, with no known crashes.

## What is done

| Milestone | Status |
|---|---|
| M0 Foundations | Done |
| M1 Dungeon | Done |
| M2 Combat | Done |
| M3 Loot | Done |
| M4 Growth | Done: experience, levels, attributes, passive perks, active skills and the classes' traits |
| M5 Run structure and saves | Done |
| M5b Town | Done |
| M6 Look and sound | Mostly in |
| M7 Hardening | Not started |

Working today:

- **Dungeon**: seeded floors with rooms, corridors, doors, secret rooms and
  stairs, in layers of five with sub-boss and boss floors. The stairs stay
  sealed while a boss lives. Every passage leads somewhere, so no dead end
  gives a secret room away.
- **Shortcuts and vaults**: ways through the rock that save walking back
  across a floor, each shut by a door barred on its far side or by a gate
  whose lever is there; and side rooms with a chest in them, shut behind a
  gate whose lever is a short walk off. None of them is ever between the
  player and the stairs.
- **Traps**: a pressure plate in the floor and a slit in the wall that looses
  three darts over it. Both can be seen by whoever looks. The darts strike
  enemies as well as the player, though an enemy walks round a plate where it
  can.
- **Combat**: melee, ranged and magic attacks, stamina, light and heavy chains,
  dodging, guarding and parrying, and enemies that can be staggered. The
  armour worn turns aside a share of every blow that lands or is blocked,
  more of a light blow than of a heavy one.
- **Enemies**: skeletons, ghouls, packs of rats and bloats that burst when
  slain; wights behind a shield that has to be broken or got round, nests
  of spiders that circle, dart in and spring back, imps that lob fire,
  leave the floor burning and blink away from whoever runs them down, and
  gaolers who hook a player who stands off and haul them in; all with
  elite versions, and three sub-bosses and three bosses.
  The Crypt and the Caves have their own: a stone guardian that slams the
  floor and an abbot that casts and raises the dead, a broodmother that
  calls her rats and a charging troll. A layer's boss keeps to its own room:
  leave it, and the boss lets you go and mends. All are jointed and animated.
  They run down a player who stands off and rouse each other, and several
  have a charge to be sidestepped, dodged or parried.
- **Loot**: generated items with rarities, equipment slots (the back among
  them, for a cloak or a quiver), a backpack and a belt, chests, drops,
  potions, and an inventory screen with a character sheet. Twelve kinds of
  weapon: the Barbarian's sword, axe, mace, greataxe, spear and
  warhammer, the Ranger's bow and crossbow, the Mage's staff and wand,
  the Monk's quarterstaff and the Rogue's dagger. Each comes in at least
  six forms, seventy-seven in all, from a hatchet to an executioner's axe,
  and every one is modelled as what its name says.
- **Gear**: every piece but a weapon is made as one of a hundred and twenty bases,
  each modelled as what its name says.
  Armour comes in plate, mail, leather and cloth for every slot (a helm, a
  kettle hat, a hood or a cowl for the head): plate turns the most, and leather
  and cloth give up armour for a bonus of their own. There are kite
  shields and pavises, grimoires, mirrors and censers, capes and pelts,
  torcs, signets, dice and keys, each favouring an attribute, and loot leans to what suits the
  class.
- **Rarity shows.** Every weapon, piece of armour and shield is made five
  ways, one to a rarity, so a better one looks it wherever it is seen, in
  the hand most of all: a common sword is rusted and notched, a rare one
  ground bright, an epic one fitted in brass with a cut stone, a legendary
  one in gold with its maker's letters inlaid down the blade, glowing in
  the rarity's colour. Kept steel catches the torchlight; rust does not.
- **Valuables**: brooches, combs, snuffboxes, necklaces, candlesticks,
  goblets and circlets, from copper to a king's, good for nothing but selling. Most are
  in the coffers and reliquaries that stand here and there on a floor; a
  chest or a boss gives one now and then.
- **Light**: a torch held in the off hand lights the dark round the
  player, and a lantern hung at the belt a bit more, with both hands free.
  Every character starts with a torch in the pack, the merchant sells
  both, a torch turns up now and then in a chest or a smashed barrel, and
  a lantern, seldom, in a chest or with a layer's boss.
  With neither, only the wall torches light the dungeon.
- **Enchants**: rare, epic and legendary gear carries one, two or three of
  twenty-one enchants that answer what happens in a fight or on the way:
  life drawn from blows, magic on each hit, more for a blow from the dark
  or after a parry, stamina or mana from a kill, thorns, more coin and
  experience, stronger potions. The same enchant on several pieces adds up
  to a cap, the piece is named for them, and the ones that do something
  you can hear make a small sound of their own. Each has a colour of
  light: an enchanted weapon shimmers faintly with it in the hand, and
  an enchant at work lets go a few small motes of it.
- **Classes**: the Barbarian, the Ranger, the Mage, the Monk, the
  Apprentice, the Necromancer, the Swashbuckler and the Rogue, each one
  row in a table: attributes, starting kit, what its loot and the merchant
  lean to, its passive and its emblem. The Monk is tanky and fights with a
  quarterstaff or its fists, which hit harder than anyone else's. The
  Apprentice picks one kind of weapon for the run and grows with it. The
  Necromancer's slain may get up and fight for it. The Swashbuckler's
  blades follow blow with blow for as long as the stamina lasts, and the
  Rogue's light weapons poison, more with every hit.
- **Allies**: the Necromancer's raised dead and a Swashbuckler Captain's
  deckhand fight beside the player with a mind of their own, and enemies go
  for whichever is nearer.
- **Weapons that move as themselves**: each of the twelve kinds has its own
  swings, thrusts, shots or casts, more than one way of making each, its
  own guard and heavy, and an enemy carrying one fights to match.
- **Growth**: experience for kills, chests and secret rooms, levels, and
  attribute points that count in a fight. Four passive perks for each
  class, trained in town once the level allows.
- **Resting**: a short rest once on each floor gives back half of health
  and mana and leaves the character Rested, every attribute 10% higher for
  five minutes; a long rest once in each layer gives back all of both and
  leaves them Well Rested, 20% higher for ten. Neither can be had with
  enemies about.
- **Skills**: two active skills for every class, trained like the perks
  (at levels 3 and 7) and used on Z and X for stamina or mana, then
  waited for; Wisdom shortens the wait. The Barbarian has Whirl, a swing
  all the way round, and War Cry, which throws everything near off its
  footing; the Ranger Volley, three arrows at once, and Piercing Shot, an
  arrow that flies on through all it strikes; the Mage Nova, a blast that
  hurls back what crowds them, and Blink, a step through the air; the Monk
  Palm Strike, a blow that drives its mark back and into the wall, and Iron
  Body, which halves the blows it takes and sends their force back; the
  Apprentice Master Stroke, its own weapon's hardest stroke at once, and
  Second Nature, a while of attacks that cost nothing; the Necromancer
  Death Mark, on the one who is to rise, and Unbind, which bursts all who
  have; the Swashbuckler Lunge, a dash behind the point, and En Garde, which
  turns a blow and answers it; the Rogue Shadowstep, to an enemy's back,
  and Coup de Grace, which takes all its poison at once. Each
  has a well on the HUD that shows it ready, cooling down with the
  seconds left, or out of reach, and its own sound and motion in the hand.
- **Traits**: one may be picked for a run on the class screen, free, to
  reshape how the class plays: Bloodinfused or Alexithymia for the
  Barbarian, Big Game Hunter for the Ranger, Powersurge or Believer for the
  Mage, who also starts with a passive, Cracked the Books, and Ironfist
  (no weapons, Strength for every floor done bare-handed) or Master's
  Disciple (twice the experience, no coin found) for the Monk. The
  Apprentice has Well Disciplined and Spell Specialization, the Necromancer
  Gravelord (some of the raised are elites, and so are more of the living),
  the Swashbuckler Captain (the deckhand) and Parrrley (a flintlock on R),
  and the Rogue Barter (treasure for payment, and more of it) and Thief (a
  black market instead of honest merchants).
- **Town**: a market square under a night sky, safe, between layers,
  reached by the portal a layer's boss leaves behind. A merchant buys and sells potions, weapons,
  armour and lights, a trainer teaches perks and skills, a jeweller pays
  four times the merchant's price for valuables and sells finer jewellery
  than the merchant has, and its own portal leads down into the
  next layer. A run starts there.
- **Waystones**: a stone found now and then in chests and on the slain.
  Set down, it opens a portal to the town from the middle of a layer, and
  the town's portal leads back to the floor exactly as it was left.
- **Currency**: coin from kills, chests and secret rooms and from selling
  loot. A twentieth of it passes to the next run when the character dies.
- **Furnishings**: barrels, crates, urns and furniture to smash for loot,
  a coffer or a reliquary now and then that is never empty, and litter such
  as webs, rubble and bones.
- **Map**: fog of war, a minimap and a full map screen, with portals, the
  townsfolk, shut doors, levers and the traps the player knows of marked.
- **Strata**: each layer is its own place, going round every four: brown
  cellars, a pale crypt, living caves and a burning deep, each with its own
  stone, air, torchlight, furnishings and mix of enemies.
- **Particles**: blood, bone chips, sparks, splinters, dust and motes of
  light, few and small, off whatever is struck, broken, cast or burning.
- **Look**: a dark dungeon lit by wall torches, with fog, procedural textures
  and models built in code; over the town, a night sky with stars and a
  moon.
- **Sound**: a mixer with a limiter and room reverb, synthesised effects, and
  ambient beds for the dungeon's own noise.
- **Screens**: a HUD, a pause screen that shows the run's seed, and settings
  for frame rate, screen lines (the world drawn in fewer lines of pixels,
  as a screen of 2001 had it; off by default), borderless fullscreen (off
  by default), mouse sensitivity, volume and whether Discord is told.
  Every perk, skill and trait has a small picture of its own.
- **Discord**: Rich Presence. With a Discord application id, the Discord
  running on the same machine shows where the player is and who they are
  playing ("Layer 2, floor 3 of 5", "Level 4 Barbarian") and how long the
  game has been open. No id is built in yet: see below.
- **Saves**: every character has a save of its own, so several runs wait
  alongside each other, listed by class. The run is written on arriving
  anywhere, every minute and when the game closes, and comes back as it
  was left, floor and all. Death deletes it.
- **Starting a run**: the game opens on the saved characters, or on the
  class screen if there are none; choosing a class begins a new run. The
  class screen compares four classes side by side and slides to the rest,
  with every class on a strip over them, and there the Apprentice picks
  the weapon it specialises in.
- **Tooling**: around 2,000 unit tests, and command-line flags that render a
  screenshot, a model, the textures or the sounds without anyone at the keyboard.

Not built yet: the Ranger's Steampunk trait (after 1.0), whose guns are found and
carried. The Swashbuckler's flintlock is the only gun until then.

## Running it

```
cargo run -p game
cargo test
```

The game opens on the saved characters, or on the class screen if there are
none, and a new run starts in the town with a seed of its own. Useful
flags go after `--`, for example `cargo run -p game -- --seed 7 --class mage`
to begin a mage at once on a chosen seed, `--trait believer` to begin with a
trait, `--depth 3` to start on a floor of the dungeon, or `--light lantern`
to start with a lantern at the belt (or `--light torch`, a torch in hand), or
`--skills` to start with the class's two skills trained. The screenshot and map modes use seed 1 unless given one, so their
output repeats, and `--lines 480` draws a screenshot in 480 screen lines.
Run with `--help` for the full list.

| Key | Action |
|---|---|
| WASD or arrows, Shift | Move, run |
| Left mouse or F | Attack |
| Right mouse or Q | Guard |
| Space | Dodge |
| R | Loose the trait, if it is one that is loosed (Bloodinfused's rage) |
| Z, X | The class's first and second skill, once trained |
| T, B | Held: a short rest (once a floor), a long rest (once a layer) |
| E | Use: take, open, pull a lever, unbar a door, search a wall, step through a portal, trade, train |
| I, M | Inventory, map |
| Left click, right click | In the inventory: pick up or put down, equip or use |
| Shift + right click, or X | In the inventory: drop the item under the mouse |
| 1 to 6 | Use what is on the belt: potions, a waystone |
| Esc | Pause |
| F11 or Alt+Enter | Fullscreen, and back to a window |

To be shown on Discord, make an application in Discord's developer portal
(its name is what the profile says is being played, and its icon is the
picture), and put its id in `settings.cfg` in `%APPDATA%\Dungeon Engine`
as a line `discord_app_id = <the id>`. `cargo run -p engine --example
discord -- <the id>` tries an id without the game. The Discord row on the
pause screen turns it off and on. Nothing goes over the network from the
game: it talks to Discord's own pipe on the machine, and sends only where
the character is, their level and their class.

The code is three crates: `crates/dungeon` generates floors, `crates/engine`
holds the window, renderer, input, audio and the link to Discord, and
`crates/game` is the game itself. Classes, enemies, weapons, enchants, rarities, potions, perks, skills and traits are
each one row to a kind in a table of their own; section 6 of the spec says
where each is and what a new one takes.
