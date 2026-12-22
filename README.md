# Purrsuit: Whisker Beat

A top-down chase and stealth game. You play Officer Whiskers, a tabby cat cop on the beat in a
small, procedurally built city. Catch rule-breakers, from litterbugs and jaywalkers up to the
Magpie, a jewel thief, without tackling innocent citizens.

![Title screen](purrsuit/screenshots/title-web.png)

## Two builds

| Folder | What it is |
|---|---|
| [`purrsuit/`](purrsuit/) | The original HTML5 build. One self-contained file, `purrsuit.html`, with all art drawn in code and all sound synthesized with Web Audio. This is the reference build. |
| [`purrsuit-rs/`](purrsuit-rs/) | A desktop port in Rust, using SDL2 and tiny-skia. It matches the HTML build's cities, rules and save format. |

## Play

**HTML build:** open `purrsuit/purrsuit.html` in a browser. It needs no server or internet.

To rebuild it from the split sources in `purrsuit/src/`, run `sh purrsuit/src/build.sh`.
That writes `purrsuit/src/dist/index.html`.

**Desktop build:** needs Rust 1.75+ and the SDL2 development library.

```sh
cd purrsuit-rs
cargo run --release
```

See [`purrsuit-rs/README.md`](purrsuit-rs/README.md) for platform setup, command-line flags,
tests and how each file maps to the HTML build.

## Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Move | WASD or arrow keys | Left stick |
| Sprint | Shift | Bumper |
| Sneak | C or Ctrl | Bumper |
| Pounce | Space | A |
| Meow (stuns runners) | E | X |
| Cat Eyes (slow time, reveal guilty) | Hold Q | Y |
| Clock out once the quota is met | Enter | |
| Pause | Esc or P | Start |

## How it plays

Patrol, spot someone acting shifty, witness the offence or get a report, then give chase.
Touch small offenders to ticket them, and pounce on bigger crooks and win the struggle. Score
and fish treats buy upgrades and coats at the precinct. Lose city trust by tackling innocent
people or letting suspects get away.

Design notes and the research behind the mechanics are in
[`purrsuit/design-notes.md`](purrsuit/design-notes.md).

## Docs

* [CHANGELOG.md](CHANGELOG.md): what changed, version by version
* [RELEASE_NOTES.md](RELEASE_NOTES.md): player-facing notes for each release

## License

Copyright (c) 2026 Daniel. All rights reserved. Purrsuit is proprietary software: the code is
shown here for reference only and may not be copied, modified or redistributed without
permission. See [LICENSE](LICENSE).

The bundled fonts (Lilita One and Nunito) are under the SIL Open Font License, see
`purrsuit-rs/assets/fonts/`.
