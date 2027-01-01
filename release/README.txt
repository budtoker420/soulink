SOULINK 0.9.0 (pre-alpha)
=========================

Soulink is a real-time, first-person 3D roguelike dungeon crawler with a
heavy emphasis on looting gear. Name your character, pick one of six races
and one of eight classes, go down through layers of five floors that are
different every run, beat the boss at the bottom of each, and trade and
train in town before the next. Death ends the run, and a small share of your
coin passes to your next character, unless you turn permadeath off when you
make the character. Everything you see and hear is generated in code.

This is unfinished: expect bugs, and saves may not carry over between
versions.


STARTING THE GAME
-----------------

Run Soulink.exe. There is nothing to install. It takes a few seconds
to load, and nothing shows until it has.

Windows SmartScreen may warn you because the file is unsigned. To get past
it, choose "More info", then "Run anyway".

You need:

  - Windows 10 or 11, 64-bit
  - A graphics card that supports Direct3D 12

If the game has to stop, a message box says why. If nothing opens and
there is no box, start it from a terminal (PowerShell or Command Prompt)
in this folder: it says there what went wrong.


CONTROLS
--------

  Mouse               Look
  WASD or arrows      Move
  Shift               Sprint
  Left mouse or F     Attack (hold with a melee weapon for a heavy blow)
  Right mouse or Q    Guard (raise it just before a blow lands to parry)
  Space               Dodge
  E                   Use: take, open, go down stairs, enter a portal,
                      pull a lever, unbar a door, search a wall, put out
                      a wall torch, bargain at an altar, trade, train
  Z, X                First and second skill, once trained
  T, B                Hold to rest where it is quiet: a short rest
                      (once a floor), a long rest (once a layer)
  R                   Your trait's power, if it has one
  1 to 6              Use an item on the belt
  I                   Inventory
  C                   Character: your numbers, and where each comes from
  M                   Map: at the side, then full, then away
  L                   Put out the light you carry, or light it again
  Esc                 Pause and settings
  F11 or Alt+Enter    Fullscreen, and back to a window (also a setting on
                      the pause screen; the game remembers it)

The game pauses by itself when you switch to another window.

In the inventory:

  Left click          Pick up or put down
  Right click         Equip or use
  Shift + right click Drop

Up to three of the same consumable share a cell. Dragging moves them all;
using, dropping or selling takes one.

At an altar:

  E or Enter          Strike the bargain
  Esc                 Walk away

In the shops and at the trainer:

  Left click          Choose; click again to buy, sell or train (one of a
                      pair of passives asks once more)
  Tab                 In a shop: what is for sale, or what you sold there
  Mouse wheel         In a shop: scroll the goods

On the character screen:

  Arrows or mouse     Choose a number or a bonus
  Mouse wheel         Scroll the bonuses

On the leaderboard:

  Left, Right         Turn between runs and daily runs, or click the tab
  Up, Down or mouse   Choose a run
  Mouse wheel         Go through the runs
  Esc                 Back to the characters

On the race screen:

  Tab, or a click     Type a name; Enter, Tab or Esc when it is done
  R                   Draw a name at random

On the class screen:

  P                   Turn permadeath off, or on again (not for the daily
                      dungeon)
  Esc                 Back to the races


THE DAILY DUNGEON
-----------------

Daily dungeon on the characters screen begins a run that is the same for
everybody who plays this version that day. The day changes at midnight UTC.
Death is always the end there, and no coin is passed on to it or from it. You
may try as often as you like. The leaderboard keeps those runs on a tab of
their own.


SAVING
------

The game saves by itself: when you arrive somewhere, when you get up from a
rest, every minute, and when you close it. Each character has its own save.
Death deletes it, unless the character was made with permadeath off: then
you wake in town with everything you carried, but your coin is gone.

A death that ends a character for good leaves a record of the run, and
Leaderboard on the characters screen lists them, best first: how deep each
got, what they were worth, how many they slew, how long they lasted and what
killed them. Only characters with permadeath count: one made with it off is
never on the leaderboard. It stays on this computer and is sent nowhere.
Runs that ended before 0.8.0 are not on it, nor is a character you
delete, and time played counts from 0.8.0 on. Each is a small file
ending .run in the "saves" folder: delete the file and the run is off the
list.

A character is played in one copy of the game at a time. A second copy says
who is being played, and will not carry them on or delete them. 0.3.0 does
not check, so do not have the same character open in both versions.

Characters from 0.3.0 and later carry over with their gear and coin. New
enemies have moved into the dungeon in this version, so a floor that an older
one saved part way through nearly always begins again at its entrance, and the
game says so. What lay on it is gone, the slain stand again and the chests are
shut. That holds for a floor left by waystone too. One saved in town between
layers loses nothing.

Do not take a character played in this version back to an older one. Older
versions cannot read most of them, and list them in grey and leave them alone.
One they can read loses things for good when they save it: 0.8.1 and older
begin the floor again, and take off the newest enchants and modifiers and any
bargain struck at an altar. 0.5.2 and older take the modifiers and
the newest enchants off their gear for good, and 0.6.0 takes Ambush off a
dagger and forgets what you could have bought back. 0.7.0 and older forget a
character's race, who is a Human from then on, and the time they were played,
and put nobody on the leaderboard. One made with permadeath off should not be
opened in 0.2.0: that version does not know of the switch, and death there is
the end.

Your saves are in the "saves" folder beside Soulink.exe, and your settings
in settings.cfg. Delete the game's folder and they go with it. Keep the game
somewhere you may write, not in Program Files, or it can neither save nor
update itself. An update from inside the game leaves both as they are. If you
unpack a newer version in a folder of its own instead, copy the "saves" folder
and settings.cfg into it before you first start it.

A character from before there were races is a Human.

Saves from when the game was called Dungeon Engine are copied here at the
first start, with your settings. The old ones stay as they were for 0.4.0
and older, and what you do in one version does not show in the other.

A save the game cannot read is listed last, in grey, with the reason. It is
left alone unless you delete it there.


DISCORD
-------

If Discord is running on this PC, your profile there shows that you are
playing, with your class's picture, your level, trait, race and class, where
you are and for how long. This is on to begin with: "Discord" on the pause
screen turns it off.


UPDATES
-------

When it starts, the game asks GitHub whether there is a newer version. If
there is, a card in the middle of the first screen says so. Install (U)
fetches it, puts it in place of this one and starts it, and a bar shows how
much has come. Later (Esc) puts the card away until the next start. Nothing is
installed unless you ask, and the game takes only an update signed by its
maker.

Only Soulink.exe is replaced: this file and CHANGELOG.md stay as they came.
What is new is told at https://github.com/budtoker420/soulink/releases

Nothing about you or your characters is sent, though GitHub sees your IP
address, as any website does. This is on to begin with: "Check for updates"
on the pause screen turns it off from the next start. It is the only thing
the game does over the network.


WHAT IS IN THIS VERSION
-----------------------

See CHANGELOG.md, beside this file.
