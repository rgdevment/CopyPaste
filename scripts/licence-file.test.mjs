import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { readLicence } from "./licence-file.mjs";

const inTemp = (body) => {
  const dir = mkdtempSync(join(tmpdir(), "licence-"));
  try {
    mkdirSync(join(dir, "LICENSES"));
    mkdirSync(join(dir, "crate", "deep"), { recursive: true });
    writeFileSync(join(dir, "LICENSES", "MIT.txt"), "MIT License\n\nthe text\n");
    body(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
};

test("a plain licence file is read as it is", () =>
  inTemp((dir) => {
    writeFileSync(join(dir, "crate", "LICENSE"), "Permission is hereby granted\n");
    assert.equal(readLicence(join(dir, "crate", "LICENSE")), "Permission is hereby granted\n");
  }));

test("a link written out as a path file is read through to its target", () =>
  inTemp((dir) => {
    writeFileSync(join(dir, "crate", "deep", "LICENSE-MIT"), "../../LICENSES/MIT.txt");
    assert.equal(readLicence(join(dir, "crate", "deep", "LICENSE-MIT")), "MIT License\n\nthe text\n");
  }));

test("a trailing newline after the path does not stop the link being followed", () =>
  inTemp((dir) => {
    writeFileSync(join(dir, "crate", "deep", "LICENSE-MIT"), "../../LICENSES/MIT.txt\r\n");
    assert.equal(readLicence(join(dir, "crate", "deep", "LICENSE-MIT")), "MIT License\n\nthe text\n");
  }));

test("a path that points nowhere is refused", () =>
  inTemp((dir) => {
    writeFileSync(join(dir, "crate", "LICENSE"), "../missing.txt");
    assert.throws(() => readLicence(join(dir, "crate", "LICENSE")), /not a file here/);
  }));

test("a link to a link is followed to the text", () =>
  inTemp((dir) => {
    writeFileSync(join(dir, "LICENSES", "ALIAS.txt"), "./MIT.txt");
    writeFileSync(join(dir, "crate", "LICENSE"), "../LICENSES/ALIAS.txt");
    assert.equal(readLicence(join(dir, "crate", "LICENSE")), "MIT License\n\nthe text\n");
  }));
