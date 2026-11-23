The values that a string may take, as closed formal machinery.
A crate of the row `mechanisms`, which depends on nothing of the workspace: a domain of values for an expression that computes a string. It knows strings, and nothing of what an expression is or of what reads a value.

## Rules

- **A value approximates in one direction: it admits every string that its expression can be, and may admit more,** so that what is read from a value misses no string. Held by the differential of `tests/it/differential.rs`: seeded trees of every operation, each string of each tree enumerated, at a width of 1 string, of 2, of the default and at a length of 3 characters.
- **A value holds at most a width of known strings, each of at most the width's length; past either it is open: one prefix and one suffix that every string shares, each of at most that length,** so that an operation's cost is bounded by its width, whatever it is given. Held by `every_result_of_an_operation_stands_within_the_width`; at each end of the two ranges by `a_join_at_the_width_keeps_each_string_and_one_string_more_leaves_what_they_share`, `a_concatenation_is_every_pair_at_the_width_and_what_the_pairs_share_one_pair_past_it` and `a_literal_as_long_as_the_length_is_exact_and_one_character_longer_keeps_its_two_ends`.
- **An open value is one prefix and one suffix, and no more.** Several prefixes side by side, or known text between two unknown parts, cannot be kept within a width by a monotone rule: a set of strings past the width then has two least covers, neither at most the other. So several known strings followed by an unknown operand are one prefix, the start that they share, and a caller that wants each apart applies the operation to each known string. Held by `several_strings_and_an_unknown_operand_are_one_prefix_the_start_that_they_share`.
- **The two ends of an open value are judged apart, and may share characters of a string:** `aba` starts with `ab` and ends with `ba`, so that a join keeps the start and the end that its strings share without asking how long each string is. Held by `a_join_past_the_width_keeps_two_ends_that_share_characters_of_a_string`, and for the cuts by `a_cut_within_the_prefix_keeps_of_the_suffix_only_what_every_string_keeps` and `a_cut_of_an_open_value_s_start_keeps_of_its_suffix_only_what_every_string_keeps`.
- **`at_most` is the order of approximation, and says what values admit:** a value that is at most another admits no string that the other does not. Held by `the_order_is_an_order_of_what_values_admit`.
- **A join is the least value of its width that both sides are at most,** so that alternatives joined in any order and any grouping give one value. Held by `a_join_is_at_least_each_side` and `a_join_is_at_most_every_value_that_is_at_least_both_sides`.
- **Every operation is monotone: of a value that is at most another, it gives a value that is at most what it gives of the other,** so that a caller that learns more of an operand never learns less of the result. Held by `every_operation_is_monotone`, for each operation in each place that it takes a value.
- **A count is of characters, never of bytes,** so that no text is split inside a character. Held by `a_length_counts_characters_and_never_bytes`.
- **No operation fails, and none panics, on any value or any text:** a place past an end is that end, and the empty separator occurs first before a text's first character and last after its last. Held by the lints of the workspace, and by the differential, which draws both.
- **No answer depends on order:** the known strings are a sorted set, and two equal values hold the same. Held by `the_known_strings_are_listed_in_order_and_an_open_value_lists_none`.
- **A law is a function of any domain, and it enters with a wrong domain that it catches,** so that a law that could not fail is seen. `tests/it/laws.rs` holds the laws, and `tests/it/wrong.rs` six domains, each the crate's own with one operation replaced, and the law that names each.
- **A run of the differential draws what it is meant to draw:** each operation, a result that holds exactly the width, and the fall of known strings to a prefix and to anything, each counted and held to a least count, so that a strategy that stops drawing one is red. Held by the four tests of `tests/it/differential.rs`.
- **An operation is added with its exact reading in `tests/it/exact.rs`, its arm in the trees of `tests/it/tree.rs` and of `tests/it/random.rs`, and its place in `applied`, of `tests/it/laws.rs`,** so that the differential and every law hold it from its first change.

## Language

Owns:

- **value**: every string that an expression may be, `Value`: known strings, or an open value; a value of no string is what an expression that gives none may be.
- **width**: the most known strings that a value holds, and the most characters of each, `Width`: past either, what is kept is the prefix and the suffix that the strings share.
- **open value**: a value whose strings are not known one by one: every string that starts with its prefix and ends with its suffix.
- **prefix**: what every string of an open value starts with.
- **suffix**: what every string of an open value ends with.
- **anything**: the open value of no prefix and no suffix, any string: an operand of which nothing is known.
- **join**: the least value of a width that two values are at most: what an expression may be when it is one of two alternatives.
- **at most**: the order of approximation, `at_most`: a value is at most another when the other admits every string that it admits.
- **template**: text as written with holes in it, each filled by a value, `Part`.
- **cut**: the part of a text before or after an occurrence of a separator, or between two places, `At`, `Keep`, `Absent` and `Edge`.

Reads from below: nothing.

Never says: cap and bound, which are the product's words, for the width; module, import, name, edge or any other word of what a string is used for, since this crate knows strings alone.

## Commands

```sh
cargo nextest run -p importa-fold  # the operations, the differential, the laws and the wrong domains
cargo test --doc -p importa-fold  # the example in the documentation
```
