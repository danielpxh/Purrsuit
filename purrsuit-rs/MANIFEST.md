# Purrsuit asset and data manifest

Generated 2026-12-21T14:34:34Z by `tools/manifest.py`. 115 of 115 items have a Rust counterpart.

The HTML build ships no image or sound files: every sprite is drawn with canvas code and every sound is synthesised. So the inventory below lists code-defined assets (draw routines, sound recipes, music, data tables, fonts and the save format) with where each lives in both builds. File hashes for both builds are at the end and in MANIFEST.json.

## Sprites (35)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| renderWorldCache | purrsuit/src/03_art.js:19 | src/art.rs:11 | static city layer: tiles, building shadows, low props |
| drawTile | purrsuit/src/03_art.js:39 | src/art.rs:50 | 13 tile types incl. water, pier, crossings |
| drawBuilding | purrsuit/src/03_art.js:145 | src/art.rs:294 | houses, shops, bank, jewel store, awnings, signs, windows |
| drawShopGoods | purrsuit/src/03_art.js:403 | src/art.rs:1063 | per-shop window displays |
| drawShopIcon | purrsuit/src/03_art.js:290 | src/art.rs:671 | big picture of each shop's goods on its roof board |
| drawAwning | purrsuit/src/03_art.js:274 | src/art.rs:582 | shop awnings: stripe, solid, canopy, rainbow |
| sign | purrsuit/src/03_art.js:435 | src/art.rs:1255 | shop name boards |
| drawFish | purrsuit/src/03_art.js:441 | src/art.rs:1266 | fish pickup, fish stall goods, fish-treat icon |
| drawPropShadow | purrsuit/src/03_art.js:449 | src/art.rs:1289 |  |
| drawProp | purrsuit/src/03_art.js:455 | src/art.rs:1300 | low props: benches, bins, hydrants, crates, boxes, bushes, planters, fountains |
| drawTallProp | purrsuit/src/03_art.js:553 | src/art.rs:1532 | trees, lamps (lit at night), traffic lights, stalls, signs |
| drawCarBody | purrsuit/src/03_art.js:587 | src/art.rs:1620 | car, taxi, van, bus; headlights at night; brake lights |
| makeLook | purrsuit/src/03_art.js:618 | src/art.rs:1708 | random citizen looks per role |
| drawHat | purrsuit/src/03_art.js:637 | src/art.rs:1786 | caps, beanies, rain hat, beret, Magpie hat |
| drawHair | purrsuit/src/03_art.js:649 | src/art.rs:1850 | 8 hair styles |
| torsoFill | purrsuit/src/03_art.js:667 | src/art.rs:1922 | hoodie, coat, stripes |
| drawHuman | purrsuit/src/03_art.js:677 | src/art.rs:1947 | people: front, back, side; carry items; scooter; booked/cuffed |
| drawCat | purrsuit/src/03_art.js:827 | src/art.rs:2362 | Officer Whiskers: 4 facings, walk cycle, pounce, sneak, dizzy, zoomies |
| drawCatEars | purrsuit/src/03_art.js:803 | src/art.rs:2301 |  |
| drawCatCap | purrsuit/src/03_art.js:815 | src/art.rs:2338 | police cap with badge |
| drawHiddenCat | purrsuit/src/03_art.js:938 | src/art.rs:2712 | cat hiding in box or bush |
| drawPigeon | purrsuit/src/03_art.js:951 | src/art.rs:2748 | idle, pecking, flying |
| drawLitter | purrsuit/src/03_art.js:966 | src/art.rs:2796 | wrappers, cans, cups |
| drawPortrait | purrsuit/src/03_art.js:974 | src/art.rs:1947 | briefing portraits: drawn with draw_human from src/ui.rs (Ui::draw_brief) |
| setCatLook | purrsuit/src/03_art.js:801 | src/art.rs:2297 | coat colours |
| drawHUD (all HUD widgets) | purrsuit/src/06_game.js:699 | src/game.rs:2390 | timer, trust bar, quota paws, boss panel, clock-out pill, score/combo, minimap, ability buttons, toasts, tips, arrows, banner |
| drawQTE | purrsuit/src/06_game.js:699 | src/game.rs:2841 | struggle meter |
| drawMinimap / renderMinimap | purrsuit/src/06_game.js:67 | src/game.rs:2346 |  |
| drawLighting | purrsuit/src/06_game.js:689 | src/game.rs:2279 | night darkness with light holes plus additive lamp glows |
| drawDecals | purrsuit/src/06_game.js:660 | src/game.rs:2032 | graffiti, reports, pickups, marbles |
| drawOverheads | purrsuit/src/06_game.js:686 | src/game.rs:2175 | awareness rings, ! marks, speech bubbles |
| drawCatFull | purrsuit/src/06_game.js:680 | src/game.rs:1983 | trail, cooldown ring, stamina pie, dizzy stars |
| FX particles | purrsuit/src/05_fx.js:2 | src/fx.rs:50 | dust, sparks, puffs, smoke, sweat, hearts, stars, confetti, feathers, spray, rings, paper, coins, floating text |
| title badge + cat (UI.animTitle) | purrsuit/src/07_ui.js:133 | src/ui.rs:563 |  |
| svgStar / svgFish (menu icons) | purrsuit/src/07_ui.js:2 | src/art.rs:1266 | menu icons: stars drawn with Canvas::star5, fish with draw_fish |

## Sounds (33)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| step | purrsuit/src/01_core.js:193 | src/audio.rs:680 | synthesised (Web Audio in HTML, software mixer in Rust) |
| pounce | purrsuit/src/01_core.js:105 | src/audio.rs:681 | synthesised (Web Audio in HTML, software mixer in Rust) |
| windup | purrsuit/src/01_core.js:197 | src/audio.rs:685 | synthesised (Web Audio in HTML, software mixer in Rust) |
| land | purrsuit/src/01_core.js:198 | src/audio.rs:686 | synthesised (Web Audio in HTML, software mixer in Rust) |
| tackle | purrsuit/src/01_core.js:199 | src/audio.rs:690 | synthesised (Web Audio in HTML, software mixer in Rust) |
| book | purrsuit/src/01_core.js:203 | src/audio.rs:695 | synthesised (Web Audio in HTML, software mixer in Rust) |
| ticket | purrsuit/src/01_core.js:204 | src/audio.rs:700 | synthesised (Web Audio in HTML, software mixer in Rust) |
| coin | purrsuit/src/01_core.js:205 | src/audio.rs:705 | synthesised (Web Audio in HTML, software mixer in Rust) |
| litter | purrsuit/src/01_core.js:206 | src/audio.rs:709 | synthesised (Web Audio in HTML, software mixer in Rust) |
| wrong | purrsuit/src/01_core.js:207 | src/audio.rs:713 | synthesised (Web Audio in HTML, software mixer in Rust) |
| alert | purrsuit/src/01_core.js:208 | src/audio.rs:717 | synthesised (Web Audio in HTML, software mixer in Rust) |
| report | purrsuit/src/01_core.js:209 | src/audio.rs:721 | synthesised (Web Audio in HTML, software mixer in Rust) |
| alarm | purrsuit/src/01_core.js:210 | src/audio.rs:726 | synthesised (Web Audio in HTML, software mixer in Rust) |
| honk | purrsuit/src/01_core.js:211 | src/audio.rs:731 | synthesised (Web Audio in HTML, software mixer in Rust) |
| spray | purrsuit/src/01_core.js:212 | src/audio.rs:738 | synthesised (Web Audio in HTML, software mixer in Rust) |
| whistle | purrsuit/src/01_core.js:213 | src/audio.rs:744 | synthesised (Web Audio in HTML, software mixer in Rust) |
| smoke | purrsuit/src/01_core.js:214 | src/audio.rs:750 | synthesised (Web Audio in HTML, software mixer in Rust) |
| flap | purrsuit/src/01_core.js:215 | src/audio.rs:754 | synthesised (Web Audio in HTML, software mixer in Rust) |
| qtick | purrsuit/src/01_core.js:216 | src/audio.rs:762 | synthesised (Web Audio in HTML, software mixer in Rust) |
| qhit | purrsuit/src/01_core.js:217 | src/audio.rs:763 | synthesised (Web Audio in HTML, software mixer in Rust) |
| qmiss | purrsuit/src/01_core.js:218 | src/audio.rs:767 | synthesised (Web Audio in HTML, software mixer in Rust) |
| ui | purrsuit/src/01_core.js:219 | src/audio.rs:768 | synthesised (Web Audio in HTML, software mixer in Rust) |
| uiok | purrsuit/src/01_core.js:220 | src/audio.rs:769 | synthesised (Web Audio in HTML, software mixer in Rust) |
| star | purrsuit/src/01_core.js:221 | src/audio.rs:773 | synthesised (Web Audio in HTML, software mixer in Rust) |
| catnip | purrsuit/src/01_core.js:222 | src/audio.rs:777 | synthesised (Web Audio in HTML, software mixer in Rust) |
| splash | purrsuit/src/01_core.js:223 | src/audio.rs:782 | synthesised (Web Audio in HTML, software mixer in Rust) |
| slip | purrsuit/src/01_core.js:224 | src/audio.rs:783 | synthesised (Web Audio in HTML, software mixer in Rust) |
| win | purrsuit/src/01_core.js:225 | src/audio.rs:784 | synthesised (Web Audio in HTML, software mixer in Rust) |
| lose | purrsuit/src/01_core.js:226 | src/audio.rs:789 | synthesised (Web Audio in HTML, software mixer in Rust) |
| escape | purrsuit/src/01_core.js:227 | src/audio.rs:794 | synthesised (Web Audio in HTML, software mixer in Rust) |
| shout | purrsuit/src/01_core.js:228 | src/audio.rs:795 | synthesised (Web Audio in HTML, software mixer in Rust) |
| purr | purrsuit/src/01_core.js:229 | src/audio.rs:796 | synthesised (Web Audio in HTML, software mixer in Rust) |
| meow | purrsuit/src/01_core.js:170 | src/audio.rs:643 | pitched cat voice, spatialised |

## Musics (4)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| day | purrsuit/src/01_core.js:236 | src/audio.rs:165 | sequenced in the audio thread (Mood::Day) |
| night | purrsuit/src/01_core.js:249 | src/audio.rs:165 | sequenced in the audio thread (Mood::Night) |
| boss | purrsuit/src/00_head.html:7 | src/audio.rs:165 | sequenced in the audio thread (Mood::Boss) |
| menu | purrsuit/src/00_head.html:67 | src/audio.rs:165 | sequenced in the audio thread (Mood::Menu) |

## Fonts (3)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| LilitaOne-Regular.ttf | purrsuit/src/00_head.html (Google Fonts link) | assets/fonts/LilitaOne-Regular.ttf (embedded with include_bytes! in src/canvas.rs) | SIL Open Font License, see assets/fonts/OFL-*.txt |
| Nunito-Bold.ttf | purrsuit/src/00_head.html (Google Fonts link) | assets/fonts/Nunito-Bold.ttf (embedded with include_bytes! in src/canvas.rs) | SIL Open Font License, see assets/fonts/OFL-*.txt |
| Nunito-ExtraBold.ttf | purrsuit/src/00_head.html (Google Fonts link) | assets/fonts/Nunito-ExtraBold.ttf (embedded with include_bytes! in src/canvas.rs) | SIL Open Font License, see assets/fonts/OFL-*.txt |

## Datas (26)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| SHIFTS | purrsuit/src/06_game.js:2 | src/game.rs:33 |  |
| PATROL | purrsuit/src/06_game.js:9 | src/game.rs:40 |  |
| UPGRADES | purrsuit/src/06_game.js:10 | src/game.rs:48 |  |
| CRIMES | purrsuit/src/04_entities.js:2 | src/entities.rs:17 |  |
| THEMES | purrsuit/src/02_world.js:5 | src/world.rs:41 |  |
| SHOP_NAMES | purrsuit/src/02_world.js:4 | src/world.rs:27 |  |
| SHOP_GOODS | purrsuit/src/03_art.js:249 | src/art.rs:1039 |  |
| SHOP_LOOKS | purrsuit/src/03_art.js:251 | src/art.rs:645 |  |
| BLDG_COLORS | purrsuit/src/02_world.js:13 | src/world.rs:30 |  |
| ROOF_COLORS | purrsuit/src/02_world.js:14 | src/world.rs:31 |  |
| SKINS | purrsuit/src/03_art.js:613 | src/art.rs:1678 |  |
| HAIRS | purrsuit/src/03_art.js:614 | src/art.rs:1679 |  |
| SHIRTS | purrsuit/src/03_art.js:615 | src/art.rs:1680 |  |
| PANTS | purrsuit/src/03_art.js:616 | src/art.rs:1681 |  |
| CAT_LOOKS | purrsuit/src/03_art.js:795 | src/art.rs:2291 |  |
| CAT | purrsuit/src/03_art.js:793 | src/art.rs:2297 |  |
| BUBBLE_SAYS | purrsuit/src/04_entities.js:12 | src/entities.rs:31 |  |
| THEME_COLS | purrsuit/src/07_ui.js:4 | src/ui.rs:102 |  |
| TL | purrsuit/src/02_world.js:2 | src/world.rs:6 |  |
| T | purrsuit/src/01_core.js:3 | src/util.rs:5 |  |
| FH | purrsuit/src/03_art.js:2 | src/art.rs:8 |  |
| NBX | purrsuit/src/02_world.js:3 | src/world.rs:23 |  |
| INK | purrsuit/src/01_core.js:32 | src/util.rs:8 |  |
| SAVE_KEY | purrsuit/src/06_game.js:18 | src/save.rs:12 |  |
| mulberry32 (seeded city generator) | purrsuit/src/01_core.js:17 | src/util.rs:80 | tests/parity.rs checks all 5 shift cities tile-for-tile |
| world generator (World class) | purrsuit/src/02_world.js:16 | src/world.rs:112 |  |

## Saves (3)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| encodeSave (PURR1: code) | purrsuit/src/07_ui.js:6 | src/save.rs:163 | byte-identical to the HTML build (tests in src/save.rs) |
| decodeSave | purrsuit/src/07_ui.js:10 | src/save.rs:168 | accepts codes from the HTML build |
| localStorage purrsuit-save-v1 | purrsuit/src/06_game.js:18 | src/save.rs:181 | desktop: <SDL pref path>/purrsuit-save-v1.json, same JSON |

## Save-fields (11)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| unlocked | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| stars | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| best | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| fish | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| upg | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| patrolBest | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| sound | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| music | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| shake | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| seenCrimes | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |
| look | purrsuit/src/06_game.js:19 | src/save.rs:79 | same JSON key, same order; unknown keys are kept |

## File hashes: html build

| File | Bytes | SHA-256 |
|---|---:|---|
| purrsuit/design-notes.md | 3502 | `caee8ea0dfe418edc4dc5e557298cf465723bce948e58ceeeb289d1abb9ccbe1` |
| purrsuit/purrsuit.html | 263422 | `879bfee3c1676cee13921b2b7ac9f20e2030c667961993dccc1bce7a65b75394` |
| purrsuit/previews/cute-cat-photo-colors.png | 95593 | `0be0c47851b3603e3499dcefa89077bb3c258e69614c7791d9697010cf08564b` |
| purrsuit/previews/precinct-coat-and-save.png | 253883 | `f452a460dd06c5cdc7209e1099eba1d7a9987254e9a0cbae8314ac7ee09ed4a0` |
| purrsuit/previews/shop-fronts-html.png | 172765 | `93987c73c67c3b4f14c91122a6d930ece6fa30a46be7a513b74f9ef0ffe678d4` |
| purrsuit/previews/tabby-officer-whiskers.png | 99395 | `d67d6801547035f180cfadf5f4d65c9e42b0c4a2aadb178000604beae8d1f461` |
| purrsuit/previews/themed-shop-window.png | 402148 | `810a6512cbba751b763e6dab98e19829559f8ed3435bc4683520d3ceefa655cc` |
| purrsuit/src/00_head.html | 14253 | `d85125ec6b5e36f8e9129260992a5462502adbb1dd3373685b79c61c5f34c27f` |
| purrsuit/src/01_core.js | 21745 | `e11a687908153c81a3ccad8567df0ee27cc7d538c9184e2ddc53af309b0f5a6b` |
| purrsuit/src/02_world.js | 21209 | `5e6b19da5117e06b8ae4d7a99d53e3708bd7ae899ca7bed72d6fa7dba578f9ac` |
| purrsuit/src/03_art.js | 72965 | `28aba89e815fe4ae88a382131790b12b0cdd54da379cb7ddf07bae35d7deb1bd` |
| purrsuit/src/04_entities.js | 33448 | `82f43d5ac25f8b871e73dcabec65fb2f5e687c85ac5c3335b0e6351ff1bd7bbf` |
| purrsuit/src/05_fx.js | 5916 | `2c55189e267420c1b90bf7ed3fd1cddcf0e4e421fceb815194b6bfc2c85f67f9` |
| purrsuit/src/06_game.js | 69371 | `a5a67743b197f6c7b97668cbcf4cf560e2888f1bc7fc158aa8c976a6c222f02e` |
| purrsuit/src/07_ui.js | 24481 | `e099e1ab76f549bc99a23ec8710259861548d66c3ea64762f64d17ff357afcd1` |
| purrsuit/src/99_tail.html | 27 | `ae086d9e42383e9861bf2400ef412a8c7214cfd110b861f7fc4f465b994833cf` |
| purrsuit/src/build.sh | 169 | `b3bbaec2477345e27eb2ea68e215b455b27caf4d44e27da24bd97d80b71b5d50` |

## File hashes: rust port

| File | Bytes | SHA-256 |
|---|---:|---|
| purrsuit-rs/.gitignore | 42 | `b51ca43816f3affd335f842f648a536dabe46c3358e738469115721df1949db8` |
| purrsuit-rs/Cargo.lock | 8994 | `21d6d899cbeeef9451f5c3c7ae7d95d32ea93a6b8104b19af630c054936e722b` |
| purrsuit-rs/Cargo.toml | 486 | `02bf279ecd8a332972c71573c4cf01793ec57cebc3eef14167e0ca3f6761ac60` |
| purrsuit-rs/MANIFEST.json | 36230 | `cce6cc16673b36cae84bf6030c79ad6464bc0f4ecd8a10ef6efe98e635123118` |
| purrsuit-rs/MANIFEST.md | 19766 | `fbc40f0b85b31eecf26d22fd718fd370d9ebe446ebb0a5ee052abcfc7c244770` |
| purrsuit-rs/README.md | 5888 | `78ad5644096ff680e9fc3fa83c2cb8af92814b80edc9a827bcb802087e0eef6a` |
| purrsuit-rs/RELEASE_NOTES.md | 4247 | `51d5141876b8afdc8fc50790fff8507a97fdd277d30330e17ea64da3caeb131a` |
| purrsuit-rs/assets/fonts/LilitaOne-Regular.ttf | 26332 | `26ad0d77404141ff7af714353cdf23c980841829dd270fc26e6c2dfcf654bd6d` |
| purrsuit-rs/assets/fonts/Nunito-Bold.ttf | 125464 | `1a025dfce6e6e03bbe31ba82277ec5ed96df8b8dd58b3df6267269490b90b1dc` |
| purrsuit-rs/assets/fonts/Nunito-ExtraBold.ttf | 125416 | `c5776505c7b3df3c3ca763477b795d6bbc6517760bede0462ab77d1fb44954a6` |
| purrsuit-rs/assets/fonts/OFL-LilitaOne.txt | 4392 | `255d5debbb80eb2ea762644311f266a279e8778f00156655a516e2b7781a63e1` |
| purrsuit-rs/assets/fonts/OFL-Nunito.txt | 4385 | `580df76c95a1ec5ab878ceb25bb3d85c6a076804e9c970c8c6972aea775fdf65` |
| purrsuit-rs/examples/catshot.rs | 849 | `c128addb60ee9f7f8a972e456f5feacc3b65279d8062c667eee1f9295a2e6f7d` |
| purrsuit-rs/examples/shopshot.rs | 1268 | `32c6fc5722c869e30b5179a755b852d2301f9640bce889ebb25ff33743c7f004` |
| purrsuit-rs/screenshots/briefing.png | 437671 | `b30849c79ff210b9f142b29925b8682c45bb43fa5d411cb3887ee6fa657369de` |
| purrsuit-rs/screenshots/downtown-night.png | 940270 | `cc196ceb44cff3f18e683be43145591ca5e58943d8631bae2aa3330641b03a47` |
| purrsuit-rs/screenshots/html-build-title-for-comparison.png | 653213 | `28ab1daf5b1fe66b16d5426f0e6e6569b31469e16891874f37b015bd846801fa` |
| purrsuit-rs/screenshots/maple-street-play.png | 698638 | `ac44cce6a3f0a289c089c1249c7631329c388d1fb4a3edca1638d70629732772` |
| purrsuit-rs/screenshots/maple-street-results.png | 327540 | `8f630332404aa504786386052fe648aa1f90d5155b9315b1fa24efb656b08429` |
| purrsuit-rs/screenshots/maple-street-shops.png | 761306 | `898111d05fdf0c096a86a6a6c81a9a30071897cd6fd954f680716d2af0190bcc` |
| purrsuit-rs/screenshots/shop-fronts.png | 378084 | `8ba09630c0f8c04bb296d854c0f0cc2cf04437b21881ca95ef6e1ae01804e4f9` |
| purrsuit-rs/screenshots/title.png | 743025 | `87e1187a6280fe2fc727c10fc04d318da15d884f27d6a8a996de574d571634cf` |
| purrsuit-rs/src/art.rs | 99375 | `531837774c114625cb5a4a2d5ee883dc38234e38c6bd3ffdfd9f601267d357ba` |
| purrsuit-rs/src/audio.rs | 30821 | `726cefa0ca838674f0e77b6f7e692fd007f1991f7078d926ec75d00fdbe9ea02` |
| purrsuit-rs/src/canvas.rs | 23419 | `c2bb9052e40edac63d64a9d426047203a8b31d150769a9a57f112b7741705787` |
| purrsuit-rs/src/entities.rs | 55448 | `ecaa729379763e39f14ac611cd22612eaf9e401226b04aac61cfcd501fa6768f` |
| purrsuit-rs/src/fx.rs | 9924 | `4e7bfa6a1b45bb42b8852f43257c572cfa9362296cf38e5e0bb6d79a6de3b59f` |
| purrsuit-rs/src/game.rs | 114764 | `15a77984fc98984b29dced68cce5fffc96aaa1d326e42fb2adc208574ecda4bc` |
| purrsuit-rs/src/input.rs | 9928 | `a25662fc6d8201329af2cd3691551cc42b34647ba8991e3bfc16784f2dc225bd` |
| purrsuit-rs/src/lib.rs | 245 | `f934bcd5d4fb87e3098ab355112ae4f82dd242616ab2ab67b83a8e91ed4d4fdb` |
| purrsuit-rs/src/main.rs | 26461 | `8e8e02dc90c2c4e9583f26c2ffbe8990fb0aaf21cad8dfd14bda8becd8c1c2cc` |
| purrsuit-rs/src/save.rs | 7453 | `28d3acd93035e372f49bf5ef923f21a8de47280a8d2d018063716d89ecc2c6ce` |
| purrsuit-rs/src/sprites.rs | 4576 | `6bdbbda103a388f77926afeb2f027a6f005e25bf9b8e6cf9aff69add72fb040e` |
| purrsuit-rs/src/ui.rs | 47654 | `1bf9935561a73a3e1fcbf501b87dfb30b6bdbba2b0a2702868cc9bc05a577f5b` |
| purrsuit-rs/src/util.rs | 6031 | `f97b999d5e9a275870c0e3461334fd18ba140cc90afd2ab37af734bea9bb5a38` |
| purrsuit-rs/src/world.rs | 35600 | `155318de321f8f5db2cdbc112dd4b4b77457c40f25d995e2f0af27ba9d5e4aaf` |
| purrsuit-rs/tests/js_default_code.txt | 291 | `ee29e64ec353e8c3116f7509482172f096d916806734a6ca0085f1104d543f41` |
| purrsuit-rs/tests/js_layouts.json | 24513 | `794502ecaf975e65ef90056b6852d09509bd77f1b20d66b112440077fd733058` |
| purrsuit-rs/tests/js_progress_code.txt | 343 | `7f5b3d763697d3ef0b9556759c47b11244d5d6c6faad48cdbc39674e9af57689` |
| purrsuit-rs/tests/parity.rs | 2660 | `894b6c4869b1de476370680efe7601e05b57436ac08a9648278a6f800f1dbe64` |
| purrsuit-rs/tests/touch.rs | 3209 | `360471b65d0c38a90536bb13435290c9ad299b695627407e9c34419360fd3372` |
| purrsuit-rs/tools/js_reference.mjs | 2191 | `cc51d23f0b0b9397e8b7ae0c927f7a90f0cafb2504386beeb8a3c51dc58668d7` |
| purrsuit-rs/tools/manifest.py | 10902 | `ae29fc0b20d240b8e9189733d7b7edab497925cabfb80077b710fc8ba9292495` |
