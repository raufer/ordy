The values that a string may take, as closed formal machinery.
A crate of the row `mechanisms`, which depends on nothing of the workspace: a domain of values for an expression that computes a string. It knows strings, and nothing of what an expression is or of what reads a value.

## Rules

- **A value approximates in one direction: it admits every string that its expression can be, and may admit more,** so that what is read from a value misses no string. Held by the differential of `tests/it/differential.rs`: seeded trees of every operation, each string of each tree enumerated, at a width of 1 string, of 2, of the default and at a length of 3 characters.
- **An expression that no operation here computes is anything, never an approximation made by hand,** since only these operations are held to the one direction. Held by nothing: it is the rule for a caller.
- **A value holds at most a width of known strings, each of at most the width's length; past either it is open: one prefix and one suffix that every string shares, each of at most that length,** so that what an operation costs is set by its width, whatever it is given. Held by `every_result_of_an_operation_stands_within_the_width`; at each end of the two ranges by `a_join_at_the_width_keeps_each_string_and_one_string_more_leaves_what_they_share`, `a_concatenation_is_every_pair_at_the_width_and_what_the_pairs_share_one_pair_past_it` and `a_literal_as_long_as_the_length_is_exact_and_one_character_longer_keeps_its_two_ends`.
- **A width holds one known string or more, by its type,** since an open value cut within one of its ends is one known string, which every width must hold; its length may be 0. Held by the type of what a `Width` is made from, and at the least width by `the_least_width_holds_the_empty_text_alone`.
- **Each operation that takes a width fits its result to that width, whatever widths its operands were made within; `cut` and `slice` take none, and their result stands within the width that their operand stands within.** Held by `each_operation_fits_its_result_to_its_own_width_and_a_cut_keeps_its_operand_s`, for the number of strings, and by `the_ends_of_an_open_operand_are_fitted_to_the_length_of_the_operation_s_width`, for the length.
- **An open value is one prefix and one suffix, and no more.** Several prefixes side by side, or known text between two unknown parts, cannot be kept within a width by a monotone rule: a set of strings past the width then has two least covers, neither at most the other. So several known strings followed by an unknown operand are one prefix, the start that they share, and a caller that wants each apart applies the operation to each known string. Held by `several_strings_and_an_unknown_operand_are_one_prefix_the_start_that_they_share`.
- **The two ends of an open value are judged apart, and may share characters of a string:** `aba` starts with `ab` and ends with `ba`, so that a join keeps the start and the end that its strings share without asking how long each string is. Held by `a_join_past_the_width_keeps_two_ends_that_share_characters_of_a_string`, and for the cuts by `a_cut_within_the_prefix_keeps_of_the_suffix_only_what_every_string_keeps`, `a_cut_of_an_open_value_s_start_keeps_of_its_suffix_only_what_every_string_keeps` and `a_cut_of_the_start_leaves_of_a_longer_suffix_what_the_longer_end_leaves`.
- **Two values are equal exactly when they admit the same strings,** so that a caller tells values apart, or keeps one of each, by `==` alone. Held by `two_values_are_equal_exactly_when_they_admit_the_same_strings`, over every value of ends and known strings of up to 2 characters.
- **`at_most` is the order of approximation, and says what values admit:** a value that is at most another admits no string that the other does not. Held by `the_order_is_an_order_of_what_values_admit`.
- **A join is the least value of its width that both sides are at most,** so that alternatives joined in any order and any grouping give one value. Held by `a_join_is_at_least_each_side` and `a_join_is_at_most_every_value_that_is_at_least_both_sides`.
- **Every operation is monotone: of a value that is at most another, it gives a value that is at most what it gives of the other,** so that a caller that learns more of an operand never learns less of the result. Held by `every_operation_is_monotone`, for each operation as each of its operands in turn.
- **A cut of an open value keeps, on its far side, what stands past the separator in the far end:** the text before the last separator starts with what stands before the last one in the prefix, and the text after the first ends with what follows the first one in the suffix. Held by `the_far_side_of_a_cut_keeps_what_stands_past_the_separator_in_the_far_end`.
- **A count is of characters, each a Unicode scalar value: never of bytes, and never of what a reader sees as one letter,** so that no text is split inside a character, and a combining mark is a character of its own. Held for a literal by `a_length_counts_characters_and_never_bytes`, for a pair by `a_pair_is_measured_in_characters_and_never_in_bytes`, for the cuts by `a_cut_of_a_known_string_counts_characters_and_never_bytes` and `a_cut_of_an_open_value_counts_characters_and_never_bytes`, and for every operation by the differential and the laws, whose texts and separators hold characters of 1, 2, 3 and 4 bytes and a combining mark.
- **No operation fails, and none panics, on any value or any text:** a mark past an end is that end, and the empty separator occurs first before a text's first character and last after its last. Held by the lints of the workspace, and by the differential, which draws both.
- **No answer depends on order:** the known strings are a sorted set. Held by `the_known_strings_are_listed_in_order_and_an_open_value_lists_none`.
- **A law is a function of any domain, which answers each operation and the order, and it enters with a wrong domain that it catches,** so that a law that could not fail is seen. `tests/it/laws.rs` holds the six laws, and `tests/it/wrong.rs` seven domains, each the crate's own with one method replaced, and the law that names each: two for the one direction, one for each other law.
- **A run of the differential draws what it is meant to draw, each counted and held to a least number,** so that a strategy that stops drawing one is red: each operation; how many texts an unknown operand is; a text and a separator past ASCII; each choice of a cut; a separator that holds a character, that overlaps itself, and that may straddle an end; a mark after the start and before the end; a result of exactly the width's strings; and the fall of known strings to a prefix, to a suffix alone and to anything. Held by the four tests of `tests/it/differential.rs`, by the table `STRATEGY` and each test's own list.
- **An operation is added with its exact reading in `tests/it/exact.rs`, its arm in the trees of `tests/it/tree.rs` and of `tests/it/random.rs`, its counts in `tests/it/census.rs`, and its row in `applied`, of `tests/it/laws.rs`,** so that the differential and every law hold it from its first change.

## Language

Owns:

- **value**: every string that an expression may be, `Value`: known strings, an open value, or anything; a value of no string is what an expression that gives none may be.
- **shape**: what a value reads as, with what it holds, `Shape`: nothing, exact, several, open or anything.
- **width**: the most known strings that a value holds, one or more, and the most characters of each, `Width`: past either, what is kept is the prefix and the suffix that the strings share.
- **open value**: a value whose strings are not known one by one, and of which a start, an end or both are: every string that starts with its prefix and ends with its suffix, one of which holds a character.
- **prefix**: what every string of an open value starts with: the empty text where no start is known.
- **suffix**: what every string of an open value ends with: the empty text where no end is known.
- **anything**: the value of any string, with neither a prefix nor a suffix: an operand of which nothing is known.
- **join**: the least value of a width that two values are at most: what an expression may be when it is one of two alternatives.
- **at most**: the order of approximation, `at_most`: a value is at most another when the other admits every string that it admits.
- **template**: text as written with holes in it, each filled by a value, `Part`.
- **cut**: the part of a text before or after an occurrence of a separator, `At`, `Keep` and `Absent`, or between two marks.
- **mark**: where a cut between two marks starts or ends, `Mark`: so many characters after a text's start, or before its end.

Reads from below: nothing.

Never says: cap, nor bound for how much a value keeps, which is its width: both are the product's words; an upper bound of two values is the order's own, and stays. Module, import, name, edge or any other word of what a string is used for, since this crate knows strings alone.

## Commands

```sh
cargo nextest run -p ordy-fold  # the operations, the differential, the laws and the wrong domains
cargo test --doc -p ordy-fold  # the example in the documentation
```
