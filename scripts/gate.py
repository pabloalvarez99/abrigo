#!/usr/bin/env python3
"""No green without work: each part of ci.sh notes how many tests passed, and `check` compares that
with gate-minimums.json. A part that did not run, has no minimum or ran nothing fails.

  gate.py rust     cargo test, crate by crate, noting each count
  gate.py rust --only NAME | --except NAME    the same for one crate, or for all the others
  gate.py vitest F note the tests that passed in vitest's JSON output
  gate.py check    the notes in $GATE_REPORT against gate-minimums.json
  gate.py jobs     every job in $NEEDS (GitHub's toJSON(needs)) succeeded; skipped is not success

Other parts append "name<TAB>count" to $GATE_REPORT themselves. A part run in groups notes "name/group",
and every group has a minimum of its own: none can make up for another. A test that is ignored or
skipped is red unless gate-exceptions.json names it and says why. Lowering a minimum or adding an
exception is a one-line change in a file of its own, so it shows in the diff."""
import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MINIMUMS = ROOT / "gate-minimums.json"
EXCEPTIONS = ROOT / "gate-exceptions.json"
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


def skip_problems(part, skipped, count, allowed):
    """A skipped test passes only when it is written down with its reason, and the list has no leftovers."""
    wrong = [f"{part}: skipped without a written exception: {name}" for name in skipped
             if not str(allowed.get(name, "")).strip()]
    wrong += [f"{part}: excepted but not skipped: {name}" for name in allowed if name not in skipped]
    if count != len(skipped):
        wrong.append(f"{part}: {count} skipped, {len(skipped)} of them named")
    return wrong


def rust_skips(part, output, allowed):
    names = re.findall(r"^test (.+?) \.\.\. ignored", output, re.M)
    count = sum(int(n) for n in re.findall(r"^test result: .*?; (\d+) ignored", output, re.M))
    return skip_problems(part, names, count, allowed)


def vitest_problems(result, allowed):
    wrong = []
    if result.get("success") is not True:
        wrong.append("web: vitest did not succeed")
    for field in ("numFailedTests", "numFailedTestSuites"):
        if result.get(field, 0):
            wrong.append(f"web: {field} is {result[field]}")
    names = [a["fullName"] for f in result.get("testResults", []) for a in f.get("assertionResults", [])
             if a.get("status") not in ("passed", "failed")]
    count = result.get("numPendingTests", 0) + result.get("numTodoTests", 0)
    return wrong + skip_problems("web", names, count, allowed)


def fail(wrong):
    for w in wrong:
        print(f"gate: FAIL {w}", file=sys.stderr)
    return 1 if wrong else 0


def rust(report, how="", which=""):
    if how not in ("", "--only", "--except"):
        return f"gate: unknown choice of crates: {how}"
    exceptions = json.loads(EXCEPTIONS.read_text(encoding="utf-8"))
    found = False
    for workspace in WORKSPACES:
        folder = ROOT / workspace
        metadata = subprocess.run(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
            cwd=folder, check=True, capture_output=True, text=True,
        ).stdout
        for package in json.loads(metadata)["packages"]:
            name = package["name"]
            found = found or name == which
            if how and (name == which) != (how == "--only"):
                continue
            run = subprocess.run(
                ["cargo", "test", "--locked", "-p", name],
                cwd=folder, stdout=subprocess.PIPE, text=True,
            )
            print(run.stdout, end="", flush=True)
            if run.returncode:
                return run.returncode
            if fail(rust_skips(f"rust:{name}", run.stdout, exceptions.get(f"rust:{name}", {}))):
                return 1
            count = passed(run.stdout)
            if count == 0 and not has_code(pathlib.Path(package["manifest_path"]).parent):
                print(f"gate: rust:{name} has no code yet, nothing to count", flush=True)
                continue
            with report.open("a") as out:
                out.write(f"rust:{name}\t{count}\n")
    if how and not found:
        return fail([f"rust: there is no crate called {which}"])
    return 0


def vitest(report, output):
    result = json.loads(pathlib.Path(output).read_text(encoding="utf-8"))
    allowed = json.loads(EXCEPTIONS.read_text(encoding="utf-8")).get("web", {})
    if fail(vitest_problems(result, allowed)):
        return 1
    with report.open("a") as out:
        out.write(f"web\t{result['numPassedTests']}\n")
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
    ran, wrong = {}, []
    for line in lines:
        part, count = line.split("\t")
        if part in ran:
            wrong.append(f"{part}: noted twice")
        ran[part] = int(count)
    if not minimums:
        wrong.append("gate-minimums.json asks for nothing")
    for part, least in minimums.items():
        # type(), not isinstance(): true is an int to Python.
        if type(least) is not int or least < 1:
            wrong.append(f"{part}: the minimum must be a whole number above 0, not {least!r}")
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
        print(f"gate: {part}: {count} passed, minimum {minimums.get(part, 'none')}")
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
