# The readings of the bash's tools, read by tests/functional_core.rs: each is defined in
# src/bash.rs and nowhere else in src/, by its name, a method included. One name per line.

# Lines as awk, `while IFS= read -r`, and `sed` split a file.
awk_lines
read_lines
sed_lines
# The space class of POSIX, of a byte and of a character, and the bytes without it.
is_space
is_space_char
trim
# The first word `read -r word _` splits off with the default IFS.
first_word
# The fields `read -r a b rest` splits a line into with the default IFS.
read_fields
# The fields `read -r a rest` splits a line into with the default IFS.
read_pair
# The fields `IFS=$'\t' read -r a b rest` splits a line into.
read_tab_fields
# The fields `IFS=$'\t' read -r a rest` splits a line into.
read_tab_pair
# The fields awk splits a line into with its default separator.
awk_fields
# The bytes as a command substitution gives them.
substituted
# The number awk reads at the start of a field.
awk_number
# A hunk's head as each awk pass of the bash sensors reads it: tests-kept's first `+<digits>`,
# binding-adrs' sed pattern, plain-rules' third field.
hunk_first_added
hunk_new_side
hunk_third_field
# A number in bash's arithmetic: octal after a leading zero, wrapping at 64 bits.
bash_number
# The words `wc -w` counts under `LC_ALL=C`.
wc_words

# `find` and `contains` of src/bash.rs are no reader: they read no byte otherwise than Rust, and
# the names are taken by `rules::find` and a method of src/glob.rs. The test reads names only, so
# a copy under another name, or a closure, passes it; that is review.
