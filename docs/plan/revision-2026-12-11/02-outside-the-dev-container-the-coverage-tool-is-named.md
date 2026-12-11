# Ticket: Outside the Dev Container, the coverage tool is named and no Linux binary is installed

## What to build

User story 5 of the closed spec `unrun-lines` asked that a contributor outside the Dev Container
learn which tool is missing and how to install it. Three places fall short of it:

- `CONTRIBUTING.md`, step 2 of *Workflow*, says that only the shell lint needs a tool
  beyond bash and coreutils, and that it skips itself where the tool is missing. Since the unrun
  lines sensor landed, `scripts/check-all.sh` also needs cargo-llvm-cov and the component
  `llvm-tools-preview`. Where they are missing, the sensor exits 2, so the checks fail and the
  pre-push hook refuses each push.
- `.devcontainer/install-cargo-llvm-cov.sh` and `.devcontainer/install-shellcheck.sh` read the
  machine by `uname -m` alone. Their `arm64` arm is the name macOS gives an Apple machine. On
  macOS, each downloads the Linux archive, the checksum agrees, and it installs a Linux binary
  that cannot run there.
- The sensor's message for a missing tool names only that installer.

Each installer refuses a system other than Linux with exit 2, naming the system, as it refuses an
unknown machine. The sensor's message names the installer for Linux, and cargo-llvm-cov's own
installation and `rustup component add llvm-tools-preview` elsewhere. `CONTRIBUTING.md` names the
tool, what its absence does to the checks and the pre-push hook, and how to install it outside the
container.

## Acceptance criteria

- [ ] Given a stand-in of `uname` on `PATH` that reports `Darwin` and `arm64`, when either
  installer runs with a directory, then it exits 2, names the system, and installs nothing.
- [ ] Given a `cargo` without `llvm-cov`, when the sensor runs, then it exits 2 and its message
  names the installer and the installation outside Linux.
- [ ] Given `CONTRIBUTING.md`, when a reader follows step 2 outside the Dev Container, then it
  names cargo-llvm-cov and `llvm-tools-preview`, says that the checks fail without them, and how
  to install them; the sentence that only the shell lint needs a tool is gone.

## Read first

- Touches: `.devcontainer/install-cargo-llvm-cov.sh`, `.devcontainer/install-shellcheck.sh`,
  `scripts/test-install-cargo-llvm-cov.sh`, `scripts/test-install-shellcheck.sh`,
  `scripts/sensor-unrun-lines.sh`, `scripts/test-sensor-unrun-lines.sh`, `CONTRIBUTING.md`
- OPS-coverage-names-unrun-lines (*The tool*, and the *Consequences* outside the Dev Container),
  OPS-dev-container-carries-and-reaches
- The golden path: the refusal of an unknown machine in either installer, and its case in the
  self-test

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the installers
would have to install on a system other than Linux, which no ADR decides, the session writes what
it found here and hands off.
