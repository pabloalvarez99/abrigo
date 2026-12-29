#!/usr/bin/env python3
"""No green without work: each part of ci.sh notes how many tests passed, and `check` compares that
with gate-minimums.json. A part that did not run, has no minimum or ran nothing fails.

  gate.py rust     cargo test, crate by crate, noting each count
  gate.py rust --only NAME | --except NAME    the same for one crate, or for all the others
  gate.py vitest F note the tests that passed in vitest's JSON output
  gate.py check    the notes in $GATE_REPORT against gate-minimums.json
  gate.py jobs     every job in $NEEDS (GitHub's toJSON(needs)) succeeded; skipped is not success

Other parts append "name<TAB>count" to $GATE_REPORT themselves. A part run in groups notes "name/group",
and its groups are added up. Lowering a minimum is a one-line
change in a file of its own, so it shows in the diff."""
import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MINIMUMS = ROOT / "gate-minimums.json"
# Workspaces to test; crates/terreno is a subtree with its own lock.
WORKSPACES = [".", "crates/terreno"]


def has_code(source):
    """Whether any line of these sources is more than a line comment."""
    return any(
        line.strip() and not line.strip().startswith("//")
        for f in source.rglob("*.rs")
        for line in f.read_text().splitlines()
    )


def passed(output):
    """Tests that passed in the output of cargo test; ignored ones do not count."""
    return sum(int(n) for n in re.findall(r"^test result: \w+\. (\d+) passed", output, re.M))


def rust(report, how="", which=""):
    if how not in ("", "--only", "--except"):
        return f"gate: unknown choice of crates: {how}"
    for workspace in WORKSPACES:
        folder = ROOT / workspace
        metadata = subprocess.run(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
            cwd=folder, check=True, capture_output=True, text=True,
        ).stdout
        for package in json.loads(metadata)["packages"]:
            name = package["name"]
            if how and (name == which) != (how == "--only"):
                continue
            run = subprocess.run(
                ["cargo", "test", "--locked", "-p", name],
                cwd=folder, stdout=subprocess.PIPE, text=True,
            )
            print(run.stdout, end="", flush=True)
            if run.returncode:
                return run.returncode
            count = passed(run.stdout)
            if count == 0 and not has_code(pathlib.Path(package["manifest_path"]).parent):
                print(f"gate: rust:{name} has no code yet, nothing to count", flush=True)
                continue
            with report.open("a") as out:
                out.write(f"rust:{name}\t{count}\n")
    return 0


def vitest(report, output):
    count = json.loads(pathlib.Path(output).read_text(encoding="utf-8"))["numPassedTests"]
    with report.open("a") as out:
        out.write(f"web\t{count}\n")
    return 0


def not_green(needs):
    """The jobs that did not succeed; no job at all is not green either."""
    if not needs:
        return ["no job to judge"]
    return [f"job {name}: {job.get('result')}" for name, job in needs.items() if job.get("result") != "success"]


def jobs():
    wrong = not_green(json.loads(os.environ.get("NEEDS") or "{}"))
    for w in wrong:
        print(f"gate: FAIL {w}", file=sys.stderr)
    return 1 if wrong else 0


def problems(minimums, lines):
    """What is wrong with the noted counts; empty when the gate is green."""
    ran, seen, wrong = {}, set(), []
    for line in lines:
        name, count = line.split("\t")
        if name in seen:
            wrong.append(f"{name}: noted twice")
        seen.add(name)
        if int(count) < 1:
            wrong.append(f"{name}: ran nothing")
        part = name.split("/")[0]
        ran[part] = ran.get(part, 0) + int(count)
    if not minimums:
        wrong.append("gate-minimums.json asks for nothing")
    for part, least in minimums.items():
        if not isinstance(least, int) or least < 1:
            wrong.append(f"{part}: the minimum must be at least 1, not {least!r}")
        elif part not in ran:
            wrong.append(f"{part}: did not run (at least {least} expected)")
        elif ran[part] < least:
            wrong.append(f"{part}: {ran[part]} passed, at least {least} expected")
    wrong += [f"{p}: ran {n} but has no minimum in gate-minimums.json" for p, n in ran.items() if p not in minimums]
    return wrong


def check(report):
    minimums = json.loads(MINIMUMS.read_text())
    lines = report.read_text().splitlines()
    for line in lines:
        part, count = line.split("\t")
        print(f"gate: {part}: {count} passed, minimum {minimums.get(part.split('/')[0], 'none')}")
    wrong = problems(minimums, lines)
    for w in wrong:
        print(f"gate: FAIL {w}", file=sys.stderr)
    if not wrong:
        print(f"gate: {len(minimums)} parts ran")
    return 1 if wrong else 0


if __name__ == "__main__":
    if sys.argv[1:] == ["jobs"]:
        sys.exit(jobs())
    commands = {"rust": (rust, (0, 2)), "vitest": (vitest, (1,)), "check": (check, (0,))}
    command, extra = commands.get(sys.argv[1] if len(sys.argv) > 1 else "", (None, ()))
    if not command or len(sys.argv) - 2 not in extra or not os.environ.get("GATE_REPORT"):
        sys.exit("usage: GATE_REPORT=file gate.py rust [--only|--except NAME]|vitest FILE|check, or NEEDS=json gate.py jobs")
    sys.exit(command(pathlib.Path(os.environ["GATE_REPORT"]), *sys.argv[2:]))
