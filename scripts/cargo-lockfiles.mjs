#!/usr/bin/env node
// Regenerates files/Cargo.lock@auth=on|off — one Cargo.lock per combination of the features that
// change the Rust workspace — with cargo, never by hand.
//
//   node scripts/cargo-lockfiles.mjs              keep every locked version, only add/remove
//                                                 workspace members (cargo update --workspace)
//   node scripts/cargo-lockfiles.mjs --upgrade    newest compatible versions (cargo generate-lockfile)
//   node scripts/cargo-lockfiles.mjs --check      fail when a lockfile is not what cargo writes
//   node scripts/cargo-lockfiles.mjs --update serde_json [--update …]
//                                                 also update these crates (security fixes)
//   --keep                                        keep the scratch workspaces (printed paths)
//
// Each combination is assembled in a scratch folder: the Rust parts of files/ (Cargo.toml, app/,
// crates/, services/, migrations/, services.json) with `@feature=on|off` conditions resolved and
// the files of disabled features removed. The paths below mirror `[features.*].files` of
// template.toml for the Rust workspace; update them when a feature adds a crate or a service.

import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const files = join(root, 'files');
const argv = process.argv.slice(2);
const args = new Set(argv);
const updates = argv.flatMap((a, i) => (a === '--update' && argv[i + 1] ? [argv[i + 1]] : []));
const upgrade = args.has('--upgrade');
const check = args.has('--check');
const keep = args.has('--keep');

/** Paths (relative to files/) that exist only when the feature is on. */
const FEATURE_PATHS = {
  auth: ['services/identity', 'crates/core/src/auth', 'migrations/1000_identity.sql'],
};
const FEATURES = Object.keys(FEATURE_PATHS);
const RUST_PARTS = ['Cargo.toml', 'app', 'crates', 'services', 'migrations', 'services.json.tmpl'];

const combos = [];
for (const auth of ['on', 'off']) combos.push({ auth });

const lockName = (sel) => 'Cargo.lock' + FEATURES.map((f) => `@${f}=${sel[f]}`).join('');

/** `name@a=on@b=off` → { name, conds: { a: 'on', b: 'off' } } for known features only. */
function parseSegment(segment) {
  const parts = segment.split('@');
  const conds = {};
  while (parts.length > 1) {
    const m = /^([a-z][a-z0-9_-]*)=([a-z0-9|_-]+)$/.exec(parts[parts.length - 1]);
    if (!m || !FEATURES.includes(m[1])) break;
    conds[m[1]] = m[2].split('|');
    parts.pop();
  }
  return { name: parts.join('@'), conds };
}

/** Copies `src` (a path inside files/) into `dest`, resolving conditions; returns nothing. */
function copyResolved(srcAbs, destDir, sel) {
  const { name, conds } = parseSegment(srcAbs.split('/').pop());
  for (const [feature, values] of Object.entries(conds)) if (!values.includes(sel[feature])) return;
  const outName = name.endsWith('.tmpl') ? name.slice(0, -'.tmpl'.length) : name;
  const destAbs = join(destDir, outName);
  if (statSync(srcAbs).isDirectory()) {
    for (const child of readdirSync(srcAbs)) copyResolved(join(srcAbs, child), destAbs, sel);
  } else {
    cpSync(srcAbs, destAbs);
  }
}

function assemble(sel) {
  const dir = mkdtempSync(join(tmpdir(), `lock-${sel.auth}-`));
  for (const entry of readdirSync(files)) {
    const { name } = parseSegment(entry);
    const out = name.endsWith('.tmpl') ? name.slice(0, -5) : name;
    if (RUST_PARTS.some((p) => p === name || p === out)) copyResolved(join(files, entry), dir, sel);
  }
  for (const [feature, paths] of Object.entries(FEATURE_PATHS)) {
    if (sel[feature] === 'on') continue;
    for (const p of paths) rmSync(join(dir, p), { recursive: true, force: true });
  }
  return dir;
}

/** The lockfile a combination starts from (none: cargo resolves it from scratch). */
function seed(sel) {
  const own = join(files, lockName(sel));
  return existsSync(own) ? own : null;
}

let failed = false;
for (const sel of combos) {
  const dir = assemble(sel);
  const target = join(files, lockName(sel));
  const start = seed(sel);
  if (start && !upgrade) cpSync(start, join(dir, 'Cargo.lock'));
  const cargoArgs = upgrade ? ['generate-lockfile'] : ['update', '--workspace'];
  execFileSync('cargo', cargoArgs, { cwd: dir, stdio: 'inherit' });
  for (const crate of updates) execFileSync('cargo', ['update', '-p', crate], { cwd: dir, stdio: 'inherit' });
  const lock = readFileSync(join(dir, 'Cargo.lock'), 'utf8');
  const name = relative(root, target);
  if (check) {
    const same = existsSync(target) && readFileSync(target, 'utf8') === lock;
    console.log(`${same ? 'ok     ' : 'DIFFERS'} ${name}`);
    failed ||= !same;
  } else {
    writeFileSync(target, lock);
    console.log(`wrote ${name}`);
  }
  if (keep) console.log(`  workspace: ${dir}`);
  else rmSync(dir, { recursive: true, force: true });
}
process.exit(failed ? 1 : 0);
