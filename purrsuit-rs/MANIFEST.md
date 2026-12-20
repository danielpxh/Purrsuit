# Purrsuit asset and data manifest

Generated 2026-12-20T09:08:01Z by `tools/manifest.py`. 112 of 112 items have a Rust counterpart.

The HTML build ships no image or sound files: every sprite is drawn with canvas code and every sound is synthesised. So the inventory below lists code-defined assets (draw routines, sound recipes, music, data tables, fonts and the save format) with where each lives in both builds. File hashes for both builds are at the end and in MANIFEST.json.

## Sprites (33)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| renderWorldCache | purrsuit/src/03_art.js:19 | src/art.rs:11 | static city layer: tiles, building shadows, low props |
| drawTile | purrsuit/src/03_art.js:39 | src/art.rs:50 | 13 tile types incl. water, pier, crossings |
| drawBuilding | purrsuit/src/03_art.js:145 | src/art.rs:294 | houses, shops, bank, jewel store, awnings, signs, windows |
| drawShopGoods | purrsuit/src/03_art.js:242 | src/art.rs:593 | per-shop window displays |
| sign | purrsuit/src/03_art.js:270 | src/art.rs:766 | shop name boards |
| drawFish | purrsuit/src/03_art.js:276 | src/art.rs:777 | fish pickup, fish stall goods, fish-treat icon |
| drawPropShadow | purrsuit/src/03_art.js:284 | src/art.rs:800 |  |
| drawProp | purrsuit/src/03_art.js:290 | src/art.rs:811 | low props: benches, bins, hydrants, crates, boxes, bushes, planters, fountains |
| drawTallProp | purrsuit/src/03_art.js:388 | src/art.rs:1043 | trees, lamps (lit at night), traffic lights, stalls, signs |
| drawCarBody | purrsuit/src/03_art.js:422 | src/art.rs:1131 | car, taxi, van, bus; headlights at night; brake lights |
| makeLook | purrsuit/src/03_art.js:453 | src/art.rs:1219 | random citizen looks per role |
| drawHat | purrsuit/src/03_art.js:472 | src/art.rs:1297 | caps, beanies, rain hat, beret, Magpie hat |
| drawHair | purrsuit/src/03_art.js:484 | src/art.rs:1361 | 8 hair styles |
| torsoFill | purrsuit/src/03_art.js:502 | src/art.rs:1433 | hoodie, coat, stripes |
| drawHuman | purrsuit/src/03_art.js:512 | src/art.rs:1458 | people: front, back, side; carry items; scooter; booked/cuffed |
| drawCat | purrsuit/src/03_art.js:662 | src/art.rs:1873 | Officer Whiskers: 4 facings, walk cycle, pounce, sneak, dizzy, zoomies |
| drawCatEars | purrsuit/src/03_art.js:638 | src/art.rs:1812 |  |
| drawCatCap | purrsuit/src/03_art.js:650 | src/art.rs:1849 | police cap with badge |
| drawHiddenCat | purrsuit/src/03_art.js:773 | src/art.rs:2223 | cat hiding in box or bush |
| drawPigeon | purrsuit/src/03_art.js:786 | src/art.rs:2259 | idle, pecking, flying |
| drawLitter | purrsuit/src/03_art.js:801 | src/art.rs:2307 | wrappers, cans, cups |
| drawPortrait | purrsuit/src/03_art.js:809 | src/art.rs:1458 | briefing portraits: drawn with draw_human from src/ui.rs (Ui::draw_brief) |
| setCatLook | purrsuit/src/03_art.js:636 | src/art.rs:1808 | coat colours |
| drawHUD (all HUD widgets) | purrsuit/src/06_game.js:693 | src/game.rs:2323 | timer, trust bar, quota paws, boss panel, clock-out pill, score/combo, minimap, ability buttons, toasts, tips, arrows, banner |
| drawQTE | purrsuit/src/06_game.js:693 | src/game.rs:2733 | struggle meter |
| drawMinimap / renderMinimap | purrsuit/src/06_game.js:63 | src/game.rs:2279 |  |
| drawLighting | purrsuit/src/06_game.js:683 | src/game.rs:2212 | night darkness with light holes plus additive lamp glows |
| drawDecals | purrsuit/src/06_game.js:654 | src/game.rs:1965 | graffiti, reports, pickups, marbles |
| drawOverheads | purrsuit/src/06_game.js:680 | src/game.rs:2108 | awareness rings, ! marks, speech bubbles |
| drawCatFull | purrsuit/src/06_game.js:674 | src/game.rs:1916 | trail, cooldown ring, stamina pie, dizzy stars |
| FX particles | purrsuit/src/05_fx.js:2 | src/fx.rs:50 | dust, sparks, puffs, smoke, sweat, hearts, stars, confetti, feathers, spray, rings, paper, coins, floating text |
| title badge + cat (UI.animTitle) | purrsuit/src/07_ui.js:114 | src/ui.rs:544 |  |
| svgStar / svgFish (menu icons) | purrsuit/src/07_ui.js:2 | src/art.rs:777 | menu icons: stars drawn with Canvas::star5, fish with draw_fish |

## Sounds (33)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| step | purrsuit/src/01_core.js:173 | src/audio.rs:680 | synthesised (Web Audio in HTML, software mixer in Rust) |
| pounce | purrsuit/src/01_core.js:85 | src/audio.rs:681 | synthesised (Web Audio in HTML, software mixer in Rust) |
| windup | purrsuit/src/01_core.js:177 | src/audio.rs:685 | synthesised (Web Audio in HTML, software mixer in Rust) |
| land | purrsuit/src/01_core.js:178 | src/audio.rs:686 | synthesised (Web Audio in HTML, software mixer in Rust) |
| tackle | purrsuit/src/01_core.js:179 | src/audio.rs:690 | synthesised (Web Audio in HTML, software mixer in Rust) |
| book | purrsuit/src/01_core.js:183 | src/audio.rs:695 | synthesised (Web Audio in HTML, software mixer in Rust) |
| ticket | purrsuit/src/01_core.js:184 | src/audio.rs:700 | synthesised (Web Audio in HTML, software mixer in Rust) |
| coin | purrsuit/src/01_core.js:185 | src/audio.rs:705 | synthesised (Web Audio in HTML, software mixer in Rust) |
| litter | purrsuit/src/01_core.js:186 | src/audio.rs:709 | synthesised (Web Audio in HTML, software mixer in Rust) |
| wrong | purrsuit/src/01_core.js:187 | src/audio.rs:713 | synthesised (Web Audio in HTML, software mixer in Rust) |
| alert | purrsuit/src/01_core.js:188 | src/audio.rs:717 | synthesised (Web Audio in HTML, software mixer in Rust) |
| report | purrsuit/src/01_core.js:189 | src/audio.rs:721 | synthesised (Web Audio in HTML, software mixer in Rust) |
| alarm | purrsuit/src/01_core.js:190 | src/audio.rs:726 | synthesised (Web Audio in HTML, software mixer in Rust) |
| honk | purrsuit/src/01_core.js:191 | src/audio.rs:731 | synthesised (Web Audio in HTML, software mixer in Rust) |
| spray | purrsuit/src/01_core.js:192 | src/audio.rs:738 | synthesised (Web Audio in HTML, software mixer in Rust) |
| whistle | purrsuit/src/01_core.js:193 | src/audio.rs:744 | synthesised (Web Audio in HTML, software mixer in Rust) |
| smoke | purrsuit/src/01_core.js:194 | src/audio.rs:750 | synthesised (Web Audio in HTML, software mixer in Rust) |
| flap | purrsuit/src/01_core.js:195 | src/audio.rs:754 | synthesised (Web Audio in HTML, software mixer in Rust) |
| qtick | purrsuit/src/01_core.js:196 | src/audio.rs:762 | synthesised (Web Audio in HTML, software mixer in Rust) |
| qhit | purrsuit/src/01_core.js:197 | src/audio.rs:763 | synthesised (Web Audio in HTML, software mixer in Rust) |
| qmiss | purrsuit/src/01_core.js:198 | src/audio.rs:767 | synthesised (Web Audio in HTML, software mixer in Rust) |
| ui | purrsuit/src/01_core.js:199 | src/audio.rs:768 | synthesised (Web Audio in HTML, software mixer in Rust) |
| uiok | purrsuit/src/01_core.js:200 | src/audio.rs:769 | synthesised (Web Audio in HTML, software mixer in Rust) |
| star | purrsuit/src/01_core.js:201 | src/audio.rs:773 | synthesised (Web Audio in HTML, software mixer in Rust) |
| catnip | purrsuit/src/01_core.js:202 | src/audio.rs:777 | synthesised (Web Audio in HTML, software mixer in Rust) |
| splash | purrsuit/src/01_core.js:203 | src/audio.rs:782 | synthesised (Web Audio in HTML, software mixer in Rust) |
| slip | purrsuit/src/01_core.js:204 | src/audio.rs:783 | synthesised (Web Audio in HTML, software mixer in Rust) |
| win | purrsuit/src/01_core.js:205 | src/audio.rs:784 | synthesised (Web Audio in HTML, software mixer in Rust) |
| lose | purrsuit/src/01_core.js:206 | src/audio.rs:789 | synthesised (Web Audio in HTML, software mixer in Rust) |
| escape | purrsuit/src/01_core.js:207 | src/audio.rs:794 | synthesised (Web Audio in HTML, software mixer in Rust) |
| shout | purrsuit/src/01_core.js:208 | src/audio.rs:795 | synthesised (Web Audio in HTML, software mixer in Rust) |
| purr | purrsuit/src/01_core.js:209 | src/audio.rs:796 | synthesised (Web Audio in HTML, software mixer in Rust) |
| meow | purrsuit/src/01_core.js:150 | src/audio.rs:643 | pitched cat voice, spatialised |

## Musics (4)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| day | purrsuit/src/01_core.js:216 | src/audio.rs:165 | sequenced in the audio thread (Mood::Day) |
| night | purrsuit/src/01_core.js:229 | src/audio.rs:165 | sequenced in the audio thread (Mood::Night) |
| boss | purrsuit/src/00_head.html:7 | src/audio.rs:165 | sequenced in the audio thread (Mood::Boss) |
| menu | purrsuit/src/01_core.js:229 | src/audio.rs:165 | sequenced in the audio thread (Mood::Menu) |

## Fonts (3)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| LilitaOne-Regular.ttf | purrsuit/src/00_head.html (Google Fonts link) | assets/fonts/LilitaOne-Regular.ttf (embedded with include_bytes! in src/canvas.rs) | SIL Open Font License, see assets/fonts/OFL-*.txt |
| Nunito-Bold.ttf | purrsuit/src/00_head.html (Google Fonts link) | assets/fonts/Nunito-Bold.ttf (embedded with include_bytes! in src/canvas.rs) | SIL Open Font License, see assets/fonts/OFL-*.txt |
| Nunito-ExtraBold.ttf | purrsuit/src/00_head.html (Google Fonts link) | assets/fonts/Nunito-ExtraBold.ttf (embedded with include_bytes! in src/canvas.rs) | SIL Open Font License, see assets/fonts/OFL-*.txt |

## Datas (25)

| Item | HTML build | Rust port | Notes |
|---|---|---|---|
| SHIFTS | purrsuit/src/06_game.js:2 | src/game.rs:32 |  |
| PATROL | purrsuit/src/06_game.js:9 | src/game.rs:39 |  |
| UPGRADES | purrsuit/src/06_game.js:10 | src/game.rs:47 |  |
| CRIMES | purrsuit/src/04_entities.js:2 | src/entities.rs:17 |  |
| THEMES | purrsuit/src/02_world.js:5 | src/world.rs:41 |  |
| SHOP_NAMES | purrsuit/src/02_world.js:4 | src/world.rs:27 |  |
| SHOP_GOODS | purrsuit/src/03_art.js:241 | src/art.rs:569 |  |
| BLDG_COLORS | purrsuit/src/02_world.js:13 | src/world.rs:30 |  |
| ROOF_COLORS | purrsuit/src/02_world.js:14 | src/world.rs:31 |  |
| SKINS | purrsuit/src/03_art.js:448 | src/art.rs:1189 |  |
| HAIRS | purrsuit/src/03_art.js:449 | src/art.rs:1190 |  |
| SHIRTS | purrsuit/src/03_art.js:450 | src/art.rs:1191 |  |
| PANTS | purrsuit/src/03_art.js:451 | src/art.rs:1192 |  |
| CAT_LOOKS | purrsuit/src/03_art.js:630 | src/art.rs:1802 |  |
| CAT | purrsuit/src/03_art.js:628 | src/art.rs:1808 |  |
| BUBBLE_SAYS | purrsuit/src/04_entities.js:12 | src/entities.rs:31 |  |
| THEME_COLS | purrsuit/src/07_ui.js:4 | src/ui.rs:99 |  |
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
| purrsuit/purrsuit.html | 240994 | `bff7371c8e3d4a67b73ecfd5460637bae936a8ba8b08b62540b60fae496ff9ff` |
| purrsuit/previews/cute-cat-photo-colors.png | 95593 | `0be0c47851b3603e3499dcefa89077bb3c258e69614c7791d9697010cf08564b` |
| purrsuit/previews/precinct-coat-and-save.png | 253883 | `f452a460dd06c5cdc7209e1099eba1d7a9987254e9a0cbae8314ac7ee09ed4a0` |
| purrsuit/previews/tabby-officer-whiskers.png | 99395 | `d67d6801547035f180cfadf5f4d65c9e42b0c4a2aadb178000604beae8d1f461` |
| purrsuit/previews/themed-shop-window.png | 402148 | `810a6512cbba751b763e6dab98e19829559f8ed3435bc4683520d3ceefa655cc` |
| purrsuit/src/00_head.html | 11771 | `1987413172ee988f7101fcf8f97a5b2f0fc9e39b190e6d3cd0fc1822881df0a3` |
| purrsuit/src/01_core.js | 20271 | `170f9c8e051ee437cd30e528823c0867756714471b71c84ab31ecd423c030320` |
| purrsuit/src/02_world.js | 21209 | `5e6b19da5117e06b8ae4d7a99d53e3708bd7ae899ca7bed72d6fa7dba578f9ac` |
| purrsuit/src/03_art.js | 56969 | `3574442f9b31b3c0aabcd7d543355495087001d699f365a9e2a66735b1810187` |
| purrsuit/src/04_entities.js | 33448 | `82f43d5ac25f8b871e73dcabec65fb2f5e687c85ac5c3335b0e6351ff1bd7bbf` |
| purrsuit/src/05_fx.js | 5916 | `2c55189e267420c1b90bf7ed3fd1cddcf0e4e421fceb815194b6bfc2c85f67f9` |
| purrsuit/src/06_game.js | 68876 | `9c7a8c5687c7e2bfe7b52c6b91e18d0321d47abeea9f64a8243fe93cf2eb8108` |
| purrsuit/src/07_ui.js | 22500 | `ba6ed24bd385e3cfa7629864660dc2d264fcf86f5d21ee61062d7afebf917611` |
| purrsuit/src/99_tail.html | 27 | `ae086d9e42383e9861bf2400ef412a8c7214cfd110b861f7fc4f465b994833cf` |
| purrsuit/src/build.sh | 169 | `b3bbaec2477345e27eb2ea68e215b455b27caf4d44e27da24bd97d80b71b5d50` |

## File hashes: rust port

| File | Bytes | SHA-256 |
|---|---:|---|
| purrsuit-rs/.gitignore | 42 | `b51ca43816f3affd335f842f648a536dabe46c3358e738469115721df1949db8` |
| purrsuit-rs/Cargo.lock | 8994 | `be6deb42799f7c5b567217494be3849be802094b2b578b626a3b5a9cab7062f4` |
| purrsuit-rs/Cargo.toml | 486 | `a7ff3960e8972fc00a115208139d8cc48f7b6c0ad6b4e97d0c675bd6fbc3b655` |
| purrsuit-rs/MANIFEST.json | 33080 | `61c0587bf7c37f262ee841b45741ebe566902a4384bb880ba13a815709d09edc` |
| purrsuit-rs/MANIFEST.md | 17698 | `5122b421e58579b67aa41ae9b26c0d6e02a955f52fd13c083beec115b21af31b` |
| purrsuit-rs/README.md | 4640 | `4eb2108de6b9b55b84739a3fb016bebc9489b0c057366a6c25486f72da336ac4` |
| purrsuit-rs/assets/fonts/LilitaOne-Regular.ttf | 26332 | `26ad0d77404141ff7af714353cdf23c980841829dd270fc26e6c2dfcf654bd6d` |
| purrsuit-rs/assets/fonts/Nunito-Bold.ttf | 125464 | `1a025dfce6e6e03bbe31ba82277ec5ed96df8b8dd58b3df6267269490b90b1dc` |
| purrsuit-rs/assets/fonts/Nunito-ExtraBold.ttf | 125416 | `c5776505c7b3df3c3ca763477b795d6bbc6517760bede0462ab77d1fb44954a6` |
| purrsuit-rs/assets/fonts/OFL-LilitaOne.txt | 4392 | `255d5debbb80eb2ea762644311f266a279e8778f00156655a516e2b7781a63e1` |
| purrsuit-rs/assets/fonts/OFL-Nunito.txt | 4385 | `580df76c95a1ec5ab878ceb25bb3d85c6a076804e9c970c8c6972aea775fdf65` |
| purrsuit-rs/examples/catshot.rs | 849 | `c128addb60ee9f7f8a972e456f5feacc3b65279d8062c667eee1f9295a2e6f7d` |
| purrsuit-rs/screenshots/briefing.png | 437671 | `b30849c79ff210b9f142b29925b8682c45bb43fa5d411cb3887ee6fa657369de` |
| purrsuit-rs/screenshots/downtown-night.png | 940270 | `cc196ceb44cff3f18e683be43145591ca5e58943d8631bae2aa3330641b03a47` |
| purrsuit-rs/screenshots/html-build-title-for-comparison.png | 653213 | `28ab1daf5b1fe66b16d5426f0e6e6569b31469e16891874f37b015bd846801fa` |
| purrsuit-rs/screenshots/maple-street-play.png | 698638 | `ac44cce6a3f0a289c089c1249c7631329c388d1fb4a3edca1638d70629732772` |
| purrsuit-rs/screenshots/maple-street-results.png | 327540 | `8f630332404aa504786386052fe648aa1f90d5155b9315b1fa24efb656b08429` |
| purrsuit-rs/screenshots/title.png | 743025 | `87e1187a6280fe2fc727c10fc04d318da15d884f27d6a8a996de574d571634cf` |
| purrsuit-rs/src/art.rs | 80964 | `781bc31322f0b4cce57227b3177853a8da92351cb05c5c8495b866902360eb29` |
| purrsuit-rs/src/audio.rs | 30821 | `726cefa0ca838674f0e77b6f7e692fd007f1991f7078d926ec75d00fdbe9ea02` |
| purrsuit-rs/src/canvas.rs | 23419 | `c2bb9052e40edac63d64a9d426047203a8b31d150769a9a57f112b7741705787` |
| purrsuit-rs/src/entities.rs | 55448 | `ecaa729379763e39f14ac611cd22612eaf9e401226b04aac61cfcd501fa6768f` |
| purrsuit-rs/src/fx.rs | 9924 | `4e7bfa6a1b45bb42b8852f43257c572cfa9362296cf38e5e0bb6d79a6de3b59f` |
| purrsuit-rs/src/game.rs | 109854 | `3ddb65a1fb01cfc6c1b3bf9a19caeebc970ebafddb44ecf8a62f6e89832ad734` |
| purrsuit-rs/src/input.rs | 4873 | `a91bba2def4d065f59e51cf4f70a58c360e0621cc8c12699b41b6869e3daeb18` |
| purrsuit-rs/src/lib.rs | 228 | `e0c5e8ecb1270a4f857db01365652354de5ea3137f015e4b0d2b16d644dbf3fd` |
| purrsuit-rs/src/main.rs | 23870 | `927ede3656eb43e8d4be30b43896f6ed0b16a0605c182c2e29627b14b9dbd1c0` |
| purrsuit-rs/src/save.rs | 7453 | `28d3acd93035e372f49bf5ef923f21a8de47280a8d2d018063716d89ecc2c6ce` |
| purrsuit-rs/src/ui.rs | 46726 | `837c18b6992e986340f562ffe2444d9a54befb95f75960d22ebf4ab0c1b9d1e3` |
| purrsuit-rs/src/util.rs | 6031 | `f97b999d5e9a275870c0e3461334fd18ba140cc90afd2ab37af734bea9bb5a38` |
| purrsuit-rs/src/world.rs | 35600 | `155318de321f8f5db2cdbc112dd4b4b77457c40f25d995e2f0af27ba9d5e4aaf` |
| purrsuit-rs/tests/js_default_code.txt | 291 | `ee29e64ec353e8c3116f7509482172f096d916806734a6ca0085f1104d543f41` |
| purrsuit-rs/tests/js_layouts.json | 24513 | `794502ecaf975e65ef90056b6852d09509bd77f1b20d66b112440077fd733058` |
| purrsuit-rs/tests/js_progress_code.txt | 343 | `7f5b3d763697d3ef0b9556759c47b11244d5d6c6faad48cdbc39674e9af57689` |
| purrsuit-rs/tests/parity.rs | 2660 | `894b6c4869b1de476370680efe7601e05b57436ac08a9648278a6f800f1dbe64` |
| purrsuit-rs/tools/js_reference.mjs | 2191 | `cc51d23f0b0b9397e8b7ae0c927f7a90f0cafb2504386beeb8a3c51dc58668d7` |
| purrsuit-rs/tools/manifest.py | 10698 | `a018e513dde1bd62ed1bd03500a7449fda9d11b0fe36014991b0e3c1943dc3ca` |
