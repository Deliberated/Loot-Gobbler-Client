//! Every C-UPE item's colours as reviewed by hand on 2026-12-03 (the picture's judgement where it was right, the
//! reviewer's where it was not). Items the game adds later are judged from their picture (see [`crate::colours`]).
//! Generated from the review; edit an entry to correct an item.

use crate::colours::Colour as C;

pub const TABLE: &[(i32, &[C])] = &[
    (306, &[C::Orange]),                                                            // Orb of Sweet Demise
    (310, &[C::Orange]),                                                            // Honey Scepter
    (579, &[C::White]),                                                             // Marble Seal
    (580, &[C::Red]),                                                               // Staff of Unholy Sacrifice
    (588, &[C::Blue]),                                                              // Bow of the Void
    (589, &[C::Blue]),                                                              // Quiver of Shadows
    (590, &[C::Blue]),                                                              // Armor of Nil
    (591, &[C::Blue, C::Purple]),                                                   // Sourcestone
    (592, &[C::Orange, C::Yellow]),                                                 // Skull of Corrupted Souls
    (593, &[C::Yellow]),                                                            // Omnipotence Ring
    (594, &[C::Yellow, C::Black]),                                                  // Ritual Robe
    (595, &[C::Red, C::White, C::Black]),                                           // Bloodshed Ring
    (596, &[C::Orange, C::Yellow, C::White]),                                       // Sword of the Colossus
    (597, &[C::Orange, C::White]),                                                  // Breastplate of New Life
    (598, &[C::Orange, C::Yellow]),                                                 // Magical Lodestone
    (599, &[C::Red]),                                                               // Cloak of Bloody Surprises
    (608, &[C::Orange]),                                                            // Tome of Holy Furor
    (610, &[C::Black]),                                                             // Helm of the Immortal
    (612, &[C::Purple]),                                                            // Seal of Divine Focus
    (613, &[C::Red, C::Green]),                                                     // Peppermint Wakizashi
    (786, &[C::Orange]),                                                            // Colossal Ring of the Crucible
    (787, &[C::Black]),                                                             // Shattered Ring of the Crucible
    (788, &[C::Orange]),                                                            // Robotic Ring of the Crucible
    (789, &[C::Pink]),                                                              // Corrupted Ring of the Crucible
    (1021, &[C::Yellow]),                                                           // The Golden Forgotten Crown
    (1023, &[C::Orange]),                                                           // Spooky Smasher
    (1024, &[C::Cyan, C::Blue]),                                                    // Longbow of Spirits and Shadows
    (1151, &[C::Red]),                                                              // Tome of the Mushroom Tribes
    (1155, &[C::Black]),                                                            // Heavy Protective Matrix
    (1156, &[C::Black]),                                                            // Magic Protective Matrix
    (1157, &[C::Cyan, C::Blue]),                                                    // Fitted Protective Matrix
    (1159, &[C::Purple]),                                                           // Locked Reactor
    (1176, &[C::Purple]),                                                           // Loaded Core
    (1177, &[C::Cyan, C::Blue, C::Purple]),                                         // Crystal Shield
    (1178, &[C::Yellow]),                                                           // Entropy Reactor
    (1200, &[C::Purple, C::White]),                                                 // Crystallised Fang's Venom
    (1201, &[C::Black]),                                                            // Crystallised Mist
    (1202, &[C::Cyan]),                                                             // Cave Dweller Trap
    (1203, &[C::Purple]),                                                           // Sporous Spray Spell
    (1205, &[C::Red]),                                                              // Fungal Breastplate
    (1206, &[C::Purple]),                                                           // Echoes Prism
    (1210, &[C::Red, C::Orange, C::Yellow, C::Pink]),                               // Dirk of Cronus (shiny)
    (1211, &[C::Purple]),                                                           // Skull of Corrupted Souls (shiny)
    (1212, &[C::Red]),                                                              // Leaf Bow (shiny)
    (1213, &[C::Orange, C::Green]),                                                 // Double Vision Darts (shiny)
    (1214, &[C::Red, C::Purple, C::Pink]),                                          // Seal of Cubic Conundra (shiny)
    (1215, &[C::Pink]),                                                             // Jewel Eye Katana (shiny)
    (1226, &[C::Red]),                                                              // Snake Eye Ring (shiny)
    (1227, &[C::Green]),                                                            // Candy-Coated Armor (shiny)
    (1228, &[C::Purple]),                                                           // Doku No Ken (shiny)
    (1230, &[C::Black]),                                                            // Sword of the Colossus (shiny)
    (1236, &[C::Yellow]),                                                           // Evergreen Dagger (shiny)
    (1237, &[C::Green]),                                                            // Garland Bow (shiny)
    (1238, &[C::Green, C::White]),                                                  // Sleigh Bell Staff (shiny)
    (1239, &[C::Orange]),                                                           // Brass Chamberstick (shiny)
    (1240, &[C::Red]),                                                              // Cheerful Chipper (shiny)
    (1241, &[C::Green]),                                                            // Candy Katana (shiny)
    (1274, &[C::Green]),                                                            // Wand of the Fallen (shiny)
    (1275, &[C::Red, C::Orange]),                                                   // Resurrected Warrior's Armor (shiny)
    (1276, &[C::Red]),                                                              // Candy Ring (shiny)
    (1277, &[C::Cyan, C::Blue, C::Purple]),                                         // Crystal Shield (shiny)
    (1278, &[C::Cyan]),                                                             // Tome of the Mushroom Tribes (shiny)
    (1328, &[C::Pink]),                                                             // Midnight Star (shiny)
    (1329, &[C::Black]),                                                            // Wavecrest Concertina (shiny)
    (1330, &[C::Orange, C::Pink]),                                                  // Staff of the Crystal Serpent (shiny)
    (1331, &[C::Blue]),                                                             // Coral Silk Armor (shiny)
    (1380, &[C::Orange, C::Blue]),                                                  // Cursed Canopic Jar
    (1381, &[C::Orange, C::Blue]),                                                  // An Ancient's Embrace
    (1382, &[C::Green]),                                                            // Cobra Serpentis Scroll
    (1383, &[C::Orange]),                                                           // Geb's Lost Hedjet
    (1387, &[C::Cyan]),                                                             // Sunken Ring
    (1388, &[C::Blue]),                                                             // Experimental Ring (shiny)
    (1389, &[C::Purple]),                                                           // Sword of the Colossus (shiny)
    (1394, &[C::Green]),                                                            // K.I.D.D. Force
    (1395, &[C::Orange]),                                                           // MMace MMurderer
    (1396, &[C::Green]),                                                            // Mister Mango
    (1397, &[C::Orange, C::Yellow]),                                                // Butter Bow
    (1398, &[C::Cyan, C::Blue, C::Black]),                                          // Caduceus of Current Craziness
    (1399, &[C::White]),                                                            // Blade of Ages
    (1405, &[C::Black]),                                                            // Necronomicon
    (1406, &[C::Cyan, C::Blue]),                                                    // Scholar's Seal
    (1407, &[C::Cyan, C::Blue]),                                                    // Ronin's Wakizashi
    (1408, &[C::Red]),                                                              // Corruption Cutter
    (1417, &[C::Blue]),                                                             // Cloak of Refraction
    (1418, &[C::Blue]),                                                             // Fractured Gemstone Wakizashi
    (1421, &[C::Green]),                                                            // Star of Enlightenment
    (1458, &[C::Orange, C::Pink]),                                                  // Hatchling Blades
    (1459, &[C::Orange]),                                                           // Caramel Spellblade
    (1460, &[C::Orange, C::Green]),                                                 // Egg Basher
    (1461, &[C::Orange]),                                                           // Bunny Ear Tachi
    (1462, &[C::White]),                                                            // Chocolate Ovipositor
    (1463, &[C::Green, C::White]),                                                  // Shard Launcher
    (1527, &[C::Red, C::Blue, C::Purple, C::Pink]),                                 // Harlequin Armor (shiny)
    (1528, &[C::Black]),                                                            // Sentinel's Sidearm (shiny)
    (1529, &[C::Blue]),                                                             // S.T.A.F.F. (shiny)
    (1530, &[C::Blue]),                                                             // Prism of Dire Instability (shiny)
    (1531, &[C::Orange, C::Yellow]),                                                // Deadly Keg (shiny)
    (1532, &[C::Pink]),                                                             // Enchantment Orb (shiny)
    (1705, &[C::White]),                                                            // Apocalypse Feather
    (1770, &[C::Black]),                                                            // Aegis Armor
    (1771, &[C::White, C::Black]),                                                  // Squadron Sheathing
    (1772, &[C::Black]),                                                            // Judge's Robe
    (1780, &[C::Cyan]),                                                             // Ghost Ship's Bell
    (1781, &[C::Green, C::Cyan]),                                                   // Rusted Mechanism
    (1783, &[C::Cyan]),                                                             // Staff of Extreme Prejudice (shiny)
    (1800, &[C::Orange, C::Purple]),                                                // Spider's Eye Ring
    (1801, &[C::Green]),                                                            // Poison Fang Dagger
    (1894, &[C::Cyan, C::Blue, C::Purple]),                                         // Staff of Esben Legacy
    (1895, &[C::White]),                                                            // Skullish Remains of Esben
    (1904, &[C::Yellow]),                                                           // Heart of Gold Prism
    (1953, &[C::Red]),                                                              // Recurring Terror Spell
    (1976, &[C::Red]),                                                              // Tome of Pain
    (1977, &[C::Red]),                                                              // Scepter of Devastation
    (1978, &[C::Red]),                                                              // pD Armor
    (2006, &[C::Yellow]),                                                           // Crescent Dagger
    (2007, &[C::Blue]),                                                             // Blue Falcon
    (2008, &[C::Yellow]),                                                           // Staff of the Eclipse
    (2009, &[C::Yellow, C::Blue]),                                                  // Rod of Radiance
    (2010, &[C::Orange, C::Yellow]),                                                // Khopesh
    (2011, &[C::Yellow]),                                                           // Shining Blade
    (2015, &[C::Purple]),                                                           // Quartermaster Scabbard (shiny)
    (2018, &[C::Red, C::Blue]),                                                     // Crystal Mace (shiny)
    (2021, &[C::Red, C::Pink]),                                                     // Void Blade (shiny)
    (2023, &[C::Red]),                                                              // E.Y.E. (shiny)
    (2025, &[C::Red, C::Yellow]),                                                   // Esben's Shaman Attire (shiny)
    (2026, &[C::Black]),                                                            // Pirate King's Cutlass (shiny)
    (2034, &[C::White]),                                                            // Shield of Flowing Clarity (shiny)
    (2036, &[C::Pink]),                                                             // Wakizashi of Eastern Winds (shiny)
    (2038, &[C::Black]),                                                            // Recurring Terror Spell (shiny)
    (2040, &[C::Purple, C::Black]),                                                 // Ritual Robe (shiny)
    (2041, &[C::Cyan, C::Blue, C::Purple]),                                         // Primal Arcana (shiny)
    (2109, &[C::Green]),                                                            // Fairy Ring
    (2110, &[C::Green]),                                                            // Woodland Robe
    (2111, &[C::Green]),                                                            // Enchantment Orb
    (2112, &[C::Green]),                                                            // Spirit Staff
    (2201, &[C::White]),                                                            // Dagger of the Hasteful Rabbit
    (2216, &[C::White]),                                                            // Helm of the Swift Bunny
    (2217, &[C::Orange]),                                                           // Vitamine Buster
    (2225, &[C::Yellow]),                                                           // Hivemaster Helm
    (2321, &[C::Red]),                                                              // Skull of Endless Torment
    (2322, &[C::Green]),                                                            // Prism of Dancing Swords
    (2323, &[C::Yellow]),                                                           // Crown
    (2324, &[C::White]),                                                            // Useless Katana
    (2325, &[C::Yellow]),                                                           // Ray Katana
    (2326, &[C::Blue]),                                                             // Midnight Star
    (2514, &[C::Orange]),                                                           // Strike Amulet
    (2517, &[C::White]),                                                            // Thousand Shot
    (2556, &[C::Orange]),                                                           // Cnidaria Rod
    (2557, &[C::Orange]),                                                           // Bottled Medusozoan
    (2563, &[C::White]),                                                            // Crystal Sword
    (2622, &[C::Green]),                                                            // Snakeskin Armor
    (2624, &[C::Green]),                                                            // Snakeskin Shield
    (2625, &[C::Orange, C::Green]),                                                 // Snake Eye Ring
    (2635, &[C::Blue]),                                                             // Sprite Wand
    (2650, &[C::White]),                                                            // Cloak of the Planewalker
    (2849, &[C::Orange]),                                                           // Chicken Leg of Doom
    (2878, &[C::Yellow]),                                                           // Amulet of Dispersion
    (2879, &[C::Blue]),                                                             // Crystal Wand
    (2880, &[C::Blue]),                                                             // Trap of the Vile Spirit
    (2881, &[C::Black]),                                                            // Tablet of the King's Avatar
    (2976, &[C::Yellow, C::Green]),                                                 // Ring of the Sphinx
    (2977, &[C::Yellow, C::Cyan]),                                                  // Ring of the Nile
    (2978, &[C::Yellow]),                                                           // Ring of the Pyramid
    (2987, &[C::Black]),                                                            // The Forgotten Crown
    (2988, &[C::Blue]),                                                             // The Twilight Gemstone
    (2989, &[C::Orange]),                                                           // Bracer of the Guardian
    (2990, &[C::Black]),                                                            // Ring of Decades
    (3044, &[C::Cyan]),                                                             // Tezcacoatl's Tail (shiny)
    (3045, &[C::Orange]),                                                           // Scepter of Rust (shiny)
    (3046, &[C::Cyan, C::Blue]),                                                    // Soul's Guidance (shiny)
    (3047, &[C::Blue]),                                                             // Sporous Spray Spell (shiny)
    (3048, &[C::Black]),                                                            // Seal of Blasphemous Prayer (shiny)
    (3049, &[C::Purple, C::Pink]),                                                  // Volcanic Sheath (shiny)
    (3073, &[C::Red, C::White]),                                                    // Demon Blade
    (3074, &[C::White]),                                                            // Doom Bow
    (3075, &[C::Red]),                                                              // Staff of Extreme Prejudice
    (3076, &[C::Purple]),                                                           // Wand of the Bulwark
    (3077, &[C::Black]),                                                            // Ancient Stone Sword
    (3078, &[C::Black]),                                                            // Seal of Blasphemous Prayer
    (3079, &[C::Pink]),                                                             // Quiver of Thunder
    (3080, &[C::Blue, C::White]),                                                   // Helm of the Juggernaut
    (3081, &[C::Yellow, C::White]),                                                 // Tome of Purification
    (3082, &[C::Red, C::Blue, C::Purple]),                                          // Dirk of Cronus
    (3083, &[C::Red]),                                                              // Orb of Conflict
    (3087, &[C::Yellow]),                                                           // Shield of Ogmur
    (3088, &[C::Purple, C::Pink]),                                                  // Coral Bow
    (3091, &[C::Pink]),                                                             // Coral Ring
    (3092, &[C::Orange]),                                                           // Robe of the Tlatoani
    (3093, &[C::Yellow, C::Purple]),                                                // Staff of the Crystal Serpent
    (3094, &[C::Purple]),                                                           // Cracked Crystal Skull
    (3095, &[C::Orange]),                                                           // Crystal Bone Ring
    (3096, &[C::Pink]),                                                             // Coral Silk Armor
    (3100, &[C::Pink]),                                                             // Coral Venom Trap
    (3101, &[C::Yellow]),                                                           // St. Abraham's Wand
    (3102, &[C::Blue, C::Purple, C::White]),                                        // Tome of Holy Protection
    (3103, &[C::Red, C::Yellow, C::White]),                                         // Chasuble of Holy Light
    (3104, &[C::Yellow]),                                                           // Ring of Divine Faith
    (3106, &[C::White]),                                                            // Bone Dagger
    (3108, &[C::Orange, C::Yellow]),                                                // Anatis Staff
    (3111, &[C::Blue]),                                                             // Captain's Ring
    (3112, &[C::Blue]),                                                             // Spectral Cloth Armor
    (3113, &[C::Purple, C::White]),                                                 // Spirit Dagger
    (3114, &[C::Blue]),                                                             // Ghostly Prism
    (3117, &[C::Red]),                                                              // America Ring
    (3120, &[C::Black]),                                                            // Scepter of Fulmination
    (3121, &[C::Black]),                                                            // Experimental Ring
    (3122, &[C::White]),                                                            // Robe of the Mad Scientist
    (3123, &[C::Black]),                                                            // Conducting Wand
    (3134, &[C::Orange, C::Yellow]),                                                // Gold Medal
    (3135, &[C::Orange]),                                                           // Silver Medal
    (3136, &[C::Orange]),                                                           // Bronze Medal
    (3167, &[C::Cyan]),                                                             // Candy Ring
    (3169, &[C::Red]),                                                              // Candy-Coated Armor
    (3181, &[C::Yellow, C::Green]),                                                 // Plague Poison
    (3182, &[C::Yellow]),                                                           // Resurrected Warrior's Armor
    (3202, &[C::White]),                                                            // Cheater Light Armor
    (3203, &[C::White]),                                                            // Cheater Robe
    (3204, &[C::White]),                                                            // Cheater Heavy Armor
    (3291, &[C::Yellow, C::White]),                                                 // Pirate King's Cutlass
    (3292, &[C::Green]),                                                            // Doku No Ken
    (3294, &[C::Orange]),                                                           // Leaf Bow
    (3295, &[C::White]),                                                            // Doctor Swordsworth
    (3296, &[C::Orange]),                                                           // Ship's Wheel Shield
    (3297, &[C::Yellow]),                                                           // X-Marks-the-Spot Spell
    (3298, &[C::Black]),                                                            // Tome of Piracy
    (3299, &[C::Cyan]),                                                             // Brine Quiver
    (3300, &[C::Red]),                                                              // Crossbones Skull
    (3301, &[C::White]),                                                            // Parrot Skeleton Scepter
    (3306, &[C::Orange]),                                                           // KoalaPOW
    (3307, &[C::Green]),                                                            // Spicy Wand of Spice
    (3308, &[C::Black]),                                                            // Robobow
    (3309, &[C::Cyan, C::Blue]),                                                    // Sunshine Shiv
    (3310, &[C::Pink]),                                                             // Arbiter's Wrath
    (3394, &[C::Black]),                                                            // Prism of Dire Instability
    (3395, &[C::Yellow]),                                                           // Spiteful Scutum
    (3756, &[C::Yellow]),                                                           // Amulet of Paramount Attack
    (3757, &[C::Yellow]),                                                           // Amulet of Paramount Defense
    (3758, &[C::Yellow]),                                                           // Amulet of Paramount Speed
    (3759, &[C::Red]),                                                              // Amulet of Paramount Vitality
    (3760, &[C::Blue]),                                                             // Amulet of Paramount Wisdom
    (3761, &[C::Orange]),                                                           // Amulet of Paramount Dexterity
    (3762, &[C::Yellow]),                                                           // Amulet of Exalted Attack
    (3763, &[C::Yellow]),                                                           // Amulet of Exalted Defense
    (3764, &[C::Yellow]),                                                           // Amulet of Exalted Speed
    (3765, &[C::Pink]),                                                             // Amulet of Exalted Vitality
    (3766, &[C::Blue]),                                                             // Amulet of Exalted Wisdom
    (3767, &[C::Orange]),                                                           // Amulet of Exalted Dexterity
    (3768, &[C::Yellow]),                                                           // Amulet of Unbound Attack
    (3769, &[C::Yellow]),                                                           // Amulet of Unbound Defense
    (3770, &[C::Yellow, C::Green]),                                                 // Amulet of Unbound Speed
    (3771, &[C::Pink]),                                                             // Amulet of Unbound Vitality
    (3772, &[C::Blue]),                                                             // Amulet of Unbound Wisdom
    (3773, &[C::Orange]),                                                           // Amulet of Unbound Dexterity
    (3774, &[C::Yellow, C::Pink]),                                                  // Amulet of Transcendent Attack
    (3775, &[C::Yellow]),                                                           // Amulet of Transcendent Defense
    (3776, &[C::Yellow, C::Green]),                                                 // Amulet of Transcendent Speed
    (3777, &[C::Pink]),                                                             // Amulet of Transcendent Vitality
    (3778, &[C::Blue]),                                                             // Amulet of Transcendent Wisdom
    (3779, &[C::Red, C::Orange]),                                                   // Amulet of Transcendent Dexterity
    (3782, &[C::Red, C::Yellow]),                                                   // Faithful Spatha
    (3783, &[C::Cyan]),                                                             // Temporal Wand
    (3784, &[C::White]),                                                            // Reliable Pugio
    (3785, &[C::Cyan]),                                                             // Transdimensional Bow
    (3786, &[C::Cyan]),                                                             // Deathmask Staff
    (3787, &[C::Red]),                                                              // Legions Odachi
    (3788, &[C::White]),                                                            // Temperate Curiass
    (3789, &[C::Orange, C::Yellow]),                                                // Glorious Banded Plate
    (3790, &[C::Cyan]),                                                             // Insightful Mourning Robe
    (3804, &[C::Yellow]),                                                           // Amulet of Superior Attack
    (3805, &[C::Yellow]),                                                           // Amulet of Superior Defense
    (3806, &[C::Yellow]),                                                           // Amulet of Superior Speed
    (3807, &[C::Red]),                                                              // Amulet of Superior Vitality
    (3808, &[C::White]),                                                            // Amulet of Superior Wisdom
    (3809, &[C::Orange]),                                                           // Amulet of Superior Dexterity
    (3820, &[C::Red, C::Black]),                                                    // Shield of Jawgmur
    (3821, &[C::Cyan]),                                                             // Kagebooshi
    (3822, &[C::Red]),                                                              // Red Riding Dress
    (3823, &[C::Black]),                                                            // Holy Order's Habit
    (3824, &[C::Black]),                                                            // Bachelor's Tuxedo
    (3825, &[C::Red]),                                                              // Haori of the Wind
    (3826, &[C::Red, C::Purple, C::White]),                                         // Platinum Segmentata
    (3827, &[C::Black]),                                                            // Big Bad Fursuit
    (3851, &[C::Orange]),                                                           // Cavalry Lance
    (3856, &[C::Red]),                                                              // Wand of Ancient Terror
    (3857, &[C::Blue]),                                                             // Dagger of the Terrible Talon
    (3858, &[C::Green, C::Purple, C::Pink]),                                        // Bow of Nightmares
    (3859, &[C::Orange]),                                                           // Staff of Horrific Knowledge
    (3860, &[C::Red]),                                                              // Corrupted Cleaver
    (3912, &[C::Orange, C::Yellow]),                                                // The Right Hook (shiny)
    (3913, &[C::Red]),                                                              // Snake Charmer Pungi (shiny)
    (3914, &[C::Green]),                                                            // Ancient Stone Sword (shiny)
    (3916, &[C::White]),                                                            // Vanguard's Visage (shiny)
    (3920, &[C::Yellow]),                                                           // Master Fishing Rod (shiny)
    (3921, &[C::Black]),                                                            // Ring of Decades (shiny)
    (3922, &[C::Cyan, C::Pink]),                                                    // Ray Katana (shiny)
    (3924, &[C::Blue, C::Purple]),                                                  // Crystal Bone Ring (shiny)
    (3925, &[C::Cyan, C::Blue]),                                                    // Prism of Dancing Swords (shiny)
    (3926, &[C::Blue]),                                                             // Coral Bow (shiny)
    (3927, &[C::Red]),                                                              // Celestial Blade (shiny)
    (3928, &[C::Red]),                                                              // Fire Dragon Battle Armor (shiny)
    (3929, &[C::Blue]),                                                             // Peacekeeper (shiny)
    (3980, &[C::Green, C::Pink]),                                                   // Clockwork Repeater Shiny (shiny)
    (3981, &[C::Blue]),                                                             // Mechanical Kogbold Limb Shiny (shiny)
    (3982, &[C::Red]),                                                              // Atavistic Soul Sabre Shiny (shiny)
    (3983, &[C::Red, C::Orange, C::Cyan]),                                          // Socket Blade Shiny (shiny)
    (3985, &[C::Orange]),                                                           // Kogbold Multitool (shiny)
    (3988, &[C::Yellow, C::Cyan, C::Blue]),                                         // Ring of Skeletal Specters (shiny)
    (3989, &[C::Red]),                                                              // Ocular Entrapment (shiny)
    (3990, &[C::Red]),                                                              // Greaterhosen Shiny (shiny)
    (4053, &[C::Blue]),                                                             // Gem of Tenderness
    (4054, &[C::Red]),                                                              // Gem of Adoration
    (4055, &[C::Pink]),                                                             // Soulful Affection
    (4058, &[C::Yellow]),                                                           // Mask of Anubis
    (4059, &[C::Yellow]),                                                           // Mask of Lightning
    (4060, &[C::Orange]),                                                           // Mask of Cnidaria
    (4061, &[C::Green]),                                                            // Mask of Mucus
    (4255, &[C::Red, C::Orange]),                                                   // Queen's Stinger
    (4302, &[C::Green]),                                                            // Sphere of Ice
    (4308, &[C::Orange]),                                                           // Beehemoth Armor
    (4309, &[C::Red]),                                                              // Beehemoth Armor
    (4310, &[C::Blue]),                                                             // Beehemoth Armor
    (4333, &[C::Orange]),                                                           // Beehemoth Quiver
    (4338, &[C::Cyan, C::Blue]),                                                    // Beehemoth Quiver
    (4339, &[C::Red, C::Orange]),                                                   // Beehemoth Quiver
    (5032, &[C::Yellow]),                                                           // Sunny Side Bow
    (5138, &[C::Black]),                                                            // Frozen Wand
    (5139, &[C::Blue]),                                                             // Freezing Quiver
    (5140, &[C::Pink]),                                                             // Spiteful Scutum (shiny)
    (5141, &[C::Yellow]),                                                           // Murky Toxin (shiny)
    (5142, &[C::Red]),                                                              // Warped Mantle (shiny)
    (5143, &[C::Pink]),                                                             // Bogwood Crook (shiny)
    (5144, &[C::Green]),                                                            // Spirit Dagger (shiny)
    (5145, &[C::Yellow, C::Green, C::Cyan]),                                        // Exalted God's Horn (shiny)
    (5146, &[C::Blue, C::Purple]),                                                  // Battalion Banner (shiny)
    (5147, &[C::Purple, C::White]),                                                 // Divine Coronation (shiny)
    (5148, &[C::Red, C::Pink]),                                                     // Collector's Monocle (shiny)
    (5153, &[C::Cyan]),                                                             // Chancellor's Cranium (shiny)
    (5164, &[C::Cyan, C::Blue]),                                                    // Esben's Twisted Heart
    (5184, &[C::Red]),                                                              // Maw of Malignance
    (5187, &[C::Red, C::White]),                                                    // Bubblegum Bucket
    (5189, &[C::Purple]),                                                           // S.H.E.A.T.H.
    (5194, &[C::Orange]),                                                           // Vision of Draconis
    (5266, &[C::Cyan, C::Blue]),                                                    // Ase's Echo
    (5271, &[C::Cyan, C::Blue, C::Purple]),                                         // Staff of Esben
    (5272, &[C::Red, C::Orange, C::Blue, C::Purple, C::Pink]),                      // Robe of the Tlatoani (shiny)
    (5273, &[C::Purple]),                                                           // Ring of the Nile (shiny)
    (5274, &[C::Orange]),                                                           // Cocoon Quiver (shiny)
    (5275, &[C::Green]),                                                            // Labyrinth Dweller's Sheath (shiny)
    (5276, &[C::Purple]),                                                           // Esben's Twisted Heart (shiny)
    (5277, &[C::Purple, C::Pink]),                                                  // Vision of Draconis (shiny)
    (5278, &[C::Blue, C::Purple, C::Pink]),                                         // Noble Mandolin (shiny)
    (5295, &[C::Red, C::Orange]),                                                   // Honey Scepter (shiny)
    (5296, &[C::Blue]),                                                             // Cracked Crystal Skull (shiny)
    (5297, &[C::White]),                                                            // Marble Seal (shiny)
    (5298, &[C::Yellow]),                                                           // Amulet of Dispersion (shiny)
    (5299, &[C::White]),                                                            // Marionette Ravager (shiny)
    (5300, &[C::Red]),                                                              // Jailer's Scythe (shiny)
    (5310, &[C::Red, C::Orange, C::Yellow, C::Green, C::Cyan, C::Blue, C::Purple]), // Sprite Wand (shiny)
    (5311, &[C::Yellow]),                                                           // Snakeskin Armor (shiny)
    (5312, &[C::Green]),                                                            // Bottled Medusozoan (shiny)
    (5313, &[C::Red]),                                                              // Brewer's Bangle (shiny)
    (5316, &[C::Yellow]),                                                           // Burial Blades (shiny)
    (5317, &[C::Black]),                                                            // Royal Guard's Cuirass (shiny)
    (5319, &[C::Cyan, C::Pink]),                                                    // Woodland Robe (shiny)
    (5320, &[C::Purple, C::Pink]),                                                  // Spectral Sword (shiny)
    (5321, &[C::Red]),                                                              // S.H.E.A.T.H. (shiny)
    (5322, &[C::Green]),                                                            // Tome of Pain (shiny)
    (5325, &[C::Pink]),                                                             // Ase's Echo (shiny)
    (5326, &[C::Blue]),                                                             // Overclocking Amulet (shiny)
    (5334, &[C::Red]),                                                              // Deliverance (shiny)
    (5335, &[C::Green]),                                                            // Pandemic Poison (shiny)
    (5336, &[C::Black]),                                                            // Boundless Vessel (shiny)
    (5337, &[C::Cyan]),                                                             // Amulet of Restoration (shiny)
    (5343, &[C::Yellow]),                                                           // Beehemoth Quiver (shiny)
    (5344, &[C::Orange]),                                                           // Beehemoth Quiver (shiny)
    (5345, &[C::Blue]),                                                             // Beehemoth Quiver (shiny)
    (5346, &[C::Green]),                                                            // Beehemoth Quiver (shiny)
    (5348, &[C::Red]),                                                              // Cave Dweller Trap (shiny)
    (5349, &[C::Blue]),                                                             // Spectral Cloth Armor (shiny)
    (5351, &[C::Red]),                                                              // B.O.W. (shiny)
    (5352, &[C::Pink]),                                                             // Chasuble of Holy Light (shiny)
    (5356, &[C::Green, C::Purple, C::Black]),                                       // Wandering Souls Spell (shiny)
    (5573, &[C::Blue, C::Purple]),                                                  // Conducting Wand (shiny)
    (5575, &[C::Orange]),                                                           // Mace of the Depths (shiny)
    (5576, &[C::Orange, C::Purple, C::Pink]),                                       // Vest of Abandoned Shadows (shiny)
    (5577, &[C::Orange]),                                                           // Orb of Aether (shiny)
    (5579, &[C::Red, C::Green, C::Cyan]),                                           // Dusky Catalyst (shiny)
    (5580, &[C::Red, C::Pink]),                                                     // Cloak of Cubic Enigma (shiny)
    (5706, &[C::Green]),                                                            // Clover Bow
    (5707, &[C::Red, C::Yellow, C::Green, C::Cyan, C::Blue]),                       // Sword of the Rainbow's End
    (5748, &[C::Cyan]),                                                             // Overwhelming Axehead (shiny)
    (5749, &[C::Orange]),                                                           // Draconic Insignia (shiny)
    (5750, &[C::Yellow]),                                                           // Irradiance Sheath (shiny)
    (5751, &[C::Yellow, C::White]),                                                 // Flowering Kimono (shiny)
    (5752, &[C::Yellow, C::Purple, C::Black]),                                      // Ethereal Happi (shiny)
    (5753, &[C::Blue, C::Purple]),                                                  // Sage's Wakibiki (shiny)
    (5793, &[C::Cyan, C::Pink]),                                                    // Spirit Staff (shiny)
    (5794, &[C::Purple, C::White]),                                                 // Breastplate of New Life (shiny)
    (5795, &[C::Blue]),                                                             // Sandstone Seal (shiny)
    (5796, &[C::Red]),                                                              // Tipsy Topper (shiny)
    (5798, &[C::White]),                                                            // Igneous Starblossom (shiny)
    (5800, &[C::Black]),                                                            // Chain Dagger (shiny)
    (5846, &[C::Cyan]),                                                             // Enchanted Ice Blade
    (5847, &[C::Cyan]),                                                             // Staff of Iceblast
    (5848, &[C::Cyan]),                                                             // Eternal Snowflake Wand
    (5849, &[C::Cyan]),                                                             // Arctic Bow
    (5850, &[C::Cyan, C::Blue]),                                                    // Frost Drake Hide Armor
    (5851, &[C::Cyan, C::Blue]),                                                    // Frost Elementalist Robe
    (5852, &[C::Cyan]),                                                             // Ice Crown
    (5853, &[C::Cyan, C::Blue]),                                                    // Frost Citadel Armor
    (5854, &[C::Cyan, C::Blue]),                                                    // Tome of Frigid Protection
    (6036, &[C::Orange]),                                                           // Helm of the Jack-o'-naut
    (6203, &[C::Pink]),                                                             // Wand of the Fallen
    (6205, &[C::Purple]),                                                           // Kageboshi
    (6206, &[C::Red]),                                                              // Sakura Wakizashi
    (6657, &[C::Blue, C::Pink]),                                                    // Shifting Shroud (shiny)
    (6661, &[C::Red, C::Orange, C::Purple]),                                        // Kageboshi (shiny)
    (6663, &[C::Red, C::Orange, C::Yellow, C::White]),                              // Esben's Wedding Ring (shiny)
    (6664, &[C::Purple]),                                                           // Magical Lodestone (shiny)
    (6665, &[C::Purple]),                                                           // Morning Square (shiny)
    (6668, &[C::Green]),                                                            // The Triangle (shiny)
    (6703, &[C::Yellow]),                                                           // Conqueror's Crown
    (6858, &[C::Cyan, C::Blue]),                                                    // Icicle Launcher
    (6859, &[C::Cyan]),                                                             // Frost Lich's Finger
    (6860, &[C::Cyan]),                                                             // Frosty's Walking Stick
    (6861, &[C::Cyan, C::Blue]),                                                    // Winter's Breath Wand
    (6862, &[C::Cyan, C::Blue]),                                                    // Saint Nicolas' Blade
    (6863, &[C::Cyan]),                                                             // Yuki
    (6937, &[C::Red]),                                                              // Tyrant's Toxin
    (6938, &[C::Black]),                                                            // Helm of Exalted Might
    (7200, &[C::White]),                                                            // Yokai Amulet
    (7285, &[C::Orange]),                                                           // Mace of the Celestial Forest (shiny)
    (7287, &[C::Cyan, C::Pink]),                                                    // Fairy Ring (shiny)
    (7290, &[C::Pink, C::Black]),                                                   // Spider Silk Bow (shiny)
    (7292, &[C::Orange]),                                                           // Thistleleaf Necklace (shiny)
    (7295, &[C::Yellow]),                                                           // Tools of the Tarnished (shiny)
    (7296, &[C::Purple, C::Pink]),                                                  // Cloak of Bloody Surprises (shiny)
    (7303, &[C::Pink]),                                                             // Ring of Divine Faith (shiny)
    (7305, &[C::Green, C::Pink]),                                                   // Ronin's Wakizashi (shiny)
    (7306, &[C::Orange, C::Yellow]),                                                // Tlatoani's Shroud (shiny)
    (7307, &[C::Green]),                                                            // Ring of the Sphinx (shiny)
    (7309, &[C::Red, C::Orange]),                                                   // Quiver of Thunder (shiny)
    (7312, &[C::Black]),                                                            // Damnation (shiny)
    (7315, &[C::Red, C::Orange, C::Yellow]),                                        // Solar Flare Igniter
    (7317, &[C::Orange, C::Yellow]),                                                // Crest of the Rising Sun
    (7319, &[C::Yellow]),                                                           // Bloom-Fire Scepter
    (7321, &[C::Orange]),                                                           // Ashen Talon
    (7323, &[C::Orange, C::Yellow]),                                                // Sovereign Cinder-Blade
    (7325, &[C::Orange, C::Yellow]),                                                // Blade of Eternal Rebirth
    (7326, &[C::White]),                                                            // Gem of Tenderness (shiny)
    (7327, &[C::Cyan, C::Blue, C::Purple, C::Black]),                               // Gem of Adoration (shiny)
    (7328, &[C::Yellow]),                                                           // Soulful Affection (shiny)
    (7354, &[C::Red, C::Green]),                                                    // Spring Rose
    (7355, &[C::Yellow, C::Green]),                                                 // Ever Green Skull
    (7356, &[C::Black]),                                                            // Floral Corset
    (7357, &[C::Red]),                                                              // Rose Brooch
    (7365, &[C::Red]),                                                              // Heart of the Eternal Pyre
    (7375, &[C::Red, C::Blue, C::Purple]),                                          // Necronomicon (shiny)
    (7377, &[C::Purple]),                                                           // Bone Dagger (shiny)
    (7378, &[C::Blue]),                                                             // Sealed Crystal Skull (shiny)
    (7379, &[C::Green, C::Cyan, C::Blue]),                                          // Coral Ring (shiny)
    (7380, &[C::Blue]),                                                             // Orb of Conflict (shiny)
    (7381, &[C::Blue]),                                                             // Armor of Nil (shiny)
    (7393, &[C::Red, C::White, C::Black]),                                          // Oryx Dominus Crest
    (7396, &[C::Orange]),                                                           // Wand of Hidden Knowledge (shiny)
    (7397, &[C::Orange]),                                                           // Adamantine Helm (shiny)
    (7405, &[C::Red]),                                                              // Shadow Serpent Sidearm (shiny)
    (7407, &[C::Purple]),                                                           // Staff of Unholy Sacrifice (shiny)
    (7408, &[C::Black]),                                                            // Wretched Rags (shiny)
    (7410, &[C::Cyan, C::Pink, C::Black]),                                          // Vitamine Buster (shiny)
    (7411, &[C::Red]),                                                              // Sulfuric Stone (shiny)
    (7428, &[C::White]),                                                            // Eggshell Carapace
    (7433, &[C::Red]),                                                              // Minotaur Mace
    (7456, &[C::Red, C::Orange, C::Yellow]),                                        // Berserker's Breastplate (shiny)
    (7457, &[C::Cyan]),                                                             // Captain's Ring (shiny)
    (7459, &[C::Green, C::Cyan]),                                                   // Crystal Wand (shiny)
    (7461, &[C::Blue]),                                                             // Shield of Ogmur (shiny)
    (7463, &[C::Cyan, C::Blue]),                                                    // Swarmlord's Sigil (shiny)
    (7466, &[C::Pink]),                                                             // Kyuuketsuki Hitogoroshi (shiny)
    (7469, &[C::Cyan, C::Blue, C::White]),                                          // Omnipotence Ring (shiny)
    (7470, &[C::Purple]),                                                           // Ring of Cubed Wisdom (shiny)
    (7473, &[C::Blue]),                                                             // Sharktooth Sigil (shiny)
    (7474, &[C::Red]),                                                              // Maw of Malignance (shiny)
    (7475, &[C::Blue, C::Purple, C::White]),                                        // Cackling Straitjacket (shiny)
    (7477, &[C::Blue]),                                                             // Wakizashi of Crossing Fires (shiny)
    (7488, &[C::Blue, C::Purple, C::Pink]),                                         // Comet of Calamity (shiny)
    (7489, &[C::Yellow, C::Green]),                                                 // Gaseous Glaive (shiny)
    (7490, &[C::Orange, C::Yellow, C::Purple]),                                     // Acidic Slasher (shiny)
    (7491, &[C::Red]),                                                              // Moonbeam Blade (shiny)
    (7492, &[C::Green, C::Pink]),                                                   // Sun's Judgement (shiny)
    (7493, &[C::Orange]),                                                           // Corrosion Cutter (shiny)
    (7494, &[C::Red, C::Purple]),                                                   // Warlord Wand (shiny)
    (7495, &[C::Purple, C::White]),                                                 // Snowblind Wand (shiny)
    (7496, &[C::Red, C::Pink]),                                                     // Fitted Protective Matrix (shiny)
    (7497, &[C::Red]),                                                              // Magic Protective Matrix (shiny)
    (7498, &[C::Red, C::Purple, C::Pink]),                                          // Heavy Protective Matrix (shiny)
    (7501, &[C::Yellow, C::Pink]),                                                  // Hama Yumi (shiny)
    (7503, &[C::Orange]),                                                           // Crystalline Sigil (shiny)
    (7506, &[C::Purple]),                                                           // Esben's Vows (shiny)
    (7509, &[C::Green]),                                                            // Crystallized Worm Spellblade (shiny)
    (7511, &[C::Green]),                                                            // Elder Heartwood Staff (shiny)
    (7512, &[C::Purple]),                                                           // The Forgotten Ring (shiny)
    (7758, &[C::Green]),                                                            // Jade Beetle
    (8333, &[C::Red]),                                                              // Cloak of Winter
    (8334, &[C::Green, C::Blue]),                                                   // Snowbound Orb
    (8335, &[C::Red]),                                                              // Pathfinder's Helm
    (8336, &[C::Red]),                                                              // Coalbearing Quiver
    (8337, &[C::Black]),                                                            // Skull of Krampus
    (8338, &[C::Red, C::Green]),                                                    // Vigil Spell
    (8339, &[C::Red]),                                                              // Greedsnatcher Trap
    (8340, &[C::Red, C::Yellow]),                                                   // Resounding Shield
    (8341, &[C::Yellow]),                                                           // Ornamental Prism
    (8342, &[C::Red]),                                                              // Nativity Tome
    (8343, &[C::Green]),                                                            // Holly Poison
    (8344, &[C::Green]),                                                            // Advent Seal
    (8345, &[C::Green]),                                                            // Ilex Star
    (8346, &[C::Red, C::Yellow]),                                                   // Scepter of Sainthood
    (8386, &[C::White]),                                                            // Orb of Aether
    (8732, &[C::Blue]),                                                             // Skull-splitter Sword
    (8841, &[C::Orange]),                                                           // Corsair Ring
    (8842, &[C::Blue]),                                                             // Diamond-Bladed Katana
    (8843, &[C::Pink]),                                                             // Staff of Adoration
    (8844, &[C::Red, C::Green, C::Pink]),                                           // Wand of Budding Romance
    (8845, &[C::Pink]),                                                             // Heartfind Dagger
    (8846, &[C::Green]),                                                            // Vinesword
    (8847, &[C::Pink]),                                                             // Cupid's Bow
    (8854, &[C::Black]),                                                            // Wand of Egg-cellence
    (8857, &[C::Yellow]),                                                           // Staff of the Rising Sun
    (8862, &[C::Orange]),                                                           // Thousand Suns Spell
    (8863, &[C::Orange]),                                                           // Robe of the Summer Solstice
    (8960, &[C::Red, C::Orange]),                                                   // Ring of the Burning Sun
    (8961, &[C::Yellow]),                                                           // Bow of the Morning Star
    (8963, &[C::Orange]),                                                           // Sword of Illumination
    (8994, &[C::Blue]),                                                             // Wakizashi of Eastern Winds
    (8996, &[C::Green]),                                                            // Unstable Anomaly
    (8997, &[C::Orange]),                                                           // Precisely Calibrated Stringstick
    (8998, &[C::Yellow]),                                                           // Barely Attuned Magic Thingy
    (8999, &[C::Black]),                                                            // Lethargic Sentience
    (9000, &[C::Orange]),                                                           // Toy Knife
    (9002, &[C::Black]),                                                            // Dagger of the Amethyst Prism
    (9084, &[C::Red]),                                                              // Present Dispensing Wand
    (9085, &[C::White]),                                                            // An Icicle
    (9086, &[C::Yellow]),                                                           // Staff of Yuletide Carols
    (9087, &[C::Blue]),                                                             // Salju
    (9088, &[C::Red, C::Green]),                                                    // Bramble Bow
    (9089, &[C::Green]),                                                            // Cocoon Quiver
    (9152, &[C::Red]),                                                              // Wakizashi of Crossing Fires
    (9610, &[C::Cyan, C::Blue]),                                                    // Bow of Eternal Frost
    (9612, &[C::Orange]),                                                           // Frostbite
    (9659, &[C::White]),                                                            // Arcane Rapier
    (9660, &[C::Yellow]),                                                           // Sandstone Seal
    (9661, &[C::Yellow]),                                                           // Amber Encrusted Helmet
    (9669, &[C::Black]),                                                            // The Forgotten Ring
    (10291, &[C::Blue, C::Pink]),                                                   // Mace of the Celestial Forest
    (10303, &[C::Orange]),                                                          // Hivemind Mace
    (10304, &[C::Red]),                                                             // Incubation Mace
    (11040, &[C::Cyan, C::Blue]),                                                   // Titan's Heart (shiny)
    (11041, &[C::Red, C::Cyan]),                                                    // Big Berdtha (shiny)
    (11044, &[C::Blue]),                                                            // Obsidian Lyre (shiny)
    (11046, &[C::Black]),                                                           // Cold Front (shiny)
    (11048, &[C::Yellow]),                                                          // Tezutsu Hanabi (shiny)
    (11061, &[C::Black]),                                                           // Rectangular Prism (shiny)
    (12067, &[C::Green]),                                                           // Nail Gun Bow
    (12068, &[C::White]),                                                           // Spatula Dagger
    (12069, &[C::Yellow]),                                                          // Screwdriver Staff
    (12070, &[C::Yellow]),                                                          // Measuring Wand
    (12071, &[C::White]),                                                           // Hammer Sword
    (12072, &[C::White]),                                                           // Sawblade Katana
    (12073, &[C::Orange, C::Yellow]),                                               // Magic Construction Vest
    (12074, &[C::Green]),                                                           // Fitted Construction Vest
    (12075, &[C::Yellow]),                                                          // Heavy Construction Vest
    (12160, &[C::Yellow, C::Green]),                                                // Evergreen Dagger
    (12161, &[C::Yellow]),                                                          // Sleigh Bell Staff
    (12162, &[C::Yellow]),                                                          // Brass Chamberstick
    (12163, &[C::Green]),                                                           // Cheerful Chipper
    (12164, &[C::Red]),                                                             // Candy Katana
    (12165, &[C::Yellow]),                                                          // Garland Bow
    (12167, &[C::Yellow]),                                                          // Oryxmas Carol
    (13265, &[C::Red, C::Purple]),                                                  // Eternal Echo
    (13986, &[C::Pink]),                                                            // Tezcacoatl's Tail
    (13987, &[C::Purple]),                                                          // Sealed Crystal Skull
    (13988, &[C::Black]),                                                           // Penetrating Blast Spell
    (14074, &[C::Orange]),                                                          // Tlatoani's Shroud
    (14149, &[C::Red]),                                                             // Spider Shuriken
    (14207, &[C::Purple]),                                                          // Lullaby
    (14212, &[C::Green, C::Purple]),                                                // Mace of the Depths
    (14214, &[C::Blue]),                                                            // Chrysalis of Eternity
    (14245, &[C::Orange]),                                                          // Mechanical Mace
    (14265, &[C::Yellow]),                                                          // Storm Caller
    (14283, &[C::Orange]),                                                          // Rusted Barrel
    (14294, &[C::Orange]),                                                          // His Majesty's Eminence
    (14336, &[C::Blue]),                                                            // Crystal Mace
    (14341, &[C::Red, C::Pink]),                                                    // Mace of the North Pole
    (14398, &[C::Orange]),                                                          // Amulet of Elemental Fire
    (14399, &[C::White]),                                                           // Amulet of Elemental Air
    (14400, &[C::Blue]),                                                            // Amulet of Elemental Water
    (14401, &[C::Green]),                                                           // Amulet of Elemental Earth
    (14402, &[C::Orange, C::Yellow, C::Green, C::Blue]),                            // Elemental Equilibrium
    (14413, &[C::Cyan, C::Blue]),                                                   // Tsunami
    (14414, &[C::White]),                                                           // Arashi
    (14415, &[C::Yellow]),                                                          // Ignis
    (14416, &[C::Orange, C::Green]),                                                // Tectonus
    (14426, &[C::Red, C::Blue]),                                                    // Light Syndicate Attire
    (14427, &[C::Red]),                                                             // Mystic Syndicate Attire
    (14428, &[C::Red, C::Blue, C::Purple]),                                         // Heavy Syndicate Attire
    (14448, &[C::Purple, C::Pink]),                                                 // Frangible Longbow
    (14449, &[C::Orange, C::Yellow]),                                               // Royal Sekhem
    (14450, &[C::Blue]),                                                            // Obsidian Macuahuitl
    (14451, &[C::Yellow]),                                                          // Gilded Chain Scythe
    (14452, &[C::Black]),                                                           // Ritual Khopesh
    (14453, &[C::White]),                                                           // Pirate's Sidearms
    (14456, &[C::Red, C::Black]),                                                   // Sunken Fire Opal Ring
    (14457, &[C::Black]),                                                           // Faded Heart Scarab
    (14458, &[C::Red, C::Purple]),                                                  // Fractured Hannya
    (14464, &[C::White]),                                                           // Valor
    (14465, &[C::Purple]),                                                          // Dusky Catalyst
    (14466, &[C::Orange]),                                                          // Warmonger
    (14470, &[C::Orange, C::Yellow, C::Green]),                                     // Mantle of the Monarchy
    (14471, &[C::Blue, C::Purple]),                                                 // Vest of Abandoned Shadows
    (14472, &[C::Black]),                                                           // Royal Guard's Cuirass
    (14491, &[C::Purple]),                                                          // Dagger of Eternal Chaos
    (14492, &[C::Blue]),                                                            // Bow of the Sky's Glory
    (14493, &[C::Blue]),                                                            // Staff of Silver Wings
    (14494, &[C::Purple]),                                                          // Wand of the Summoned One
    (14495, &[C::Purple, C::Pink]),                                                 // Sword of the Unending Chaos
    (14497, &[C::Blue]),                                                            // Skybound Blade
    (14498, &[C::Purple]),                                                          // Shadowbeast Hide
    (14499, &[C::Purple, C::Black]),                                                // Robe of Dark Summoning
    (14500, &[C::Blue]),                                                            // Armor of Heavenly Light
    (14502, &[C::Blue]),                                                            // Light Syndicate Attire (shiny)
    (14503, &[C::Blue]),                                                            // Mystic Syndicate Attire (shiny)
    (14504, &[C::Blue]),                                                            // Heavy Syndicate Attire (shiny)
    (14660, &[C::Red, C::Orange]),                                                  // Blitz Sheath
    (14662, &[C::Red, C::Green]),                                                   // Snowman's Sheath
    (14698, &[C::Orange, C::Cyan, C::Blue]),                                        // Spirit's Bane
    (14815, &[C::Blue]),                                                            // Cloak of Eerie Trepidation
    (14816, &[C::Pink]),                                                            // Irradiance Sheath
    (14817, &[C::Pink]),                                                            // Kaiken
    (14818, &[C::Red]),                                                             // Volcanic Sheath
    (14819, &[C::Orange, C::Blue]),                                                 // Labyrinth Dweller's Sheath
    (14820, &[C::Pink]),                                                            // Quartermaster Scabbard
    (14875, &[C::Red, C::Pink]),                                                    // Adamantine Helm
    (14876, &[C::Red, C::Black]),                                                   // Berserker's Breastplate
    (14976, &[C::Orange, C::Yellow]),                                               // Peacekeeper
    (14980, &[C::Black]),                                                           // Vanguard's Visage
    (14981, &[C::Red, C::Orange, C::Yellow]),                                       // Noble Mandolin
    (14992, &[C::Blue, C::Purple]),                                                 // Primal Arcana
    (15717, &[C::Green]),                                                           // Greaterhosen
    (15718, &[C::Orange]),                                                          // Mighty Stein
    (15757, &[C::Purple]),                                                          // B.O.W.
    (15758, &[C::Purple]),                                                          // S.T.A.F.F.
    (15759, &[C::Purple]),                                                          // E.Y.E.
    (15761, &[C::Purple]),                                                          // Q.U.I.V.E.R.
    (16929, &[C::Green]),                                                           // Bogwood Crook
    (17041, &[C::Blue]),                                                            // Esben's Vows
    (17187, &[C::Black]),                                                           // Sentinel's Sidearm
    (17499, &[C::Yellow]),                                                          // Overclocking Amulet
    (17501, &[C::Black]),                                                           // Steam Pipe
    (17560, &[C::White]),                                                           // Fractal Blades
    (17561, &[C::Blue]),                                                            // Barnacle Basher
    (17563, &[C::Green]),                                                           // Burial Blades
    (17564, &[C::Green]),                                                           // Beehemoth Quiver
    (17565, &[C::Green]),                                                           // Beehemoth Armor
    (17601, &[C::Cyan]),                                                            // Ring of the Sniper
    (17602, &[C::Cyan]),                                                            // Ring of the Swiftblade
    (17632, &[C::Black]),                                                           // Aspirant's Plate
    (17633, &[C::Red]),                                                             // Aspirant's Robes
    (17634, &[C::Cyan]),                                                            // Aspirant's Hide
    (17635, &[C::Cyan]),                                                            // Ring of the Stalwart
    (17636, &[C::Cyan]),                                                            // Ring of the Magus
    (17691, &[C::Yellow]),                                                          // Amulet of Lightning
    (17700, &[C::Cyan, C::Blue, C::White]),                                         // Beekeeper's Flamethrower (shiny)
    (17706, &[C::Cyan]),                                                            // Aspirant's Sword
    (17707, &[C::Cyan]),                                                            // Aspirant's Bow
    (17708, &[C::Cyan]),                                                            // Aspirant's Wand
    (17709, &[C::Cyan]),                                                            // Aspirant's Dagger
    (17710, &[C::Cyan, C::Blue]),                                                   // Aspirant's Staff
    (17711, &[C::Cyan]),                                                            // Aspirant's Blade
    (17718, &[C::Orange, C::Yellow]),                                               // Tome of Holy Protection (shiny)
    (17719, &[C::Purple]),                                                          // Scepter of Devastation (shiny)
    (17720, &[C::Yellow]),                                                          // Penetrating Blast Spell (shiny)
    (17840, &[C::Purple]),                                                          // Demon Blade (shiny)
    (17842, &[C::Blue]),                                                            // Fractal Blades (shiny)
    (17845, &[C::Green]),                                                           // Plague Poison (shiny)
    (17846, &[C::Blue]),                                                            // Water Dragon Silk Robe (shiny)
    (17847, &[C::Orange]),                                                          // Deadly Keg
    (17848, &[C::Black]),                                                           // Tipsy Topper
    (17849, &[C::Orange]),                                                          // Double Vision Darts
    (17850, &[C::Orange]),                                                          // Cask Corslet
    (17856, &[C::White]),                                                           // The Right Hook
    (17857, &[C::Orange, C::Yellow]),                                               // Brewer's Bangle
    (17927, &[C::Pink]),                                                            // Turncoat Cape (shiny)
    (17928, &[C::Cyan, C::Blue]),                                                   // Diplomatic Robe (shiny)
    (17929, &[C::Red]),                                                             // Vesture of Duality (shiny)
    (17930, &[C::Yellow, C::Blue, C::Purple]),                                      // Centaur's Shielding (shiny)
    (17931, &[C::Blue]),                                                            // Gladiator Guard (shiny)
    (17933, &[C::Green]),                                                           // Spider Shuriken (shiny)
    (17934, &[C::Yellow]),                                                          // Cloak of the Mad God (shiny)
    (17935, &[C::Black]),                                                           // Cnidaria Rod (shiny)
    (17936, &[C::Green, C::Pink]),                                                  // Polarity Poison (shiny)
    (18074, &[C::Orange]),                                                          // Piper's Pan Flute
    (18079, &[C::Orange, C::Yellow]),                                               // Mouse Trap
    (18345, &[C::White]),                                                           // Needlessly Large Spoon
    (18347, &[C::Orange, C::Cyan]),                                                 // Polarity Poison
    (18355, &[C::Red]),                                                             // Chefs Atire
    (18358, &[C::White]),                                                           // Eggshell Cowl
    (18360, &[C::White]),                                                           // Chef's Hat
    (18499, &[C::Red]),                                                             // Recursion Mace
    (19212, &[C::White]),                                                           // Keychain Cutlass
    (19250, &[C::Blue]),                                                            // Crystal Key
    (19252, &[C::Blue]),                                                            // Mimicry Trap
    (19254, &[C::Blue]),                                                            // Prismimic
    (19282, &[C::Black]),                                                           // Cursed Spire Spell
    (19291, &[C::White]),                                                           // Rage Claws
    (19298, &[C::Black]),                                                           // Siege Scepter
    (19304, &[C::Blue]),                                                            // Seal of Cubic Conundra
    (19307, &[C::Blue, C::Purple]),                                                 // Cloak of Cubic Enigma
    (19321, &[C::Cyan]),                                                            // +Makakoyumi
    (19322, &[C::Yellow]),                                                          // +Tezutsu Hanabi
    (19324, &[C::Green]),                                                           // Rainbow Rod
    (19350, &[C::Green, C::White]),                                                 // Perennial Cranium
    (19354, &[C::Green, C::Pink]),                                                  // Hanagasaku
    (19750, &[C::Orange]),                                                          // Damnation
    (19756, &[C::Orange]),                                                          // Pirate King's Cutlass
    (19757, &[C::Orange]),                                                          // Cloak of Cubic Enigma
    (19948, &[C::Black]),                                                           // Wavecrest Concertina
    (19950, &[C::Green]),                                                           // Snake Charmer Pungi
    (19951, &[C::Yellow]),                                                          // Pharaoh's Requiem
    (19969, &[C::Black]),                                                           // Orb of Conquest
    (19971, &[C::Red, C::Black]),                                                   // Chief's War Horn
    (19973, &[C::Black]),                                                           // Seal of the Battle God
    (20275, &[C::Red, C::Black]),                                                   // Brutal Buckler
    (20276, &[C::Red]),                                                             // Mad Javelin
    (20466, &[C::Red]),                                                             // Tezutsu Hanabi
    (20468, &[C::Red, C::Orange]),                                                  // Sage's Wakibiki
    (20480, &[C::Blue]),                                                            // Rain Maker
    (20604, &[C::Blue]),                                                            // Ethereal Happi
    (20605, &[C::Orange]),                                                          // Taiko Drums
    (20606, &[C::Red]),                                                             // Elegant Parasol
    (20703, &[C::Black]),                                                           // Basic Fishing Rod
    (20706, &[C::Pink]),                                                            // Flowering Kimono
    (20722, &[C::Orange]),                                                          // Intermediate Fishing Rod
    (20723, &[C::Orange]),                                                          // Master Fishing Rod
    (20726, &[C::Cyan]),                                                            // Legendary Fishing Rod
    (20745, &[C::Blue]),                                                            // Fortitude
    (20746, &[C::Orange, C::Yellow, C::Purple]),                                    // Vigor
    (20764, &[C::Black]),                                                           // Token of Happiness
    (20765, &[C::Red, C::Yellow]),                                                  // Token of Warmth
    (20766, &[C::Purple]),                                                          // Mischief
    (20795, &[C::Blue, C::Purple]),                                                 // Kagenohikari
    (20810, &[C::White]),                                                           // Expert Fishing Rod
    (20858, &[C::Yellow]),                                                          // Makakoyumi
    (20882, &[C::Red]),                                                             // Bloodbath Blade
    (20883, &[C::Blue]),                                                            // Cloak of the Deep
    (20885, &[C::Pink]),                                                            // Celestial Recurve
    (20889, &[C::Red]),                                                             // Doom's Emblem
    (20893, &[C::Black]),                                                           // Skull of Restless Souls
    (20900, &[C::Orange, C::Blue]),                                                 // Evolutionary Records
    (20901, &[C::Blue]),                                                            // Runes of Knowledge
    (20903, &[C::Blue, C::Pink]),                                                   // Torrential Staff
    (20904, &[C::Orange]),                                                          // Cavalry Lance
    (20905, &[C::Red]),                                                             // Adventurer's Scarf
    (20906, &[C::Orange]),                                                          // Mace of the Pumpkin Effigy
    (20917, &[C::Green]),                                                           // Pollen Incendiary
    (20962, &[C::White]),                                                           // Blacklight Artifice
    (20977, &[C::Green]),                                                           // Staff of the Saint
    (20983, &[C::Green]),                                                           // Prismatic Slasher
    (21002, &[C::Black]),                                                           // Amaterasu
    (21010, &[C::Black]),                                                           // Demon Lord's Skull
    (21120, &[C::Purple]),                                                          // Shadow Serpent Sidearm
    (21210, &[C::Red, C::Black]),                                                   // Prism of Shattered Light
    (21227, &[C::Red, C::Black]),                                                   // Tome of the Tarnished Gods
    (21228, &[C::Black]),                                                           // Cloak of the Darkened Sun
    (23326, &[C::Black]),                                                           // Jade Storm
    (23327, &[C::White]),                                                           // Cloak of the Mad God
    (23328, &[C::Blue]),                                                            // Shield of Flowing Clarity
    (23330, &[C::Cyan]),                                                            // Random Spell Extraction Device
    (23332, &[C::White]),                                                           // Krathana
    (23334, &[C::Black]),                                                           // Silex's Hammer
    (23335, &[C::White]),                                                           // Mirror Cloak
    (23337, &[C::Yellow, C::Green]),                                                // Archerang
    (23339, &[C::Red]),                                                             // Spelling Spell
    (23341, &[C::Yellow]),                                                          // Tome of Moral Support
    (23343, &[C::Red]),                                                             // Challenger Helm
    (23344, &[C::Yellow]),                                                          // Shield of Pogmur
    (23346, &[C::Purple]),                                                          // Seal of Eternal Life
    (23347, &[C::Yellow]),                                                          // Lightning in a Bottle
    (23349, &[C::White]),                                                           // Epiphany Skull
    (23351, &[C::Red, C::Pink]),                                                    // Helium Trap
    (23352, &[C::White]),                                                           // Karma Orb
    (23353, &[C::Black]),                                                           // Fool's Prism
    (23354, &[C::Yellow]),                                                          // Honey Scepter Supreme
    (23355, &[C::Orange]),                                                          // Unshuriken
    (23357, &[C::Orange]),                                                          // NSFWakizashi
    (23512, &[C::White]),                                                           // Ocular Entrapment
    (23623, &[C::Green]),                                                           // Pandemic Poison
    (23624, &[C::Red, C::Green, C::Cyan]),                                          // Amulet of Restoration
    (23625, &[C::Orange, C::Cyan]),                                                 // Boundless Vessel
    (23627, &[C::Cyan]),                                                            // Deliverance
    (23631, &[C::Red, C::Yellow, C::Pink]),                                         // Amulet of Desecration
    (23732, &[C::Black]),                                                           // Damnation
    (23742, &[C::Green, C::Cyan, C::Blue]),                                         // Command Cornea
    (23745, &[C::Green, C::Cyan]),                                                  // Sinister Syringes
    (23794, &[C::Cyan]),                                                            // Jailer's Scythe
    (23898, &[C::Black]),                                                           // Tools of the Tarnished
    (23915, &[C::White]),                                                           // Overwhelming Axehead
    (23916, &[C::Black]),                                                           // Motivational Megaphone
    (23919, &[C::Green]),                                                           // Cackling Straitjacket
    (24414, &[C::Black]),                                                           // Wretched Rags
    (24834, &[C::Green]),                                                           // Soul's Guidance
    (24965, &[C::Cyan, C::White]),                                                  // Hero's Dagger
    (24966, &[C::Red, C::Cyan]),                                                    // Hero's Bow
    (24967, &[C::Cyan]),                                                            // Hero's Staff
    (24968, &[C::Red, C::Purple]),                                                  // Hero's Wand
    (24969, &[C::Cyan]),                                                            // Hero's Sword
    (24970, &[C::Cyan]),                                                            // Hero's Katana
    (24971, &[C::Cyan]),                                                            // Hero's Blades
    (24972, &[C::Red]),                                                             // Hero's Longbow
    (24973, &[C::Cyan]),                                                            // Hero's Spellblade
    (24974, &[C::Black]),                                                           // Morning Star of the Hero
    (24975, &[C::Cyan]),                                                            // Hero's Flail
    (24976, &[C::Cyan]),                                                            // Hero's Tachi
    (25109, &[C::Green]),                                                           // Painbow
    (25113, &[C::Orange]),                                                          // Botany Book
    (25442, &[C::Blue]),                                                            // MotMG Quiver Proc 2
    (25443, &[C::Blue]),                                                            // MotMG Quiver Proc 3
    (25449, &[C::Blue]),                                                            // MotMG Quiver Proc 1
    (25457, &[C::Green]),                                                           // Huntsman's Volley
    (25458, &[C::Blue]),                                                            // MotMG Quiver Proc 4
    (25590, &[C::Black]),                                                           // Brambletooth Tachi
    (25686, &[C::Red, C::Pink]),                                                    // Alien Core: Power
    (25688, &[C::Green, C::Purple]),                                                // Foramite Staff
    (25690, &[C::Red]),                                                             // Comet of Calamity
    (25691, &[C::Orange, C::Yellow]),                                               // Gaseous Glaive
    (25692, &[C::Green]),                                                           // Acidic Slasher
    (25693, &[C::Red]),                                                             // Fire Blade
    (25694, &[C::Blue]),                                                            // Moonbeam Blade
    (25695, &[C::Orange, C::Yellow]),                                               // Blazon Bow
    (25696, &[C::Red, C::Orange]),                                                  // Sun's Judgement
    (25697, &[C::Green]),                                                           // Corrosion Cutter
    (25698, &[C::Blue]),                                                            // Dueling Daggers
    (25699, &[C::Orange, C::Yellow]),                                               // Warlord Wand
    (25700, &[C::Blue]),                                                            // Snowblind Wand
    (25701, &[C::Yellow]),                                                          // Alien Core: Warp
    (25702, &[C::Green]),                                                           // Alien Core: Corrosion
    (25703, &[C::Cyan, C::Blue]),                                                   // Alien Core: Dark Matter
    (25786, &[C::Cyan, C::Blue]),                                                   // Phantasm Dirk
    (25788, &[C::Cyan, C::Blue]),                                                   // Oryxmas Ornament: Energized
    (25789, &[C::Orange, C::Yellow]),                                               // Oryxmas Ornament: Weak
    (25790, &[C::Red]),                                                             // Oryxmas Ornament: Exposed
    (25991, &[C::Yellow]),                                                          // Abyssal Trophy
    (26026, &[C::Black]),                                                           // Warped Mantle
    (26036, &[C::Green]),                                                           // Thistleleaf Necklace
    (26095, &[C::White]),                                                           // Henchman's Claymore
    (26096, &[C::Black]),                                                           // Tyrant's Wand
    (26097, &[C::Black]),                                                           // Predator Bow
    (26098, &[C::Black]),                                                           // Bounty Hunter's Dagger
    (26099, &[C::Black]),                                                           // Oppressor's Staff
    (26100, &[C::White]),                                                           // Blade of the Assailant
    (26129, &[C::Green]),                                                           // Sulfuric Stone
    (26193, &[C::Cyan]),                                                            // Frostbite Blades
    (26196, &[C::Blue]),                                                            // Longbow of the Great Glacier
    (26224, &[C::Cyan, C::Blue]),                                                   // Snowblind Spellblade
    (26227, &[C::Cyan]),                                                            // The North Star
    (26229, &[C::Cyan, C::Blue]),                                                   // Lament of the Frozen Prisoner
    (26232, &[C::Cyan, C::Blue]),                                                   // Aurora Tachi
    (26258, &[C::Green]),                                                           // Joker Timbrel
    (26259, &[C::Red]),                                                             // Dragon Mace
    (26262, &[C::Green, C::Blue]),                                                  // Tome of the Dragon
    (26263, &[C::Orange, C::Yellow]),                                               // Dragon Slayer
    (26264, &[C::Green]),                                                           // The Heart of the Dragon
    (26274, &[C::White]),                                                           // Corsair's Crown Jewel
    (26275, &[C::Green]),                                                           // Sheath of Thunderous Rites
    (26276, &[C::Pink]),                                                            // Forbidden Artifact
    (26277, &[C::Purple]),                                                          // Storied Blades
    (26745, &[C::Purple]),                                                          // Heart Jewel Blades
    (26746, &[C::Pink]),                                                            // Anteros Longbow
    (26747, &[C::Pink]),                                                            // Love Heart Spellblade
    (26748, &[C::Purple, C::Pink]),                                                 // Morning Star Of Sweet Miracles
    (26749, &[C::Pink]),                                                            // Lovestruck Yoyo
    (26750, &[C::Purple, C::Pink]),                                                 // Sweetheart Taichi
    (27627, &[C::Cyan, C::Blue]),                                                   // Ring of Skeletal Specters
    (28241, &[C::Orange, C::Black]),                                                // Wandering Souls Spell
    (28458, &[C::Red]),                                                             // Beach Shovel
    (28459, &[C::Yellow, C::Green, C::White]),                                      // Dual Pops
    (28460, &[C::Orange]),                                                          // Water Pistol
    (28461, &[C::Red]),                                                             // Beach Umbrella
    (28462, &[C::Red, C::Yellow]),                                                  // Flip-Flops
    (28463, &[C::Green]),                                                           // Pool Noodle
    (28464, &[C::Orange]),                                                          // Life Jacket
    (28465, &[C::White]),                                                           // Summer Dress
    (28466, &[C::Pink]),                                                            // Swim Tube
    (28467, &[C::Orange]),                                                          // Sun Hat
    (28478, &[C::Blue]),                                                            // Coral Soda
    (28479, &[C::Black]),                                                           // Chocsicle
    (28480, &[C::Orange, C::White]),                                                // Bottled Lemonade
    (28829, &[C::Yellow]),                                                          // Avarice
    (28830, &[C::Yellow]),                                                          // Gambler's Fate
    (28832, &[C::Red, C::Pink]),                                                    // Turncoat Cape
    (28833, &[C::Yellow]),                                                          // Collector's Monocle
    (28834, &[C::Orange]),                                                          // Lumiaire
    (28835, &[C::Red]),                                                             // Chaotic Scripture
    (28837, &[C::Red, C::Orange, C::Purple]),                                       // Vesture of Duality
    (28838, &[C::Orange]),                                                          // Divine Coronation
    (28839, &[C::Purple]),                                                          // Superior
    (28840, &[C::Purple]),                                                          // Genesis Spell
    (28843, &[C::Purple]),                                                          // Diplomatic Robe
    (28844, &[C::Black]),                                                           // Chancellor's Cranium
    (28846, &[C::Red, C::Orange]),                                                  // Enforcer
    (28847, &[C::Orange]),                                                          // Ballistic Star
    (28848, &[C::Red, C::Orange]),                                                  // Centaur's Shielding
    (28849, &[C::Orange]),                                                          // Battalion Banner
    (28851, &[C::Yellow]),                                                          // Divinity
    (28853, &[C::Yellow]),                                                          // Oryx's Escutcheon
    (28855, &[C::Red, C::Yellow]),                                                  // Gladiator Guard
    (28856, &[C::Yellow]),                                                          // Exalted God's Horn
    (29037, &[C::Blue]),                                                            // Void Blade
    (29040, &[C::Orange, C::Yellow]),                                               // Murky Toxin
    (29646, &[C::Red]),                                                             // Trap of the Blood Spirit
    (29647, &[C::Green]),                                                           // Orb of Terror
    (29718, &[C::Green]),                                                           // Clover Star
    (29720, &[C::Yellow, C::Green]),                                                // Katana of Good Fortune
    (29768, &[C::Red]),                                                             // Harlequin Armor
    (30037, &[C::Blue, C::Purple, C::White]),                                       // Helm of the Juggernaut - Midas
    (30038, &[C::Blue, C::Purple, C::White]),                                       // Helm of the Juggernaut - Jade
    (30039, &[C::Blue, C::Purple, C::White]),                                       // Helm of the Juggernaut - Chaos
    (30041, &[C::Pink]),                                                            // Quiver of Thunder - Overcharged
    (30042, &[C::Red]),                                                             // Orb of Conflict - Chaos
    (30050, &[C::Green]),                                                           // Leaf Dragon Hide Armor
    (30051, &[C::Cyan, C::Blue]),                                                   // Water Dragon Silk Robe
    (30052, &[C::Orange]),                                                          // Fire Dragon Battle Armor
    (30053, &[C::Purple]),                                                          // Celestial Blade
    (31603, &[C::Pink]),                                                            // Sharktooth Sigil
    (31607, &[C::White, C::Black]),                                                 // Silken Sigil
    (31611, &[C::Red, C::Pink]),                                                    // Draconic Insignia
    (31612, &[C::Orange, C::Yellow]),                                               // Swarmlord's Sigil
    (31648, &[C::Blue]),                                                            // Crystalline Sigil
    (31650, &[C::Black]),                                                           // Hawkmaster Sigil
    (31651, &[C::Yellow]),                                                          // Sigil of the Rubber Duck
    (31652, &[C::Orange]),                                                          // Legion Elite Sigil
    (32440, &[C::Orange]),                                                          // Wedding Dress Explosion
    (32722, &[C::Blue]),                                                            // Enchanted Ice Shard
    (32723, &[C::Cyan]),                                                            // Ring of the Northern Light
    (32724, &[C::Blue]),                                                            // Frimarra
    (34335, &[C::Pink]),                                                            // Heartseeker Katana
    (34337, &[C::Red, C::Pink]),                                                    // Chocolate Armor
    (34338, &[C::Pink, C::White]),                                                  // Sweetener Ring
    (34340, &[C::Orange]),                                                          // Lovebite Armor
    (36563, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 1
    (36564, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 2
    (36565, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 3
    (36566, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 4
    (36567, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 5
    (36568, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 6
    (36569, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 7
    (36570, &[C::Yellow]),                                                          // Sandstone Seal Life Stream Proc 8
    (36588, &[C::Yellow, C::Green]),                                                // Wormface
    (36589, &[C::Black]),                                                           // Wormtooth Saw
    (36624, &[C::Blue]),                                                            // Mimic Crystal
    (37466, &[C::Green]),                                                           // Wanderer's Cape
    (37467, &[C::Purple]),                                                          // Cuirass of the Black Blade
    (37468, &[C::Orange, C::Purple]),                                               // Pirate Queen's Brigandine
    (37469, &[C::Orange]),                                                          // Emblem of the Empire
    (37470, &[C::Pink]),                                                            // Amulet of the Great Shaman
    (37516, &[C::Purple, C::Pink]),                                                 // Q.U.I.V.E.R. (shiny)
    (37517, &[C::Green]),                                                           // Kaiken (shiny)
    (37518, &[C::Blue]),                                                            // Trap of the Vile Spirit
    (37519, &[C::Purple, C::Pink]),                                                 // Snakeskin Shield (shiny)
    (37520, &[C::Green]),                                                           // Queen's Stinger (shiny)
    (37521, &[C::Yellow]),                                                          // Makakoyumi (shiny)
    (37675, &[C::Purple]),                                                          // Trap of the Vile Spirit (shiny)
    (37677, &[C::Green]),                                                           // K.I.D.D. Force 2.0
    (37678, &[C::Red]),                                                             // FFabulous FFlail
    (37679, &[C::Orange, C::Yellow]),                                               // Groovy Mango
    (37680, &[C::Orange]),                                                          // Baked Bow
    (37681, &[C::Blue]),                                                            // Caduceus Of Enlightened Chaos
    (37682, &[C::Red, C::Green]),                                                   // Blade of Blooming
    (37689, &[C::Black]),                                                           // Fool's Prism
    (37691, &[C::White]),                                                           // Eggshell Carapace
    (37692, &[C::Orange]),                                                          // Carrotroot Vestments
    (37693, &[C::Orange]),                                                          // Fudgeclad Armor
    (38292, &[C::Purple]),                                                          // Fractured Gemstone Wakizashi (shiny)
    (38293, &[C::Purple, C::Pink]),                                                 // Poison Fang Dagger (shiny)
    (38294, &[C::Black]),                                                           // Scholar's Seal (shiny)
    (38295, &[C::Blue, C::Black]),                                                  // The Forgotten Crown (shiny)
    (38296, &[C::Orange]),                                                          // Brambletooth Tachi (shiny)
    (38297, &[C::Cyan, C::Blue]),                                                   // Oryx's Escutcheon (shiny)
    (38298, &[C::Red, C::Blue]),                                                    // Chaotic Scripture (shiny)
    (38299, &[C::Red, C::Pink]),                                                    // Gambler's Fate (shiny)
    (38500, &[C::Blue]),                                                            // Genesis Spell (shiny)
    (38501, &[C::Yellow, C::Purple]),                                               // Ballistic Star (shiny)
    (38502, &[C::Green]),                                                           // Orb of Sweet Demise (shiny)
    (38515, &[C::Yellow, C::Blue]),                                                 // Incubation Mace (shiny)
    (38520, &[C::Black]),                                                           // Scepter of Fulmination (shiny)
    (38522, &[C::Green]),                                                           // Wand of the Bulwark (shiny)
    (38525, &[C::Pink]),                                                            // Cloak of Refraction (shiny)
    (38528, &[C::Orange, C::Yellow]),                                               // Steam Pipe (shiny)
    (38529, &[C::Blue]),                                                            // Mighty Stein (shiny)
    (38530, &[C::Red, C::Yellow]),                                                  // Ring of the Pyramid (shiny)
    (38543, &[C::Orange]),                                                          // Bramble Bow (shiny)
    (38544, &[C::Red, C::Cyan, C::Blue, C::Pink]),                                  // Corsair Ring (shiny)
    (38545, &[C::Red]),                                                             // Jade Storm (shiny)
    (38546, &[C::Red, C::Pink]),                                                    // Leaf Dragon Hide Armor (shiny)
    (38547, &[C::White]),                                                           // Brain Cube (shiny)
    (38548, &[C::Red]),                                                             // Barnacle Basher (shiny)
    (38549, &[C::White]),                                                           // Valor (shiny)
    (38551, &[C::Pink, C::White]),                                                  // St. Abraham's Wand (shiny)
    (38553, &[C::Blue]),                                                            // Coral Venom Trap (shiny)
    (38554, &[C::Black]),                                                           // Fungal Breastplate (shiny)
    (38555, &[C::Red, C::Purple, C::Pink]),                                         // Spider's Eye Ring (shiny)
    (38556, &[C::Orange, C::White]),                                                // Pharaoh's Requiem (shiny)
    (38582, &[C::Yellow]),                                                          // Venerable Doom Bow
    (38583, &[C::Yellow]),                                                          // Venerable Ancient Stone Sword
    (38584, &[C::Orange, C::Yellow, C::Purple]),                                    // Venerable Staff of the Crystal Serpent
    (38585, &[C::Yellow, C::Purple]),                                               // Venerable Spirit Dagger
    (38586, &[C::Yellow, C::Cyan, C::Blue]),                                        // Venerable Crystal Wand
    (38587, &[C::Green]),                                                           // Venerable Doku No Ken
    (38588, &[C::Yellow]),                                                          // Venerable Resurrected Warrior's Armor
    (38589, &[C::Yellow]),                                                          // Venerable Robe of the Mad Scientist
    (38590, &[C::Yellow, C::Purple, C::Pink]),                                      // Venerable Coral Silk Armor
    (38591, &[C::Yellow, C::Green]),                                                // Venerable Ring of the Sphinx
    (38592, &[C::Yellow, C::Cyan]),                                                 // Venerable Ring of the Nile
    (38593, &[C::Yellow]),                                                          // Venerable Ring of the Pyramid
    (38594, &[C::Yellow, C::Purple, C::Pink]),                                      // Decades Chronicle
    (39800, &[C::Cyan, C::Blue]),                                                   // Chilling Blow
    (39810, &[C::Cyan, C::Blue]),                                                   // Frigid Kris
    (39827, &[C::Cyan]),                                                            // Ice Sculptor's Chisel
    (39847, &[C::Cyan]),                                                            // Ice Sculptor's Pick
    (41481, &[C::Green]),                                                           // Cask Corslet (shiny)
    (41482, &[C::Black]),                                                           // Motivational Megaphone (shiny)
    (41484, &[C::White]),                                                           // Arcane Rapier (shiny)
    (41485, &[C::Red]),                                                             // Ghostly Prism (shiny)
    (41486, &[C::Black]),                                                           // Bracer of the Guardian (shiny)
    (41488, &[C::Red]),                                                             // Perennial Cranium (shiny)
    (41652, &[C::Cyan]),                                                            // Frost Storm Bow
    (41654, &[C::Cyan]),                                                            // Snow Branch
    (41656, &[C::Cyan, C::Blue, C::White]),                                         // Snowflake Blade
    (41739, &[C::Pink]),                                                            // Eggsponential Scepter
    (41740, &[C::Orange, C::Yellow]),                                               // Marionette Ravager
    (41742, &[C::Red, C::Orange]),                                                  // Kyuuketsuki Hitogoroshi
    (41744, &[C::Blue]),                                                            // Spectral Sword
    (41746, &[C::Red]),                                                             // Spider Silk Bow
    (41749, &[C::Orange]),                                                          // Elder Heartwood Staff
    (41751, &[C::Black]),                                                           // Wand of Hidden Knowledge
    (41808, &[C::Red]),                                                             // Legion Elite Robe
    (41809, &[C::Red]),                                                             // Legion Elite Leather Armor
    (41810, &[C::Red]),                                                             // Legion Elite Plate Armor
    (41811, &[C::Red]),                                                             // Legion Elite Dagger
    (41813, &[C::Red]),                                                             // Legion Elite Bow
    (41816, &[C::Red]),                                                             // Legion Elite Staff
    (41818, &[C::Red]),                                                             // Legion Elite Wand
    (41820, &[C::Red]),                                                             // Legion Elite Sword
    (41822, &[C::Red]),                                                             // Legion Elite Katana
    (41824, &[C::Red]),                                                             // Legion Elite Cloak
    (41827, &[C::Red]),                                                             // Legion Elite Quiver
    (41829, &[C::Red]),                                                             // Legion Elite Spell
    (41831, &[C::Red]),                                                             // Legion Elite Tome
    (41832, &[C::Red, C::Black]),                                                   // Legion Elite Helm
    (41833, &[C::Red]),                                                             // Legion Elite Shield
    (41835, &[C::Red]),                                                             // Legion Elite Seal
    (41836, &[C::Red]),                                                             // Legion Elite Poison
    (41837, &[C::White]),                                                           // Legion Elite Skull
    (41838, &[C::Red]),                                                             // Legion Elite Scepter
    (41839, &[C::Red]),                                                             // Legion Elite Star
    (41841, &[C::Red]),                                                             // Legion Elite Wakizashi
    (41843, &[C::Red]),                                                             // Legion Elite Sheath
    (41845, &[C::Red, C::Black]),                                                   // Legion Elite Trap
    (41846, &[C::Red]),                                                             // Legion Elite Drums
    (41847, &[C::Red]),                                                             // Legion Elite Orb
    (41848, &[C::Red]),                                                             // Legion Elite Prism
    (41849, &[C::Red]),                                                             // Legion Elite Mace
    (42085, &[C::Orange]),                                                          // Stone Pickaxe
    (42087, &[C::Black]),                                                           // Iron Pickaxe
    (42088, &[C::Green]),                                                           // Emerald Pickaxe
    (42089, &[C::Cyan]),                                                            // Diamond Pickaxe
    (42093, &[C::Black]),                                                           // Explorer's Shovel
    (42095, &[C::Black]),                                                           // Seeker's Chisel
    (42097, &[C::Black]),                                                           // Blacksmith Hammer
    (42099, &[C::Black]),                                                           // Metal Tray
    (42101, &[C::Red]),                                                             // Dynamite
    (42103, &[C::Orange, C::Yellow]),                                               // Glowing Torch
    (42278, &[C::Orange]),                                                          // The Crimson Blade
    (42280, &[C::Red]),                                                             // Blood Coated Dirk
    (42282, &[C::Red]),                                                             // Ceremonial Wand
    (42284, &[C::Red]),                                                             // Blood Siphoning Katana
    (42286, &[C::Red]),                                                             // Occult Bow
    (42289, &[C::Red]),                                                             // Scepter of the Transgressor
    (42290, &[C::Red, C::Orange]),                                                  // Esoteric Buckler
    (42292, &[C::Red]),                                                             // Scarlet Etched Branch
    (42294, &[C::Red]),                                                             // Blood Ritual Tools
    (42298, &[C::Red]),                                                             // Sacramental Crossbow
    (42301, &[C::Red]),                                                             // The Hemomancer's Ring
    (42352, &[C::Blue]),                                                            // Elderfrost Keepsake
    (42353, &[C::Blue]),                                                            // Winter's Dire Kiss
    (42354, &[C::Blue]),                                                            // Frozen Whisper
    (42355, &[C::Cyan, C::Blue]),                                                   // Icebreaker Maul
    (42356, &[C::Blue]),                                                            // Frostfall Rod
    (44489, &[C::Black]),                                                           // Squidver Proc 1
    (44490, &[C::Black]),                                                           // Squidver Proc 2
    (44491, &[C::Black]),                                                           // Squidver Proc 3
    (44492, &[C::Black]),                                                           // Squidver Proc 4
    (44494, &[C::Red]),                                                             // Squidver
    (44831, &[C::Blue]),                                                            // Ring of Cubed Wisdom
    (44913, &[C::Purple]),                                                          // Morning Square
    (44916, &[C::Blue]),                                                            // The Triangle
    (46071, &[C::Blue]),                                                            // Esben's Shaman Attire
    (46072, &[C::Blue]),                                                            // Esben's Wedding Ring
    (47907, &[C::Pink]),                                                            // Ravenous Wand
    (47947, &[C::Blue, C::Purple]),                                                 // Rectangular Prism
    (47955, &[C::White]),                                                           // Cold Front
    (47977, &[C::Blue]),                                                            // Rift Rippers
    (47998, &[C::Blue, C::Purple]),                                                 // Obsidian Lyre
    (47999, &[C::Green, C::Cyan, C::Blue]),                                         // Shifting Shroud
    (48003, &[C::Red]),                                                             // Babel Blocks
    (48081, &[C::Orange]),                                                          // General's Arsenal
    (48120, &[C::Black]),                                                           // Stoneborn Husk
    (48129, &[C::White]),                                                           // Fossilized Skull
    (48139, &[C::Purple]),                                                          // Wrathful Conduit
    (48140, &[C::Red]),                                                             // Big Berdtha
    (48142, &[C::Orange]),                                                          // Scary Stories
    (48143, &[C::White]),                                                           // Barnacle Shell
    (48144, &[C::Red]),                                                             // Skeletal Sigilpede
    (48154, &[C::Blue]),                                                            // Laser Rifle
    (48890, &[C::Red]),                                                             // Teratoma
    (49468, &[C::Red, C::Orange]),                                                  // Clockwork Repeater
    (49469, &[C::Red]),                                                             // Mechanical Kogbold Limb
    (49470, &[C::Orange, C::Yellow]),                                               // Atavistic Soul Sabre
    (49471, &[C::Yellow]),                                                          // Socket Blade
    (49540, &[C::Red]),                                                             // Trick Scepter ADMIN
    (49640, &[C::Black]),                                                           // Pirate's Artillery
    (49690, &[C::Orange]),                                                          // Kogbold Cower Shield
    (49693, &[C::Black]),                                                           // Scepter of Rust
    (49694, &[C::Orange, C::Yellow]),                                               // Brain Cube
    (49695, &[C::Black]),                                                           // Chain Dagger
    (49696, &[C::Orange]),                                                          // Laser Pointer
    (50307, &[C::Black]),                                                           // Kogbold Multitool
    (51675, &[C::Cyan, C::White]),                                                  // Helm of the Juggernaut (shiny)
    (51676, &[C::Red]),                                                             // Skull of Endless Torment (shiny)
    (51677, &[C::Blue, C::Purple, C::White]),                                       // Corruption Cutter (shiny)
    (51678, &[C::Cyan, C::Purple]),                                                 // Warmonger (shiny)
    (51679, &[C::Blue]),                                                            // Quiver of Shadows (shiny)
    (51680, &[C::Blue]),                                                            // Amber Encrusted Helmet (shiny)
    (51746, &[C::Cyan, C::Blue, C::White]),                                         // Helm of the Juggernaut - Midas (shiny)
    (52022, &[C::Blue]),                                                            // Splatter-proof Apron
    (52023, &[C::White]),                                                           // Reinforced Apron
    (52024, &[C::Red]),                                                             // Apron of Conjuring
    (52064, &[C::Red, C::Orange, C::Purple]),                                       // Foramite Staff (shiny)
    (52066, &[C::Orange]),                                                          // Blazon Bow (shiny)
    (52068, &[C::White]),                                                           // Dueling Daggers (shiny)
    (52070, &[C::Blue]),                                                            // Fire Blade (shiny)
    (52253, &[C::White]),                                                           // Throwing Knives
    (52254, &[C::Red]),                                                             // Acrobat's Edge
    (52255, &[C::Orange]),                                                          // Lion Tamer
    (52256, &[C::Red]),                                                             // Dreamcaster
    (52257, &[C::Red, C::Blue]),                                                    // Ringmaster's Bow
    (52258, &[C::Red, C::Yellow, C::Black]),                                        // Carnival's Conjurer
    (53182, &[C::Yellow, C::Green]),                                                // Snake Eye Ring
    (53183, &[C::Yellow]),                                                          // Spider's Eye Ring
    (53184, &[C::Green]),                                                           // Poison Fang Dagger
    (53185, &[C::White]),                                                           // Doom Bow
    (53186, &[C::Red]),                                                             // Staff of Extreme Prejudice
    (53187, &[C::White]),                                                           // Cloak of the Planewalker
    (53188, &[C::Yellow, C::White]),                                                // Pirate King's Cutlass
    (53189, &[C::Green]),                                                           // Doku No Ken
    (53190, &[C::Orange]),                                                          // Leaf Bow
    (53191, &[C::Red]),                                                             // Skull of Endless Torment
    (53192, &[C::Green]),                                                           // Leaf Draon Hide Armor
    (53193, &[C::Blue]),                                                            // Water Dragon Silk Robe
    (53194, &[C::Orange]),                                                          // Fire Dragon Battle Armor
    (53195, &[C::Yellow, C::Pink]),                                                 // Sullen Blade
    (53196, &[C::Black]),                                                           // The Forgotten Crown
    (53197, &[C::Pink]),                                                            // The Twilight Gemstone
    (53198, &[C::Orange]),                                                          // Bracer of the Guardian
    (53199, &[C::Red]),                                                             // Demon Blade
    (53212, &[C::White]),                                                           // Adventurer's Scarf (shiny)
    (53213, &[C::Green, C::Cyan, C::Blue]),                                         // Torrential Staff (shiny)
    (53214, &[C::Green]),                                                           // Celestial Recurve (shiny)
    (53215, &[C::Green]),                                                           // Mace of the Pumpkin Effigy (shiny)
    (53216, &[C::Orange, C::Yellow]),                                               // Pirate's Artillery (shiny)
    (53217, &[C::Red]),                                                             // Skull of Restless Souls (shiny)
    (53218, &[C::Blue]),                                                            // Doom's Emblem (shiny)
    (53219, &[C::Black]),                                                           // Cavalry Lance (shiny)
    (53220, &[C::Black]),                                                           // Cloak of the Deep (shiny)
    (53221, &[C::Cyan, C::Blue, C::Purple]),                                        // Evolutionary Records (shiny)
    (53222, &[C::Blue]),                                                            // Pollen Incendiary (shiny)
    (53223, &[C::Green, C::Pink]),                                                  // Bloodbath Blade (shiny)
    (53224, &[C::Pink]),                                                            // Runes of Knowledge (shiny)
    (53801, &[C::Yellow]),                                                          // Boomerang Blades
    (53818, &[C::Red]),                                                             // Hovering Spellblade
    (53819, &[C::Orange, C::Yellow, C::Black]),                                     // Seismic Flail
    (53820, &[C::Orange]),                                                          // Hookblade Tachi
    (53821, &[C::Yellow, C::Green]),                                                // Acidic Aspergillum
    (53822, &[C::Orange, C::Yellow]),                                               // Harpoon Longbow
    (53826, &[C::Pink]),                                                            // Legacy Coral Bow
    (53827, &[C::Pink]),                                                            // Legacy Coral Venom Trap
    (53828, &[C::Pink]),                                                            // Legacy Coral Silk Armor
    (53829, &[C::Orange, C::Pink]),                                                 // Legacy Coral Ring
    (53831, &[C::Blue]),                                                            // Coral Bow (shiny)
    (53832, &[C::Blue]),                                                            // Coral Venom Trap (shiny)
    (53833, &[C::Blue]),                                                            // Coral Silk Armor (shiny)
    (53834, &[C::Green, C::Cyan, C::Blue]),                                         // Coral Ring (shiny)
    (54896, &[C::Blue]),                                                            // Hydroflow Cloak
    (54899, &[C::Blue]),                                                            // Hydroflow Quiver
    (54901, &[C::Blue]),                                                            // Hydroflow Spell
    (54903, &[C::Blue]),                                                            // Hydroflow Tome
    (54904, &[C::Blue]),                                                            // Hydroflow Helm
    (54905, &[C::Blue]),                                                            // Hydroflow Shield
    (54907, &[C::Blue]),                                                            // Hydroflow Seal
    (54908, &[C::Blue]),                                                            // Hydroflow Poison
    (54909, &[C::Blue]),                                                            // Hydroflow Skull
    (54910, &[C::Blue]),                                                            // Hydroflow Scepter
    (54911, &[C::Blue]),                                                            // Hydroflow Star
    (54913, &[C::Blue]),                                                            // Hydroflow Wakizashi
    (54915, &[C::Blue]),                                                            // Hydroflow Sheath
    (54917, &[C::Blue]),                                                            // Hydroflow Trap
    (54918, &[C::Blue]),                                                            // Hydroflow Singing Glass
    (54919, &[C::Blue]),                                                            // Hydroflow Orb
    (54920, &[C::Blue]),                                                            // Hydroflow Prism
    (54921, &[C::Blue]),                                                            // Hydroflow Mace
    (54923, &[C::Blue]),                                                            // Hydroflow Sigil
    (55381, &[C::Orange]),                                                          // Beekeeper's Flamethrower
    (55382, &[C::Orange, C::Green]),                                                // Hama Yumi
    (55383, &[C::Cyan, C::Purple]),                                                 // Crystallized Worm Spellblade
    (55409, &[C::Orange, C::Blue, C::Purple]),                                      // Igneous Starblossom
    (55414, &[C::Red, C::Orange]),                                                  // Combcutter Kunai
    (55416, &[C::Blue]),                                                            // Excubicur
    (55418, &[C::Cyan, C::Blue]),                                                   // Thousand Shot (shiny)
    (55420, &[C::Yellow]),                                                          // Superior Mask of Anubis
    (55421, &[C::Yellow]),                                                          // Superior Mask of Lightning
    (55422, &[C::Yellow]),                                                          // Superior Mask of Cnidaria
    (55423, &[C::Yellow]),                                                          // Superior Mask of Mucus
    (56435, &[C::Orange]),                                                          // Neo Sun's Judgement
    (56436, &[C::Orange, C::Yellow, C::Purple]),                                    // Neo Blazon Bow
    (56437, &[C::Blue]),                                                            // Neo Laser Rifle
    (56451, &[C::Purple]),                                                          // Neo Foramite Staff
    (56452, &[C::Red]),                                                             // Neo Comet of Calamity
    (56453, &[C::Orange, C::Yellow]),                                               // Neo Gaseous Glaive
    (56454, &[C::Green, C::Blue]),                                                  // Neo Acidic Slasher
    (56455, &[C::Red]),                                                             // Neo Fire Blade
    (56456, &[C::Blue]),                                                            // Neo Moonbeam Blade
    (56457, &[C::Green]),                                                           // Neo Corrosion Cutter
    (56458, &[C::Blue]),                                                            // Neo Dueling Daggers
    (56459, &[C::Orange, C::Yellow, C::Purple]),                                    // Neo Warlord Wand
    (56460, &[C::Blue]),                                                            // Neo Snowblind Wand
    (56461, &[C::Purple]),                                                          // Neo Loaded Core
    (56462, &[C::Yellow, C::Purple]),                                               // Neo Entropy Reactor
    (56463, &[C::Red, C::Yellow, C::Blue, C::Purple]),                              // Neo Reality Reactor
    (56464, &[C::Cyan, C::Blue, C::Purple]),                                        // Neo Fitted Protective Matrix
    (56465, &[C::Cyan, C::Blue, C::Purple]),                                        // Neo Magic Protective Matrix
    (56466, &[C::Cyan, C::Blue, C::Purple]),                                        // Neo Heavy Protective Matrix
    (56467, &[C::Purple]),                                                          // Neo Alien Core: Power
    (56468, &[C::Yellow, C::Purple]),                                               // Neo Alien Core: Warp
    (56469, &[C::Green, C::Purple]),                                                // Neo Alien Core: Corrosion
    (56470, &[C::Blue, C::Purple]),                                                 // Neo Alien Core: Dark Matter
    (57113, &[C::Pink]),                                                            // Blooming Bouquet Staff
    (57114, &[C::Pink]),                                                            // Eternal Bloom Wand
    (57115, &[C::Pink]),                                                            // Blossom Bow
    (57116, &[C::Pink]),                                                            // Petal Strike Sword
    (57117, &[C::White]),                                                           // Rosebite Dagger
    (57118, &[C::Pink]),                                                            // Floral Edge Katana
    (57126, &[C::Green]),                                                           // Leaf Woven Robe
    (57127, &[C::Pink]),                                                            // Jacket Of Blossoms
    (57128, &[C::Pink]),                                                            // Floral Guard Armor
    (57129, &[C::Green, C::Pink]),                                                  // Ring Of Radiant Petals
    (57471, &[C::Orange]),                                                          // Titan's Heart
    (59893, &[C::Red, C::Orange, C::Yellow, C::Green, C::Cyan, C::Blue]),           // Eden's Embrace
    (63770, &[C::Pink]),                                                            // Sweettreats Bow
    (63772, &[C::Cyan]),                                                            // Sweettreats Staff
    (63774, &[C::Pink]),                                                            // Sweettreats Wand
    (63775, &[C::Red, C::Yellow, C::Green, C::Cyan, C::Blue]),                      // Sweettreats Katana
    (63790, &[C::Red]),                                                             // Sweettreats Ring
    (63867, &[C::White]),                                                           // Retrowinds Dagger
    (63868, &[C::White]),                                                           // Retrowinds Bow
    (63869, &[C::White]),                                                           // Retrowinds Staff
    (63870, &[C::White]),                                                           // Retrowinds Wand
    (63871, &[C::White]),                                                           // Retrowinds Sword
    (63872, &[C::White]),                                                           // Retrowinds Katana
    (63880, &[C::White]),                                                           // Retrowinds Robe
    (63881, &[C::White]),                                                           // Retrowinds Leather Armor
    (63882, &[C::White]),                                                           // Retrowinds Heavy Armor
    (63900, &[C::Orange, C::Blue]),                                                 // Sweettreats Sword
    (63902, &[C::Orange]),                                                          // Sweettreats Dagger
    (65056, &[C::Orange]),                                                          // Staff of Rich History
    (65057, &[C::Orange]),                                                          // Entrancing Hourglass
    (65058, &[C::Orange]),                                                          // Traditional Blouse
    (65059, &[C::Orange]),                                                          // Bronze Pocketwatch
    (65339, &[C::Red]),                                                             // Trick Mace
    (65441, &[C::Yellow, C::Pink, C::White]),                                       // Eggstatic Conductor
    (65504, &[C::Yellow]),                                                          // Divinity (shiny)
    (65505, &[C::Purple, C::White]),                                                // Lumiaire (shiny)
    (65506, &[C::Cyan, C::Blue, C::Purple]),                                        // Superior (shiny)
    (65507, &[C::Yellow, C::Purple]),                                               // Enforcer (shiny)
    (65508, &[C::Pink]),                                                            // Avarice (shiny)
    (65509, &[C::Blue]),                                                            // Bow of the Void (shiny)
    (65510, &[C::Yellow]),                                                          // Hivemaster Helm (shiny)
    (65511, &[C::Cyan, C::Blue]),                                                   // Laser Pointer (shiny)
    (65512, &[C::Purple, C::Pink]),                                                 // The Twilight Gemstone (shiny)
    (65513, &[C::Green]),                                                           // Star of Enlightenment (shiny)
    (65514, &[C::Black]),                                                           // Doom Bow (shiny)
    (65515, &[C::Cyan, C::White]),                                                  // Cloak of the Planewalker (shiny)
    (65516, &[C::White]),                                                           // Crystal Sword (shiny)
    (65517, &[C::White]),                                                           // Robe of the Mad Scientist (shiny)
    (65518, &[C::Pink, C::White]),                                                  // Tome of Purification (shiny)
    (65531, &[C::Yellow]),                                                          // Kendo Stick (shiny)
];
