# Purrsuit: Whisker Beat — design notes

An original top-down chase and stealth game. You play Officer Whiskers, a tabby cat cop on the beat in a small procedurally built city. Your job is to catch rule-breakers, from litterbugs and jaywalkers up to the Magpie, a jewel thief.

## What the research said, and how it shaped the game

| Research finding | Where it shows up in the game |
| --- | --- |
| Stealth guards work best with readable vision cones, a gradual awareness meter and a grace period before a full alert (GMTK "School of Stealth"; Mark of the Ninja and Shadow Tactics show the system openly) | Every suspect has a visible awareness arc that fills with "?" and then "!". The fill rate depends on distance, angle, whether you're sneaking or sprinting, and noise. Suspects who haven't seen you yet can be "silent collared" for double points. |
| Safe refuge spots let players plan (Batman's gargoyles, Hitman's crates) | Cardboard boxes and bushes. Stand still in one and you're hidden. It's a cat, so obviously boxes. |
| Player favouring and fairness: halve senses off-screen, never punish instantly | Suspects can't hear you from off-screen, and awareness decays when you back off. |
| Pursuit and evade steering with dynamic prediction, T = distance / max speed (Reynolds-style steering) | The pounce aim assist leads moving targets with dynamic T. Fleeing suspects use a flow field away from you, blended with a pull toward the city exits. |
| Forgiveness mechanics (Celeste): input buffering and generous windows | Pounce input is buffered for 0.15 s, pounce hitboxes are generous, and the struggle ring's sweet spot shrinks gradually. |
| Game feel and "juice": screen shake of 0.1 to 0.3 s, a short freeze on impact, squash and stretch, particles, layered sound with pitch variation | Trauma-based shake, an 80 ms hit stop on tackles, squash and stretch on the cat, dust, stars and confetti, and every sound synthesized live with random pitch. |
| Dynamic music layers crossfaded by game state (web.dev, Web Audio games) | A procedural jazz cop-show loop. Drums and a lead line fade in whenever a chase is on. |
| Intensity ramps: alternate peaks and rests, build to a finale, and don't stay "at 11" (Trinity: intensity ramps; Schell's interest curve) | Five shifts ramp from tutorial litterbugs to a night heist boss. Crime frequency rises within each shift, and quiet patrol stretches sit between chases. |

## Core loop

Patrol, spot a suspicious person (they look shifty before acting), witness the offence or get a report, then chase. Catch them by touching or pouncing, and big crooks need a struggle ring. Then book them for score, combo and city trust. Spend fish treats on upgrades at the precinct.

## Verbs

Move, sprint (stamina), sneak, pounce (wind-up, leap, land), meow (stuns runners and alerts everyone), Cat Eyes (slows time and reveals guilty people), and hide in boxes and bushes.

## Rule-breakers

Litterbug, Jaywalker, Spray Tagger, Sidewalk Scooter, Pickpocket, Fish Snatcher, Shoplifter, and the Magpie (boss with smoke bombs, marbles and three struggle phases).

## Fail states

City trust hits zero (from tackling innocent people or letting suspects escape), the timer runs out before the quota, or the Magpie escapes.

## Art and audio

Everything is drawn in code at runtime: canvas paths for the cat, the people, cars, buildings, trees and props. All sound and music are synthesized with the Web Audio API. There are no image, model or audio files.
