DUNGEON ENGINE 0.2.0 (pre-alpha)
================================

Dungeon Engine is a real-time, first-person 3D roguelike dungeon crawler
with a heavy emphasis on looting gear. Pick one of eight classes, go down
through layers of five floors that are different every run, beat the boss
at the bottom of each, and trade and train in town before the next. Death
ends the run, and a small share of your coin passes to your next character.
Everything you see and hear is generated in code.

This is unfinished: expect bugs, and saves may not carry over between
versions.


STARTING THE GAME
-----------------

Run DungeonEngine.exe. There is nothing to install.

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
                      search a wall, trade, train
  Z, X                First and second skill, once trained
  T, B                Hold to rest where it is quiet: a short rest
                      (once a floor), a long rest (once a layer)
  R                   Your trait's power, if it has one
  1 to 6              Use an item on the belt
  I                   Inventory
  M                   Map
  Esc                 Pause and settings
  F11 or Alt+Enter    Fullscreen, and back to a window (also a setting on
                      the pause screen; the game remembers it)

In the inventory:

  Left click          Pick up or put down
  Right click         Equip or use
  Shift + right click Drop


SAVING
------

The game saves by itself: when you arrive somewhere, when you get up from a
rest, every minute, and when you close it. Each character has its own save.
Death deletes it.


WHAT IS IN THIS VERSION
-----------------------

See CHANGELOG.md, beside this file.
