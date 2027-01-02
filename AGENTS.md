# Krateron: rules for coding agents

Turn-based strategy on a small planet of ice and basalt, for web, iOS and Android. Written in Rust. The whole game, planet and interface, is one small picture in twelve colours that Rust draws by itself. A thin shell for each platform shows it enlarged and hands touches in. No server and no accounts of ours, no tracking. Game Center, iCloud and Play Games are the player's own. The web game and the app from GitHub use none of them.

## Enforced, not asked

1. No tool attribution anywhere: no co-author trailer or "generated with" line in a commit, pull request, issue or comment, no session link, no tool's name in a branch, no bot as author.
2. A pull request title is a Conventional Commit: `feat: a unit moves`.
3. A pull request closes one issue: its description starts with `Closes #n`.

The commit hook, `.claude/hooks/guard.js` and the required check `conventions` enforce these. Do not work around them. The repository's rules are set by `scripts/repo/apply-settings.sh` from the files here; a change to them is a pull request.
Once for each clone: `git config core.hooksPath .githooks`.

## From issue to merge

1. One issue, one agent, one worktree: `git worktree add .claude/worktrees/<issue> -b <type>/<issue>-<slug> origin/main`.
2. Read the issue and what it names, nothing else. Build only what it lists.
3. Change only what stands under "Files" in the issue. Others work on the rest right now. Something shared does not fit: a small pull request of its own first.
4. What can be seen is looked at: `cargo x look <scene>`, phone and desktop. Name the three worst faults, mend them, look once more. Then it is done.
5. `cargo x check` once, before the push. It is all that `ci` runs.
6. One pull request: `Closes #n`, up to three lines, the scenes to look at. Then `gh pr merge <n> --squash --auto`. It merges when `ci` and `conventions` are green.
7. Above about 800 hand-written lines: stop, merge what stands on its own, go on in a second pull request.
8. `main` is red: that comes before everything else. Mend it or revert.
9. A part, a shared change or a mend of `main` gets a small issue of its own first (`gh issue create`, same milestone), and its pull request closes that one. Only the last part closes the big issue.
10. A feature with words comes in all languages, in the same pull request: `docs/words.md`, "A new line". Its issue says so, and has `crates/game/words/*.txt` and the four files of characters, `crates/kit/sprites/letters-{ja,ko,zh-Hans,zh-Hant}.txt`, under "Files". Two of those may run side by side, the second one merges `main`: `docs/words.md`, "Side by side". A new galaxy has files of its own, so any number of them may: `docs/play.md`, "A level as text".

## Versions

- One milestone is one version and is called so: number, then name. One that raises only the last number is called by its number alone, such as `1.3.1`. Every issue stands in the version it ships with. "Later" is no version: an issue leaves it before work on it starts. `conventions` enforces it.
- `main` carries the next version, in `Cargo.toml` only. `ci` is red when that version has a tag. The build number is the count of commits, nobody types it.
- The middle number goes up for a milestone, and that version gets a name. The last one goes up for every small change after that, a mend or a small feature, without a name: 1.5.1, 1.5.2. The first one only when the owner says so.
- Two different builds never carry the same number. What was with testers is out: the next change has the next number.
- Each version has one lead, who takes it from the plan to published without asking: merges, forms and texts at the stores, builds for testers, the tag, the reviews. The owner picks the name, types passwords and codes and accepts terms, nobody else does.
- A merge goes to https://main-krateron.hey-41c.workers.dev only. The live web, TestFlight, the closed test on Google Play and GitHub get a version together, from one tag: `release.yml`.
- To release: all issues of the milestone closed, what is new in all languages in `scripts/stores/new.txt`, `main` green, then `git tag v1.2.0 origin/main` and `git push origin v1.2.0`. A published release and its tag cannot be changed any more. A run that got no Mac from GitHub starts again by itself, ten times at most: `again.yml`. Once Apple has the build, `gh workflow run stores -f run="testers --send" -f version=1.2.0` brings it to the public group of TestFlight.
- Android and iPhone always carry the same version and build number, else `release.yml` stops.
- After a release a pull request with the next version in `Cargo.toml` follows at once: until then `ci` is red.
- Testers get tagged versions. So the last playtest comes before the tag, on https://main-krateron.hey-41c.workers.dev, and what testers find is the next small version. By hand, `gh workflow run release` only tries the upload itself: TestFlight, and with `-f testers=true` the closed test on Google Play too, where `scripts/stores/new.txt` has to tell of that version. The same commit can be released later, it is not uploaded twice.
- A mend that cannot wait starts at the tag, not on `main`. On `main` its version would conflict and `ci` would not run, so its pull request goes against a branch made from the tag, such as `1.2`. Is it green and its issue closed by hand, its last commit gets the tag. A second pull request brings the mend to `main`.

## Decide, do not ask

Nobody answers questions during the build. A step that is refused is not worked around: note it in the pull request or the report and go on with the next thing. Take the simplest way that fits `docs/play.md` and `docs/interface.md`, and write it into the pull request as `Assumed: ...`. New ideas beyond the issue are left out.

## What is fixed

| What | Where |
|---|---|
| The rules, and the words for things | `docs/rules.md`, proven by `tests/golden` |
| What the player sees at each moment, the campaign | `docs/play.md` |
| The look of the interface, every screen | `docs/interface.md` and its pictures |
| How a letter is drawn, small and big | `docs/letters.md` |
| The look of the planet, tiles and units | `art/basalt/STYLE.md`. Read only the sections its first table names |
| The look of the planets of the five other races, do's and don'ts | `art/source/home-planets/README.md` |
| The look of the pictures of the achievements, how to add one | `art/source/achievements/README.md` |
| Every word a player sees or hears, one file for each language | `docs/words.md`, `crates/game/words` |
| The world, the figures, who talks how | `docs/story.md` |
| A galaxy: its planets, how they are won, every word that is said | its page in `docs/systems` |
| What goes to Apple and Google, and what their forms were told | `docs/app-store.md`, `docs/google-play.md` |
| How achievements and leaderboards get into the stores | `docs/achievements.md`, `scripts/stores` |
| How the planet is drawn, what is hard | `docs/engine.md` |

Where text and picture disagree, the picture wins.

## Where things go

| Crate | Holds | Knows |
|---|---|---|
| `rules` | The rules, the board, levels. No screen, no clock, no random but the state's own | nothing |
| `rivals` | Who plays against you | rules |
| `kit` | The picture and its twelve tones, letters, signs, keys, plates: the parts of the interface | nothing |
| `planet` | Draws a scene as a planet, says which tile lies under a finger. Knows no rules | kit |
| `music` | Makes the songs from lists of notes, which `art/source/music/notes.py` writes down | nothing |
| `game` | Screens, one match, saving. The only place where all meet | all above but `music` |
| `web` | The border to the web page in `shell/web` | game, music |
| `x` | The commands below | game, kit, music, rivals, rules |

- `art`: style guide, pictures, Blender sources, the code that makes the music (`art/source/music`), the first planet in JavaScript. Never needed to build or check the game.
- Every screen in every state has a name in `crates/game/src/scenes.rs`. A new state gets one. `cargo x look <name>` and `?scene=<name>` on a preview show it.

## Commands

| Command | Does |
|---|---|
| `cargo x check` | format, lint, tests: all that the checks run |
| `cargo x check long` | the campaign from the first start to the last win on phone, tablet and desktop, taps without looking, and every scene in every language: a minute. Not the measure of towers, some 15 minutes: `cargo test --release -p rivals --test towers -- --ignored --nocapture` |
| `cargo x look <scene> [phone\|tablet\|desktop] [language]` | a picture in `.look`, without a browser |
| `cargo x look all` | every scene |
| `cargo x words [language]` | what is missing or wrong in a language, each with its line. No word: one line for each language |
| `cargo x play <galaxy\|planet>` | bots play it, normal and hard: what passes, what fails and by how much, `par`. Under a minute on 3 threads; `THREADS=8` before it for more. A number behind it: so many matches, however long. No word: all planets whose file says `checked` |
| `cargo x play weeks` | the same for the 156 weekly planets, `crates/rules/levels/weeks.txt` |
| `cargo x pictures` | the pictures of the achievements and leaderboards for the stores, in `.look/stores` |
| `cargo x tap <planet> [hard] "x,y ..."` | plays by hand: the picture after these taps and a log of them, in `.look` |
| `cargo x song <name>` | a song of the game as a file in `.look`, and how long it took. `art/source/music/compare.py` holds it against the approved one |
| `cargo x pictures` | the pictures of the achievements, the leaderboards and the week for the stores, in `.look/stores`. How they look: `art/source/achievements/README.md` |
| `cargo x pictures page [language]` | the pictures of the pages at Apple and Google in all languages, in `.look/stores`: `docs/app-store.md`, `docs/google-play.md` |
| `cargo x web`, `cargo x serve` | the web build, and the web build in a browser. On Windows stop `serve` before the next `cargo x` |
| `node scripts/try.mjs "play jet; look match phone"` | the same commands on GitHub, for the pushed branch: prints what they say, pictures in `.look/try`. Also `test ...` for `cargo test ...`, and `times` |

## The style in five lines

- Twelve tones, `kit::Tone`. There is no other colour, no blend, no soft edge. On the planet of another race the eight that belong to no side have other colours: `crates/planet/src/home.rs`.
- Dusk, steel, pale and frost stand only on buildings and units of the five races, frost on bare ice too, steel and dusk on the dark tiles while something is chosen. Interface, other ground, spires and all of basalt, its units too, keep the other eight. On the planets of the five they stand on the ground and the woods too.
- A side's colour means that side. Never a button, a warning or an ornament.
- Planet and interface share one grid of pixels. Lines are one pixel.
- States change by swapping tones, at once.
- Few things on screen. What is chosen has a name and one short line, a figure speaks when something new happens: `docs/play.md`. Never a wall of text. One word for one thing: `docs/rules.md`.

## Checks: few and quick

| Runs | When |
|---|---|
| `cargo x check` | once before a push, and in `ci` |
| `cargo x check long`, phone builds, cold eyes, blind play (`docs/play.md`) | once at the end of a milestone, in the issue that closes it |

- No test for what the types or the golden logs prove already. A test asserts a behaviour the issue lists.
- All tests together stay under 30 seconds. What is slower goes to the end of a milestone.
- One look, one round of mending. A strict reviewer always finds more; stop when the issue is met.

## Smallest diff that passes

Only what the issue lists. No function without a caller. A comment is one sentence that says why. No new dependency: what the game needs is small enough to write. One exception: `play-services-games-v2`, Google's library for Play Games, only in the bundle for Google Play. No `unsafe` outside the borders to the platforms.
