# Developer guide

## Repository layout

```text
native/             Domain, diagnostics, OS inventory, history, CLI, MCP
desktop/            Native GPUI interface, tray indicators and OS integration
locales/            25 language catalogs keyed by English identifiers (fr.json is the source)
packaging/          Linux package metadata, GRUB entry, icons
scripts/            Packaging, benchmark, screenshots, visual regression and offline localization
tests/              Presentation contracts and CLI/MCP integration with the official SDK
third_party/        The GPLv2 preboot memory test component and its sources
docs/               This documentation site (VitePress)
```

## Building

Docker provides Rust and the GPUI system libraries without installing a compiler on the host.

```sh
npm ci

# Desktop application, built in the GPUI toolchain container
npm run desktop
desktop/target/release/computy

# Linux .deb package, written to release/
npm run package

# Engine and CLI only
npm run build:engine
./native/target/release/computy-cli --help
```

For a host build you need Rust 1.100+ and the
[GPUI platform libraries](https://github.com/zed-industries/zed/blob/main/docs/src/development/linux.md).
macOS disk images come from `scripts/package-macos.sh`; Windows builds are distributed as a
portable zip. Build Windows and macOS packages on their own operating systems — or let GitHub
Actions do it.

## Checks

```sh
npm test                 # Node contracts, catalogs, CLI/MCP integration
npm run test:native      # Engine tests
npm run test:desktop     # Desktop tests in the GPUI container
npm run check:privacy    # No home paths, host names or private terms in tracked files
npm run spellcheck       # English everywhere except the translation catalogs (CSpell)
npm run format:check

# Everything in one container
docker compose run --build --rm verify
```

**Red → Green → Refactor** cycles are recorded in the [RGR journal](../project/rgr). The
[validation report](../project/validation) lists observed results and the platforms that still
need testing on physical machines.

## Continuous integration

| Workflow | Runs on | Does |
| --- | --- | --- |
| **Computy checks and packages** (`checks.yml`) | Pull requests and pushes to `main` that touch code | Format, clippy, tests and packages on Linux, Windows, Intel Mac and Apple Silicon |
| **PR title** (`pr-title.yml`) | Pull requests | Checks that the title, which becomes the squash commit on `main`, follows Conventional Commits and is spelled in English |
| **Release downloads** (`release.yml`) | A published GitHub release | Validates versions and changelog, builds every platform and attaches the installers |
| **Screenshots** (`screenshots.yml`) and **Publish screenshots** (`screenshots-publish.yml`) | Pull requests and pushes to `main` that touch the interface, its translations or the demo data | Capture every screen, light and dark; preview the changed ones in the pull request; update the README and site images |
| **Documentation site** (`docs.yml`) | Pushes to `main` that touch `docs/` or the changelog; manual runs | Builds this site and publishes it to GitHub Pages |

Pull requests must pass the **CI ok** check before they can be merged. A pull request that
changes only text skips the four-platform Rust build, so its check completes in seconds, and
its merge builds nothing on `main` but this site, when `docs/` or the changelog changed. Text
means Markdown, `docs/`, `.github/FUNDING.yml`, the spelling dictionaries, and the screenshot
and commit-message tooling. Markdown under `vendor/` and `third_party/` is code: `vendor/gpui`
compiles its README into the crate. The **Spelling** and **Privacy** jobs read text too, so
**CI ok** waits for them on every pull request.

That list is written twice in `checks.yml`, for pushes (`paths-ignore`) and for pull requests
(the `changes` job): change both together.

## Language and commits

Code, identifiers, comments, documentation, commit messages and pull request titles are written
in English; only the translation catalogs in `locales/` hold other languages. `npm run
spellcheck` runs [CSpell](https://cspell.org) with `cspell.json`. A technical term it does not
know goes into `.cspell/project-words.txt`; text that is in another language on purpose gets a
`cspell:ignore` comment at the top of its file.

Commit messages and pull request titles follow
[Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`, for
example `fix(tray): keep the popover on the active screen`. `npm install` enables the hooks in
`.githooks/`: `commit-msg` checks the message and `pre-commit` runs the privacy check.

## Screenshots

The images in the README and on this site are never taken on a contributor's computer, and
never committed to `main`.

- **Screenshots** builds the desktop application in the GPUI container, starts it in its
  deterministic capture mode on a headless Wayland compositor and loads
  `scripts/screenshots/demo-fixture.json` — a fictional machine with no personal data. Every
  screen is captured in English, light and dark, by `scripts/screenshots/capture.py`. It runs
  without write access (safe for forks) and uploads the images as an artifact.
- **Publish screenshots** stores them on the orphan `screenshots` branch, rewritten as a single
  commit so that it never grows:
  - `current/` holds the screens of `main`, plus the light/dark presentation image composed by
    `scripts/screenshots/presentation.py`. The README links to these files and the
    documentation workflow copies them into the site.
  - `pr-<n>/` holds the previews of pull request `<n>`. Its description gets a section listing
    only the screens that are new or changed, as before / after / pixel difference
    (`scripts/screenshots/publish.py`, with a tolerance for anti-aliasing noise). Once the pull
    request is merged or closed, the next publish removes its previews.
- After a merge, if `main` has exactly the tree the pull request was captured from, its images
  are reused instead of building again.

To add a screen, add it to `SCREENS` in `capture.py` and reference it with
`<Screenshot name="…" alt="…" />` in a page. To reproduce locally (needs Docker):

```sh
npm run desktop
scripts/gpui-docker.sh python3 scripts/screenshots/capture.py --output /tmp/computy-screens
```

The separate pixel-comparison harness (`npm run visual:capture && npm run visual:compare`) checks
the interface against the pre-migration baseline; see [Validation](../project/validation).

## Documentation

```sh
npm --prefix docs ci
sh scripts/screenshots/fetch.sh  # the current screens, from the screenshots branch
npm --prefix docs run dev        # http://localhost:5173/computy/
```

Project documentation is maintained in English. User-facing changes go in the root
`CHANGELOG.md` (Keep a Changelog), which this site includes as its [changelog](../changelog).

## Translations

See [Languages and themes](../guide/languages#generating-missing-translations) for the catalogs
and the offline generator.

## Releasing

See [Installation and updates](../guide/installation#github-downloads): bump the versions,
add a dated changelog section, then publish a GitHub release with the matching tag.
