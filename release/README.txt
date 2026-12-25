DUNGEON ENGINE 0.3.0 (pre-alpha)
================================

Dungeon Engine is a real-time, first-person 3D roguelike dungeon crawler
with a heavy emphasis on looting gear. Pick one of eight classes, go down
through layers of five floors that are different every run, beat the boss
at the bottom of each, and trade and train in town before the next. Death
ends the run, and a small share of your coin passes to your next character,
unless you turn permadeath off when you make the character. Everything you
see and hear is generated in code.

This is unfinished: expect bugs, and saves may not carry over between
versions.


STARTING THE GAME
-----------------

Run DungeonEngine.exe. There is nothing to install. It takes a few seconds
to load, and nothing shows until it has.

Windows SmartScreen may warn you because the file is unsigned. To get past
it, choose "More info", then "Run anyway".

You need:

  - Windows 10 or 11, 64-bit
  - A graphics card that supports Direct3D 12

If nothing opens, start it from a terminal (PowerShell or Command Prompt)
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
                      pull a lever, unbar a door, search a wall, trade,
                      train
  Z, X                First and second skill, once trained
  T, B                Hold to rest where it is quiet: a short rest
                      (once a floor), a long rest (once a layer)
  R                   Your trait's power, if it has one
  1 to 6              Use an item on the belt
  I                   Inventory
  C                   Character: your numbers, and where each comes from
  M                   Map
  Esc                 Pause and settings
  F11 or Alt+Enter    Fullscreen, and back to a window (also a setting on
                      the pause screen; the game remembers it)

In the inventory:

  Left click          Pick up or put down
  Right click         Equip or use
  Shift + right click Drop

On the character screen:

  Arrows or mouse     Choose a number or a bonus
  Mouse wheel         Scroll the bonuses

On the class screen:

  P                   Turn permadeath off, or on again


SAVING
------

The game saves by itself: when you arrive somewhere, when you get up from a
rest, every minute, and when you close it. Each character has its own save.
Death deletes it, unless the character was made with permadeath off: then
you wake in town with everything you carried, but your coin is gone.

Characters from 0.2.0 carry over with their gear and coin. One saved part
way through a floor begins that floor again, once, at its entrance.

A character made with permadeath off should not be opened in 0.2.0: the
older version does not know of the switch, and death there is the end.


WHAT IS IN THIS VERSION
-----------------------

See CHANGELOG.md, beside this file.
