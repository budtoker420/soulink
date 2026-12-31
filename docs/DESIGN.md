# Soulink: how systems link

The rules for making a new thing in Soulink and tying it to what is already
there. [SPEC.md](SPEC.md) says what the game does and holds every number; this
says how to decide what to add. The aim is one question the player keeps
asking: *what if I put these two together?*

## 1. Four layers, each with its own question

| Layer | The question it answers | Example |
|---|---|---|
| Attributes | Who are you? | +3 Dexterity |
| Modifiers | What are you good at? | +5% ranged damage |
| Enchants | What do you do? | After a parry, the next blow hits harder |
| Traits and skills | How do you play? | Kills store rage, loosed on a key |

Attributes are broad and always count. A modifier is one narrow number that
always counts. An enchant answers a moment in the fight. A trait or a skill is
a rule of one class's own. If a new idea could sit in two layers, it is not
sharp enough yet.

Rarity climbs the same ladder. A common piece has attributes, an uncommon one
adds a modifier, a rare one an enchant, and a legendary one more of each. A
relic stands beside the ladder: a legendary with a rule in the place of two of
its enchants (section 9).

## 2. Makers and takers

Every mechanic either makes a state or cashes one in. A new one names both
ends: what it makes, and what already takes it, or the other way about. A
state with one maker and one taker is a combination someone wrote. A state
with several of each is one the player finds.

| State | Made by | Cashed in by | Room for more |
|---|---|---|---|
| Staggered | Impact on gear, a parry, War Cry, heavy blows, Feint, Opening Move, Dirty Fighting, Deep Freeze, Showstopper, Mountain, Earthshaker, Palm Strike and slams, Nova, Unbind, the flintlock, an Orc's Blood Up | Cruel, Rending, Pack, the stagger bonus, Drumbeat, Executioner, Measured Blow, Long Wind, Second Wind, Earthshaker, Festering | None: this is the model |
| Unaware | Quiet on gear, Smoke Bomb, Shadowstep, distance, Vanish, Opportunist, an Elf's Light Foot, the dead to a Skeleton, Gravewalker Boots | Ambush, Assassin, Chain of Shadows, Soft Soles, an Elf's Light Foot | Little |
| Poisoned | A Rogue's blade, a Venom Vial, Plague Bearer, Black Tongue, Grave Rot | Coup de Grace, Contagion, Twist the Knife, Strong Brew, Catch Breath, Festering, Long Goodbye | Little |
| Bleeding | Rending, Heavy Hands, Cut and Thrust, Barbed Arrows, Barbed Oil, the Open Vein Dirk | Butcher, Red Mist, Dirty Fighting, Thousand Cuts, Contagion | Little |
| Chilled | Rimed, Arcane Mastery, Pinning Shot, Strong Brew, Deep Freeze, a Frost Flask, the Winterhem Cloak | Brittle, Shatter, Deep Freeze, and whoever parries or dodges | Little |
| Death Marked | Death Mark, Quarry, Pressure Point, Perfected, a Black Candle | More damage, raising, Contagion, Black Tongue | One payoff outside the Necromancer |
| Edge | Practised, Thick Hide, Bulwark, Fleet Foot, Perfect Moment, Quick Reply, Opportunist | The next blow: best on one that strikes many | Little |
| Quickened | Light Step, Turned Blade, Quick Draw, Quick Tongue, Muscle Memory, Flow State, Red Mist, Spellstorm, a Gnome's Tinker's Mind, an Orc's Blood Up | Whatever counts hits | Little |
| Ward | Bracing, Stone Body, Last Stand, a Human's Grit, a Skeleton's Put Back Together | Defiant, Berserk: low, and not dead of it | Little |
| Just blocked | The guard | Thorns, Resolve, Rimed, Bulwark, Unmoved, Rooted, Mountain, Unbowed | Little |
| Just parried | The guard, En Garde, the Gloves of the Hollow Hand | Riposte, Stone Body, Full Sails, Turned Blade, Perfect Moment, Returning Tide | Little |
| Just dodged | The dodge | Slipstream, Feint, Wellspring, Light Step, Fleet Foot, Skirmisher, Opportunist, Quick Reply, Sea Legs | Little |
| Low health | Being hit | Berserk, Blood Price, Vanish, Overchannel, Last Stand, Scapegoat, a Human's Grit, an Orc's Blood Up, a Skeleton's Put Back Together | Little |
| Standing still | Choosing to | Steady, Stillness, Still Waters, Rooted | Little |

When looking for the next thing to make, start from the last column.

## 3. One number, one home

- A number that always counts is a field of `Boons` (`training.rs`), and
  whatever moves it is an `Effect`, be it a perk, a passive, a trait, a race,
  a modifier, a relic or a bargain.
- Something that answers a moment is a field of `Gear` (`enchants.rs`), and
  says so with `Event::Proc` when it does its work.
- A passive or a race's gift that answers a moment is a `Rule` (`combat/rules.rs`): when, what,
  how often. What it leaves behind is one of the states above, so that the
  next thing made can use it. Only what no rule can say is a `Twist`, as
  much of what a relic does is.
- Nothing keeps a multiplier of its own on the side.

This is what makes links nobody planned. Spell power drives a staff, the magic
a blade adds to each hit and a Rogue's poison, because all three read the one
number. So a Rogue has a use for a wizard's ring, and nobody had to write that.

## 4. Add within a layer, multiply across layers

The same bonus from two pieces adds up, to a cap. Bonuses from different layers
multiply. So the fifth ring of melee damage is worth less than the first piece
of something new, and mixing beats stacking. A share has a cap. Points that
grow with depth cannot, so what gives them is kept to few slots.

## 5. The harder to trigger, the bigger the payoff

| When it counts | About how much, a piece |
|---|---|
| Always | 3 to 6% |
| Against elites and bosses | 8 to 15% |
| Against the staggered, or low on health | 15 to 30% |
| After a parry | 30 to 60% |
| Against the unaware | 40 to 70% |

A bonus that always counts should never be the best thing on a piece for
someone who plays well.

## 6. Borrowed, not barred, and never dead

Anyone may wear anything, and a piece made for another way to play should tempt.
But nobody should find a line that could never do anything for them. Loot leans
to what suits the class, and leaves out what only another class could use.

## 7. Nothing feeds itself

Nothing sets itself off, and what an action gives back is less than what it
costs. No skill strengthens the player for as long as the shortest wait for it.
A strong combination is strong for a moment, or for a price.

What a rule does never sets off a rule. Moments are told only of what the player
does and what is done to them, and a rule that gives something back waits before
it gives again. A relic is held to the same: its arrow flying back or its blow
landing again is no attack of the player's, and nothing answers it.

## 8. If it works, it shows

Every bonus is on the item's card, in the comparison with what is worn and on
the character screen, with its share of each number it moves. What answers a
moment also has its light and its sound in the fight. A bonus that is idle says
why.

## 9. A relic is one rule and one catch

A relic changes how its wearer plays, and says so in two lines: a rule no other
piece has, and a catch that belongs to that rule.

- **It costs a slot, two enchants and the catch**, and only one is worn at a
  time, so no two rules ever meet.
- **It works through what is there**: an `Effect`, a `Rule`, or a state from
  section 2. It is dealt only to those who could use it.
- **It is measured against its twin**, the same legendary without the rule and
  with all its enchants, in a kit otherwise epic
  (`what_each_relic_is_worth_table` in `gear_bench.rs`). It should be worth
  wearing for at least one build, and about 10% better at the very best.
- **Some are judged by play.** Tollkeeper, Gravewalkers and Second Grave turn
  on coin, on not being noticed and on whole floors, and the bench has none of
  those.

An altar's bargain is the same trade without the slot: a gift at a price, both
told before it is struck. It is never offered to someone it could do nothing
for. It moves numbers or is over at once, and answers no moment of the fight, so
it has nothing to set off.

## Before adding anything

1. What state does it make or cash in, and what is at the other end?
2. Which two classes want it, for different reasons?
3. What does it compete with in its slot?
4. What is the most it can stack to, with everything at once?
5. Which number or event does it go through?
6. How does the player find out that it worked?

An idea with no answer to the first two is a number, and probably a modifier.

## Three builds to test the rules by

- **Venom scholar** (Rogue): spell power and poison on the jewellery, magic on
  hit on the dagger. Everything pays into Coup de Grace.
- **First mate** (Captain): melee damage and companion damage. The deckhand
  strikes for a share of the player's blow, so the two multiply.
- **War drum** (Barbarian): skill cooldown on the head and shoulders, Cruel on
  the axe. War Cry staggers, and comes round sooner to do it again.

If a change makes one of these plainly the best thing to wear for everyone, or
no longer worth trying, the change is wrong.
