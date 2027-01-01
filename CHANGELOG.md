# Changelog

Everything that has gone into Soulink, newest first.

Each release is a heading, and under it the days its work landed on. The
figures quoted are the ones in force when that day's work landed; the spec
(`docs/SPEC.md`) holds the current ones.

## 0.9.0, pre-alpha (1 January 2027)

The twelfth release, and still a pre-alpha. It gives the dungeon more to fear
and more to gamble on: light that gives you away, three new traps, altars and
relics, new enemies and masters for the Burning Deep, a dungeon of the day, and
music.

**Save in town before you update.** Characters from 0.8.1 keep their level,
coin and gear, but new enemies have moved into the dungeon, so a floor you are
part way through nearly always begins again at its entrance, and what lay on it
is gone. That holds for one you left by waystone too. Do not take a character
back to an older version: it cannot open most of them, and takes things from
the rest.

### 1 January 2027

#### Music

- **The game has a score**, made in code like everything else. A quiet dungeon
  has low strings and a far voice. Something hunting you brings in trembling
  strings, a real fight a drum and a driving pulse, and a boss low brass and
  men's voices. It rises in a second or two and lets go slowly, so a lull is
  not the end of it. The Town has a lute, and the title the dungeon's quiet.
- **Music has a volume of its own**, under Volume in the settings. At 0% it is
  silent and every other sound is left alone.

#### Stealth

- **Light gives you away.** In the dark an ordinary enemy sees you from two
  fifths as far as before; by a torch, from as far as ever. A torch in your hand
  or a lantern at your belt lights you up wherever you go. Bosses and sub-bosses
  do not care, and nothing within a tile and a half needs to see you.
- **Wall torches can be put out** with the use key, for good.
- **L puts out the light you carry**, and lights it again.
- **Dexterity makes you harder to notice**, by sight and by ear: 2% a point over
  10, to half at the most.
- **An eye over the belt shows how well seen you are**: open, half shut or
  shut. It goes red while anything is after you.

#### Traps

- **Three new traps lie under the plates**: spikes, flame jets and gas vents.
  Each has a plate of its own to be told by, and how deep you are decides which
  you meet. The first floor has only darts and spikes.
- **Spikes stop a charge.** Lead a charging Brute over them and it stands there
  reeling, badly hurt.
- **Gas poisons whoever stands in it**, you included, and goes up all at once if
  fire reaches it. A torch is fire, on the wall or in your hand. A lantern is
  not.
- **Deaths by each trap are named**, on the death screen and the leaderboard.

#### The daily dungeon

- **A daily dungeon**, from its own plate on the characters screen. Its seed
  comes from the date (UTC), so everybody gets the same one that day, with no
  network. It is always permadeath, no coin is passed on to it or from it, and
  you may try as often as you like.
- **The leaderboard has two tabs**, Runs and Daily. Daily runs are listed by
  day, latest first, and are not among the others.

#### Sound

- **Altars sound like what they are.** Touching one is a hand on cold stone and
  low voices answering. Striking a bargain is an iron weight coming down and a
  grave toll, and a Purse pours its coin out over that.
- **A Second Grave Ring is heard saving you**: a lid shut, a breath dragged in,
  and the ground breaking open.

#### Fixed

- **The use key does nothing while the full map is open**, and the line that says
  what it would do is gone. It showed through the foot of the map, and you could
  take the stairs without meaning to.
- **What just happened is told over the full map**, "The pack is full" and the
  like, where it was hidden under it.

### 31 December 2026

#### Altars

- **Altars stand in the dungeon** from the second floor down, on not quite half
  of the floors without a boss. Look for a low red fire against a wall. Each
  offers one bargain, once: a gift at a price, with both on the card before you
  strike it. Walking away costs nothing, and what is struck is saved at once.
- **There are eight bargains.** Three last the run: health for damage, stamina
  for quicker skills, and a fifth of your health for a relic. Two last until you
  leave the floor: twice the coin while everything hurts more, and twice the
  luck while enemies notice you from further. Three are done at once: your
  weapon for one a rarity better, all your coin for an epic, and a bell that
  maps the whole floor, secrets and all, and brings everyone on it to you.
- **An altar offers nothing you could not use**, and will not bargain with
  enemies about. What is still in force shows beside the rests on the HUD, and
  on the Bonuses page.

#### Relics

- **Twelve relics**, legendary pieces with a rule of their own and a catch to go
  with it. Arrows that fly back to you, a shield that throws shots back, a crown
  that keeps the raised up longer and halves your healing, a sword that hits by
  the weight of your purse and spills it, a ring that gets you up once a floor.
- **An altar may have one for you from the third floor down**, and a layer's
  boss leaves one half of the time. You only find those you could use, and none
  twice in a run.
- **You can wear one at a time.** A relic has one enchant where a legendary has
  three. Its name has a colour of its own, and its card gives the rule in green
  and the catch in red.

#### Enemies

- **The Burning Deep has masters of its own.** The Slag Golem holds its lesser
  lair and the Cinder Drake its last, where the Brute and the Lord used to turn
  up again. The Brute and the Lord keep to the Cellars.
- **Three new enemies.** The Mimic passes for a shut chest until you come for
  what is in it, and has always swallowed something. The Mourner hangs back and
  keens, which mends and quickens the pack in front of her. The Grub goes under
  the floor and comes up at your feet.
- **Every enemy has more ways to strike**: two to four more each, out of a jab, a
  lunge, a sweep, a crush and a second blow on the heels of the first. Each is
  drawn back in a way of its own. They are harder to read, and not stronger: the
  damage over a fight is within 12% of what it was.
- **The Bloat has a new body**: a stitched, split belly lit from inside, one arm
  swollen and the other down to the bone.

#### Sound

- **Bosses and sub-bosses sound like something to be afraid of.** Their voices
  have a chest under them, a growl that grates and a tear at the top of a roar,
  and they are held for longer. The Broodmother no longer whistles, the Abbot's
  chant grinds where it used to sing, and the Guardian wakes like a tomb.
- **They have voices of their own throughout.** The Abbot drew back with a
  skeleton's rattle, the Broodmother with a bloat's gurgle, and the Troll slept
  like a bloat. The Lord and the Troll no longer share the Brute's grunt.
- **You hear them see you**: a sub-boss 3 dB over anything ordinary, where it
  was no louder than a ghoul, and a boss 5 dB over, up from 4.

#### Gear

- **Thorns is cut** to 5 to 10% of the blow a piece, from 40 to 80%, and to 20%
  in all, from 150%. One piece added a third to your damage in a mob, or far
  more, just for being hit, and beat every other line. Pieces you already have
  come down to 20%.
- **Lines nobody would have picked are worth having**: Reaver gives 12 to 20
  stamina a kill, up from 8 to 15, and Practised sharpens the blow after a skill
  by 30 to 60%. Stamina recovery goes to 10 to 16% a piece, from 4 to 8%, and
  all attributes to 2 to 4 points, from 1 to 3.
- **Cruel holds them there**: a staggered enemy reels for longer by the same
  share as the damage it adds, 15 to 30% a piece. Sub-bosses and bosses shrug
  that part off.

#### Consumables

- **Five new consumables, for every class.** A Fighter's Tonic refills your
  stamina. A Frost Flask is thrown and chills everyone within 2.5 tiles of
  where it bursts for 5 seconds. Barbed Oil makes your next 12 hits cause
  bleeding, with any weapon. A Black Candle puts a Death Mark on the enemy
  you look at. A Floor Chart maps all of the floor you could walk to, but no
  secret rooms.
- **Where to get them**: the merchant always has a tonic or three, and some of
  three of the other four, the black market has some of two of the five, and
  half of the sight elixirs you would have found are one of them instead. They
  cost 10 to 35 coin on the first floor.
- **The merchant and the black market always have a sight elixir**, up from one
  visit in two, since fewer are found.
- **Consumables stack**: up to three of the same share a cell, on the belt and
  in the pack, and a potion stacks with those of the same amount. What you pick
  up or buy joins a stack by itself, dragging moves the whole stack, and using,
  dropping or selling takes one.
- **The HUD counts the hits left** on an oiled or venomed weapon.

### 30 December 2026

#### Gear

- **Seven new enchants**, each tied to what the classes already do. Rending
  makes the staggered bleed, Brittle breaks the footing of the chilled, and
  Rimed chills whoever strikes you. Practised puts an edge on the blow after a
  skill, Bracing turns a potion into a ward, Defiant hits harder behind a ward,
  and Pack sends your raised or your deckhand at the staggered.
- **Seven old ones are modifiers now**, since they always counted and answered
  nothing: Runed (magic on hit), Sundering (impact), Ironhand (hardened hands),
  Muffled (quiet), Mending (potions), Gilded (coin) and Scholar (experience).
  Gear you already have keeps its name and its powers.
- **Two new modifiers**: mana recovery and guard. The one for poison now counts
  for bleeding too. Attack speed goes to 3 to 6% a piece, from 2 to 4%.
- **Modifiers sit in fewer places**: coin found on rings, experience on the
  head, amulets and trinkets, and stamina recovery and movement speed no longer
  on jewellery. What old pieces have of them stays.
- **Loot looks at your character, not only your class**: your trait, race, the
  Apprentice's weapon and what you have trained. A line that could never do
  anything for you is no longer made.

### 29 December 2026

- **Seven of the eight class emblems are redrawn**, all but the Barbarian's, and
  their pictures on Discord with them. The Monk's fist stands in a ring of prayer
  beads, the Apprentice's sword lies over a tome, the Necromancer has a proper
  cowl, the Mage's eye a crystal in it, and the Rogue's dagger goes through a
  thief's mask. The Ranger's bow and the Swashbuckler's skull are better made.
- **The campfire and the moon of the two rests** are carved and lit like every
  other mark. They were the last pixel pictures on the HUD.
- **The inventory's figure is made anew**, from the bones out: a wayfarer in a
  blue cowl and cloak with leather gloves, belt and boots, carved and lit like
  the emblems, where there was a flat blue shape.
- **Discord picks up a redrawn class picture**, where it used to go on showing
  the old copy it had kept.
- **Starting the game no longer makes the whole PC stutter**, sound and all. It
  still uses every core to paint its textures and make its sounds, but gives way
  to other programs until its window is up. It starts as fast as before.

## 0.8.1, pre-alpha (29 December 2026)

The eleventh release, and still a pre-alpha. It is a small one: those who
fight for you fight better, and Discord shows the picture of your class.

### 28 December 2026

#### Those who fight for you

- **Allies stay on whoever they strike at**: the raised and a Captain's
  deckhand turn with their target and step after it till the blow lands, where
  they used to stand still and swing at where it had been. A blow with nobody
  left to take it is not struck. In a bench of 984 fights they land 97% of
  their blows, up from 83%, and 40% more of them.
- **They run to a fight and keep up with you**, whatever they were in life, and
  go round chests, corners and you. They come to a fight you can see even if
  they cannot.
- **Putrid Magic goes by Wisdom too**: each point makes a kill half a percent
  likelier to rise. A new Necromancer's rise 47% of the time, up from 40%.
- **Intelligence keeps the raised up longer**, half a second a point: 17.5
  seconds for a new Necromancer, up from 10.
- The character sheet says how many of your kills rise, and what Wisdom and
  Intelligence do for the raised.

#### Discord

- **Discord shows your class's picture** while you play, and the game's own
  icon while you are at the menus.

## 0.8.0, pre-alpha (28 December 2026)

The tenth release, and still a pre-alpha. It is about who your character is and
what is left of them: a name and one of six races, a leaderboard of the runs
that death has ended, blood that stays where it falls, and every sigil in the
game carved anew.

### 28 December 2026

#### A name and a race

- **You name your own character**, up to 16 letters, or draw a name at random.
  A new character begins on a screen of its own for this, before the class.
- **There are six races, and any of them may be any class.** Each has its own
  attributes, a gift, what the gift costs, and one way the dungeon or the town
  treats it differently:
  - **Human**: a ward when brought low, 10% more experience, a trainer 10%
    cheaper.
  - **Elf**: noticed from nearer and 25% harder on the unaware, and sees secret
    doors from beside them. 8% less health.
  - **Skeleton**: gets up from a killing blow once every 3 minutes, mends by
    killing, and is noticed from half as far by the dead. Potions heal half.
  - **Gnome**: skills are ready sooner, using one quickens you, and trap plates
    do not feel you. 12 less stamina.
  - **Goblin**: 20% more damage from behind and 25% more coin. Every keeper asks
    15% more.
  - **Orc**: brought low, staggers everyone close and is quicker for 6 seconds.
    Skills take 10% longer and enemies notice you from further.
- **You see from your race's own height and cry out in its voice.** A Gnome
  looks up at nearly everything, and a Skeleton rattles.
- **The characters you already have are Human**, and so gain the ward, the
  experience and the cheaper trainer.
- After a death both screens come up filled in as the fallen was.
- **Discord shows your race and trait too**, as in "Lv. 12 Captain Skeleton
  Swashbuckler", and the floor as "Layer 2: Floor 3/5".
- An older version opens a character of another race as a Human, for good.

#### A leaderboard

- **Your past runs are kept, and listed best first.** Leaderboard on the
  characters screen puts them up: the deepest floor, then the level, then the
  net worth, then the latest.
- Each says who the character was, how far they got, how many they slew, what
  they were worth (the purse and everything worn and carried), how long they
  were played, when it ended and what dealt the last blow.
- Over the list are the bests of them all: how many runs, the deepest, the
  richest, the most slain and the longest.
- **It never leaves your computer.** Each run is a small `.run` file in the
  `saves` folder. Delete the file and the run is off the list.
- **Only characters with permadeath count.** One made without it is never on
  the leaderboard, and neither is one you delete.
- Runs that ended before this version are not on it, and for the characters you
  already have the time played counts from now on.

#### Every sigil redrawn

- **All 137 sigils are new**: every skill, perk, passive, trait and race. They
  were small pixel pictures with their corners rounded off. Now each is carved
  in worn steel, brass, bone, hide and stone, and lit by the same fire as the
  pictures of items.
- **The eight class emblems and the star, heart, drop and coins** are redrawn to
  match.
- **The game's own icon is new as well**: the same torch in its brass frame, in
  the title bar, on the taskbar and on the program file.
- **The race list shows every race in its colours**, dimmed until it is picked,
  as the class list does. They were grey shapes.

#### Blood that stays

- **Blood stains the floor and the walls**, and runs down flat stone. It stays
  until you leave the floor, where it used to be gone in 8 seconds. Only past
  900 marks do the oldest go.
- **The slain lie in a pool** as big as they were, and a bleeding enemy leaves a
  trail. Your own blood stains too.
- A blow draws more than twice the blood it did, and a kill more still.
- Bloats and spiders leave olive ichor. Bone, stone, wisps and char leave
  nothing.
- Stains are not saved, and are gone when you come back to a floor.

#### A map to walk by

- **M lays a see-through map down the right of the view**, in place of the
  minimap, and it stays from floor to floor. A second M opens the full map and a
  third puts it away; Escape closes either.
- M opens the full map straight from the inventory and the character screen.

#### Inventory and character

- **Inventory, Stats, Perks and Bonuses have a tab each**, gone between with the
  Tab key or a click. I opens the inventory, and C the last of the other three.
- Perks are grouped by what you have, what you can train now, what comes later
  and what is closed to you.
- On those pages a click chooses, and the mouse passing over only previews.
- **Dragging works as it should**: an item goes down where you let go of the
  button, or back where it was if it does not fit. It used to stay in hand until
  another click.
- Escape with an item in hand puts it back first, and closes the screen on the
  next press.

#### The screens before the game

- **The class screen is a list and one big page**, with attributes as bars and
  what every skill costs, how long it takes to come back and what it does.
- Up and Down now pick the class and Left and Right the trait, the other way
  round from before. Only Begin, Enter or E starts a run: a second click on a
  class no longer does.
- **Settings can be opened from the characters screen**, the mouse wheel scrolls
  the list, and New character, Settings and Quit take one click.
- The game's version is on the characters, class and pause screens.
- A click leaves the death screen, after a second.

#### Fixed

- The view no longer shakes when you walk into an enemy, a chest, a barrel or
  anything else that stands in the way.
- The inventory's close button closes it.
- A double click on a character's X no longer deletes the character: the second
  click has to come half a second later.
- The characters screen opens on the character last played.
- The pause screen opens on Resume, not on whatever row lies under the mouse,
  and no longer says a run is saved when permadeath has ended it.
- The mouse wheel scrolls the trainer's list.

## 0.7.0, pre-alpha (28 December 2026)

The ninth release, and still a pre-alpha. It is about what your character does
and what your coin buys: every class passive now has a rule of its own, there
are 64 more to pick from past level 9, and the shops get better the deeper you
go and sell back what you sold them.

### 28 December 2026

#### Passives that do something

- **Every class passive has a rule of its own** on top of the number it always
  gave: a Barbarian's heavy blows leave wounds, a Mage's bolts chill, a Rogue's
  full dose of poison slows. A character who has them trained has the rules at
  once, for nothing.
- **Levels 11, 14, 17 and 20 bring a pick**: two passives side by side, of which
  a character learns one and the other is closed for the run. The trainer asks
  first. 64 in all, for 4,000, 6,500, 10,000 and 15,000 coin.
- **They work together through a few shared states**: an edge on the next blow,
  a moment of speed, a ward over the health bar, and enemies that bleed or are
  chilled, beside the staggered, unaware, poisoned and marked there already
  were. So a passive, a skill and an enchant can find each other.
- Nothing a passive does sets off another. A passive's sigil lights beside the
  skills as it works, and the character screen says what one still needs before
  it can work.
- Bleeding enemies are tinted red and chilled ones blue, passives have sounds of
  their own, and a bar shows an edge, a moment of speed or a ward while it
  lasts.
- With Bulwark or Unmoved a block costs a third of your stamina at most, where a
  blow deep down broke any guard.
- A save with one of the new passives cannot be read by an older version.

#### Enchants

- **Contagion** hands on bleeding too, and is found by a Barbarian and a
  Swashbuckler as well.
- **Daggers can carry Ambush**, for a blow out of a Shadowstep or smoke. The
  Swashbuckler, who has neither, seldom sees it.
- A Nova's kills count as magic for Powersurge.

#### Shops

- **What you sell can be bought back** for what you were paid, until you leave
  town, in coin only. Every keeper has a Buyback tab beside what is for sale;
  the Tab key or a click goes between them.
- **Stalls get bigger and better with depth**: the merchant, who had 8 pieces of
  gear, has 12 to begin with and 20 by the fifth layer, and the jeweller, who
  had 6, has 9 and then 15, with epics and legendaries among them.
- The black market grows with them, from 10 pieces to 12 and then 20. Its
  unidentified pieces get better odds the deeper you are, and cost what those
  odds are worth.
- The mouse wheel scrolls the goods.

#### Easier on the ears

- **Cave dirt no longer grates underfoot.** Its loose stones rang high and
  bright at every step; now it is a boot on packed earth, with a dull crunch.

## 0.6.0, pre-alpha (27 December 2026)

The eighth release, and still a pre-alpha. It is about gear: uncommon finds and
better now carry modifiers to build a character around, and there are three new
enchants. The flintlock's shot is a proper blast of fire and smoke.

### 27 December 2026

#### Gear carries modifiers

- **Uncommon gear and better now rolls modifiers**: melee, ranged or spell
  damage, attack and casting speed, magic damage on hit, all attributes,
  health, mana, stamina recovery, pace, skill cooldown, companion damage and
  poison. One to a piece, two on a legendary, each in place of one of the
  attribute bonuses it used to roll.
- **Skills, companions and poison can be built for**: gear can make skills
  ready sooner, a raised skeleton or a deckhand hit harder and a Rogue's
  poison bite deeper. The last two are only found by those who can use them.
- **The same modifier on several pieces adds up**, most of them to a cap, and
  multiplies with perks and traits. A random kit deals about what it did, with
  up to a tenth less health deep down; one hunted for deals some 10 to 25%
  more than that.
- The item card, the comparison with what is worn and the character screen all
  tell of them. Gear in an old save is as it was.
- [docs/DESIGN.md](docs/DESIGN.md) is new: the rules for how the game's systems
  link.

#### Three new enchants

- **Contagion** (melee weapons, staves, wands and foci, for a Rogue or a
  Necromancer): an enemy that dies poisoned or Death Marked hands 40 to 70% of
  it on to the nearest one within 3 tiles.
- **Feint** (cloaks, legs and feet): dodging through a blow throws whoever
  swung it off balance, 30 to 50% as much as a parry would. Now those who
  cannot parry, a Ranger or a Mage, have an answer to a blow too.
- **Resolve** (shields, shoulders and chests): a blocked blow takes 3 to 6% of
  its wait off every skill, once a second at most, and not while Iron Body or
  Second Nature is up.

#### The flintlock goes off like one

- **The Swashbuckler's pistol (Parrrley) is a blast**: a torn star of fire off
  the muzzle, a flame up out of the pan, burning grains down the hall, a cloud
  of powder smoke that rolls aside, a harder kick and a light that fills the
  room.
- **It is the loudest thing in the game**: a crack, then a low boom that rolls
  off down the halls.
- **The bullet bites**: chips, sparks and dust off a wall, and sparks off
  whoever it hits.

## 0.5.2, pre-alpha (27 December 2026)

The seventh release, and still a pre-alpha. It is all about sound: blows land
harder, creatures and the ground are heard, and the menus and chests no longer
pop. How the game plays has not changed.

### 27 December 2026

#### The whole game sounds heavier

- **Every weapon bites in its own way.** A sword, an axe, a mace, a dagger and
  a fist each have a sound of their own over the flesh, bone or armour they
  strike. A chain climbs in pitch with each blow, and its finisher and a heavy
  land lower and fuller.
- **A killing blow is heard**, bigger for an elite and biggest for a boss, and
  a heavy creaks as it is drawn back.
- **Creatures cry out in pain**, each kind in its own voice, and their feet
  are heard: bones, claws, boots and a giant's tread, so what is behind you
  can be heard coming. A body falls when it dies.
- **Your own footsteps follow the ground**: stone, boards, cave grit, burnt
  rock and the town's cobbles. Plate, mail and leather shift as you walk, and
  more in a dodge.
- **Your heart is heard below 30% health**, faster the nearer you are to
  death.
- **Rare, epic and legendary finds land with a sound of their own**, each
  longer and deeper than the last. You will know a legendary.
- **Things sound like what they are made of** when picked up, put on, dropped
  or traded, and the pack and the menus answer the hand.
- **Arrows, blocks, parries, spells, doors, gates, levers, smashed barrels and
  urns, potions, chests and a new level** are all reworked: a sharper crack,
  more body and more weight.
- The dungeon's own noise dips a little under a loud blow.

#### No more pops and hiss

- **Menus no longer pop.** Choosing something is a small iron latch dropping
  home on old oak, and nothing on a screen echoes as if it were in a dungeon.
- **Chests, doors, drinks, coins and packs sound solid**: wood, iron and hide
  with weight in them, where some went off like a cork.
- **Cloth, leather, mail and stone rub and catch** where they used to hiss.

## 0.5.1, pre-alpha (27 December 2026)

The sixth release, and still a pre-alpha. It makes word of a newer version
hard to miss, and shows how far the download has come. Nothing else in the
game has changed.

### 27 December 2026

#### A newer version is hard to miss

- **A card in the middle of the screen says when a newer version is out**, on
  the screens before a run, where it was one small line at the foot. Install
  (U) gets it and Later (Escape) puts the card away until the next start; the
  line stays, and U still gets the update. Enter does nothing on the card and
  its first half second takes no key or click, so nothing is installed by
  accident.
- **A bar on the card fills as the update downloads**, with the percentage.
  Hide (Escape) puts the card away and the download goes on: the line at the
  foot gives the percentage too, and the card comes back only if the download
  fails.
- Whoever updates from 0.5.0 still sees 0.5.0's small line for this update,
  and the card from the next one on.

## 0.5.0, pre-alpha (27 December 2026)

The fifth release, and still a pre-alpha. The game has a name of its own,
says when a newer version is out and can put it in place itself, and keeps its
settings and saves beside it. A save made by 0.4.0 is brought over the first
time it starts, with the character, gear and coin as they were.

### 27 December 2026

#### Updates from inside the game

- **The game says when a newer version is out**, on the screens before a run,
  and U fetches it, puts it in place and starts it. Nothing is installed
  unasked. Your saves and settings are left alone.
- **An update must be signed.** The game carries the public half of a key and
  refuses anything the secret half did not sign, and an old version passed
  off as a new one.
- **It asks GitHub once, as it starts**, and sends nothing about you. "Check
  for updates" on the pause screen turns it off. It is the first thing the
  game has ever done over the network.
- 0.4.0 and older cannot do this, so this version has to be got by hand. It
  brings your characters over by itself.

#### A name of its own

- **The game is called Soulink.** "Dungeon Engine" was a working name. The
  program is now `Soulink.exe`, where it was `DungeonEngine.exe`.
- **The program has its icon**, the burning torch, in Explorer and on
  shortcuts. Only the game's window had it before.
- **Your settings and saves are kept beside the game**, in `settings.cfg`
  and a `saves` folder, where they were in `%APPDATA%\Dungeon Engine`. The
  first time the game starts it copies them from there. The old ones are left
  as they were for 0.4.0 and older, and what you do in one version no longer
  shows in the other.
- **Put the game somewhere you may write**, not in Program Files, or it has
  nowhere to save. When you unpack a later version in a folder of its own,
  copy `settings.cfg` and the `saves` folder across to it.

## 0.4.0, pre-alpha (27 December 2026)

The fourth release, and still a pre-alpha. The game pauses when you leave
its window and fits a small one, the merchant sells waystones, the deeper
bosses pay as bosses do, Discord shows what you are playing, and much has
been made sturdier, saves above all. A save made by 0.3.0 is carried on in
it with the character, gear and coin as they were, on the floor it was left
on; a very few of those floors begin again from their entrance.

### 27 December 2026

#### Pausing, small windows and two copies

- **The game pauses by itself** when you switch to another window or
  minimise it, and waits for you to resume. The click that brings its window
  back no longer presses whatever is under it.
- **Everything fits a small window.** Under 1280 x 720 the inventory and
  character screens are shrunk to fit, where their edges used to be cut off.
  So are the HUD, the map, the town's screens, the class screen, the list of
  characters, and the death and pause screens, wherever their parts would be
  cut off or run into each other.
- **A character is played in one copy of the game at a time.** Another copy
  says who is being played, and will not carry them on or delete them. The
  last copy to save used to win, which could undo a death. 0.3.0 does not
  check, so do not have one character open in both versions.
- **Coin a dead character passed on** is collected once, and all of it,
  however many copies are open.
- **Discord shows what you are playing** without any setting up: your class
  and level, where you are and for how long, whenever Discord is running.
  It is on to begin with, and the pause screen turns it off. The game now
  has an application id built in; a `discord_app_id` in `settings.cfg` is
  still used in its place.

#### Hardening

- **Saves.** A character who dies for good stays dead even if another
  program had their save open at that moment. Saves and settings are on the
  disk before they replace the last, so a power cut should not leave an
  empty one. A damaged save can no longer strand a character outside the
  dungeon, hold a two-handed weapon and an off-hand piece at once, or turn
  attributes negative.
- **The fight.** Enemies find their way round portals and come free of props
  they were stuck on, and one that charges no longer ends up in the wall.
  A big enemy can no longer shove you through the wall at the corner of a
  room, and being pressed in behind a chest no longer traps you. Packs no
  longer start on the spot a lever is pulled from.
- **Between floors.** Fire and flashes of light stay on the floor they were
  on.
- **Levels** make an Apprentice's own weapon and a Swashbuckler's blades
  better at once, where the fight used to wait until some gear changed.
- **A first click only selects**, in the shops and at the trainer. It could
  buy, sell or train whatever was already selected.
- **Sound** comes back after the output is unplugged or switched, and starts
  when a device appears after the game has.
- **The graphics card.** The game opens it again if its driver crashes or is
  updated. If it cannot go on, the run is saved first.
- **If the game has to stop**, a message box says why.
- **The window** opens whole on a display with scaling, and holds the cursor
  when it is moved to another monitor. Keys held while switching to the
  game are no longer taken as pressed.
- **Discord** is asked again after a refusal that may pass.
- **`--pos`** off the floor is an error.
- **Saves** keep their format and version, and 0.3.0 can open one from this
  version. A saved floor where one of a pack stood at a lever is nearly
  always as it was left. A few start afresh, once, and say that they have
  shifted: what lay there is gone, the slain stand again and the chests are
  shut. The character, gear and coin are as they were.

#### Saves that tell you

- **A save the game cannot read is listed**, last of all under "Cannot be
  read", greyed, with its name and why. It used to be left off the list
  without a word, as if the character were gone. The file is left alone, so
  a version of the game that can read it still will; it can be deleted from
  the list as any other can.
- **An enemy never comes back as one of another kind.** A save now says what
  each enemy left on the floor is. If a later version of the game would
  stand others there, the floor starts afresh and says that it has shifted,
  where some used to be swapped without a word.
- **A character who fell** on a floor that has since shifted is told so when
  they wake in town.
- **Saves** keep their format and version. One from before says nothing of
  kinds and is taken as it always was, and 0.3.0 reads a new one, passing
  over what it does not know.

#### What the deeper bosses leave

- **Every boss and sub-boss pays as one.** The Bone Abbot and the Cave Troll
  leave four to six items, the first a piece of gear of rare or better, as
  the Lord does; the Tomb Guardian and the Broodmother leave at least two,
  the first of uncommon or better, as the Brute does. The four of them had
  been paying what an ordinary enemy does, and about half of the Tomb
  Guardians and Broodmothers left nothing at all.
- **The second and third layers are worth more for it**, by about seven
  pieces of gear each. The Lord, the Brute and everything else leave what
  they did.
- **Saves** keep their format and version. One of the four still standing
  on a saved floor pays the new way when it falls.

### 25 December 2026

#### Waystones for sale

- **The merchant sells waystones**, one to three on every visit to town,
  whether before a layer or by waystone. They are made for the first floor
  of the layer, as the rest of the stall is, and asked at their worth: 60
  coin on the first floor, 20% more for every floor of their level.
- **Never more than three on the stall.** The merchant still buys yours for
  an eighth of its worth, 7 on the first floor. It joins the stall if fewer
  than three are there; otherwise it is paid for just the same but not put
  out, and cannot be bought back.
- **Nobody else sells them.** The jeweller has none and neither has the
  black market, so a Thief still only finds them. They turn up in the
  dungeon as often as they did, and the rest of the merchant's goods are
  what they were.
- **Saves** keep their format and version. One made in town by 0.3.0 has
  the stall as it was, less any waystones past three, and the merchant's
  first new ones come with the next visit.

## 0.3.0, pre-alpha (25 December 2026)

The third release, and still a pre-alpha. C opens a screen of the
character's numbers and what each is made of, floors have shorter ways
round, levers, vaults and dart traps, secret rooms are hidden better,
permadeath can be turned off, imps blink, and the window opens with the
game on it. A save made by 0.2.0 is carried on in it with the character,
gear and coin as they were; a floor saved part way through begins again
from its entrance. A character made with permadeath off should not be
opened in 0.2.0, which does not know of the switch and would have death be
the end of them.

### 25 December 2026

#### The character screen

- **C opens a screen of your numbers.** Twenty of them, under five headings:
  the six attributes; health, mana and stamina and what of each comes back a
  second; damage, attack time and skill wait; armour, guard and pace;
  experience and coin. It opens in the dungeon and in town, and the dungeon
  stands still under it. C or Escape closes it, and I and C go straight from
  the inventory to it and back. Attribute points are still spent in the
  inventory.
- **Every number is taken apart.** Choose one and it says what it is made up
  of, in the order it is counted, and where each part is from: the class,
  points spent, each piece of gear, an attribute, a perk, the passive, the
  trait, an enchant or a rest. A Barbarian with 14 Vitality and Thick Hide has
  219 health: 50 that everyone has, 140 for the Vitality, and 15% more for the
  perk. What counts only some of the time, such as an enchant against the
  staggered, says so and is left out of the total.
- **And says what it works on**: damage as a light blow, the chain's third
  and a heavy one deal it, skill wait in seconds for each skill you have,
  armour against a ghoul, a skeleton and the heaviest blow of the floor's
  kind, pace as walking and running speed.
- **Every bonus is listed**, with a picture and where it comes from: a rest's
  buff and the time it has left, the trait, the passive, perks and skills,
  each piece worn, and each enchant at its total. Choose one and it says what
  it gives and what you would be without it: "219, 190 without".
- **One that does nothing for you says so.** It is dimmed and marked "Idle",
  with the reason: "Needs a staff or a wand in hand", or bare hands, or a
  skill that costs more than you have when full.
- **What goes together lights up.** A number lights the bonuses that are part
  of it, and a bonus the numbers it moves.
- **It cannot disagree with the fight.** The figures are asked of the code the
  fight itself uses, and tests hold the parts of each to it for every class
  and trait.
- **The mouse wheel works**, for the first time and on this screen only so
  far: it scrolls the bonuses, three rows a notch, and a touchpad does the
  same. The arrows or WASD and pointing with the mouse choose.
- **`--character`** pictures the screen with `--screenshot`.

#### Shortcuts, levers and vaults

- **Less walking back.** Floors now have shorter ways round, dug straight
  through the rock between places a long walk apart. Seeing the whole of a
  first floor and leaving it takes 508 steps where it takes 620 with them
  walled up, 18% less; on the other depths measured, down to the twelfth,
  they save 12 to 17%. A floor has one or two of them on average.
- **Each is shut until it is opened from beyond.** Some are doors barred on
  the far side: the use key takes the bar off from there, and from the near
  side says "Barred from the other side". The rest are iron-bound gates,
  with the lever that opens one a few steps from its far side.
- **Levers are pulled with the use key.** The arm comes down and the gate
  grinds open wherever it is: it is heard from the way it lies, the game
  says "A gate grinds open", and the gate is put on the map. A door once
  opened stays open.
- **Vaults.** A side room with one way in may be shut behind a gate, with one
  of the floor's chests in it and nothing that fights. Its lever is on a wall
  4 to 16 steps from the gate. There is at most one on a floor down to the
  fourth, and at most two from the fifth.
- **Nothing shut is ever between the player and the stairs**, and no lever is
  behind its own gate. Shut doors stop bodies, eyes and shots, and enemies
  never open one.
- **On the map**, a shut door is rust red and a lever a small mark against
  its wall, dimmer once it is pulled.

#### Dart traps

- **A plate in the floor and a slit in the wall.** Step on the plate and it
  clicks and sinks, and about a third of a second later three darts come out
  of the slit, one after another, over where you stand. Each does two thirds
  of a skeleton archer's arrow on the same floor (11.9 on the first), and can
  be dodged, blocked or parried as an arrow is.
- **They can be seen by a careful eye, and walked round.** The plate is one
  whole slab, a little proud of the broken paving. In a passage it always
  leaves a lane along one wall. It is armed again once nobody has been on it
  for 4 seconds.
- **They hurt everyone.** The darts strike whoever is first in their way, and
  what they kill counts as yours. Enemies know the plates and go round one
  where the way round is not much longer; where there is no other way they
  walk over it and take the darts. Charging or shoved, they do not look where
  they step.
- **A trap you have sprung, or seen go off, is marked on the map** with a
  small red cross.
- **Few on the first floor, more further down**: two at most on the first,
  four on average on the third and about seven on the twelfth. There are none
  in the room you arrive in, in a boss's or a sub-boss's room or in a vault.
- **Heard**: nine new sounds, for a lever, a gate, a bar coming off, a door
  that will not open, a plate going down and coming up, and a dart loosed,
  striking a body and spent on stone. `--sounds` writes them and a
  `hazards.wav`; nobody has listened to them yet.

#### Secret rooms that hide

- **No more dead ends that give them away.** Nearly every secret door was at
  the end of a passage that led nowhere, and no other passage did, so the map
  pointed to each one. Now the hidden door is in the wall of an ordinary room
  or the side of a passage that runs on past it, whatever leads from it to
  the room is hidden behind it, and no passage on any floor is a dead end.
- **The tell is the same as it was**: the stones of a hidden door are a touch
  darker than the wall round them. Nothing is ever stood in front of one.

#### Saves from before this, and the command line

- **Every floor is laid out differently from before.** A character saved in
  the middle of a floor, or in town on a visit from one by waystone, comes
  back to that floor at its entrance, with the floor begun afresh and the
  words "The floor has shifted since you were here". It happens once; the
  character, gear and coin are as they were. What lay on that floor is
  gone, and a boss beaten there stands again.
- **Saves keep** which gates and barred doors are open and which traps are
  known. Every trap comes back armed.
- **`--open-doors`** starts with every gate and barred door open, and
  **`--spring`** springs the nearest trap for a `--screenshot`. `--map` prints
  gates, barred doors, levers, plates and slits (`G`, `=`, `L`, `^`, `*`), and
  a bookshelf as `H`, since `=` is now a barred door.

#### Permadeath can be turned off

- **A switch on the class screen.** At the left of the heading, on to
  begin with: P or a click turns it off, and the words beside it say what
  that means. The character is made as it stands and keeps it for good;
  the switch stays as it was set for the next one made, until the game is
  closed.
- **Death is then not the end.** The death screen says "You fell" and the
  coin lost, and Enter wakes the character in the town with health, mana
  and stamina full and everything they carried. All their coin is gone,
  and none of it passes on.
- **The town's portal leads back.** To the floor they fell on, kept as a
  waystone's visit keeps it, at the nearest ground they had seen that
  nothing still up is within 5 tiles of or could see them on. They step
  out of a portal that shuts behind them, facing back the way they fell.
- **The fight is over when they get there.** Whoever was after them waits
  where it stood, as hurt as it was, and has forgotten them; a boss is
  back where it waits and whole; nothing is left in the air or burning.
- **It cannot be taken back.** Their save is kept, and written at the
  moment of death as that of one who has fallen with an empty purse, so a
  game shut on the death screen opens with them in the town all the same.
  The characters screen says "No permadeath" after their name.
- A character with permadeath dies as before, and every save from before
  is of one. On the command line `--no-permadeath` begins a run without
  it, and `--dead` pictures the death screen.

#### Imps blink

Rumpos's idea: imps can teleport, and be a pest about it.

- **An imp run down is gone.** When the player, or one of theirs, comes
  within 1.8 tiles of an imp, it gathers itself for a quarter of a second
  and vanishes, and is out again that instant 3.5 to 6 tiles off, in
  sight, behind the player's back wherever there is room there, with its
  next gob of fire no more than half a second away.
- **And so is one shot at.** An arrow, a bolt or a bullet 0.3 s from
  reaching it sends it off the same way, sooner than the quarter second
  if it must (0.12 s at the least), and the shot flies on through where
  it stood. It never comes out in that shot's way. Only one loosed from
  close by gets there first: inside about 3 tiles with a bow, 2 to 2.5
  with a staff or a wand, 4 with a flintlock.
- **It cannot do it twice running.** It waits 6 s before it can blink
  again, so the first rush or the first arrow is the bait and the second
  is the kill. A blow that staggers it while it gathers itself stops it,
  and one with nowhere to come out (a closet, a dead end) stays and claws.
- **Seen and heard.** It balls up small with its cracks flaring and embers
  drawn in to it; leaves soot, smoke and a few falling embers where it
  stood; and springs out of nothing in a flash of orange and a burst of
  cinders, on one foot with its arms flung up, laughing. Three sounds of
  its own: a sucked-in snicker as it gathers, a dull pop where it went,
  and a crack and a sung jeer where it comes out, which is how it is
  found. `--sounds` writes them and a `blinks.wav`; nobody has listened
  to them yet. `--pose blink-up` and `--pose blink` show the two poses.

#### The window opens with the game on it

- **No white window first.** The game's window used to open empty, which
  on Windows is white, and stand so for the three or four seconds the
  textures and models took; a game left in fullscreen showed that white
  as a window and only then filled the screen. The window is now kept
  hidden until its first frame is drawn, so the first thing seen is the
  game, already at its full size. Nothing shows while it loads.
- **It still comes to the front.** As it is shown it takes the keyboard,
  and the cursor is taken at the middle of the window when the game opens
  straight into play; on a menu the cursor is left free, as before.

## 0.2.0, pre-alpha (25 December 2026)

The second release, and still a pre-alpha. Every class now has its two
skills, there is resting, short once a floor and long once a layer, four
new enemies are met, a sub-boss starts alone and a boss keeps to its
room, magic shows on the weapon that carries it, and the game goes
fullscreen. A save made by 0.1.0 is carried on in it with the character,
gear and coin as they were; a floor saved part way through may be met with
other enemies on it, or begun again from its entrance.

### 24 December 2026

#### Skills for the five later classes

Every class now has two skills on Z and X, learned from the trainer at
levels 3 and 7 for 300 and 1,700 coin, as the Barbarian's, the Ranger's and
the Mage's are.

- **Monk: Palm Strike and Iron Body.** Palm Strike (22 stamina, 7 s) is one
  blow at the enemy in front, with a weapon or bare hands, that breaks an
  ordinary enemy's footing and drives it 2 tiles back; a wall or another
  enemy in the way and it is slammed for the blow's damage again. Iron Body
  (25 stamina, 20 s) halves every blow taken for 4 s behind a guard that
  cannot break, and what was kept off, up to three times the weapon's
  damage, goes out in the Monk's next blow to land.
- **Apprentice: Master Stroke and Second Nature**, both only with the one
  kind of weapon it has made its own. Master Stroke (15 stamina, 8 s) is
  that weapon's hardest stroke at once: a heavy charged in full with steel,
  or one arrow or bolt landing twice as hard. Second Nature (20 stamina,
  22 s) makes that weapon's attacks free for 8 s, and each that lands
  hurries the Master Stroke, which comes round three times in it.
- **Necromancer: Death Mark and Unbind.** Death Mark (16 mana, 12 s) marks
  the enemy looked at within 9 tiles for 8 s: every blow on it deals 20%
  more, the raised go for it first, and if it falls marked it rises for
  certain. Unbind (22 mana, 16 s) bursts every one of the raised where it
  stands, each for a second and a half of the weapon's work on all within
  1.8 tiles, and what the bursts slay may rise in its turn.
- **Swashbuckler: Lunge and En Garde.** Lunge (18 stamina, 6 s) is a dash of
  up to 3 tiles behind the point and a thrust at one and a half times the
  weapon's damage; with a sword or a dagger the chain carries on from it.
  En Garde (15 stamina, 12 s) holds the blade up for a second: whatever
  comes from the front is parried whenever it comes, and a blow from near
  at hand is answered with a thrust at twice the weapon's damage, the chain
  left at its finisher.
- **Rogue: Shadowstep and Coup de Grace.** Shadowstep (18 stamina, 9 s) puts
  the Rogue down at the back of the enemy looked at within 3.5 tiles, who
  loses them for a second, and their next blow leaves two doses of poison
  for one. Coup de Grace (20 stamina, 14 s) is a stab that takes at once
  all the poison in an enemy had still to take and half as much again.
- **No one to do it to.** A Death Mark or a Shadowstep with nobody looked
  at, and an Unbind with none of the raised standing, is refused with
  nothing spent: "No one for Death Mark".
- **The Apprentice's card** on the class screen has room for its six
  things to learn with the row of weapons under them.
- **Seen**: each skill has its own sigil and its own move of the hand,
  and in the world a brand of deep green hangs over the one marked for
  death, the raised burst in green out to the edge of their reach, a slam
  throws a ring of dust, a Shadowstep leaves dark scraps at either end and
  a Coup de Grace brings the poison out in a gout.
- **On the HUD**, while what a skill left is still running, its well stays
  lit with a word and the time left over it and a bar running out under
  it: IRON and then FORCE, FREE, UNSEEN, GUARD.
- **Heard**: twenty-six new sounds, the ten skills' own from their first
  breath to what they leave behind. Nobody has listened to them yet.

#### Resting

- **A short rest, once on each floor.** Hold T for 0.8 s where it is quiet.
  It gives back half of maximum health and of maximum mana and all of
  stamina, and leaves the character **Rested**: every attribute 10% higher
  for 5 minutes.
- **A long rest, once in each layer.** Hold B. It gives back all of health,
  mana and stamina, and leaves the character **Well Rested**: every
  attribute 20% higher for 10 minutes.
- **The dungeon stands still for a rest**, 2.4 s for a short one and 4 s for
  a long, while the eyes close and the view sinks.
- **On the HUD**, two small wells in the bottom right corner, a low fire
  under T and a moon under B, show which rests are still to be had and go
  dark once spent; a bar fills while a key is held; and the buff that
  counts stands over them with its time left. The character screen names
  the buff and shows what it adds to each attribute.
- **Heard**: settling down to each rest, getting up from it, and a buff
  wearing off, six new sounds, all the player's own.
- **Not with enemies about.** There is no resting while anything on the
  floor has noticed the player, nor with an enemy in plain view within 7
  tiles, nor in town, where there is no need. A rest refused is not spent.
- **The two buffs do not add up.** The stronger counts while it lasts, and
  the weaker after it if it still has time to run. Their time runs only in
  play in the dungeon: not in town, nor on the pause and inventory screens.
  They carry down the stairs, and through town.
- **Saves** keep the rests taken and the time each buff has left, and the
  game is saved on getting up from a rest. Saves from before are read as
  they were, with no rest taken.
- **`--rested <short|long>`** starts a character just up from that rest, and
  **`--resting <short|long>`** holds its key down before a `--screenshot`,
  to picture the key part held or the rest under way.

### 23 December 2026

#### Four new enemies, each with a way of fighting of its own

- **Four more ordinary enemies**, eight in all where there were four. Each
  is met on every layer and is most at home in one, and each asks
  something of the player that none of the others does.
- **The Wight** (the Crypt's): a dead man-at-arms behind a tall shield.
  While the shield is up, a blow, an arrow or a bolt at his front mostly
  glances off (15% gets through) and wears his footing instead. Break the
  guard and he reels wide open for 1.1 s; or get behind him; or strike as
  he strikes, when the shield swings aside for his one slow cut.
- **Spiders** (the Caves'): the size of a dog, two or three together. They
  will not stand and trade blows. They circle 2.2 tiles off, facing the
  player, and every few seconds one darts in, bites and springs back out
  of reach whether the bite landed or not. They are struck as they come
  in, or run down in the moment they are spent.
- **The Imp** (the Burning Deep's): small, quick to back away, and never
  close by choice. It lobs fire over whatever stands between: the gob
  comes down under a second later where the player stood, bursts, and
  leaves that floor burning for 4 s. The fire burns the pack as it does
  the player, and never an imp. Run down, it does not last.
- **The Gaoler** (the Cellars'): a heavy turnkey with a cleaver, and a hook
  on a chain for a player who stands off. The hook is dodged, blocked or
  parried as a blow is; if it bites he hauls them across the floor to his
  feet and into his cut. A dodge tears free. A hook that catches nothing
  leaves him dragging the chain back in for a second and a half.
- **Who lives where** has moved over to make room: the new kinds take
  between 22 and 29 of every 100 places for an ordinary enemy on a layer,
  from the old four in proportion (the spec has the table).
- **Saves** are read as before. A game saved part way through a floor may
  find some of that floor's enemies changed for one of the new kinds, or
  a pack a different size, when it is loaded. Fire on the floor, a gob in
  the air and a hook that is out are not kept: a game resumes without
  them.
- **`--meet` and `--wait`** picture a fight: `--meet imp` (or
  `spider,spider,spider`, `wight-elite` and so on) puts those enemies,
  awake, four tiles before the player, and `--wait <seconds>` lets the
  game run on that long before the screenshot is taken.

#### A sub-boss alone

- **A sub-boss starts alone.** Its room was filled like any other, so it
  was often met with skeletons or a pack of rats about it. Now no other
  enemy starts in its room, nor within 8 tiles of it in the rooms about,
  packs and the elites of secret rooms among them. A chest may still stand
  by it, and the Broodmother still calls her brood in the fight. A
  sub-boss's floor holds a few enemies fewer for it.
- **Saves** are read as before. A game saved on a sub-boss's floor starts
  that floor afresh at its entrance, with the character kept whole.

#### The boss keeps to its room

- **A layer's boss cannot leave the room it waits in.** Its walk, its blows
  and its charge all stop at the room's edge, so a doorway is out of its
  reach, and a charge out through one stops as against a wall.
- **Leave the room and it lets you go.** Out of it for a second and a half,
  that is: a dodge over the threshold and back costs you nothing, and in
  that time it follows as far as the room's edge and strikes at you there if
  it can reach. Then it drops whatever it was doing,
  hurries back to where it stood at twice its run, and once there mends half
  of its full health a second until it is whole. Nothing harms it until then,
  and it heeds nobody, even if you come back in. What it had called up fights
  on, and follows you out. Your allies leave the boss alone until you are
  back in the room with it.
- **Nothing harms it from outside its room either.** A shot down the passage
  or a War Cry from the doorway does nothing to it, waiting or on its way
  home, and a blow that does nothing is heard as a dull knock.
- **Saves** are read as before. A boss that had called up its dead and was
  made whole again is saved as having called them, so it does not call them
  a second time when the game is carried on; and one saved on its way home
  is still on its way home.
- **You can tell that it has let you go.** It grumbles and turns on its heel
  in a puff of dust, stands bowed over itself as it mends and draws itself up
  as its health comes back, and green motes rise off it until it is whole.

#### Magic that shows, and coin that rings

- **An enchanted weapon shimmers in the hand.** Until now it looked like
  any other of its rarity. Each enchant has a colour of light of its own
  (blood for Leeching, frost for Runed and Siphoning, old gold for
  Plunder, and so on), and a weapon that carries one shows it two ways,
  both faint: a tinge of the colour over the whole weapon that breathes,
  seen in the dark and all but lost by torchlight, and every few seconds a
  soft band of it running from the hand to the tip in under a second. A
  weapon of two or three enchants glints oftener, in each one's colour in
  turn. It lies on the weapon's own surface, strongest on its steel, and
  throws no light; a plain weapon has none of it.
- **A staff or a wand gathers its spell.** Through the windup of a cast a
  bolt's cold light gathers at its head, and is gone as the bolt leaves.
- **Enchants are seen at work**, each in its own colour and never more
  than a few small motes: off the enemy for what a blow did (a mote or
  two at every blow for Runed, Cruel and the other steady ones; three to
  five for a Riposte, an Ambush, a full Flurry or Thorns), and drawn in
  low towards the player for what a kill gave back, its stamina, mana and
  coin one after another as they are heard.
- **Other magic that had no sign has one**: Vigil as it mends, Mending in
  the draught, a Powersurge as it takes a kill, a secret door for as long
  as the sight elixir that showed it lasts, an enchanted thing lying on
  the floor now and then, and the Bone Abbot as it gathers a spell or
  calls up the dead.
- **Coin found rings, and rings better the more of it there is.** What a
  kill, a chest or a secret room pays is now bright discs of metal struck
  together, in seven sizes: one short ring for a single coin, a pair, a
  few, a handful, a purse, a trove and, from 250 coin, a hoard of thirty
  strikes tumbling for nearly a second and a half and settling on a last
  few clear rings. Each is longer, fuller, brighter and a little louder
  than the one before, and never louder than the level-up. Several kills
  at one stroke are heard as one find, as big as all their coin together.
  Coin at a merchant's counter keeps its duller clink and pour, so a find
  is told from a purchase.
- **The engine draws shimmers**, a new kind of instance beside lit,
  glowing and fire: coloured light laid over a thing already drawn, at
  that thing's own depth, as a band across it or a wash over all of it.
- **`--clock <seconds>`** pictures the world with its clock at that
  second in a `--screenshot`, to catch a glint part way along a blade.

#### The whole monitor

- **Borderless fullscreen.** F11 or Alt+Enter goes to fullscreen and back
  at any time: in play, in town, on any screen or menu. The window loses
  its title bar and border and covers the whole of the monitor it is on.
  The display's mode is not changed, so Alt+Tab to another program is as
  quick as from a window, and leaving fullscreen puts the window back as
  it was.
- **A Fullscreen row on the pause screen**, after the screen lines, Off by
  default. It is the same setting the keys change, kept in `settings.cfg`
  as `fullscreen`, so a game left in fullscreen starts in fullscreen.

## 0.1.0, pre-alpha (23 December 2026)

The first release: a zip for Windows, 64-bit, with the game as it stands
and everything below in it. It is a pre-alpha: playable, and unfinished.
A save made by it may not open in a later version.

### 23 December 2026

#### The release

- **The released game opens no console window.** Started from its icon it
  is a window and nothing else; started from a terminal it still writes
  there, so `--help`, `--map` and the picture modes report as before, and
  a failure to start says why. A debug build keeps its console.
- **`release/package.ps1` builds and packs the zip**: the game with the C
  runtime linked in, so it runs on a Windows that never had it installed,
  and with the paths of the machine it was built on taken out of it,
  beside a `README.txt` of how to start and play it and this changelog.

#### Rarity shows in the thing

- **Every weapon, piece of armour and shield is made five ways**, one to a
  rarity, and an item is the one of its rarity wherever it is seen: in the
  hand, on the floor and in its picture. A common piece is rusted, pitted
  and notched, with grey wood and stiff dark leather; an uncommon one is
  plain and sound; a rare one is ground bright, its fittings bright steel;
  an epic one is fine work fitted in brass; a legendary one is as it left
  its maker's hand, fitted in gold.
- **Stones and inlay.** An epic or a legendary piece carries one cut stone
  where the eye goes (a pommel, the middle of a guard, the eye of an axe,
  a helm's brow, a shield's boss), and a legendary one a line of inlay as
  well: its maker's letters down a fuller or up a haft, a thread round a
  rim. Both glow in the rarity's colour, and a legendary one's breathes
  slowly. On an epic or a legendary staff or wand the crystal itself
  burns in the rarity's colour.
- **Kept metal catches the light.** Polished steel and gold take a soft,
  broad sheen from the torches near them and from the carried light, so a
  fine blade lightens as it turns in the hand and a rusted one stays
  dull. How much each part of a thing shines is painted into it.
- A form is still the same form: a legendary falchion is a falchion by
  its outline, and handles as one.
- An unidentified piece at the black market is shown as a common one, so
  its look gives nothing away until it is bought.
- `--rarity <name>` with `--hold` pictures a weapon of that make in the
  hand, and `--wares` with `--model` shows every rarity of a thing side
  by side.

### 22 December 2026

#### Four more classes

- **The Apprentice** picks one kind of weapon on the class screen and makes
  it its own: a little harder and quicker with every level, and any other
  weaker and slower. Its kit, its loot and the merchant's goods go by it.
  *Well Disciplined* gives three points in every attribute for no plate and
  no mail, and *Spell Specialization* takes up a staff or a wand.
- **The Necromancer** raises its dead: four in ten of those it slays by its
  own blow get up and fight for it for ten seconds, more at once with more
  Intelligence. With *Gravelord* some of them are elites, and so are more
  of the living.
- **The Swashbuckler** quickens with one-handed blades, and a blow that
  lands lets the next follow at once while there is stamina for it.
  *Captain* brings a deckhand who strikes twice when you do, and *Parrrley*
  a flintlock on R: 5.5 seconds to reload, and 40% more coin for a kill
  with it.
- **The Rogue** poisons with light weapons, more with every hit. *Barter*
  pays the merchants in treasure and has better luck with loot, and *Thief*
  is turned away by honest merchants and trades with a hooded one at the
  dead end of the south lane: gear for less, some of it not identified
  until it is bought.
- **Allies** fight with a mind of their own and stay out of your view.
  Enemies go for whichever is nearer, you or them.
- **Daggers**, a twelfth kind of weapon in seven forms, quicker and shorter
  than a sword. Skeletons carry them from the second floor down.
- **Smoke bombs and venom vials**, for a Rogue alone and sold on the black
  market: one hides you from what is near for four seconds, the other
  doubles the poison of the next twelve hits.
- **The class screen** shows four cards at a time under a strip of all
  eight emblems, and slides to the rest.
- The new classes have four perks each and no skills on Z and X yet. The
  Bard, the Cleric and the Templar, a line each in the class ideas, are
  not in.

#### Blood, sparks and dust

- **Blows throw something up.** Flesh bleeds, more for a harder blow and
  most for a kill, and the drops lie on the floor for some seconds. A
  skeleton sheds chips of bone, a bloat its ichor, the Tomb Guardian stone
  and the Bone Abbot cold light. Your own blood falls low in the view.
- **Steel sparks** on a block, a parry and a wall; barrels splinter, urns
  shed clay, arrows chip stone, and magic bolts leave a trail and burst.
- **Dust** at a dodge, a charge, a crash and a slam, and grit when a secret
  door opens. Embers fall from torches and a little dust hangs in their
  light.
- **Motes** at a new level, a potion drunk, an open portal, and off epic and
  legendary loot on the floor.
- Only the look has changed: the same seed plays, drops and saves the same.

#### Every weapon moves as itself

- **Each of the eleven kinds of weapon has animations of its own.** All the
  swung ones shared four swings, so a spear was chopped like a sword.
  Now each has its own rest, guard, charge and heavy, and two ways of making
  each step of the chain, taken in turn: an axe sticks where it bites, a
  mace and a warhammer bounce off the blow, a quarterstaff strikes with both
  ends and is spun on its way home, and a spear is only ever thrust.
- **Crossbows are loaded.** One was posed as a bow and never seen to be
  spanned. It now kicks, is spanned in one of two ways, and has a quarrel
  laid in the groove.
- **Bows have two ways of drawing, staffs and wands four of casting.**
- **Skeletons fight like what they carry**: spears are levelled and thrust,
  warhammers go straight up and straight down, wands are flicked. Swords and
  spears have a second way.
- Only the look has changed: no blow lands sooner, later, further or harder.
- `--moves <file.png>` pictures everything the weapon in hand does, moment
  by moment, and `--wield` takes every kind of weapon.

#### Things that are what they are called

- **Seventy named weapons**, at least six to each kind, and every one has a
  model of its own that is what its name says: rapiers, flamberges,
  cleavers, sickles, flails, halberds, hornbows, repeaters. The lighter
  ones trade 2 to 10% of their damage for a bonus on an attribute; the
  heavy ones hit 2 to 8% harder.
- **Sixty pieces of armour**, where there were thirty-one, each with a
  model of its own: great helms, kettle hats, bascinets and sallets;
  gorgets, aventails and shawls; breastplates, gambesons, doublets and
  habits; tassets, baldrics and cinctures; cuisses, splints, hose and
  kilts; sollerets, buskins, clogs and sandals.
- **Sixty shields, books, cloaks, quivers and jewels**, where there were
  twenty-seven, each with a model of its own: heaters, kite shields and
  pavises; grimoires, bells, mirrors and hourglasses; pelisses, copes and
  pelts; lockets, chokers and rosaries; claw rings and knuckles; whistles,
  compasses, dice and keys. Gems, flames and the like glow in the rarity's
  colour.
- **Four new valuables** (a comb, a snuffbox, a candlestick and a ewer), and
  a model for each of the ten. What a find is worth on the whole is as it
  was.
- **A boss's trophy is the thing its name says**: a tusk, a mitre, a severed
  claw, a heart.
- **Weapons are held so that you can see them**: axes and bows were held
  edge-on and looked like sticks. They show their flat at rest and turn the
  edge forward for the blow.
- `--hold <name>` starts a run with a weapon of that name in hand.

#### The inventory, pointed at

- **Every item has a card**, not only the enchanted ones, and it says all
  there is to know: damage or armour, how a weapon handles, every bonus, the
  floor it was made for, what it sells for, enchants, what it would take the
  place of and what wearing it would change, damage and enchants among it.
  Bonuses on weapons and armour were listed nowhere before.
- **The merchant's and the jeweller's screens show the same card** for
  everything on the stall and everything of yours, with how it compares with
  what you wear. Their status bar keeps to the name and the price.
- **The inventory's bar at the bottom no longer describes items.** It holds
  the mouse and key hints, and the screen's messages.
- **Pointing at an item selects it**, so X, Enter and Space act on it with no
  click first.
- **Shift + right click drops** the item under the mouse. X still does too.

#### Fire, and what it lights

- **Fire looks like fire**: tongues of painted flame that tear and flicker,
  with sparks and a little smoke, on the walls, in the hand and in the
  Town's braziers, where it was a flat orange leaf.
- **Torches and lanterns throw more light**, and the dark between them has
  shape. It is still dark: the ambient is raised only a little.
- **A weapon away from a torch reads as wood and steel**, not as a black
  shape.
- **The Caves are rock**: the walls and roof lean, swell and hang, with dead
  roots through the roof.
- Rooms people lived in have worn boards of their own in each layer, and the
  Town's square is laid in bigger setts.

#### The menus, made of something

- **Every menu is wood, leather, iron and bronze**, painted, where they were
  flat rectangles: nailed planks in a hammered iron frame, stitched leather
  plates, sunken wells, raised bronze buttons, brass knobs on the sliders,
  and a metal rim of its rarity's colour round every item.
- **The inventory has a plain paper doll**, not a figure of blocks: a cloaked
  figure in blue cloth with a gold line round it, one arm held out, with each
  equipment cell over the part of the body it is for.
- **An item's picture is the item**: every picture in the pack is taken from
  the thing's own model at startup.
- **The lettering is written with a pen** at every size above the smallest,
  and the class emblems and perk sigils are engraved, not pixels.

#### Masters of the Crypt and the Caves

- **The second and third layers have a sub-boss and a boss of their own**,
  where every layer had the brute and the lord. They return with their
  places, every fourth layer; the Cellars and the Burning Deep keep the old
  two.
- **The Tomb Guardian** (Crypt, floors 2 and 4 of the layer): slow, plated
  in stone, sure of its footing. It slams the floor with its maul, and the
  shock goes all round it, 2.1 tiles out. Walk clear, dodge, block or parry.
- **The Bone Abbot** (Crypt, floor 5): casts fans of three bolts from
  across the arena, beats off whoever closes, and raises three skeletons
  out of the floor at two thirds of its health and again at one third.
- **The Broodmother** (Caves, floors 2 and 4): a rat grown to the size of a
  cow. Quick, she pounces, reels if a wall stops her, and calls four rats
  at 70% and at 35% of her health.
- **The Cave Troll** (Caves, floor 5): the most health and the heaviest
  blow of any. It charges the length of the arena and slams the floor.
- **A stagger stops a slam, a spell or a summons** on its way.
- **A Big Game Hunter's trophy is named for the boss that left it**, and
  the armour tile measures against the blow of the boss of that layer.
- **Saves** are read as before. A game saved in the Crypt or the Caves with
  the old sub-boss or boss still standing finds the new one in its place.

#### Strata, rats and bloats

- **Each layer is a place of its own.** The Cellars, the Crypt, the Caves
  and the Burning Deep lie one under another and then round again, each
  with its own walls, floors and ceilings (21 new textures), its own dark,
  fog and torchlight, and its own furnishings, litter and mix of enemies.
  An ordinary floor's banner names the place.
- **One floor is no longer all one stone.** Crypts are dressed stone
  wherever they lie, quarters have a boarded floor, ruins are down to bare
  earth, and from the third floor of a layer they have broken through into
  the place below.
- **Rats**, quick, knee-high and weak, in packs of three or four that
  together are worth about one skeleton. How wide a weapon sweeps matters.
- **The Bloat**, slow, fat and sturdy, which swells for 0.7 seconds when
  slain and then bursts, hurting the player and other enemies alike. One
  burst can set off the next.
- **The game starts faster**: textures are painted on every core at once.
- **Saves**: a floor saved before this may be laid out afresh when it is
  next loaded, with the game's usual line saying so. The character and
  what they carry are untouched.

#### The Monk

- **A fourth class, the Monk**, from the class ideas document: tanky,
  with limited weaponry. It starts with Strength 12, Vitality 15, Agility
  11, Dexterity 10, Intelligence 5 and Wisdom 7, leaning on Vitality and
  then Strength, so it sets out with 200 health, the most of the four. It
  has no passive.
- **It has no skills yet.** Z and X do nothing for it, the trainer lists
  four rows for it, the class screen four lines under "Can learn", and the
  HUD shows no skill wells.
- **Its fists are worth fighting with.** A Monk's bare hands deal five
  points more than anyone else's, about what a common sword deals in a
  second on the first floor, and Ironhand adds to them as ever.
- **The quarterstaff**, its own weapon and the only one it leans to: two
  hands, quick, a long reach, a wide arc and a light shove. It carries
  the melee enchants. No enemy carries one.
- **Four perks**, at levels 2, 4, 6 and 9 for the usual prices: Stone Body
  (12% more health), Open Palm (10% more damage with melee weapons and
  bare hands), Light Step (6% faster on foot) and Unmoved (a blocked blow
  lets 35% less through).
- **Two traits.** Ironfist: no weapon can be equipped, and every floor
  completed bare-handed, by the stairs or a boss's portal, adds 2
  Strength, up to 25 floors. The inventory refuses a weapon with a line
  saying so, the merchant stocks none, loot leans to no kind of weapon,
  and the run sets out bare-handed. Master's Disciple: twice the
  experience from everything, and no coin found; selling still pays.
  Both numbers are the document's, and will be tuned.
- **Its gear.** With both hands on the staff, its loot leans to cloaks
  where an off-hand piece would be, the merchant keeps a second ring,
  amulet or trinket for it in that piece's place, and Ambush, Steady and
  Siphoning, which it gets nothing from, seldom come up on what it finds.
- **The class screen shows four cards**, picked with 1 to 4. On a window
  too narrow for four in full (under about 1,100 pixels) the cards close
  up: less room round and inside them, lower tiles with smaller values,
  the kit's cells a little closer, and a skill marked by its key without
  the "Skill" tag.
- Saves know the Monk as `monk` and write Ironfist's floors only once
  there are some, so older files read as they did. `--class monk`,
  `--trait ironfist` and `--trait masters-disciple` begin one at once.
  About a dozen more tests, among them that a class with no skills copes
  wherever skills are counted.

#### The classes in a table

Nothing about play changes here. Each class is one row in
`crates/game/src/classes.rs`: its name and save word, the line the class
screen gives it, its starting attributes and the two it leans on, the
attribute its damage comes from, its starting weapon and kit, the off-hand
piece and back pieces its loot leans to and the merchant keeps, whether it
spends mana, its passive and its emblem. These were matches on the class
spread over the class screen, the loot, the merchant and the saves.

#### Valuables, troves and a jeweller

- **Valuables.** Jewellery that is good for nothing but selling: a
  brooch, a bangle, a necklace, a figurine, a goblet or a circlet, never
  worn, with no bonus and no enchant, a cell of the pack each. Its rarity
  is all its worth and its name says which: copper or pewter for a common
  one, silver, gold, then set with sapphire or ruby, and for a legendary
  one the Pale King's. A common brooch is worth 10 coin on the first floor
  and a circlet 28; an uncommon one twice that, a rare 3 times, an epic 6
  and a legendary 15.
- **Troves.** Two new things stand here and there in the dungeon, about
  two to a floor: a **coffer**, an iron-bound strongbox that takes two
  blows, mostly where people lived and in secret rooms, and a
  **reliquary**, a gilt casket on a plinth, in crypts and in the boss's
  arena. Neither is ever empty. Three in five of what a coffer holds are
  valuables and 85 in 100 of a reliquary's, which is the luckier of the
  two.
- **Valuables elsewhere.** One turns up on top of whatever else is there
  in 3 chests in 100, one secret chest in ten, on one elite in twenty-five
  and one sub-boss in three, and with a layer's boss nearly always. A
  first floor pays about two and a half in all.
- **A jeweller in town**, behind a showcase in the north-east corner of
  the square. The jeweller buys only jewellery: a valuable for half its
  worth, four times what the merchant gives, and a ring, an amulet or a
  trinket for a quarter, twice the merchant's. The jeweller sells six
  pieces of worn jewellery on each visit, uncommon to epic, which the
  merchant never has. At the merchant's the status bar now says when a
  piece would fetch more elsewhere.
- **What it comes to.** A cleared first layer's ten to twenty-five
  valuables fetch about a third of the coin found again at the jeweller's:
  a piece or two more of the merchant's gear, or most of the way to one of
  the jeweller's.
- **Saves** keep valuables and the jeweller's goods; a save from before
  reads as it did, and the jeweller lays out fresh goods for it.
- `--valuables` starts with one of every kind in the pack and `--jeweller`
  pictures the jeweller's screen.

#### Fifty-eight bases of gear

- **Every piece of gear but a weapon is now made as a base** that says
  what it is: its name, how much of the usual armour it carries, and the
  attribute it favours, on which it always carries one bonus more.
- **Armour in four makes**, one of each for every slot: plate carries a
  quarter more than mail and nothing else, leather a fifth less with
  Dexterity or Agility of its own, cloth two fifths less with
  Intelligence or Wisdom. A helm, a coif, a hood and a cowl are four
  different things to find. A crown, a brigandine and the Monk's vestment
  are the odd ones out.
- **Shields, foci, cloaks and jewellery** have bases too: a buckler or a
  tower shield; a skull, a tome, an orb or a censer; a cape, a shroud or a
  mantle; a quiver or an arrow case; four kinds of amulet, four of ring
  and six of trinket, one for every attribute.
- **Loot leans to the class** in bases as in weapons: four pieces in five
  are made as something that suits it, so the Barbarian mostly finds plate
  and mail, the Ranger mail and leather, the Mage mail and cloth.
- **A run starts as its class is dressed**: a Barbarian's hauberk and a
  Monk's vestment carry 8 armour, a Ranger's jerkin 6 and a Mage's robe 5.
  The base a class sets out in is in its row of the class table.
- No attribute gets two bonuses from one piece any more than it did: what
  a base favours is kept apart from what the rarity rolls.

#### More on tables

- **Props** (barrels, crates, urns, furniture and the troves) are one row
  each in `PropKind::def`, their sounds included.
- **Keepers**, the townsfolk who trade, are one row each in `Keeper::def`:
  what they pay for what, what they ask, and what they lay out. The trade
  screen reads its words and prices from the row.
- **Valuables**, **troves**, **bases** and the **makes** of armour are
  tables from the start, and a rarity's row now says what a valuable of it
  is made of and is worth.

#### Three new kinds of weapon

- **The spear**, the Barbarian's: two-handed, the longest reach in the
  game (1.65 tiles) in the narrowest arc (22 degrees either side), quick
  to come back (0.15 s windup, 0.34 s recovery), and it shoves little. It
  deals 19 a second, as the greataxe does, so its thrust hits about as
  hard as a sword's cut.
- **The warhammer**, the Barbarian's: two-handed, the slowest blow there is
  (0.3 s windup, 0.7 s recovery) and the heaviest, with the most impact
  (30) and knockback (0.6) of any weapon, so it breaks a foe's footing
  soonest; it reaches only 1.2 tiles and deals 17.5 a second, a little
  less than the greataxe, for that.
- **The crossbow**, the Ranger's: two-handed and ranged, quick to loose and
  slow to span (0.32 s and 0.95 s), its bolt flying at 24 tiles a second
  and 15 tiles far, against the bow's 16 and 11, and hitting about twice
  as hard as an arrow, so over time it deals what the bow does, 13 a
  second. It counts as a bow: the Ranger's Volley and Piercing Shot, Steady
  Aim and Quick Draw all take it, and its enchants are the bow's.
- **In the dungeon.** Skeletons carry them too: a few a spear from the
  first floor, and from the second a few a warhammer (elites often) or a
  crossbow. A Skeleton Crossbowman stands off and shoots as an archer does,
  from 9 tiles, its bolt at 14 tiles a second; a spearman reaches furthest
  of all; a skeleton with a warhammer hits hardest of all and is slowest to
  swing.
- **Seen and heard.** Each has its own model, held in first person and by a
  skeleton and lying on the floor (the crossbow on its belly, its prod
  level), and its own icon. The spear sounds as the sword does, the
  warhammer as the mace and the greataxe, the crossbow as the bow. The
  spear and the warhammer are swung in first person as the other melee
  weapons are; the crossbow is raised and loosed as the bow is.
- **Loot and the merchant.** They are found and sold as the class's other
  weapons are, and the balance over two layers holds for them: about five
  thrusts of a spear to fell a skeleton, about three blows of a warhammer
  or three or four crossbow bolts, and the sub-boss and boss fall as fast
  as to the sword and the bow.

### 21 December 2026

#### Two skills for every class

- **Six active skills**, two to a class. The Barbarian has Whirl, a swing
  all the way round at 1.4 times the weapon's damage, and War Cry, which
  throws every enemy within 4 tiles off its footing for a second and a
  half (a sub-boss or a boss loses 60 poise instead) and hurts no one.
  The Ranger has Volley, three whole arrows 9 degrees apart, and Piercing
  Shot, one arrow at twice the damage that flies on through every enemy
  in its line. The Mage has Nova, a blast all round that deals what two
  seconds of casting would and hurls back what is within 2.5 tiles, and
  Blink, a step of up to 4 tiles the way the player is moving, past
  enemies and props but never through a wall.
- **Z and X.** The first skill goes on Z and the second on X. A key with
  nothing trained on it does nothing.
- **Learned from the trainer**, like the perks and between them in the
  list: the first at level 3 for 300 coin, the second at level 7 for
  1,700.
- **Each costs stamina or mana and then has to be waited for**: 8 to 20
  seconds by the skill. Wisdom shortens the wait by 1% a point over 10
  and lengthens it by 1% a point under, between 0.6 and 1.25 times its
  length, so cooldown reduction, which Wisdom always said it governed,
  now has a system. A wait already running is not changed.
- **A skill takes the weapon as a swing does**: a windup, the moment it
  lands, a recovery. It drops the guard and lets go of a charge and the
  chain; a press while the weapon is busy is kept for 0.3 s; a dodge can
  cut its recovery short, but the cooldown is not given back.
- **A skill that cannot start says why** and costs nothing: "Whirl is not
  ready", "Volley needs a bow", "Too winded for Whirl", "Not enough mana
  for Nova".
- **The enchants count them as the blows they are made of.** A Whirl is a
  heavy swing (Plunder pays on its kill, Riposte answers through it), the
  arrows of a Volley and a Piercing Shot are arrows, and a Nova is a
  blast. Flurry counts a Whirl or a Nova as one hit however many it
  reaches, and a Piercing Shot once for each enemy it goes through.
- **A well on the HUD for each skill trained**, right of the belt, with
  the skill's sigil and its key over it: full colour when ready, dimmed
  and shaded from the top with the seconds left while it cools down,
  dimmed when there is not the stamina, the mana or the right thing in
  hand, lit in brass while it is under way. With no skill trained there
  is nothing new to see.
- **The screens know the skills.** The trainer's row for a skill carries
  a "Skill" tag and its key, and says what it costs, how long this
  character waits for it and what it needs in hand ("30 stamina", "8.5 s
  cooldown", "needs a melee weapon"). The class screen's card lists all
  six things a class can learn, perks and skills in the trainer's order.
  The character sheet shows all six in two columns, a trained skill with
  its tag and key, and the mouse over any of them says what it is in the
  status bar. Wisdom now "Governs spell power, cooldowns". Each skill has
  a sigil of its own.
- **Each skill has a voice of its own**, synthesised like everything
  else: a round whoosh for Whirl that peaks as it lands, a breath and a
  bellow for War Cry, one thick release of three strings for Volley, a
  tighter draw and a harder release for Piercing Shot, a gathering and a
  burst bigger than a bolt's for Nova, air snapping shut for Blink. A
  skill not ready or wanting another weapon gives a soft refusal. A pack
  staggered or felled in one tick is now heard as three at most, spread a
  little and the later ones softer, for every blow and not only the
  skills. `--sounds` writes them and a `skills.wav`. They have been
  measured and tested but not yet listened to by anyone.
- **The weapon in hand shows each skill**: swept across the whole view
  for a Whirl, thrown wide and shaking for a War Cry, canted with three
  arrows on the string for a Volley, drawn tighter and harder for a
  Piercing Shot, raised and brought down for a Nova, dipped for a Blink.
  A War Cry shudders the view; a Whirl never turns it. A Nova throws a
  cold burst of light with a ring going out along the ground to the
  blast's edge, and a Blink a small flash where the mage was and where
  they now stand.
- **New flags.** `--skills` starts with the class's two skills trained,
  the character raised to level 7 if short of it, nothing paid.
  `--use-skill z` or `x` with `--screenshot` also presses that skill and
  runs on for the `--attack` seconds, or half a second, before the
  picture. `--pose` with a skill's name and `--swing` pictures the
  weapon that far through the skill.
- **Saves** write a trained skill by its key with the perks (`whirl`,
  `war-cry`, `volley`, `piercing-shot`, `nova`, `blink`), and it comes
  back on its key. Cooldowns are not kept.
- **The purse.** A skill is a choice against the merchant's stall, not
  part of what a layer must pay for. Over the same simulated runs as the
  economy's other figures, the first is in reach after a cleared first
  layer, with the perks and potions, in 35 runs of 36, at the cost of a
  piece of gear; the second after a cleared second layer in every run,
  with the last perk.
- About sixty more tests.

#### Discord can say where you are

- **Rich Presence.** The game can tell the Discord running on the same
  machine what the player is doing, and Discord shows it on their
  profile: where they are ("Choosing a class", "In Town", "Trading with
  the merchant", "Layer 2, floor 3 of 5" with the sub-boss and boss floors
  marked, "Died on layer 2, floor 3 of 5"), who they are playing ("Level 4
  Barbarian") and how long the game has been open.
- **It needs a Discord application id, and none is built in yet.** Until
  there is one, a line `discord_app_id = <the id>` in `settings.cfg` shows
  a player under an application of their own, and with no id nothing
  happens at all. `cargo run -p engine --example discord -- <the id>`
  tries an id out.
- **A Discord row on the pause screen**, On by default, kept in the
  settings file as `discord_presence`. Off takes the game off the profile
  at once.
- **Nothing goes over the network from the game.** It talks to Discord's
  own pipe on the machine, on a thread of its own, with no new library:
  a Discord that is slow, stuck or not running costs nothing, is looked
  for every 15 seconds and is told afresh when it comes back. Changes are
  kept to one every 4 seconds, inside what Discord allows.
- **Only the place, the level and the class are sent**: no character or
  save name, no seed, no path. Headless runs and tests never open it.
- Tried against a real Discord as far as it refusing a made-up id. Setting
  what is shown has not been seen on a real profile yet, for want of an
  id. About forty more tests.

#### One row for each kind of thing

Nothing about play changes here: every number, name, roll and picture is
as it was. What changes is where each is kept, so that adding to the game
is a row and not a hunt through a dozen files.

- **Enemies have a bestiary.** Each kind is one row: its stats, charge and
  sidestep, whether it takes up weapons, its rank, its share of the
  spawns, experience, pay, loot luck, the rig it is drawn with and the
  voice it has. These were about twenty-five lookups spread over combat,
  the sounds, the models, growth, the purse, the loot and the HUD.
- **The boss is a rank, not the lord by name.** The sealed stairs, the way
  out, the trophy and the rage a kill gives ask for whatever kind holds
  the rank. Which kinds a floor is peopled with, and how often, is in
  their rows, and a seed peoples a floor exactly as it did.
- **Weapons have a table.** One row holds a weapon's name, save word,
  attack, class, damage, handling in the player's hand and in an enemy's,
  how often an enemy carries it, and its model, icon, grip, sound and
  pose. Six copies of the list of weapons and two each of which class
  uses which and starts with which are gone.
- **Enchants, rarities and consumables** are a row each. The lists of five
  that were read by a rarity's place in them are gone, so a sixth rarity
  could no longer run off the end of one.
- **Perks and traits** are a row each. A perk's row now holds what it does
  and its sigil; they were three lists kept in step by hand.
- **Saves name what is trained by key**, not by its place in the trainer's
  list, so the list can grow. Older saves read as they always did; a
  build from before this cannot read a newer save with a perk trained,
  and leaves it alone. Nothing else in a save changes.
- **Texture layers** are a row each: number, name, painter and whether it
  must tile. They come out pixel for pixel as before.
- The spec's section 6 says where each table is and what a new enemy,
  weapon, enchant, rarity, potion, perk or trait takes. Twenty-three more
  tests, most of them holding the tables to their lists.

#### A light of your own

- **A torch and a lantern.** Two plain tools that light the dark round the
  player: always common, with no armour, bonuses or enchants. A torch is
  held in the off hand, so it takes the place of a shield or a focus, and
  a bow, a greataxe or a staff leaves no hand for it. A lantern hangs at
  the belt in a slot of its own, the fifteenth, takes no hand and lights a
  bit more. With neither, only the wall torches light the dungeon.
- **Every new character carries a torch** in the pack, not in hand, and
  the class screen names it with the rest of the kit.
- **The merchant sells both on every visit**, for every class: a torch for
  20 coin and a lantern for 150, the same on every layer. The merchant
  pays 1 and 9 for them. A lantern is in reach after the first layer, for
  a little less than the cheapest piece of gear on the stall.
- **Found in the dungeon.** A torch turns up now and then in a chest or a
  smashed barrel, crate or urn, about one every floor or two; a lantern
  only in a chest or with a layer's boss, about once a layer. Either comes
  on top of what else is found there, never in its place.
- **Saved like everything else**, held, hung, carried, lying about or on
  the merchant's stall. Older saves read as they did; the format's version
  is unchanged.
- **`--light torch`** or **`--light lantern`** starts a run with one
  equipped, in place of the bare light `--light` used to give.
- **A darker dungeon.** The ambient is two fifths of what it was and the
  fog is deeper with it, a wall torch is a little weaker and shorter, and
  about two rooms in five hang no torch at all (never the room the player
  arrives in, nor a boss's or a sub-boss's). A hand torch lights a pool
  about three tiles across and a lantern about a tile further, both weaker
  than a torch on a wall. A torch held is seen burning in the lower left of
  the view.

#### An older screen

- **Screen lines.** A fourth setting on the pause screen, after the frame
  rate: Native (the default), 720, 540, 480 or 360. The world is drawn in
  that many lines of pixels and stretched over the window, its pixels
  square and crisp, as a screen of around 2001 showed it. The HUD, the
  screens and all lettering stay sharp, and textures are smoothed as
  before. It is off by default and kept in `settings.cfg` as
  `screen_lines`.
- **`--lines`** draws a picture in that many lines, since a headless run
  never reads the settings.
- The art direction allows a coarse frame as the player's choice; blocky
  textures are still never allowed.

#### A way back to town

- **Waystones.** A new consumable, found now and then in chests and on the
  slain: about one every two or three floors over the first layer. It is
  never for sale. It is worth 60 coin on the first floor.
- **Set down, it opens a portal to town.** From the belt, on any floor no
  boss holds, a portal tears open a pace ahead. Through it is the town as
  after a layer: a rest, the trainer, and the merchant with goods laid out
  for that visit.
- **The town's portal leads back to the floor exactly as it was left.**
  The player comes back where they stepped from. Every enemy is where it
  stood, with the health it had and after the player if it was. Chests,
  props, secret doors, what lay on the ground and the map are as they
  were. The portal then shuts: one stone is one visit.
- **It is saved like everything else.** A game saved in town on a visit
  keeps the floor to go back to, and the characters list says which floor
  the character is away from. Older saves read as they did; the format's
  version is unchanged.
- **`--waystone`** starts a run with one on the belt, and for a picture
  sets one down first.

#### Enemies that are a match for the player

- **Enemies hit harder and take more killing.** On the first floor a
  skeleton has 53 health and strikes for 21 (it was 30 and 8), a ghoul 37
  and 16 (22 and 6), the sub-boss 600 and 44 (260 and 22), the boss 1400
  and 56 (600 and 28).
- **Enemies keep pace with depth.** Enemy health grows 60% of its
  first-floor figure a floor and damage 55%, where both grew 10%. That is
  as fast as the damage and health of a character who keeps their gear and
  levels up. Armour on gear and health potions grow to match.
- **The player's heaviest strokes are trimmed.** A fully charged heavy
  deals 2.2 times a light blow (it was 2.5) and the chain's finisher 1.5
  (1.6). A full greataxe heavy no longer kills a same-floor skeleton
  outright.
- **Armed skeletons are reined in.** A weapon multiplies a skeleton's blow
  by less, a greataxe by 1.8 and not 2.5, so an elite's blow stays under
  the boss's.
- **Mana.** A staff's cast costs 6.2 mana (it was 9) and a wand's 2.8 (4),
  so tougher enemies do not starve the Mage.

#### Enemies that close the distance

- **They run.** An enemy that fights hand to hand breaks into a run once
  the player is more than 3 tiles off, and does not slow until it has
  struck. A walk gets away from nothing; a sprint still gets clear.
- **They step into their blows** for as long as they still follow the
  player, so backing straight off no longer makes every blow miss. A step
  aside once the blow's facing has locked still does.
- **Charges.** The ghoul pounces, the sub-boss charges the length of a hall
  and reels if a wall stops it, and the boss lunges. Each gives warning,
  and can be sidestepped, dodged through, parried or blocked.
- **A ghoul springs aside** from every other shot, where it has the room.
- **The alarm.** An enemy that notices the player, or is struck unawares,
  rouses those within 5 tiles that can see it. Enemies also notice from
  about a tile further off.
- **Shots no longer hold a pack off.** An enemy whose footing held walks on
  against the shove of a blow, and an arrow or a bolt wears footing down
  half as fast as steel in the hand.
- **Poses and sounds for all of it:** a run, a brace and a charge for each
  kind, and six new sounds. The brace is played louder than an ordinary
  tell, since it is the warning.

#### The ranged kit costs something

- Drawing a bow or casting holds the player to 55% of their pace, from the
  start of the draw to the end of its recovery, with no sprint.
- An arrow costs 7 stamina. It is never refused, but a bow drawn on an
  empty bar takes twice as long to draw.
- Shots carry 11 tiles from a bow, 9 from a staff and 8 from a wand (they
  carried 16, 14 and 12).
- A bow deals about 72% of a sword's damage a second.

#### Stamina

- Stamina no longer comes back while a melee swing is under way. The rest
  is counted through the swing, so it returns the moment the weapon is
  free, but a slow weapon gets none back in the tail of its own swing.

#### Armour

- **Armour counts.** Every blow that lands on the player, or is taken on
  the guard, first loses the share the armour worn turns. The share is
  measured against the blow, so armour turns more of a light blow than of a
  heavy one.
- The character sheet says what the armour worn is worth against the blows
  of the floor faced, and gear in the pack or at the merchant's says what
  wearing it would change.

#### Enchants, shown

- An enchanted item has a card naming each enchant, a glint in the corner
  of its cell, and the enchants worn are listed on the character sheet.
- `--enchanted` dresses the character in enchanted gear for every slot, to
  see enchants worn and at work.
- An item's name has a third line on its card, so no name is cut short.
- The third greataxe is a Bardiche, not a Reaver, now that Reaver is an
  enchant's name.

#### Measured, not guessed

- Three tables can be printed on demand from the tests: what a kept-up
  kit's armour turns, whether enemies are a match for a character who
  keeps up over the first two layers, and what becomes of a scripted player
  who only holds attack and backs away (or only walks in and swings).

#### Housekeeping

- Two pieces of dead code removed; the workspace builds with no warnings.

### 20 December 2026

- **A back slot** that takes a cloak or a quiver. The quiver moves there
  from the off hand. The cloak has its own icon, shows on the paper doll,
  and has a model for when it lies on the floor.
- **Enchants on gear.** Rare, epic and legendary loot rolls enchants,
  leaning to what suits the class, and is named for what it does. There are
  twenty-one: some work on the player's blows (Leeching, Runed, Sundering,
  Cruel, Ambush, Giant-slayer, Steady, Berserk, Flurry, Riposte), some
  against the enemy (Thorns, Muffled), some on a dodge or a kill
  (Slipstream, Reaver, Siphoning, Plunder), and some outside the fight
  (Mending, Gilded, Scholar, Vigil among them). The ones that announce
  themselves have a small sound each. Enchants are kept in saves.

### 19 December 2026

#### Combat

- **The combat core.** Enemies have poise, stagger when it breaks, and
  blows that can miss. The player has stamina, a three-step chain with a
  finisher, a charged heavy, a dodge, a guard and a parry.
- A held press chains a heavy out of a light. Light swings cost stamina.
- Skeletons carry weapons: swords, axes, maces, greataxes, bows, staves and
  wands, each changing how its skeleton fights.
- The player's eyes are at a man's height, and arrows and spells fly at
  chest height.

#### Character growth

- **Experience and levels.** Kills, chests and secret rooms give
  experience; a level gives attribute points to spend on the character
  sheet. Strength, Agility, Dexterity and Wisdom count in the fight; health
  comes back slowly by Vitality; Agility sets stamina and how fast it
  returns.
- **Perks.** Each class has four passive perks to train in town.
- **Traits.** Each class has traits to pick at the start of a run, and the
  Mage a passive. The Big Game Hunter's trophy is its own kind of item.
- Every perk, trait and passive has a sigil of its own.

#### The town

- **A town between layers**, joined to the dungeon by portals: a square
  under an open night sky with stars, a moon and drifting cloud, cobbles
  and moss, jettied houses, a wall and its gate, a well, lantern posts, a
  cart and benches.
- **Coin.** Kills, chests and secret rooms pay coin, more further down.
- **A merchant and a trainer**, each with a screen of their own, and a
  purse on the HUD.

#### Characters and saves

- A class screen with three cards, and a characters screen listing saved
  characters to carry on, start anew or delete.
- Each character's run is saved to a file of its own.
- Each game started without `--seed` gets a new seed. The seed shows on the
  pause screen.

#### The dungeon

- **Loot.** Chests open and lay their loot on the floor.
- **Furnishings.** Barrels, crates, tables, chairs and shelves to smash,
  some holding loot, and litter: webs, dust, rubble, bones and urns.
- **Secret rooms** hold two luckier chests and, some of them, an elite
  sealed inside, let out when the door is found.
- **A map.** A minimap on the HUD and a full map on M, filled in as the
  player explores.

#### Look

- **The art pass.** Walls and floors in rough hand-cut stone with variants
  per tile, doorways framed in timber, beams across the ceiling, soot over
  the torches, shadow baked into corners, and a real stair well.
- The skeleton, the ghoul, the brute and the lord rebuilt and repainted;
  weapons, the chest, the torch and the loot remodelled.
- **Animation.** Enemies have jointed bodies that walk, strike, flinch and
  fall.
- **Darkness.** The dungeon is dark with small pools of firelight, and the
  player carries no light of their own.
- Every item icon redrawn as a picture 24 pixels square.

#### Sound

- **Sound output**: a mixer with a stone-room reverb, a look-ahead limiter,
  and synthesised effects.
- **The sound rework.** Dark, dry foley for the world, magic and combat;
  voices for the ghoul, the brute and the lord; the mix staged by measured
  loudness.
- **The dungeon's own noise**: air, a draught, a drone, torches, drips and
  what stirs unseen. The town has a sound of its own too.

#### Settings

- A pause screen with frame rate, mouse sensitivity and volume, and a way
  back to the list of characters.
- The frame rate can be capped.

#### Documents

- A readme with the goals and what is done.

### 18 December 2026

- **The start.** The spec and a Rust workspace of three crates: the
  dungeon generator, the engine and the game.
- **Dungeon generation.** Seeded floors with rooms and corridors, floor
  kinds, boss arenas, spawn placements, stairs down and secret doors.
- **The engine.** A wgpu renderer with first-person walking, a 2D overlay
  with text, moving mesh instances, point lights and glowing instances.
- **The game.** A HUD, melee combat, then ranged and magic attacks; items,
  equipment slots and an inventory and character screen; creatures, the
  chest, weapons and projectiles as models built in code.
- **Art direction.** The art direction document, and a first restyle to
  it: the HUD and inventory in wood, leather and bronze, wall torches,
  repainted textures, and elites marked by their gear.
- **Loot.** Generated loot and a starting kit, drops to pick up off the
  floor, and potions drunk from a belt shown on the HUD.
- **The spec grew** to cover the run structure and permadeath, endless
  layers, the town, classes, attributes, traits and elites.
