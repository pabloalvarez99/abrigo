# Contributing

Issues and pull requests are welcome.

## Run the checks

```sh
./ci.sh
```

It is the local run of the gate; GitHub Actions runs the same file in parts.
Miri runs apart (`scripts/miri.sh`). It needs
rustup, Python 3, Node 22, `curl` and Chromium or Google Chrome (`CHROME=/path` if it is
not on `PATH`). The first run downloads the BESTEST reference files. See the
[README](README.md) for running the page.

## Ground rules

- Safety comes first: see [docs/SAFETY.md](docs/SAFETY.md). "I don't know"
  counts as danger.
- Rebase on `main`; no merge commits in your branch.
- Every figure and warning needs a source. New data needs a licence that allows
  it, and a row in [DATA.md](DATA.md).
- A change merges when the `gate` check is green on its exact commit.
- Review is blind where it can be, and a blocking finding comes with a repro.

## How-tos

Short guides, for people and for coding assistants:

- [A linear branch](.agents/skills/linear-branch/SKILL.md)
- [Test on GitHub](.agents/skills/test-on-github/SKILL.md)
- [What protects people](.agents/skills/protective-warning/SKILL.md)
- [Advice must not jump](.agents/skills/advice-does-not-jump/SKILL.md)
- ["We found none" is a claim](.agents/skills/not-found-is-a-claim/SKILL.md)
- [Blind review](.agents/skills/blind-review/SKILL.md)
- [Add a test without leaving a hole](.agents/skills/add-a-test/SKILL.md)
- [A wait that runs out is a failure](.agents/skills/timeouts-fail/SKILL.md)
- [A secret was pushed](.agents/skills/leaked-secret/SKILL.md)
