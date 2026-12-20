# Changelog

All notable changes to this project are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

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

[Unreleased]: https://github.com/danielpxh/Purrsuit/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/danielpxh/Purrsuit/releases/tag/v0.1.0
