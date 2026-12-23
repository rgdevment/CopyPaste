#!/usr/bin/env python3
import os
import pathlib
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
WHERE = pathlib.Path(os.environ.get("RUNNER_TEMP", ROOT / "target")) / "hung-tests"
CDB = pathlib.Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / (
    r"Windows Kits\10\Debuggers\x64\cdb.exe"
)
EVERY = 30
# the slowest healthy test takes 97 s and nextest ends any at 10 minutes
UP_FOR = 240
CDB_LASTS = 180


def up_for_minutes() -> list[tuple[int, pathlib.Path]]:
    asked = (
        f"Get-Process | Where-Object {{ $_.Path -like '{ROOT / 'target'}\\*' "
        f"-and $_.StartTime -lt (Get-Date).AddSeconds(-{UP_FOR}) }} | ForEach-Object {{ \"$($_.Id) $($_.Path)\" }}"
    )
    said = subprocess.run(
        ["powershell", "-NoProfile", "-Command", asked], capture_output=True, text=True, timeout=60, check=False
    )
    found = (line.split(" ", 1) for line in said.stdout.splitlines() if " " in line)
    return [(int(pid), pathlib.Path(path)) for pid, path in found]


def reading(pid: int, exe: pathlib.Path) -> tuple[subprocess.Popen, pathlib.Path]:
    WHERE.mkdir(parents=True, exist_ok=True)
    kept = WHERE / f"{exe.stem}-{pid}.txt"
    symbols = f"{exe.parent};srv*{WHERE.parent / 'symbols'}*https://msdl.microsoft.com/download/symbols"
    # -pvr only reads: the process is neither stopped nor ended, should it be slow and not hung
    asked = [str(CDB), "-pvr", "-p", str(pid), "-y", symbols, "-c", "~*k 100;q"]
    with kept.open("w", encoding="utf-8") as file:
        return subprocess.Popen(asked, stdin=subprocess.DEVNULL, stdout=file, stderr=file), kept


def look(told: set[int]) -> None:
    new = [(pid, exe) for pid, exe in up_for_minutes() if pid not in told]
    told.update(pid for pid, _ in new)
    begun = [(exe, *reading(pid, exe)) for pid, exe in new]
    ends = time.monotonic() + CDB_LASTS
    for exe, cdb, kept in begun:
        try:
            cdb.wait(max(0, ends - time.monotonic()))
        except subprocess.TimeoutExpired:
            cdb.kill()
            print(f"the stacks of {exe.name} are cut short after {CDB_LASTS} s", flush=True)
        print(f"{kept.stem} has been up for over {UP_FOR} s; its stacks:", flush=True)
        print(kept.read_text(encoding="utf-8", errors="replace"), flush=True)


def main() -> int:
    running = subprocess.Popen(sys.argv[1:], cwd=ROOT)
    told: set[int] = set()
    while True:
        try:
            return running.wait(EVERY)
        except subprocess.TimeoutExpired:
            if os.name != "nt":
                continue
        try:
            look(told)
        except Exception as why:
            print(f"the stacks could not be read: {why}", flush=True)


if __name__ == "__main__":
    sys.exit(main())
