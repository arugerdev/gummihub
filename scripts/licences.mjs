// Writes the licences of everything that goes inside the installer. It fails if one has no text,
// because then the installer could not be given to anyone.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

const OUTPUT = "apps/desktop/src-tauri/licences.txt";
const TARGET = "x86_64-pc-windows-msvc";
const IS_TEXT = /^(licen[cs]e|copying|copyright|notice|unlicense)/i;

/** For the packages that do not bring their text. Each one says which licence it has. */
const common = (name) => readFileSync(join("scripts", "licences", `${name}.txt`), "utf8");

function textsOf(folder) {
  const names = readdirSync(folder, { withFileTypes: true });
  const files = names.filter((file) => file.isFile() && IS_TEXT.test(file.name));
  return files.map((file) => readFileSync(join(folder, file.name), "utf8"));
}

function crates() {
  const run = (...args) => execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 1 << 28 });
  const all = JSON.parse(
    run("metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET),
  );
  // Without what is only for building or testing.
  const used = new Set(
    run(
      "tree",
      "-p",
      "gummihub",
      "-e",
      "normal",
      "--target",
      TARGET,
      "--prefix",
      "none",
      "--locked",
    )
      .split("\n")
      .map((line) => line.trim().split(" ").slice(0, 2).join(" ")),
  );
  return all.packages
    .filter(({ name, version, source }) => source && used.has(`${name} v${version}`))
    .map(({ name, version, license, authors, manifest_path }) => ({
      name,
      version,
      license,
      authors,
      folder: dirname(manifest_path),
    }));
}

function packages() {
  const found = new Map();
  const visit = (name, from) => {
    let folder = dirname(createRequire(from).resolve(name));
    const isRoot = () => {
      const file = join(folder, "package.json");
      return existsSync(file) && JSON.parse(readFileSync(file, "utf8")).name === name;
    };
    while (!isRoot()) folder = dirname(folder);
    if (found.has(folder)) return;
    const file = join(folder, "package.json");
    const { version, license, author, dependencies = {} } = JSON.parse(readFileSync(file, "utf8"));
    const authors = [typeof author === "object" ? author.name : author].filter(Boolean);
    found.set(folder, { name, version, license, authors, folder });
    for (const other of Object.keys(dependencies)) visit(other, file);
  };
  const app = join(process.cwd(), "apps/desktop/package.json");
  const { dependencies } = JSON.parse(readFileSync(app, "utf8"));
  for (const name of Object.keys(dependencies)) visit(name, app);
  return [...found.values()];
}

const texts = new Map();
const missing = [];
for (const item of [...crates(), ...packages()]) {
  let own = textsOf(item.folder);
  if (own.length === 0) {
    const known = ["MIT", "Apache-2.0", "MPL-2.0", "BSD-3-Clause"].find((name) =>
      item.license?.includes(name),
    );
    if (!known) {
      missing.push(`${item.name} ${item.version} (${item.license})`);
      continue;
    }
    const who = item.authors.length > 0 ? item.authors.join(", ") : `the authors of ${item.name}`;
    own = [`Copyright (c) ${who}\n\n${common(known)}`];
  }
  for (const text of own) {
    const clean = text.replaceAll("\r\n", "\n").trim();
    const names = texts.get(clean) ?? [];
    texts.set(clean, [...names, `${item.name} ${item.version} (${item.license})`]);
  }
}
// Its settings for KH3 go inside the program.
const loader = readFileSync("apps/desktop/src-tauri/ue4ss-kh3/LICENSE", "utf8").trim();
texts.set(loader, [...(texts.get(loader) ?? []), "Settings of UE4SS 4.0.0 (MIT), changed"]);
if (missing.length > 0) {
  console.error(`Without a licence text:\n${missing.join("\n")}`);
  process.exit(1);
}

const line = "=".repeat(80);
const parts = [...texts].map(([text, names]) => `${line}\n${names.join("\n")}\n${line}\n\n${text}`);
const head = `GummiHub is free software under the GNU General Public License, version 3.
Its source code is at https://github.com/arugerdev/gummihub

${readFileSync("LICENSE", "utf8").trim()}

${line}

GummiHub is made with the following, each one with its own licence.`;
writeFileSync(OUTPUT, `${[head, ...parts].join("\n\n")}\n`);
console.log(`${OUTPUT}: ${texts.size} texts`);
