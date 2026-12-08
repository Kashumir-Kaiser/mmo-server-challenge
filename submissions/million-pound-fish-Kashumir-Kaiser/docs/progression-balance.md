# Stage 1 progression baseline

This document records the initial tuning envelope for the gameplay branch. It is a mathematical model, not a measured playthrough or a guarantee of player completion time. The server remains authoritative. Re-run `node tools/check-balance.mjs` and the full release suite after modifying these assumptions.

## Player milestones

| Milestone | Target active play time | Acceptance condition |
|---|---:|---|
| First fish and skiff license | 2–5 min | A fresh player catches a fish and completes the village tutorial. |
| First rod upgrade and first school arrival | 5–10 min | First upgrade can be funded by the quest reward alone; ferry fare or free sailing remains available. |
| First learned school technique | 8–15 min | The player completes a school's first quest and uses its learned technique. |
| Complete a school storyline | 20–35 min | Three skills, mastery trial and boss permit earned; gear can be afforded from catches and quest rewards. |
| First regional boss clear | 25–45 min | A prepared solo player or crew clears all three phases. |
| Full four-school tour | 60–120 min | All four quest lines and boss clears; optional objectives are not a forced grind. |
| Leviathan | Endgame | Recommended rod level 4+, line level 3+; still accessible early for a voluntary difficult challenge. |

Targets are cumulative from account creation. Travel, learning, mistakes, random species selection and multiplayer assistance can change results substantially. These are playtest hypotheses, not enforced timers. Do not add forced waiting to hit the targets.

## Equipment cost envelope

The shared `web/balance.json` table controls prices and maximum rod output. Each component costs 27 materials and 550 coins to max; both cost 54 and 1,100. The first upgrade costs one material and no coins, preserving tutorial access. Level 4 and 5 rod output requires verified quality 100 and 115 respectively.

## Solo catch model

The following exact expectations enumerate every integer weight in the current catalog, weighted by the ordinary regional species probabilities. Assume every check succeeds with quality at least 115, no fittings, techniques, crew, bonuses or failures. Numbers are successful checks per catch; not seconds or server benchmarks.

| Habitat | Rod 1 | Rod 2 | Rod 3 | Rod 4 | Rod 5 | Average sale coins | Average ordinary harvest materials |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ternhaven / ordinary open water | 3.00 | 2.00 | 1.00 | 1.00 | 1.00 | 62.00 | 1.55 |
| Open-water hotspot shoal | 7.50 | 4.00 | 2.80 | 2.20 | 1.90 | 512.00 | 10.55 |
| Dragonhook | 6.40 | 3.41 | 2.47 | 1.99 | 1.64 | 202.20 | 3.82 |
| Yin-Yang | 6.05 | 3.20 | 2.35 | 1.88 | 1.64 | 178.18 | 3.41 |
| Jade Current | 6.40 | 3.41 | 2.47 | 1.99 | 1.64 | 186.70 | 3.53 |
| Stormfang | 7.40 | 3.99 | 2.80 | 2.33 | 1.85 | 215.25 | 4.03 |

Sale and harvest are mutually exclusive. Regional harvest also grants regional parts; the table excludes them. Hotspot shoals remain a deliberate opportunistic reward; their availability depends on the seeded hotspot and valid casting terrain, not on this table. Measure their actual economy impact in playtests.

## Boss progression

| Encounter | Base phase pulls | Total | Perfect-quality max rod, no techniques or crew |
|---|---|---:|---:|
| Horned Dragon Carp | 16 / 20 / 24 | 60 | 12 checks |
| Twin-Soul Koi | 18 / 24 / 26 | 68 | 13 checks |
| Jadeback Guardian | 20 / 26 / 30 | 76 | 15 checks |
| Thunderjaw Shark | 22 / 28 / 32 | 82 | 14 checks |
| Leviathan | 24 / 32 / 40 | 96 | 20 checks |

The regional boss model assumes quality 150, so its phase bonuses apply. Leviathan has no phase-specific modifiers yet. Its expanded resistance is an interim fix, not the final boss redesign. With only the level-2 blank, Leviathan takes 48 successful checks before misses or other effects. Early access remains a choice rather than a recommendation.

## Validation gates

- Tutorial reward can fund the initial blank and unlock diving.
- Higher component prices match both server checks and client affordability.
- Rare fish remain multiple-check encounters even with a fully upgraded rod.
- School technique quests and regional boss permit prerequisites remain reachable.
- The same deterministic weight and species draws are preserved; no changes to core USE or terrain.
- Real multiplayer smoke tests, Rust unit tests, dev-feature tests and official conformance/hold measurements are required before considering the gameplay balance validated.
- Later character progression must account for these prices and resistance values instead of multiplying every stat without a ceiling.

## Next stage

Introduce ranks, experience, mastery and meaningful attributes. Design those systems around verified catch events and retain the existing first-fish, school, equipment and permit gates. Avoid per-tick simulation for inactive accounts.

## Stage 3 combat update

The earlier tables are the pre-combat resistance baseline, not current round counts. Advanced encounters introduce personal endurance, tension, tactics, counterable telegraphs and one-round openings. The rules and species profiles are documented in the README and `web/combat.json`. Core pull budgets and regional phase quality rules remain the starting point.

The automated Rust model `deliberate_play_can_clear_every_boss_with_low_level_gear` now exercises every actual boss phase, using the actual rod and phase calculations for level-2 gear at quality 120 and level-5 gear at quality 150. It chooses Brace for a Surge, Release for a Dive or Lightning, and otherwise manages energy and tension before reeling. No attributes, equipment fittings, techniques, mastery, crew, or failures are assumed. The acceptance bound is fewer than 300 verified rounds with zero overload damage. This proves a viable tactical route under the modeled inputs when the Rust test passes; it is not a measured average playtime or live-browser test. The separate multiplayer smoke scenario uses the telegraphed counters on actual fishing checks.

For future technique expansion, openings are personal and nonstacking. No ability should remove the requirement to submit a valid check or grant a reward from a failed line. Evaluate the release build and full regression suite before declaring Stage 3 fully validated.

## Stage 5 refinement economy baseline

All 36 component refinements together cost 21,120 coins, 768 common materials, 336 regional parts and 12 guardian cores (three from each regional guardian). This excludes the initial component craft prices and ordinary blank/line/fitting upgrades. A single component's full refinement costs 880 coins / 32 materials / 14 parts / one core times the rarity factor for the first three resources only. It is intentionally a long-term optional sink, not a required gate to current boss encounters. Qualified crews can earn cores without needing to win ownership of the fish; no core sale or exchange is implemented. The level-3 equipment effects preserve a maximum 164 personal endurance and 100 focus, and do not change base movement or the core protocol. The worst-case modeled inventory snapshot with refinement is 1,288 bytes including framing (1,300-byte limit); the Rust regression covers this bound. Further equipment or economy fields should use a separate compact, change-driven snapshot rather than growing the existing inventory frame. Prices are initial analytical tuning, not a measured completion-time target.

## Mythical equipment

Four mythical recipes together require an additional 10,000 coins, 170 materials, 80 regional parts, eight guardian cores and four Leviathan essence, excluding the prerequisite +3 legendary masterworks. Their benefits are contextual rather than a further global tier of upgrades. New relic state is transmitted separately; the kit tuple still has four slots and one 16-bit ownership mask. The endgame resource requirement is optional and provisional until live testing.

Worst-case modeled inventory size with all four mythical slots active is 1,292 bytes including framing; the separate maximum relic record is 48 bytes including framing. Rust packet-size regressions cover both. No new state is sent on ordinary movement ticks.

## Skiff outfitter economy

All four utilities and three cosmetic trims cost 1,810 coins and 48 materials combined. Utilities cost 1,340 coins and 48 materials; trims cost 470 coins. Only one utility and one trim can be equipped. The five-point sounder bonus changes regional rare-fish selection only in surface water; no extra RNG draw, movement changes or new terrain access. The third recovery use has its ordinary item cost and cannot bypass round limits. The skiff is optional; these purchases are not progression gates. The four-field snapshot is separate from inventory.

The maximum skiff snapshot is 49 bytes including framing. Recovery allowance is personal: joining an angler with a medicine locker does not share the bonus. At maximum Luck and Trophy Chum, the sounder produces 34/28/38% common/uncommon/rare in normal regional waters and 24/30/46% in a rare shoal. It never changes nonregional selection.

### Permanent equipment catalog totals (excluding supplies and travel)

| Equipment collection | Coins | Common materials | Regional parts | Guardian cores | Leviathan essence |
|---|---:|---:|---:|---:|---:|
| Maximum blank and line | 1,100 | 54 | 0 | 0 | 0 |
| All four fittings | 600 | 24 | 20 | 0 | 0 |
| Twelve base components | 6,360 | 179 | 72 | 0 | 0 |
| All 36 refinements | 21,120 | 768 | 336 | 12 | 0 |
| Four mythical artifacts | 10,000 | 170 | 80 | 8 | 4 |
| Seven skiff items | 1,810 | 48 | 0 | 0 | 0 |
| **Total** | **40,990** | **1,243** | **508** | **20** | **4** |

These are catalog-derived collection costs, not a recommended mandatory progression path. Maxing one build costs much less. Live economy and multiplayer acceptance still require measurement.

## Stage 6 tide ecology baseline

Tide specimens substitute floor(band probability / 3) percentage points inside the relevant rarity band (normal rare ebb tide: 2 of the original 7 percentage points). Bait and Luck scale the substitution. For a given cast seed, weight, value, pulls and RNG draw count are unchanged. School quest families and reward scales are preserved. Each specimen has separate first-discovery XP. The new ecology mask does not enlarge inventory. Tide windows use server ticks, not decorative weather.
