import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

// Windows picks Square44x44Logo.targetsize-N*.png for the taskbar, Start's list and
// Alt+Tab. Up to 48 px they must stay the plain CP frames of small.ico; above that,
// the brand PNGs. The release workflow must ship all of them.
const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const dir = path.join(REPO, "app", "src-tauri", "icons", "msix");
const icoFile = path.join(REPO, "app", "src-tauri", "icons", "small.ico");
const brand = (n) => path.join(REPO, "resources", "brand", "png", `copanda-${n}.png`);
const releaseYml = path.join(REPO, ".github", "workflows", "release.yml");

const SMALL = [16, 20, 24, 30, 32, 36, 40, 48];
const BRAND = [64, 96, 256];
const VARIANTS = ["", "_altform-unplated", "_altform-lightunplated"];
const name = (size, variant) => `Square44x44Logo.targetsize-${size}${variant}.png`;
const SIG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function icoFrames(buf) {
  const count = buf.readUInt16LE(4);
  const frames = new Map();
  for (let i = 0; i < count; i++) {
    const e = 6 + i * 16;
    const size = buf[e] || 256;
    const len = buf.readUInt32LE(e + 8);
    const off = buf.readUInt32LE(e + 12);
    frames.set(size, buf.subarray(off, off + len));
  }
  return frames;
}

const png = (file) => fs.readFileSync(path.join(dir, file));

test("every size x variant exists and nothing else is in the folder", () => {
  const want = [];
  for (const s of [...SMALL, ...BRAND]) for (const v of VARIANTS) want.push(name(s, v));
  assert.equal(want.length, 33);
  assert.deepEqual(fs.readdirSync(dir).sort(), want.sort());
});

test("each PNG is a PNG as wide and tall as its targetsize", () => {
  for (const file of fs.readdirSync(dir)) {
    const size = Number(/targetsize-(\d+)/.exec(file)[1]);
    const b = png(file);
    assert.ok(b.subarray(0, 8).equals(SIG), `${file} is not a PNG`);
    assert.equal(b.readUInt32BE(16), size, `${file} width`);
    assert.equal(b.readUInt32BE(20), size, `${file} height`);
  }
});

test("16-48 px are the frames of small.ico, byte for byte", () => {
  const frames = icoFrames(fs.readFileSync(icoFile));
  for (const s of SMALL) {
    const frame = frames.get(s);
    assert.ok(frame, `small.ico has no ${s} px frame`);
    for (const v of VARIANTS) {
      assert.ok(png(name(s, v)).equals(frame), `${name(s, v)} differs from small.ico`);
    }
  }
});

test("64, 96 and 256 px are the brand PNGs, byte for byte", () => {
  for (const s of BRAND) {
    const src = fs.readFileSync(brand(s));
    for (const v of VARIANTS) {
      assert.ok(png(name(s, v)).equals(src), `${name(s, v)} differs from copanda-${s}.png`);
    }
  }
});

test("release.yml copies them into the package and counts 33", () => {
  const text = fs.readFileSync(releaseYml, "utf8");
  assert.match(
    text,
    /cp app\/src-tauri\/icons\/msix\/Square44x44Logo\.targetsize-\*\.png msix\/Assets\//,
  );
  assert.match(
    text,
    /ls msix\/Assets\/Square44x44Logo\.targetsize-\*\.png \| wc -l\)" -eq 33/,
  );
});
