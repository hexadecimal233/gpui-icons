#!/usr/bin/env node
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import crypto from "node:crypto";
import { execFileSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const CRATES = path.join(ROOT, "crates");
const USER_AGENT = "gpui-icons-sync";

const args = process.argv.slice(2);
const command = args[0];
const options = { set: null, to: null, json: false };
for (let index = 1; index < args.length; index++) {
  const arg = args[index];
  if (arg === "--set") options.set = args[++index];
  else if (arg === "--to") options.to = args[++index];
  else if (arg === "--json") options.json = true;
  else throw new Error(`unknown argument: ${arg}`);
}

const COMMANDS = new Set(["check", "update"]);
if (!COMMANDS.has(command)) {
  console.error("usage: node tools/icons.mjs <check|update> [--set ID] [--to VERSION|COMMIT] [--json]");
  process.exit(2);
}
if (options.to && !options.set) {
  console.error("--to requires --set");
  process.exit(2);
}

function loadConfigs() {
  return fs
    .readdirSync(CRATES, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => {
      const file = path.join(CRATES, entry.name, "upstream.json");
      if (!fs.existsSync(file)) return null;
      return { crate: entry.name, dir: path.join(CRATES, entry.name), config: JSON.parse(fs.readFileSync(file, "utf8")) };
    })
    .filter(Boolean)
    .sort((left, right) => left.config.set.localeCompare(right.config.set));
}

async function fetchJson(url) {
  const response = await fetch(url, { headers: { "user-agent": USER_AGENT } });
  if (!response.ok) throw new Error(`${url}: ${response.status} ${response.statusText}`);
  return response.json();
}

async function download(url, file) {
  const response = await fetch(url, { headers: { "user-agent": USER_AGENT } });
  if (!response.ok) throw new Error(`${url}: ${response.status} ${response.statusText}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  fs.writeFileSync(file, bytes);
  return bytes;
}

const npmPath = (name) => name.replace("/", "%2F");

async function npmLatest(name) {
  return fetchJson(`https://registry.npmjs.org/${npmPath(name)}/latest`);
}

async function npmVersion(name, version) {
  return fetchJson(`https://registry.npmjs.org/${npmPath(name)}/${version}`);
}

async function gitHead(repo, branch) {
  try {
    const output = execFileSync(
      "git",
      ["ls-remote", `https://github.com/${repo}.git`, `refs/heads/${branch}`],
      { encoding: "utf8", timeout: 15000 },
    ).trim();
    const head = output.split(/\s+/)[0];
    if (head) return head;
  } catch {
    // Fall through to the API when git transport is blocked or slow.
  }
  const data = await fetchJson(`https://api.github.com/repos/${repo}/commits/${encodeURIComponent(branch)}`);
  if (!data.sha) throw new Error(`cannot resolve ${repo}#${branch}`);
  return data.sha;
}

async function resolveLatest(config) {
  const source = config.source;
  if (source.kind === "npm") {
    const latest = await npmLatest(source.package);
    return { version: latest.version, integrity: latest.dist.integrity, tarball: latest.dist.tarball };
  }
  if (source.kind === "github") {
    return { commit: await gitHead(source.repo, source.branch) };
  }
  throw new Error(`${config.set}: unknown source kind ${source.kind}`);
}

async function resolveTarget(config, to) {
  const source = config.source;
  if (source.kind === "npm") {
    const version = to || (await npmLatest(source.package)).version;
    const meta = await npmVersion(source.package, version);
    return { kind: "npm", version, integrity: meta.dist.integrity, tarball: meta.dist.tarball };
  }
  if (source.kind === "github") {
    const commit = to || (await gitHead(source.repo, source.branch));
    return { kind: "github", commit, tarball: `https://codeload.github.com/${source.repo}/tar.gz/${commit}` };
  }
  throw new Error(`${config.set}: unknown source kind ${source.kind}`);
}

function verifyIntegrity(bytes, integrity) {
  const expected = integrity.replace(/^sha512-/, "");
  const actual = crypto.createHash("sha512").update(bytes).digest("base64");
  if (actual !== expected) throw new Error(`integrity mismatch: expected ${integrity}, got sha512-${actual}`);
}

function extractTarball(tarball, temp, integrity) {
  const archive = path.join(temp, "source.tgz");
  return download(tarball, archive).then((bytes) => {
    if (integrity) verifyIntegrity(bytes, integrity);
    const source = path.join(temp, "source");
    fs.mkdirSync(source, { recursive: true });
    execFileSync("tar", ["-xzf", archive, "-C", source]);
    return source;
  });
}

function packageRoot(source, kind) {
  if (kind === "npm") return path.join(source, "package");
  const entries = fs.readdirSync(source, { withFileTypes: true }).filter((entry) => entry.isDirectory());
  if (entries.length !== 1) throw new Error(`expected one GitHub archive root, got ${entries.length}`);
  return path.join(source, entries[0].name);
}

function clear(dir) {
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
}

function copyTree(source, target) {
  fs.cpSync(source, target, { recursive: true });
}

function svgStems(dir, recursive) {
  const names = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const file = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (recursive) names.push(...svgStems(file, true));
    } else if (entry.name.endsWith(".svg")) {
      names.push(entry.name.slice(0, -4));
    }
  }
  return names.sort();
}

function unique(names) {
  const sorted = [...new Set(names)].sort();
  if (sorted.length !== names.length) {
    const duplicates = names.filter((name, index) => names.indexOf(name) !== index);
    throw new Error(`duplicate names: ${duplicates.slice(0, 5).join(", ")}`);
  }
  return sorted;
}

function writeLines(file, values) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `${values.join("\n")}\n`);
}

function copyLicense(source, target) {
  fs.mkdirSync(path.dirname(target), { recursive: true });
  fs.copyFileSync(source, target);
}

function writeMetadata(crate, relative, value) {
  const file = path.join(crate, relative);
  if (fs.existsSync(file)) {
    const existing = JSON.parse(fs.readFileSync(file, "utf8"));
    if (JSON.stringify(existing) === JSON.stringify(value)) return;
  }
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);
}

function validate(crate, layout, expected) {
  const namesFile = path.join(crate, layout.names);
  const names = fs.readFileSync(namesFile, "utf8").trim().split("\n").filter(Boolean);
  if (names.length !== expected) throw new Error(`${layout.names}: expected ${expected}, found ${names.length}`);

  const icons = path.join(crate, layout.icons);
  const files = svgStems(icons, true);
  if (layout.kind === "phosphor") {
    for (const weight of layout.weights) {
      const count = svgStems(path.join(icons, weight), false).length;
      if (count !== expected) throw new Error(`${layout.icons}/${weight}: expected ${expected}, found ${count}`);
    }
    return;
  }
  if (layout.kind === "kubai-line" || layout.kind === "kubai-layered") {
    for (const variant of layout.variants) {
      const count = svgStems(path.join(icons, variant), true).length;
      if (count !== expected) throw new Error(`${layout.icons}/${variant}: expected ${expected}, found ${count}`);
    }
    return;
  }
  if (files.length !== expected) throw new Error(`${layout.icons}: expected ${expected}, found ${files.length}`);
}

async function installRemix({ pkg, crate, layout, target }) {
  const icons = path.join(crate, layout.icons);
  clear(icons);
  copyTree(path.join(pkg, "icons"), icons);
  const names = unique(svgStems(icons, true));
  writeLines(path.join(crate, layout.names), names);
  copyLicense(path.join(pkg, "License"), path.join(crate, layout.license));
  writeMetadata(crate, "assets/remixicon.json", {
    name: "Remix Icon",
    version: target.version,
    icon_count: names.length,
    source: target.tarball,
    homepage: "https://remixicon.com",
    repository: "https://github.com/Remix-Design/RemixIcon",
    license: "Remix Icon License 1.0",
  });
  validate(crate, layout, names.length);
}

async function installLucide({ pkg, crate, layout, target }) {
  const icons = path.join(crate, layout.icons);
  clear(icons);
  copyTree(path.join(pkg, "icons"), icons);
  const names = unique(svgStems(icons, false));
  writeLines(path.join(crate, layout.names), names);
  copyLicense(path.join(pkg, "LICENSE"), path.join(crate, layout.license));
  writeMetadata(crate, "assets/lucide.json", {
    name: "Lucide",
    version: target.version,
    icon_count: names.length,
    source: target.tarball,
    homepage: "https://lucide.dev",
    repository: "https://github.com/lucide-icons/lucide",
    license: "ISC",
  });
  validate(crate, layout, names.length);
}

async function installPhosphor({ pkg, crate, layout, target }) {
  const icons = path.join(crate, layout.icons);
  clear(icons);
  for (const weight of layout.weights) {
    copyTree(path.join(pkg, "assets", weight), path.join(icons, weight));
  }
  const names = unique(svgStems(path.join(pkg, "assets", "regular"), false));
  writeLines(path.join(crate, layout.names), names);
  copyLicense(path.join(pkg, "LICENSE"), path.join(crate, layout.license));
  writeMetadata(crate, "assets/phosphor.json", {
    name: "Phosphor Icons",
    version: target.version,
    icons: names.length,
    weights: layout.weights.length,
    icon_count: names.length * layout.weights.length,
    source: target.tarball,
    homepage: "https://phosphoricons.com",
    repository: "https://github.com/phosphor-icons/core",
    license: "MIT",
  });
  validate(crate, layout, names.length);
}

function stripGhost(markup) {
  const stack = [];
  let hide = 0;
  return markup.replace(/<g( [^>]*)?>|<\/g>|<[^>]+>/g, (token, attrs) => {
    if (token === "</g>") {
      const top = stack.pop();
      if (top === "hide") hide--;
      return top === "keep" && !hide ? token : "";
    }
    if (token.startsWith("<g") && (token[2] === " " || token[2] === ">")) {
      if (/opacity="0"/.test(attrs || "")) {
        stack.push("hide");
        hide++;
        return "";
      }
      const keep = /mask=/.test(attrs || "");
      stack.push(keep ? "keep" : "drop");
      return keep && !hide ? token : "";
    }
    return hide ? "" : token;
  });
}

async function installKubaiLine({ pkg, crate, layout, target }) {
  const icons = path.join(crate, layout.icons);
  clear(icons);
  const lineModule = await import(pathToFileURL(path.join(pkg, "packages/core/src/line.js")).href);
  const { lineStill, lineMarkup } = lineModule;
  const source = path.join(pkg, "icons-line");
  const names = [];

  for (const file of fs.readdirSync(source).sort()) {
    if (!file.endsWith(".json")) continue;
    const def = JSON.parse(fs.readFileSync(path.join(source, file), "utf8"));
    names.push(def.name);
    for (const variant of layout.variants) {
      let svg;
      if (variant === "line-duo" || variant === "solid-tint") {
        const colors = { dark: "currentColor", light: "#BAC5FA", fill: "#E8ECFD" };
        if (def.tone) colors.badge = def.tone;
        const markup = lineMarkup(def, { s: 2, variant, colors })
          .replace(/ pathLength="1"/g, "")
          .replace(/__K__/g, def.name);
        svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="128" height="128" fill="none">${stripGhost(markup)}</svg>`;
      } else {
        svg = lineStill(def, {
          s: 2,
          variant,
          color: "currentColor",
          size: 24,
          id: def.name,
          ...(def.tone ? { badge: def.tone } : {}),
        });
      }
      const dir = path.join(icons, variant, def.category);
      fs.mkdirSync(dir, { recursive: true });
      fs.writeFileSync(path.join(dir, `${def.name}.svg`), `${svg}\n`);
    }
  }

  const uniqueNames = unique(names);
  writeLines(path.join(crate, layout.names), uniqueNames);
  copyLicense(path.join(pkg, "LICENSE-ICONS"), path.join(crate, layout.license));
  const corePackage = JSON.parse(fs.readFileSync(path.join(pkg, "packages/core/package.json"), "utf8"));
  writeMetadata(crate, "assets/kubai.json", {
    name: "Kubai Icons (Line)",
    version: corePackage.version,
    commit: target.commit,
    icon_count: uniqueNames.length,
    variants: layout.variants,
    source: "https://github.com/kubai087/kubai-icons",
    homepage: "https://icons.kubai.design",
    license: "MIT",
  });
  validate(crate, layout, uniqueNames.length);
}

async function installKubaiDuotone({ pkg, crate, layout, target }) {
  const icons = path.join(crate, layout.icons);
  clear(icons);
  const metadata = JSON.parse(fs.readFileSync(path.join(pkg, "duotone.json"), "utf8"));
  const names = [];
  for (const item of metadata) {
    const category = item.category || "uncategorized";
    const dir = path.join(icons, category);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(pkg, "svg-duotone-mono", `${item.name}.svg`), path.join(dir, `${item.name}.svg`));
    names.push(item.name);
  }
  const uniqueNames = unique(names);
  writeLines(path.join(crate, layout.names), uniqueNames);
  copyLicense(path.join(pkg, "LICENSE"), path.join(crate, layout.license));
  writeMetadata(crate, "assets/kubai-duotone.json", {
    name: "Kubai Icons (Duotone)",
    version: target.version,
    icon_count: uniqueNames.length,
    source: "https://www.npmjs.com/package/kubai-icons-static",
    homepage: "https://icons.kubai.design",
    license: "MIT",
  });
  validate(crate, layout, uniqueNames.length);
}

async function installKubaiLayered({ pkg, crate, layout, target }) {
  const icons = path.join(crate, layout.icons);
  clear(icons);
  const metadata = JSON.parse(fs.readFileSync(path.join(pkg, "icons.json"), "utf8"));
  const names = [];
  for (const variant of layout.variants) {
    const source = path.join(pkg, variant === "color" ? "svg" : "svg-soft");
    for (const item of metadata) {
      const category = item.category || "uncategorized";
      const dir = path.join(icons, variant, category);
      fs.mkdirSync(dir, { recursive: true });
      const file = path.join(dir, `${item.name}.svg`);
      const svg = fs
        .readFileSync(path.join(source, `${item.name}.svg`), "utf8")
        .replace('width="24" height="24"', 'width="128" height="128"');
      fs.writeFileSync(file, svg);
      if (variant === layout.variants[0]) names.push(item.name);
    }
  }
  const uniqueNames = unique(names);
  writeLines(path.join(crate, layout.names), uniqueNames);
  copyLicense(path.join(pkg, "LICENSE"), path.join(crate, layout.license));
  writeMetadata(crate, "assets/kubai-layered.json", {
    name: "Kubai Icons (Layered)",
    version: target.version,
    icon_count: uniqueNames.length,
    variants: layout.variants,
    source: "https://www.npmjs.com/package/kubai-icons-static",
    homepage: "https://icons.kubai.design",
    license: "MIT",
  });
  validate(crate, layout, uniqueNames.length);
}

const INSTALLERS = {
  remix: installRemix,
  lucide: installLucide,
  phosphor: installPhosphor,
  "kubai-line": installKubaiLine,
  "kubai-duotone": installKubaiDuotone,
  "kubai-layered": installKubaiLayered,
};

async function updateOne(entry) {
  const { crate, dir, config } = entry;
  const target = await resolveTarget(config, options.to);
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), `gpui-icons-${config.set}-`));
  try {
    const source = await extractTarball(target.tarball, temp, target.integrity);
    const pkg = packageRoot(source, target.kind);
    const installer = INSTALLERS[config.layout.kind];
    if (!installer) throw new Error(`${config.set}: unknown layout ${config.layout.kind}`);
    await installer({ pkg, crate: dir, layout: config.layout, target });

    if (target.kind === "npm") {
      config.source.version = target.version;
      config.source.integrity = target.integrity;
    } else {
      config.source.commit = target.commit;
    }
    fs.writeFileSync(path.join(dir, "upstream.json"), `${JSON.stringify(config, null, 2)}\n`);
    return target;
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

async function main() {
  const selected = loadConfigs().filter((entry) => !options.set || entry.config.set === options.set);
  if (!selected.length) throw new Error("no matching crates");

  if (command === "check") {
    const rows = [];
    let changed = false;
    for (const { config } of selected) {
      const pinned = config.source.version || config.source.commit;
      try {
        const latest = await resolveLatest(config);
        const next = latest.version || latest.commit;
        const status = next === pinned ? "ok" : "update";
        changed ||= status !== "ok";
        rows.push({ set: config.set, pinned, latest: next, status });
      } catch (error) {
        changed = true;
        rows.push({ set: config.set, pinned, latest: "-", status: `error: ${error.message}` });
      }
    }
    if (options.json) {
      console.log(JSON.stringify(rows, null, 2));
    } else {
      const width = Math.max(3, ...rows.map((row) => row.set.length));
      console.log(`${"set".padEnd(width)}  pinned     latest     status`);
      for (const row of rows) {
        console.log(`${row.set.padEnd(width)}  ${row.pinned.padEnd(10)} ${row.latest.padEnd(10)} ${row.status}`);
      }
    }
    if (changed) process.exitCode = 1;
    return;
  }

  for (const entry of selected) {
    const target = await updateOne(entry);
    console.log(`${entry.config.set}: ${target.version || target.commit}`);
  }
  console.log("updated; run cargo test and review the diff");
}

main().catch((error) => {
  console.error(error.stack || error.message || error);
  process.exit(1);
});
