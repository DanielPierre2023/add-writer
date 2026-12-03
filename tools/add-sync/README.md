# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/wordcraft that ADD Writer was last taken from
(WordCraft 0.18.1). The weekly sync reads it, renames the newer upstream changes the same way and
merges them, then moves it forward.

## Renames

| Upstream | ADD Writer |
|---|---|
| WordCraft (display name) | ADD Writer |
| `wordcraft` (binaries, packages, folders, kebab ids, MCP server and tool names, the `wordcraft.tsv` catalog name) | `add-writer` |
| `wordcraft_` / `_wordcraft` (Rust crate names, snake ids, log targets) | `add_writer_` / `_add_writer` |
| `WordCraft<Name>`, `Wordcraft<Name>`, `…::WordCraft` (identifiers, WiX ids such as `WordcraftExe`, `WordCraftVersion`) | `AddWriter<Name>`, `…::AddWriter` |
| `wordcraft<Name>` (camelCase) | `addWriter<Name>` |
| `WORDCRAFT_` (environment variables), `EnvNames::for_app("WORDCRAFT")` | `ADD_WRITER_`, `for_app("ADD_WRITER")` |
| Windows ProgIDs `WordCraft.Document`, `WordCraft.RichText`, … | `AddWriter.Document`, … (a ProgID takes no space) |
| `ai.storyteller.wordcraft` (bundle, app and desktop id) | `com.addindividualsolutions.add-writer` |
| storytold/wordcraft (any case), getartcraft.com/apps/wordcraft | DanielPierre2023/add-writer |
| storytold/craft-libs (Cargo.toml, crates/ui-egui/Cargo.toml, Cargo.lock) | DanielPierre2023/craft-libs, same revision |
| storytold/craft-i18n (`craft-i18n.rev`, the Flatpak manifests, the README's quick start; the catalogs are `add-writer.tsv` there) | DanielPierre2023/craft-i18n |
| `CARGO_BIN_EXE_wordcraft…` | `CARGO_BIN_EXE_add-writer…` (Cargo keeps the dash) |
| `Programs\ArtCraft\WordCraft`, MSI suite folder `ArtCraft` | `Programs\ADD\ADD Writer`, `ADD` |
| "ArtCraft Launcher" | "ADD Launcher" |
| Manufacturer / vendor / developer Learning Machines LLC | ADD Individual Solutions Ltd |

"a ADD" in English text becomes "an ADD". The WiX UpgradeCode and the `WordcraftApp` /
`WordcraftFileTypes` component GUIDs are ADD Writer's own (`AddWriterApp`, `AddWriterFileTypes`)
and must never take upstream's values, so ADD Writer installs beside WordCraft. The display name
has a space: quote it in shell scripts.

## Kept as upstream wrote them

Documents, user files, web pages and the shared craft-libs crates depend on these:

- the document formats themselves (`.docx`, `.doc`, `.odt`, `.rtf`, `.txt`, `.md`, `.html`) and
  WordCraft's own markers inside them, so documents round-trip between both apps:
  the .docx fit part `customxml/wordcraftfit.xml` (root `wordcraftFit`, namespace
  `urn:wordcraft:fit`, kind `wordcraft-fit-v1`), craft-docx's `wordcraft:*` passthrough keys
  (`customXml.roots`, `embedded.parts`, `settings.orig`, `vbaProject.related`, `app.kept`,
  `glossary.read`, `settings.mailMerge.rels`, `theme.fonts`, `unmodelled.roots` — the library names
  them, so literals in tests keep the spelling), the canvas transform extension
  `urn:wordcraft:canvas-xfrm`, and the ODT embedded-object marker `<wordcraft:odf-object`;
- craft-libs' own emitted names where there is no hook: craft-odf writes `meta:generator`
  "WordCraft" and the ODF marker style names `WordCraft_20_*`; craft-proof searches
  `WordCraft/dictionaries` paths. Where craft-libs has a hook, ADD Writer uses it (see below);
- the web build's page API `window.wordcraft` / `self.wordcraft` (`const APP` in
  `apps/add-writer-web/src/api.rs` and `host.rs`; craft-web-api's contract), so pages written for
  it keep working;
- craft-libs identifiers: `craft::update::suite::WORDCRAFT` (replaced by an app-side override);
- other storytold repositories: storytold/egui and storytold/winit (`[patch.crates-io]`),
  storytold/vectorcraft and storytold/winprint (git dependencies), craft-fonts (ADD's fork at
  upstream's commit), craft-contrib, and links to numbered upstream issues and pull requests;
- data files, byte for byte: the validation corpus `crates/validate/corpus/` (and its generators
  and manifests), the fixed test fonts in `assets/fonts/`, and made-up test font names such as
  "AddWriter Nowhere Face" rename only together with the tests that assert them;
- authorship: "WordCraft contributors" in ATTRIBUTION.md, the licences and `docs/contributors.md`;
  upstream's screenshots in `docs/images/` (names and links); the macOS DMG Finder layout
  `packaging/macos/dmg/dmg-layout.DS_Store` (a binary whose old name bytes are inert); the Flatpak
  launcher path `xdg-data/ArtCraft/versions`.

## Not taken from upstream

- The ArtCraft brand: `docs/brand/`, the title bar's and backstage's Discord community button and
  its `ui.discord` command, Options › General "Show the community button" (`show_discord`), the
  ribbon Help group's Community Discord button, the `discord`/`discordPill` icons, the About
  window's Discord link, and the Discord, getartcraft.com, SonarCloud, CodeRabbit and "Crafting
  Apps" parts of the README, docs, MCP instructions and packaging metadata. Removed with the
  feature, its tests: `title_bar_discord_button_keeps_accent_fill_and_icon_contrast_in_wide_and_narrow_windows`
  and `discord_icons_distinguish_title_bar_pill_and_ribbon_accent` (`crates/ui-egui/src/chrome/tests.rs`)
  and `the_community_button_off_hides_the_backstage_discord_link_too` (`crates/ui-egui/src/tests/chrome.rs`).
- The page-and-pen app icon: `assets/app-icon/` is the ADD mark, rendered by `packaging/icons.sh`
  (resvg; the Nightly variants are the same artwork on a deeper tile). Upstream's pixel-derivation
  machinery went with it: `packaging/nightly-icons.py`, `packaging/nightly-icons-tests.py` (its
  suite line in `packaging/nightly-tests.py`) and `assets/app-icon/nightly-provenance.json`.
- Upstream's workflows (`.github/workflows/*`), `.github/dependabot.yml`, the nightly-signing
  policy and Linux public key, their contract test (`packaging/nightly-release-tests.py`, and its
  line in `packaging/nightly-tests.py`), `docs/nightly-release-preparation.md` and
  `sonar-project.properties`. CI is `.github/workflows/build.yml`.
- LICENSE-MIT, NOTICE, README.md, AGENTS.md's "This repository" section, ATTRIBUTION.md's icon
  rows and `docs/releasing.md`'s first section carry ADD's own text: merge upstream changes into
  them by hand.

## ADD's own additions

- Saved files name this app through craft-libs' hooks: `craft_docx::set_application_name("ADD
  Writer")` before every .docx write (`crates/docx/src/lib.rs`), RTF
  `export_with_generator(&shared, "ADD Writer")`, and the LaTeX byline and HTML generator meta
  rewritten app-side (`crates/formats/src/latex.rs`, `html.rs`). ODT keeps craft-odf's
  `meta:generator` (no hook).
- Self-update from this repository's releases, with the ADD icon, navy accent, developer and
  bundle id (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`); the Windows version resource's
  CompanyName and LegalCopyright (`apps/add-writer/build.rs`).
- About window links: "Source code" and "Report a problem" to this repository only; the MCP
  server's instructions name this repository and its issue tracker; the sample document's
  hyperlink opens this repository.
- The interface catalogs come from ADD's craft-i18n fork (`craft-i18n.rev`), where the Romanian
  catalog was completed; `APP_CATALOG` is `add-writer.tsv`.
