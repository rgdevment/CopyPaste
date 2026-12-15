import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";

// A checkout without symlink support (git on Windows) writes a link as a small
// file holding the path it points at. Read that path's target instead, so the
// text is the same on every system.
export const readLicence = (file, depth = 0) => {
  const text = readFileSync(file, "utf8");
  const one = text.trim();
  if (!/^\.{1,2}\/[^\r\n\0]*$/.test(one)) return text;
  const target = resolve(dirname(file), one);
  if (depth < 4 && existsSync(target) && statSync(target).isFile()) return readLicence(target, depth + 1);
  throw new Error(`${file} looks like a link to ${one}, which is not a file here`);
};
