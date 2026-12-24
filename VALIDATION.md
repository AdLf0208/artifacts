# Validation

## 0.2.31 — Chorus Totem: a fatal hit is replaced by a random teleport and a heal (2026-12-20)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50546971491 | fmt `EXIT:0`; unit `EXIT:101` with exactly the new test's missing symbols (26 errors); e2e skipped by the workflow's `needs: ladder` gate |
| Unit tests | hosted run 50551189166 | **71 passed**, 0 failed (68 runtime + 3 schema) |
| Lints | hosted run 50551189166 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50551189166 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `34474f51ebdfdff5d157fa957231f1647b3c629c104f5d570cede30c20bd46a4`, 123,499 B |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified` |
| Hosted pipeline | run 50551189166 on `test/github-actions-artifacts` | success; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1`; SHOT_GATE=PASS frames=2 |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=66 ok=66` |

The in-game lines: the totem **carried** in the inventory is no protection
(the fatal hit killed the player); **worn**, the same hit leaves the player
alive at health 10.0 (1 + `healthRestored` 9), the applied Speed effect is
cleared, the position moved from `[0.5,201.0,0.5]` to
`[12.365…,201.0,7.530…]`, and the totem was consumed. Two frames were
read-open against those lines and deleted after the verdict.

## 0.2.27 — Vampiric Glove: landed melee hits absorb health (2026-12-19)

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50425767471 | fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (35: 24×`E0425`/2×`E0599`/9×`E0609`); e2e skipped by the workflow's `needs: ladder` gate |
| Unit tests | hosted run 50437403805 | **63 passed**, 0 failed (60 runtime + 3 schema) |
| Lints | hosted run 50437403805 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50437403805 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `1553fc13216d883107bc1629862eb96932fa8c0b8b248e29d22ef47cc6836df1`, 105,155 B |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified`, every row ok |
| Hosted pipeline | run 50437403805 on `test/github-actions-artifacts` | success; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=60 ok=60`; `artifacts` `logs=9 ok=9` |

The in-game differential (read through `ctl effects` `.health`, with the
vampiric cap pinned to 1 in the e2e config): a carried glove heals nothing
(10.0 stays), the worn one heals the capped 1.0 after a landed sword hit
(10.0 -> 11.0), and a hit on a cow left at 2 HP heals only
min(cap, 0.2 × 2) = 0.4 (10.0 -> 10.4): the ratio, the per-hit cap and the
clamp to the victim's remaining health. The wear (120) and the broken model
variant are separate behaviours and are not carried.

## 0.2.26 — Panic Necklace: speed after any damage, 2 s hurt cooldown (2026-12-19)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50418411418 | fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (20: 13×`E0425`/3×`E0599`/4×`E0609`); e2e skipped by the workflow's `needs: ladder` gate |
| Unit tests | hosted run 50419465558 | **57 passed**, 0 failed (54 runtime + 3 schema) |
| Lints | hosted run 50419465558 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50419465558 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `d26282202553332a3fba0ebfea091edc43a5e31935ca9fb0807d833646f115e4`, 99,086 B |
| Registry check | hosted workflow | `CHECK_EXIT=0` (`artifacts 0.2.26 (native-mod, …, for 26.3)`) |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified`, every row ok |
| Hosted pipeline | run 50419465558 on `test/github-actions-artifacts` | success; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=58 ok=58`; `artifacts` `logs=9 ok=9` |

The in-game differential (read through `ctl effects`): a magic hit leaves no speed
while the necklace is merely carried, grants `speed` amplifier 0 at ~155t once it is
worn (179 at grant), and the 2 s item hurt cooldown blocks a right-click equip until
it expires - proven by the same right click succeeding after the wait. A
vanilla-give control proves the read route in the same leg. The wear (500) and the
broken model variant are separate behaviours and are not carried.

## 0.2.25 — Obsidian Skull: fire resistance after a fire hit, 60 s hurt cooldown (2026-12-19)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50404451961 | fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (19: 13×`E0425`/2×`E0599`/4×`E0609`); e2e skipped by the workflow's `needs: ladder` gate |
| Intermediate red | hosted run 50406053651 | fmt `EXIT:1` (two rustfmt diffs, fixed) |
| Unit tests | hosted run 50406720706 | **56 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50406720706 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50406720706 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `5aad8d978bf546fb57c446ed45e95398dd83e7fe50c053460e39c53d455de641`, 96,188 B (run 50408664131; the earlier green package 94,968 B `a22b6c98…` was superseded by the README-corrected branch) |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified`, every row ok |
| Hosted pipeline | runs 50406720706 / 50408664131 on `test/github-actions-artifacts` | success; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=56 ok=56`; `artifacts` `logs=9 ok=9` |

The in-game differential (read through `ctl effects`): a hit in `#minecraft:is_fire`
leaves no fire resistance while the skull is merely carried (or after a non-fire hit),
grants `fire_resistance` amplifier 0 at ~595t once it is worn (619 at grant), and the
60 s item hurt cooldown blocks a right-click equip until it expires - proven by the
same right click succeeding after the wait. A vanilla-give control proves the read
route in the same leg. The wear (60) and the broken model variant are separate
behaviours and are not carried.

## 0.2.24 — Antidote Vessel: caps negative effect durations while worn (2026-12-18)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50387795846 | fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (22: 15×`E0425`/2×`E0599`/5×`E0609`); e2e skipped by the workflow's `needs: ladder` gate |
| Intermediate reds | hosted runs 50387016699 / 50389818761 | fmt `EXIT:1` (two rustfmt diffs, fixed) / unit `error[E0004]` non-exhaustive pattern (the new artifact's arm added) |
| Unit tests | hosted run 50390596725 | **55 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50390596725 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50390596725 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `7df143414de5…f9c25e`, 92,744 B (run 50393111576; the earlier green package 91,630 B `e742081d…` was superseded by the README-corrected branch) |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified`, every row ok |
| Hosted pipeline | runs 50390596725 / 50393111576 on `test/github-actions-artifacts` | success; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=54 ok=54`; `artifacts` `logs=9 ok=9` |

The in-game differential (read through `ctl effects`): a 10 s slowness stays 197t while the
vessel is merely carried, is capped to 97t once worn, a non-cancellable resistance stays 197t
(the tag filter), and slowness stays 197t again after taking it off. A vanilla-give control
proves the read route in the same leg. The wear (100), the 2 s cooldown, the piglin-loved flag
and the broken model variant are separate behaviours and are not carried.

## 0.2.23 — Snorkel: water breathing while worn and air replenishing (2026-12-18)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50311353317 | fmt `EXIT:0`; unit `EXIT:101` with exactly the designed errors (22: 18×`E0425`/2×`E0599`/2×`E0609`); e2e skipped by the workflow's `needs: ladder` gate |
| Formatting, red | hosted run 50312726119 | fmt `EXIT:1`, one rustfmt diff (fixed) |
| Unit tests | hosted run 50313440580 | **54 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50313440580 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50313440580 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `8c28cd2002cd…db8ad22`, 89,366 B (final rebuild 50367174431 after the README push; the first green package was 88,341 B `a484d4be…`) |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | `1/1 package(s) verified`, every row ok |
| Hosted pipeline | runs 50313440580 / 50367174431 on `test/github-actions-artifacts` | success; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=50 ok=50` |

The in-game differential (read through `ctl effects`): no `water_breathing` while the snorkel is
merely carried, `water_breathing` at amplifier 0 while worn with air replenishing, its duration
falling under water (612 < 618, not refreshed) and recovering at the surface (617), and none again
after taking it off (the unequip rule withdraws only the port's own instance). A vanilla-give
control proves the read route in the same leg. The underwater wear (900 at 0.2/s) and the repair
variant the item also has upstream are separate behaviours and are not carried.

## 0.2.22 — Scarf of Invisibility: invisibility while worn (2026-12-18)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50141122959 | unit `EXIT:101` with exactly the designed errors (19: 16×`E0425`/2×`E0599`/1×`E0609`); e2e skipped by the workflow's `needs: ladder` gate |
| In-game red (content absent) | hosted run 50147911037 | ladder success, e2e `EXIT:3` at `Horizon: mod artifacts requested unknown item artifacts:scarf_of_invisibility` |
| Unit tests | hosted run 50167132167 | **53 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50167132167 | clippy `EXIT:0`, 0 warnings (after the `collapsible_if` fix from run 50146846529) |
| Formatting | hosted run 50167132167 | fmt `EXIT:0` (after the rustfmt fix from run 50143026031) |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `a2845b142e67…fabc97`, 85,415 B (same sha in runs 50155804898, 50163640076, 50167132167) |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | every row ok except `package matches the tree` (`differs: README.md` — the hosted branch carries the author repo's older README; recorded tool-level limitation) |
| Hosted pipeline | run 50167132167 on `test/github-actions-artifacts` | success, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=44 ok=44` |

The in-game differential (read through `ctl effects`): no `invisibility` while the scarf is
merely carried, `invisibility` at amplifier 0 while worn in the off hand, and none again after
taking it off (the unequip rule withdraws only the port's own instance). A vanilla-give control
proves the read route in the same leg. The toggle key, toggle-based durability, hide-when-invisible
and hide-particles components and the repair variant the item also has upstream are separate
behaviours and are not carried.

## 0.2.21 — Night Vision Goggles: night vision while worn (2026-12-17)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50102296098 | unit `EXIT:101` with exactly the designed errors (19: 16×`E0425`/2×`E0599`/1×`E0609`); e2e `EXIT:1` at `the content mod did not provide artifacts:night_vision_goggles` |
| Unit tests | hosted run 50108822187 | **52 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50108822187 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50108822187 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `bb04c6c9b796…ee5c12`, 83,399 B |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | every row ok except `package matches the tree` (`differs: README.md` — the hosted branch carries the author repo's older README; recorded tool-level limitation) |
| Hosted pipeline | run 50108822187 on `test/github-actions-artifacts` | success, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=42 ok=42` |

The in-game differential (read through `ctl effects`): no `night_vision` while the goggles are
merely carried, `night_vision` at amplifier 0 while worn in the off hand, and none again after
taking them off (the unequip rule withdraws only the port's own instance). A vanilla-give control
proves the read route in the same leg. The toggle key, toggle-based durability, reduced-night-vision
strength and the repair variant the item also has upstream are separate behaviours and are not
carried.

## 0.2.20 — Charm of Sinking: oxygen bonus +1.5 while worn (2026-12-17)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50086920569 | unit `EXIT:101` with exactly the designed errors (5: `E0425`×1/`E0599`×2/`E0609`×2); e2e `EXIT:1` at `the content mod did not provide artifacts:charm_of_sinking` |
| Unit tests | hosted run 50088614270 | **51 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50088614270 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50088614270 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `cd1b64d44e36…bb13`, 79,801 B |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | every row ok except `package matches the tree` (`differs: README.md` — the hosted branch carries the author repo's older README; recorded tool-level limitation) |
| Hosted pipeline | run 50088614270 on `test/github-actions-artifacts` | success, `ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-4vcpu-ubuntu-2404`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=40 ok=40` |

The in-game differential: `minecraft:oxygen_bonus` reads 0.0 carried, 1.5 worn in the off hand
(base 0 + 1.5), 0.0 after taking it off. The sinking, underwater fall immunity, toggle key and
underwater durability the item also has upstream are separate behaviours and are not carried.

## 0.2.19 — Charm of Shrinking: scale -50% while worn (2026-12-17)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | hosted run 50066524526 | unit `EXIT:101` with exactly the designed errors (7: `E0425`×1/`E0599`×4/`E0609`×2); e2e `EXIT:1` at `the content mod did not provide artifacts:charm_of_shrinking` |
| Unit tests | hosted run 50070589164 | **50 passed**, 0 failed (`unit.log` `EXIT:0`) |
| Lints | hosted run 50070589164 | clippy `EXIT:0`, 0 warnings |
| Formatting | hosted run 50070589164 | fmt `EXIT:0` |
| Package | hosted workflow, two builds compared | `BUILD_CMP=identical`, `eafb1fe93f67…fffd`, 78,094 B |
| Registry check | hosted workflow | `CHECK_EXIT=0` |
| Fits the pinned build | hosted workflow | `7ec3f5b  made for`, `FITS_EXIT=0` |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | every row ok except `package matches the tree` (`differs: README.md` — the hosted branch carries the author repo's older README; recorded tool-level limitation) |
| Hosted pipeline | run 50070589164 on `test/github-actions-artifacts` | success, GitHub-hosted `ubuntu-24.04`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=38 ok=38` |

The in-game differential: `minecraft:scale` reads 1.0 carried, 0.5 worn in the off hand
(base 1 × (1 + −0.50)), 1.0 after taking it off. The toggle key and the toggle-based
durability the item also has upstream are separate behaviours and are not carried.

## 0.2.18 — Cloud in a Bottle: safe fall distance +3 while worn (2026-12-17)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | `cargo test` before the implementation, and hosted run 50041829710 | local `EXIT:101`; hosted unit `EXIT:101` with exactly the designed errors (`E0425`×1/`E0599`×2/`E0609`×2); e2e `EXIT:1` at `the content mod did not provide artifacts:cloud_in_a_bottle` |
| Unit tests | `cargo test` | **49 passed**, 0 failed (hosted unit.log the same) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings (hosted clippy.log `EXIT:0`) |
| Formatting | `cargo fmt --check` | exit 0 (hosted fmt.log `EXIT:0`) |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` twice | byte-identical (`cmp`), `554a9613…c9a0`, 76,707 B, 75 entries |
| Registry check | `cargo horizon-mod check artifacts.hmod` | exit 0 |
| Fits the pinned build | `cargo horizon-mod fits artifacts.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | 1/1 |
| Hosted pipeline | `gh-slice.sh prepare` + push-triggered run on `test/github-actions-artifacts` | GH run 50043679206 success, `ROUTE_DECISION backend=github kind=full`; unit/fmt/clippy/native-build `EXIT:0`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=36 ok=36` |

The in-game differential: `minecraft:safe_fall_distance` reads 3.0 carried, 6.0 worn in the off
hand (base 3 + 3), 3.0 after taking it off. The double jump the item also grants upstream is a
separate behaviour and is not carried (no key-input/motion path in this port).

## 0.2.17 — Digging Claws: block break speed +30% while worn (2026-12-17)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | `cargo test` before the implementation, and hosted run 50023286037 | hosted unit `EXIT:101` with exactly the designed errors (`E0425`×1/`E0599`×4/`E0609`×4); e2e `EXIT:1` at `the content mod did not provide artifacts:digging_claws` |
| Unit tests | `cargo test` | **48 passed**, 0 failed |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` twice | byte-identical, `fb7e7a91…dd9f`, 74,572 B |
| Registry check | `cargo horizon-mod check artifacts.hmod` | exit 0 |
| Fits the pinned build | `cargo horizon-mod fits artifacts.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | 1/1 |
| Hosted pipeline | `gh-slice.sh prepare/dispatch/mirror` on `test/github-actions-artifacts` | GH run 50035318638 success, `ROUTE_DECISION backend=github kind=full`; unit/fmt/clippy/native-build `EXIT:0`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=34 ok=34` |

The in-game differential: `minecraft:block_break_speed` reads 1.0 carried, 1.3 worn in the off
hand (base 1.0 × (1 + 0.30)), 1.0 after taking it off.

## 0.2.16 — Steadfast Spikes: knockback resistance +1 while worn (2026-12-17)

The current record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | `cargo test steadfast_spikes` before the implementation, and hosted run 49997962192 | local `EXIT:101`; hosted unit `EXIT:101` with exactly the designed errors (`E0425`/`E0599`×2/`E0609`×2) |
| Unit tests | `cargo test` | **47 passed**, 0 failed |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` twice | byte-identical, `c8a33df8…9702`, 72,658 B |
| Registry check | `cargo horizon-mod check artifacts.hmod` | exit 0 |
| Fits the pinned build | `cargo horizon-mod fits artifacts.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | 1/1 |
| Hosted pipeline | `gh-slice.sh prepare/dispatch/mirror` on `test/github-actions-artifacts` | GH run 50006790783 success, `ROUTE_DECISION backend=github kind=full`; unit/fmt/clippy/native-build `EXIT:0`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=32 ok=32` |

The in-game differential: `minecraft:knockback_resistance` reads 0.0 carried, 1.0 worn in
the off hand, 0.0 after taking it off. Upstream's second attribute for the item,
`ModAttributes.SLIP_RESISTANCE`, is the mod's own attribute and the pin registers no mod
attributes, so it is not carried.

## 0.2.15 — Pocket Piston: attack knockback +0.75 while worn (2026-12-17)

The 0.2.15 record; the full per-slice history since 0.2.1 is in `notes.md`.

Validated on Linux with Rust 1.99.1 against Horizon
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | `cargo test pocket_piston` before the implementation | `EXIT:101`, `E0425`/`E0599`/`E0609` on `POCKET_PISTON_ATTACK_KNOCKBACK_BONUS_DEFAULT`, `PocketPiston`, `pocket_piston_*` |
| Unit tests | `cargo test` | **46 passed**, 0 failed |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` twice | byte-identical, `7cacaffa…d76c`, 70,685 B |
| Registry check | `cargo horizon-mod check artifacts.hmod` | exit 0 |
| Fits the pinned build | `cargo horizon-mod fits artifacts.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | 1/1 |
| Hosted pipeline | `gh-slice.sh prepare/dispatch/mirror` on `test/github-actions-artifacts` | GH run 49982962077 success, `ROUTE_DECISION backend=github kind=full`; unit/fmt/clippy/native-build `EXIT:0`; e2e `PASS` + `EXIT:0`; SELFTEST `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=30 ok=30` |

The in-game differential: `minecraft:attack_knockback` reads 0.0 carried, 0.75 worn in
the off hand, 0.0 after taking it off.

## 0.2.1 — slice 3, the off hand is the worn slot (2026-11-20)

Validated on Linux with edition 2024 against the pinned SDK of Horizon
`0b14f8acfd97fa2c750e42795249dcc981178ca4` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`). Commands ran
directly in `ports/artifacts` with `CARGO_INCREMENTAL=0`; the game was built by
`ports/tools/launcher-game.sh` (launcher 0.2.78, Nightly `0b14f8a`).

| Check | Command | Result |
|---|---|---|
| Unit tests, red | `cargo test --offline` before the implementation | `cargo_exit 101`, 19 `E0425` on `worn_from_slots`/`WORN_SLOT` |
| Unit tests | `cargo test --offline` | **24 passed**, 0 failed |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** |
| Formatting | `cargo fmt --check` | exit 0 |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` twice | exit 0, `cmp`-identical |
| Registry check | `cargo horizon-mod check artifacts.hmod` | `artifacts 0.2.1 (native-mod, … for 26.3)`, exit 0 |
| Pinned build | `cargo horizon-mod fits artifacts.hmod --build 0b14f8a` | `0b14f8a  made for`, exit 0 |
| SDK gate | `python3 ports/tools/verify-sdk-package.py artifacts` | 1/1 |
| In game, default | `ports/tools/launcher-game.sh run artifacts` | `PASS` + `EXIT:0` |
| In game, no package | `GAME=$CONTROL_GAME bash tools/e2e.sh` | `FAIL` + `EXIT:1` |
| In game, config off | `MODE=control bash tools/e2e.sh` | `CONTROL PASS` + `EXIT:0` |
| In game, counterfactual | `SELFTEST=1 bash tools/e2e.sh` | `FAIL` + `EXIT:1` |
| In game, the old package | the new `tools/e2e.sh` against the 0.2.0 build | `FAIL: merely carried: no bonus … got 5.2` + `EXIT:1` |
| Log gate | `python3 ports/tools/check-e2e-logs.py artifacts-e2e --strict` | `logs=6 ok=6 missing-exit=0 bad-exit=0` |

`cargo horizon-mod fits --build nightly` reported `does not fit: 1 item changed` because the
package's generated `uses.json` recorded the port's **local** `Config` as the SDK `type:Config`
with `"built": "full"` (a source-text name collision, not a real SDK literal); the 2026-11-20
repair renamed the local type to `ServerConfig`, so the table is true and the package now reports
**`f00125f  fits`** (exit 0). The package targets `0b14f8a` and `--build 0b14f8a` remains the
gate. Current package: **23,673 B**, SHA-256
`9382fa0cc62bddf15cf410c5811063a1e14c27489a7f355815b00ab5c5726442`; see `notes.md` §Registry
fit-gate repair.

Evidence: `ports/_shared/evidence/artifacts/slice3-*.log` and
`ports/_shared/evidence/artifacts-e2e/`.

## 0.2.0 — the SDK package (2026-11-18)

Validated on Linux with rustc 1.97.0, edition 2024, against the pinned SDK of Horizon
`0b14f8acfd97fa2c750e42795249dcc981178ca4` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml` `[native]`). Every
command ran **directly in `ports/artifacts`** with `CARGO_INCREMENTAL=0`: the SDK layout
has no staged tree, and `build-slot.sh` speaks the retired `horizon.py` tool.

| Check | Command | Result |
|---|---|---|
| Formatting | `cargo fmt --check` (not `--all`: it would format the fetched SDK) | exit 0 |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** |
| Unit tests | `cargo test` | **21 passed**, 0 failed |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` | `Built ./target/horizon-mod/artifacts.hmod`, exit 0 |
| Registry check | `cargo horizon-mod check artifacts.hmod` | `artifacts 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, 23,267 B, sha256 `72ebd4a2…cae3`, exit 0 |
| Pinned build | `cargo horizon-mod fits artifacts.hmod --build nightly` | `0b14f8a  made for`, exit 0 |
| `runtime.rs` | `unzip -p artifacts.hmod src/runtime.rs \| sha256sum` | `7f23ded0…2207`, byte-identical to the retired `mixins/artifacts/runtime.rs` |
| Reproducible | two consecutive builds | same 23,267 B, same sha256 |

Evidence: `ports/_shared/evidence/artifacts/sdk-*.log`, `sdk-uses.json`,
`sdk-sha256.txt`, `sdk-entries.txt`, `sdk-runtime-cmp.txt`.

**Not re-run:** the in-game e2e. It needs a *launcher-built* game carrying the package
(`horizon-launcher native-build …`), which is not installed here; `tools/e2e.sh` is kept
and updated for the one-package layout (its `GAME` must be that build, and its config
file now lives in the game folder's `config/`). The 0.1.0 runs below stand as the
behaviour's evidence — the rules are the same file, byte for byte.

## 0.1.0 — the retired `.hnmod` bundle

Validated on Linux with Rust 1.95.0 on **2026-11-09**, against Horizon
`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9` + horizon-mixins
`5a64af938ec86b00d53d16a408aabc0038fb3e57` (the exact revisions in the retired
`compatibility.json`). The previous record was the `83ad384f` pin.

| Check | Result |
|---|---|
| `cargo fmt` + `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, 0 warnings |
| `cargo test --locked --offline` | 21 passed, 0 failed |
| `python3 tools/horizon.py stage` | pinned Horizon export, 89 s |
| `python3 tools/horizon.py check` | exit 0, 0 warnings, 53 s |
| `python3 tools/horizon.py test` | embedded `game::artifacts::tests`: 21 passed, 1240 filtered |
| `python3 tools/horizon.py build` | fast client binary, exit 0 (479 s) |
| `tools/package.sh` | `.hmod` 4,492 B `d2136172…b7321d` (15 entries); `.hnmod` with the content embedded 14,874 B `ca84a1cb…8b8e9` (10 entries, incl. `mixins/artifacts/data/artifacts-content.hmod`); a second run reproduced both |
| `cargo horizon-mod check artifacts.hnmod --kind native-mod` | exit 0, `native-mod … for 26.3` |
| `tools/e2e.sh` | `PASS` + `EXIT:0` (`ports/_shared/evidence/artifacts/e2e.log`) |
| `SELFTEST=1 tools/e2e.sh` | `FAIL` + `EXIT:1` (`e2e-negative.log`) |
| `EMBEDDED=1 tools/e2e.sh` (no `--dev-mod`) | `PASS` + `EXIT:0` (`e2e-embedded.log`), control leg shows the ids unknown |
| `EMBEDDED=1 SELFTEST=1 tools/e2e.sh` | `FAIL` + `EXIT:1` (`e2e-embedded-selftest.log`) |
| `ports/tools/check-e2e-logs.py artifacts --strict` | 4/4 ok |

The retired tooling (`tools/horizon.py`, `tools/package.sh`, `tools/test_stage.py`,
`tools/test_template.py`, `tools/audit/`) is kept under
`ports/_shared/evidence/artifacts/retired-hnmod-0.1.0/tools/`; the 0.1.0 `.hmod` and
`.hnmod` are beside it. Those commands no longer run — the format they target is gone.

No Minecraft resources or player data in the repository are read or changed; e2e runs
use a scratch `HORIZON_HOME`/`XDG_*` under `/tmp/opencode`.
