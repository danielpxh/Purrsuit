# Changelog

All notable changes to this project are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.6] - 2026-12-22

### Added

- A Ko-fi banner on the start screen, in both builds. It opens https://ko-fi.com/zephrous.

## [0.1.5] - 2026-12-22

### Changed

- The cat's meow is back to the sound it had before 0.1.3, in both builds.

### Fixed

- Desktop build: the shift list fits all six shifts and Free Patrol inside its card.

## [0.1.4] - 2026-12-22

### Added

- Desktop build: the Precinct screen shows the seven badges, like the HTML build.

### Changed

- The shift briefing now says "Enter to Start" and "Start Shift", in both builds.
- HTML build: buying an upgrade or coat keeps your place on the Precinct screen instead of
  jumping back to the top.

### Fixed

- HTML build: the buttons at the bottom of the Precinct, briefing and results screens no longer
  move while you scroll. Only the content above them scrolls.
- Magpie's Return now saves its stars and best score, in both builds.
- Desktop build: Start Patrol no longer crashes.
- Desktop build: a large fish treat count no longer runs off the edge of the Precinct screen.

## [0.1.3] - 2026-12-22

### Added

- Cat coats to buy at the Precinct: Ginger, Silver and Smoke cost 40, 60 and 80 fish treats.
  Tabby is free. Once bought, a coat can be worn any time.
- A bonus mission on every shift, such as "Catch 3 or more with no wrong tackles". Finishing
  one pays 30 fish treats, once.
- Seven badges, such as First Ticket, Silent Paws and Magpie Caught. They are shown on the
  Precinct screen and on the results screen when earned.
- Touch help icons on How to Play, next to each touch control.
- Magpie's Return, a harder final rematch with the Magpie. She has four hearts, smokes more
  often and throws marbles sooner.

### Changed

- Menu, button and heading text now uses Title Case, for example "Start Patrol" and
  "How to Play?".
- "The beat" is now "Your Patrol Area", and "Beat report" is now "Shift Report".
- The cat's meow sounds more like a cat: a soft hum that opens into a long "eh-ow".
- Reset Progress asks you to confirm first. The HTML build also needs you to type Yes.
- The HTML build's code is formatted for readability. Behaviour is unchanged.
- The desktop build matches the HTML build for coats, missions, badges and the new shift.

## [0.1.2] - 2026-12-21

### Added

- HTML build fits every screen: touch controls show straight away on phones, the title screen
  is no longer cut off, small-screen menus keep their main buttons in view, the game fills the
  visible screen on iPhone, a Fullscreen button appears where the browser supports it, and a
  portrait tip suggests turning the phone sideways.
- The HTML build's title and pause screens get the same Controls setting as the desktop build
  (Auto, Touch or Keyboard). In Auto, pressing a key hides the touch controls again. The
  setting is saved with progress, the same way in both builds.

### Changed

- Sprite cache: people, cars, trees and lamps are drawn once and reused each frame, in both
  builds, so frames cost less on phones and slower computers. They look the same as before.

## [0.1.1] - 2026-12-21

Shop Fronts.

### Added

- Rooftop signs on every shop, each with a large picture of what it sells.
- Per-shop colour themes for walls, awnings, signs and windows across all 16 shops and the
  fish market, and four awning styles (striped, scalloped, flat canopy, rainbow).
- A sack of coffee beans in the cafe window display.
- Touch controls in the desktop build: drag on the left to move, tap Pounce, Meow, Eyes,
  Sprint and Sneak on the right. A key press hides them again, and any tap counts during a
  struggle.
- Controls (Auto, Touch, Keyboard) and Fullscreen buttons on the title and pause screens.
- Touch tests (`purrsuit-rs/tests/touch.rs`) and a shop-front screenshot example.

### Changed

- Both builds got the same shop-front update and still draw the same city tile for tile.
  Game rules and save data are unchanged.

## [0.1.0] - 2026-12-20

First public version.

### Added

- HTML5 build (`purrsuit/purrsuit.html`): five shifts across procedurally built cities, from
  Maple Street to the Magpie night heist, plus Free Patrol.
- Rule-breakers: Litterbug, Jaywalker, Spray Tagger, Pavement Scooter, Pickpocket, Fish
  Snatcher, Shoplifter, and the Magpie boss with three struggle phases.
- Cat verbs: sprint, sneak, pounce, meow, Cat Eyes, and hiding in boxes and bushes.
- Stealth system with visible awareness arcs and Silent Paws catches for bonus points.
- Precinct upgrades (Swift Paws, Big Lungs, Spring Legs, Mighty Meow, Night Eyes, Lucky Bell)
  and coat colours (Tabby, Ginger, Silver, Smoke), bought with fish treats.
- Offline save, with `PURR1:` save codes to move progress between devices.
- Procedural art and synthesized sound effects and music. No image or audio files.
- Desktop port in Rust and SDL2 (`purrsuit-rs/`), with keyboard, mouse and gamepad support,
  fullscreen toggle, and saves that work in both directions with the HTML build.
- Parity tests checking that the Rust cities match the HTML build tile for tile, and an
  asset manifest (`purrsuit-rs/MANIFEST.md`) mapping every sprite, sound and data table
  across both builds.

### Known gaps

- The desktop port has no touch controls or Android/iOS packaging yet.
- Canvas `shadowBlur` glows are approximated with gradients in the desktop port.

[Unreleased]: https://github.com/danielpxh/Purrsuit/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/danielpxh/Purrsuit/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/danielpxh/Purrsuit/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/danielpxh/Purrsuit/releases/tag/v0.1.0
