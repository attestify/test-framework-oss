# Test Framework OSS 0.3.0

This version adds thirteen public macro names while retaining all eight
existing names. Its immutable distribution identity is the signed annotated
`0.3.0` tag; an untagged checkout is source rather than a released distribution.
TF-P and final downstream immutable bindings have their own availability.

The four exact shorter names are `error_outer_eq!`, `error_has_message!`,
`error_starts_with!` and `error_contains!`. They preserve the old helpers'
Err-Result input, comma grammar, bounds, evaluation and runtime diagnostics.

The nine current-profile additions are `error_matches!`,
`classification_matches!`, `error_classification_matches!`, `error_eq!`,
`error_ne!`, `classification_eq!`, `error_is_user!`, `error_is_system!` and
`error_has_classification!`. They use real Kernel OSS 0.8 values and keep
independent field/state observations distinct from actual operators/predicates.
`is_ok!` and `is_error!` retain their generic value/borrow selection contracts.

All six old `kernel_error_*` names are deprecated since 0.3.0 and remain
available. Four notices name their exact shorter equivalents. The provenance
two retain real 0.4 descriptor/schema/history behavior and explain the explicit
0.8 semantic migration. No removal version is selected. Intentional legacy
compatibility tests and examples use narrowly scoped allowances; normal clean
routes remain strict, with separate unsuppressed warning/deny controls.

Each macro now has its own definition, inline Rustdoc and colocated tests under
`src/assertions/<name>/`. The declarations-only parent replaces the flat
assertions source file. Public crate-root names, the public assertions module
and feature behavior remain compatible. The thirteen original provider legacy
test entrypoints/outcomes are preserved; their named fixture has its own
test-owned type and companion tests.

Both SDK profiles are dev-only in the Framework. The library adds no normal
Kernel dependency. Tests cover independent state/relations, borrowing and
evaluation, real public compiler/warning/feature routes and retained consumer
evidence. Inline and usage examples use their actual SDK profiles. The 21
temporary Markdown source-comment drafts were retired after verified transfer,
execution and link checks; long usage pages remain.

The existing `nape_filesystem` source and historical 0.2.5 changelog remain
unchanged. The required all-features strict Clippy check retains 11
expect_fun_call and one suspicious_open_options diagnostics in that existing
filesystem module. That cleanup is deferred to a future filesystem-maintenance
iteration; this version does not suppress them or claim that command passed.
The Error assertion source, individual tests and SDK-correct examples have
independent review evidence; those claims remain distinct from the retained
filesystem quality limitation.
