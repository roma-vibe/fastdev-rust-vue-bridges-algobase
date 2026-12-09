# Rust + Vue (bridges) with algobase client skeleton — instructions for AI agents

This repository is a fastDev skeleton (`rust-vue-bridges-algobase`). It is not a project: fastDev copies `files/` into
new projects and renders `*.tmpl` files. Read the fastDev skeleton authoring guide first
(MCP tool `get_authoring_guide`, or `docs/skeleton-authoring.md` in the fastDev repository).

- Change `template.toml` and `files/` only; `files/AGENTS.md.tmpl` and `files/SPEC.md.tmpl` are the
  instructions of the future projects, not of this repository.
- Do not commit, tag or edit `CHANGELOG.md` by hand: validate, verify and publish through fastDev
  (`validate_skeleton`, `verify_skeleton`, `publish_skeleton`). Publishing commits, creates the
  `vX.Y.Z` tag, pushes and updates the registry.
- Never move or delete a published tag.
- Everything is written in English.
- This skeleton is a fork of `rust-vue-bridges` 1.2.0 (`forked_from` in the manifest, keep it). Its
  difference is the algobase client, always on: `files/crates/algobase-client` (a member through
  `crates/*`, not in `[workspace.dependencies]`: cargo warns about unused workspace dependencies),
  `files/docs/algobase.md`, the `ALGOBASE_*` keys in `.env.example.tmpl` and algobase sections in
  `AGENTS.md.tmpl`, `SPEC.md.tmpl`, `README.md.tmpl` and `docs/architecture.md.tmpl`. Keep the
  client's types in step with the algobase contract (requests send only fields the provider
  accepts; answers take new fields as optional with `#[serde(default)]`).
- Port relevant changes of `rust-vue-bridges` by hand when `get_skeleton` shows `parent.newer`.
- The `auth` feature switches files by `features.auth` lists and `@auth=on|off` alternatives
  (`crates/core/src/lib.rs`, `caller.rs`, `Cargo.lock`, root `Cargo.toml`, `app/Cargo.toml`,
  `app/src/main.rs`, `app/src/tests.rs`). `[verify] variants` cannot turn features off, so before
  publishing also create a project with `auth` off (`create_project`, version `draft`) and run
  `npm run check` and `npm run build` in it.
- Two `Cargo.lock` files: regenerate them with `node scripts/cargo-lockfiles.mjs` (keeps locked
  versions, adds or removes workspace members; `--upgrade` for newest compatible versions,
  `--update <crate>` for one crate, `--check` to compare) whenever Rust dependencies or workspace
  members change.
- A new service must be linked in `app/` (both `auth` variants where it applies), in
  `[workspace.dependencies]` and in `services.json.tmpl`; `app/src/tests.rs` fails otherwise.
