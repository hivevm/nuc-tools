# nuc gate compares a script's blob after git's end-of-line conversion

Observed: on 2026-12-17, review 1 of ticket 13 of `nuc-v0-13` found that `nuc gate` hashes the
tree's scripts with `git hash-object`, which applies the end-of-line conversion of the repository.
Under `core.autocrlf`, a working copy with CRLF line ends hashes as the template's blob with LF line
ends. `nuc gate` then runs the script in-process, while bash run on the same file fails on the
carriage returns. The gate passes where the runner fails (Q-1). The gap holds for every script the
gate ports, not only for the fixups check.

The fix: `nuc gate` hashes each file it compares as it stands in the working tree, with no
conversion, such as by `git hash-object --no-filters`. `Tree::hash_files` converts on purpose for
`docs/base-blobs`, which hashes as the bash does, so the gate needs a way of its own. A contract
test then holds a CRLF copy under `core.autocrlf` to run as bash. Weigh whether the decision belongs
in API-gate-reads-closed-runner-forms clause 4.

Where: `src/shell/gate.rs` (`blobs`), `src/shell/tree.rs` (`Tree::blobs_of`, `hash_files`),
`tests/contract.rs`.

Drafted: 2026-12-17
