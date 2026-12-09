# Changelog

## 1.0.0 — 2026-12-09

_Forked from rust-vue-bridges 1.2.0. Not verified on the publishing machine: data=volume, docker=run: Docker >=24; data=local, docker=run: Docker >=24._

- Fork of rust-vue-bridges 1.2.0 with the algobase client built in: the algobase-client crate, docs/algobase.md, ALGOBASE_* keys, and algobase sections in AGENTS.md, SPEC.md and README.md.
- The client reads the optional warnings list of recommend and search answers.
- Security: serde_json 1.0.157, serde 1.0.230, pin-project-lite 0.2.19, vue-i18n 11.4.27, cross-spawn 7.1.2, ws 8.23.1; no unused argon2 without accounts.
- docs/bridges.md mentions docker/entrypoint.sh only when the project uses Docker.
