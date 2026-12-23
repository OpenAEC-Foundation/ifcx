// Build ifcx-save as one small WebAssembly module for a tool in TypeScript (architecture/saving-and-merging.md), and run
// the cases of conformance/save-and-merge.json against it. The result is target/ifcx-save: the module, its glue, the
// cases and the commit it came from. A tool copies that folder.
//
//   node crates/ifcx-save-wasm/build.mjs            build and check
//   node crates/ifcx-save-wasm/build.mjs <folder>   only check the module in that folder
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const folder = process.argv[2] ?? join(root, "target/ifcx-save");

if (!process.argv[2]) {
  const small = { CARGO_PROFILE_RELEASE_OPT_LEVEL: "s", CARGO_PROFILE_RELEASE_LTO: "true", CARGO_PROFILE_RELEASE_CODEGEN_UNITS: "1", CARGO_PROFILE_RELEASE_PANIC: "abort", CARGO_PROFILE_RELEASE_STRIP: "true" };
  execFileSync("cargo", ["build", "--release", "-p", "ifcx-save-wasm", "--target", "wasm32-unknown-unknown"], { cwd: root, stdio: "inherit", env: { ...process.env, ...small } });
  mkdirSync(folder, { recursive: true });
  copyFileSync(join(root, "target/wasm32-unknown-unknown/release/ifcx_save_wasm.wasm"), join(folder, "ifcx-save.wasm"));
  copyFileSync(join(root, "crates/ifcx-save-wasm/ifcx-save.mjs"), join(folder, "ifcx-save.mjs"));
  for (const name of ["save-and-merge.json", "unknown-data.ifcx"]) copyFileSync(join(root, "conformance", name), join(folder, name));
  const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8" }).trim();
  writeFileSync(join(folder, "SOURCE"), `OpenAEC-Foundation/ifcx ${git("rev-parse", "HEAD")}${git("status", "--porcelain", "crates") ? " with local changes" : ""}\n`);
}

const { loadSave } = await import(pathToFileURL(join(folder, "ifcx-save.mjs")));
const { save, saveCopy, saveOnto } = await loadSave(readFileSync(join(folder, "ifcx-save.wasm")));
const { cases } = JSON.parse(readFileSync(join(folder, "save-and-merge.json"), "utf8"));
const text = JSON.stringify;
assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(readFileSync(join(folder, "ifcx-save.wasm")))), [], "it needs nothing around it");
for (const { name, opened, current, base, ours, separate, result, clash } of cases) {
  const run = () => saveOnto(text(current), text(opened), text(base), text(ours), separate);
  if (result) assert.deepEqual(JSON.parse(run()), result, name);
  else assert.throws(run, (error) => clash.every((place) => error.message.includes(place)), name);
}
// Digits, a byte order mark and letters outside ASCII come back as they were; also in a file larger than the memory.
const file = `\ufeff{"note":"é €","data":[{"path":"a","attributes":{"x":1,"big":9007199254740993123,"fine":1.50,"long":"${"é".repeat(2_000_000)}"}}]}\n`;
const node = (x) => text({ data: [{ path: "a", attributes: { x } }] });
assert.equal(save(file, node(1), node(1)), file);
const saved = save(file, node(1), node(2));
assert.ok(saved.startsWith("\ufeff") && saved.includes("9007199254740993123") && saved.includes("1.50") && saved.includes("é €") && saved.includes('"x": 2'));
// Pass the other writer's text directly. JSON.parse would round the integer and drop the trailing zero.
const current = '{"data":[{"path":"a","attributes":{"x":1,"big":9007199254740993123,"fine":1.50}}]}';
const merged = saveOnto(current, node(1), node(1), node(2));
assert.equal(JSON.parse(merged).data[0].attributes.x, 2);
assert.match(merged, /"big":\s*9007199254740993123\s*[,}]/);
assert.match(merged, /"fine":\s*1\.50\s*[,}]/);
assert.throws(() => save("no", node(1), node(2)), /IFCX/);
const others = readFileSync(join(folder, "unknown-data.ifcx"), "utf8");
const price = (price) => text({ data: [{ path: "lijn-7", attributes: { "acme::cost": { price } } }] });
assert.equal(save(others, price(12.5), price(12.5)), others);
assert.deepEqual(JSON.parse(save(others, price(12.5), price(13.5))), JSON.parse(others.replace("12.5", "13.5")));
const list = (items) => text({ data: [{ path: "a", attributes: { list: items } }] });
const unclear = [list([{ n: 1, unknown: 1 }, { n: 2, unknown: 2 }]), list([{ n: 1 }, { n: 2 }]), list([{ n: 3 }])];
assert.throws(() => save(...unclear), /a\/list/);
assert.deepEqual(JSON.parse(saveCopy(...unclear)), JSON.parse(unclear[2]));
console.log(`${cases.length} cases all right; ${Math.round(readFileSync(join(folder, "ifcx-save.wasm")).length / 1024)} KB in ${folder}`);
