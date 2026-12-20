v0.2.18: Big accounts sync again

**Server sync:** 
- Accounts with many records sync again (fixes "response too big for into_string")

**Buffs overlay:** 
- Item cooldowns reset when you enter another dungeon, realm or the Nexus

v0.2.17: Ice Sculptor's Pick

**Buffs overlay:** 
- The Ice Sculptor's Pick's 10-second cooldown, started when you use your ability while wearing it

v0.2.16: Share while you are there

**Share this bag:** 
- SHARE ALL offers a dungeon's loot only while you are in that dungeon; after you leave, Battles still has its Share button

v0.2.15: Who exalted what

**Exaltations (Playbag):** 
- The chart is split into eras, one shade per character, blending from one into the next; only characters that gained exaltations stand in it
- Pointing at a character or its era lights its exaltations in both charts and turns the Gantt chart's tracks gold there
- A box shows what that character gained per stat (as a share of 75), the stat labels show its own +x / 75, gold where it finished the stat
- A dead character shows its gravestone where it died
- The class in focus comes first, then the classes with the most exaltations

**Characters:** 
- A dead character's halo fits in its box, and Copy as image shows the halo too

**Fixes:** 
- Exaltations gained while the app was off are no longer credited to the dungeon it started in (such entries are cleared)
- Guild hall shooting tests count when the app was started inside the guild hall
- Stray shots under a second no longer show as an extra test

v0.2.14: Cheaters, exaltations and sync

**Cheaters (DPS):** 
- Show cheaters: off, potential cheaters + cheaters, or cheaters only; the Overview opens the middle one
- A left click on a player opens one menu: in how many of your dungeons they were a potential cheater, Focus on them, and Report cheater
- A focused player's row is highlighted; runs without them are greyed out, and dungeons where they were a potential cheater are tagged
- Potential cheaters are shared through the server (needs server v0.9.11): a player other members flagged is tagged for you too

**Exaltations (Playbag):** 
- A Gantt chart of every exaltation, stat by stat, in the pot colours, with each stat's progress and the dungeons it came from
- The line chart below shares its axis, shows x/5 above each pot, and a dashed line follows the pointer through both charts
- Hovering a gain shows its dungeon; a click opens it in Battles
- Characters stand under the chart with their fame; close ones are stacked, and a click opens them in Characters

**Characters:** 
- Opened from elsewhere: the right character is picked (alive or in the graveyard), the list scrolls to it, and the range switches to All
- A box above the loadout: a bigger face, fame and age, total playtime and fame per hour (dungeon time only), the fame chart and Copy as image

**Share a whole dungeon:** 
- Inside a dungeon, Share posts all its loot so far; it stays shown after posting and can be shared again once more drops
- A dungeon's loot is kept on disk, so restarting the app inside it keeps the earlier bags

**Sync:** 
- Dungeon counts, the levelling log, exaltation gains, saddlebag and forge logs, drop owners and dungeons' loot now sync too, so every PC shows all of it

**Fixes and smaller things:** 
- Battles: a dungeon opened from elsewhere scrolls to the middle of the list and pulses, even where a filter would hide it
- Battles: clicking the picked difficulty again turns the Difficulty filter off
- Small dungeon portals are drawn as big as the others

v0.2.13: Every cheater shown

**DPS run history:** 
- Show: cheaters now shows every run with a cheater, potential ones too
- Cheaters by their records or reported are tagged red, potential ones orange
