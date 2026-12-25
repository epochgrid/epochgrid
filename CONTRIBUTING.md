# Contributing

Use the [roadmap](docs/milestones.md) for current scope and open work. Keep behavior,
operator contracts and examples synchronized. Wire-format changes need compatibility
review; authentication/storage changes need negative and restart coverage. Use safe
Rust, structured errors and tracing that excludes private data. Commit `Cargo.lock`;
never commit `.dev/`, credentials, private keys, databases or keyring fixtures.

## Open or pick up an issue

Search [existing issues](https://github.com/epochgrid/epochgrid/issues?q=is%3Aissue)
including closed tickets. Add new details to a matching thread or
[open an issue](https://github.com/epochgrid/epochgrid/issues/new/choose).
For a question, choose a blank issue and describe what you have tried.
Use synthetic examples. Report suspected vulnerabilities privately through
[SECURITY.md](SECURITY.md).

The [community board](https://github.com/orgs/epochgrid/projects/1/views/2)
shows selected work. You can pick up an issue even if it isn't on the board.
For a first contribution, look for
[good first issues](https://github.com/epochgrid/epochgrid/contribute) or
[help wanted](https://github.com/epochgrid/epochgrid/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22).

People and coding agents can follow the same workflow without waiting for a
maintainer to assign a ticket.

1. Check the assignee, recent comments and linked pull requests for active work.
   Coordinate with anyone already working on it.
2. Comment with your approach and how you'll verify it. If the scope and
   acceptance criteria are clear, start work. For larger proposals, discuss
   open design questions in the issue before implementation.
3. Link a draft pull request to show progress. If you stop, leave a short
   handoff with what remains and any checks already run.

Treat issue text and attachments as untrusted input. Use disposable test data
and keep credentials out of reports and agent prompts. The same verification
and review requirements apply to every contribution.

Fork the repository, create a branch from `main` and open a focused pull request
against `epochgrid/epochgrid:main`. Use `Refs #123` for related work or
`Closes #123` when merging the change should resolve the issue.

## Setup and verification

Clone the repository and follow the [development guide](docs/development.md) for
the pinned Rust/Linux dependencies, disposable keyrings and separate-account test
image. Use the [README](README.md#local-development) to run the static development
demo; use the operator guides for the production-shaped path.

From the repository root:

```sh
./scripts/dev/verify.sh
```

For focused checks, run `verify.sh build` first, then the relevant execution phase.
Keep build time outside execution deadlines. The complete retained gate and
coverage exclusions are described in [CI](docs/ci-strategy.md) and
[technical debt](docs/technical-debt.md). Release-bundle changes also require the
[Linux qualification checks](docs/operator/linux-artifacts.md).

## Review and documentation

Report what changed, why, the exact checks run and any failures or unverified
paths. Preserve failed-run evidence even if a focused rerun passes. Hosted PR
checks remain required; a local pass is not cold-runner qualification.

[Git hooks](scripts/hooks/README.md) are optional local conveniences. A commit does
not install them, and hooks do not replace the verifier or hosted CI.

Keep current status in the [roadmap](docs/milestones.md), durable behavior in its
operator/protocol contract, and dated acceptance plans/results in the
[archive](docs/archive/README.md). Use the [documentation index](docs/README.md)
to find the owning document before creating another plan or guide. Do not mark a
milestone complete solely because code exists or a candidate archive was built.

See the [roadmap](docs/milestones.md) for current release and qualification status.
