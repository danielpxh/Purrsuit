# Release notes

## Purrsuit 0.1.6: Coffee for Whiskers

*December 22, 2026*

- **Support me on Ko-fi.** The start screen has a new banner under Officer Whiskers. It opens
  [ko-fi.com/zephrous](https://ko-fi.com/zephrous) if you'd like to treat him to a coffee.

Nothing about how the game plays has changed.

To play in a browser, download `purrsuit-0.1.6-html.zip`, unzip it and open `purrsuit.html`.

Your saved progress carries over.

## Purrsuit 0.1.5: The Old Meow

*December 22, 2026*

- **The old meow is back.** Officer Whiskers' meow is the sound from before 0.1.3 again.

In the desktop source, the shift list also fits all six shifts and Free Patrol inside its card.

To play in a browser, download `purrsuit-0.1.5-html.zip`, unzip it and open `purrsuit.html`.

Your saved progress carries over.

## Purrsuit 0.1.4: Steady Buttons

*December 22, 2026*

- **Buttons that stay put.** The buttons at the bottom of the Precinct, briefing and results
  screens no longer move while you scroll. Only the content above them scrolls.
- **The Precinct keeps your place.** Buying an upgrade or a coat no longer jumps you back to the
  top of the screen.
- **Magpie's Return keeps your result.** Your stars and best score on the last shift are now saved.
- **Clearer words.** The shift briefing now says "Enter to Start" and "Start Shift".

The desktop source also gets the seven badges on its Precinct screen, and Start Patrol no longer
crashes there.

To play in a browser, download `purrsuit-0.1.4-html.zip`, unzip it and open `purrsuit.html`.

Your saved progress carries over.

## Purrsuit 0.1.2: Fits Every Screen

*December 21, 2026*

- **The web version fits every screen.** Phones get the touch controls straight away, the
  title screen no longer gets cut off, menus on small screens keep their main buttons in view,
  the game fills the visible screen on iPhone, and there's a Fullscreen button wherever the
  browser supports one. In portrait, a tip suggests turning the phone sideways.
- **Controls setting in the web version too.** The web version's title and pause screens get
  the same Controls button as the desktop version: Auto, Touch or Keyboard. In Auto, pressing
  a key hides the touch controls again. The setting is saved with your progress, the same way
  in both versions.
- **Smoother on phones and slower computers.** People, cars, trees and lamps are drawn once
  and then reused, so each frame does less work. They look the same as before.

Nothing about how the game plays has changed, and your saved progress carries over.

To play in a browser, download `purrsuit-0.1.2-html.zip`, unzip it and open `index.html`.

## Purrsuit 0.1.1: Shop Fronts

*December 21, 2026*

Every shop in town now looks like the shop it is.

- **A sign on every roof.** Each shop has a board on its roof with a big picture of what it
  sells: a steaming coffee cup at the cafe, a loaf at the bakery, a teddy bear at the toy shop,
  a vinyl record at the record store, a teapot at the tea house, and so on.
- **Shop fronts in their own colours.** All 16 shops plus the fish market have their own wall,
  awning, sign and window colours, with four kinds of awning: striped, scalloped, flat canopy
  and rainbow.
- **Touch controls on desktop.** On a touch-screen laptop or tablet PC, touch the screen and the
  on-screen controls appear. Drag on the left to move, and tap Pounce, Meow, Eyes, Sprint and
  Sneak on the right. Press a key and they hide again.
- **Controls and Fullscreen settings** on the title and pause screens.

The rules haven't changed, and your saved progress carries over.

## Purrsuit 0.1.0: Officer Whiskers reports for duty

*December 20, 2026*

The first release of Purrsuit: Whisker Beat. Officer Whiskers is on patrol, and nobody breaks
the rules on these streets.

### What's in it

- **Five shifts and Free Patrol.** Start on sunny Maple Street ticketing litterbugs, work up
  through Harbor Row and Downtown Lights at night, and finish with a heist against the Magpie.
- **Eight kinds of rule-breaker.** Litterbugs and jaywalkers get a ticket on touch. Pickpockets,
  fish snatchers and shoplifters struggle when you grab them. The Magpie fights back with smoke
  bombs and marbles.
- **Play it sneaky or play it loud.** Sneak up on suspects who haven't seen you for a Silent
  Paws catch, or sprint, pounce and meow to stop runners. Hold Q for Cat Eyes to slow time and
  spot the guilty. Hide in cardboard boxes, because you're a cat.
- **Watch who you tackle.** Grabbing an innocent citizen costs points and city trust.
- **The precinct.** Spend fish treats on six upgrades and four coat colours.
- **Saves that travel.** Progress saves on your device and works offline. Copy a save code to
  carry it to another device, including between the browser and desktop versions.

### Two ways to play

- **Browser:** open `purrsuit/purrsuit.html`. No install, no internet needed.
- **Desktop (Windows, macOS, Linux):** build `purrsuit-rs/` with Rust and SDL2. Supports
  gamepads and fullscreen (F11 or Alt+Enter).

### Known issues

- No touch controls in the desktop version yet, so no phone or tablet build.
- A few glow effects look slightly softer on desktop than in the browser.
