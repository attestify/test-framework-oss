# kernel_error_eq!

Asserts an original Err Error has the expected Kind/Audience and exact message equality; returns ().

## Purpose and choice

Use kernel_error_eq! when the promised outcome is exact outer on an Err Result. Kind is the broad failure category; Audience is User/System recipient. Supply independent expectations from the operation's contract. This helper checks the actual outer getters only, not public field/getter consistency or complete optional state.

Passing does not call actual Error ==/!=, check all Error fields/getters, compare a pair or prove provenance/Classification absence. It does not accept a direct Error or a builder's Ok(Error) as RS. Do not wrap a successful Error into synthetic Err or rerun an operation to fit this shape.

## Availability and setup

This macro is retained in provider 0.3.0. It was also present in TF-O 0.2.5 and the TF-P 0.2.2 public re-export. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK. The first four old outer/message contracts use accessors also present in 0.8, but that is a bounded source-inspected observation, not executed 0.8 compatibility or a Classification guarantee. These complete programs deliberately use the real 0.4 profile.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{kernel_error_eq};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
kernel_error_eq!(RS, K, A, M);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- RS — required original Result<T, Error> expression; use &result to preserve it. Its Err is the SDK Error and ordinary T must be Debug because the Ok arm formats it.
- K — required independent expected Kind value.
- A — required independent expected Audience value.
- M — independently expected exact message expression; these programs use &str. It must support the actual comparison with message() and its Debug diagnostic; no new String-lvalue borrowing guarantee is added.

Returns () after Err selection and all stated outer conditions match. Returns no Error or Result.

## Complete normal example

The original operation returns System/GatewayError with exactly Read failed. The independently specified Kind, Audience and message match, and the borrowed original Result remains available. The visible try_read_record fixture is an ordinary failure producer, not a wrapper converting a tested Ok(Error).

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_eq;

// A visible fixture operation returns its ordinary Err result.
fn try_read_record() -> Result<(), Error> {
    Err(Error::for_system(Kind::GatewayError, "Read failed."))
}

fn main() {
    let result = try_read_record();
    kernel_error_eq!(&result, Kind::GatewayError, Audience::System, "Read failed.");
    let _: &Result<(), Error> = &result;
}
```

## Meaningful failure

Kind and Audience match. Expected Write failed. differs from observed Read failed., so the inherited exact-message mismatch is the first failure. The final macro call panics at the stated assertion; actual local checks confirmed this category. Investigate the independent promised contract and actual operation, rather than weakening expectations to obtain a pass.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_eq;

// A visible fixture operation returns its ordinary Err result.
fn try_read_record() -> Result<(), Error> {
    Err(Error::for_system(Kind::GatewayError, "Read failed."))
}

fn main() {
    let result = try_read_record();
    kernel_error_eq!(&result, Kind::GatewayError, Audience::System, "Write failed.");
    let _: &Result<(), Error> = &result;
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Wrong Ok uses the inherited 'An Error was expected, although one was not returned:' prefix and formats the Ok payload. On Err, failures are 'Kind does not match.', then 'Audience does not match.', then 'The Error Message does not match.'. Kind/Audience/message diagnostics include their expected and actual values. These inherited messages do not acquire the new kernel error assertion prefix. Inspect the actual invocation when locating failure; no whole panic-hook/backtrace byte sequence or stronger custom caller-location formatting is promised.

| Contrast | Expected meaning |
| --- | --- |
| Wrong branch | Ok panics; expected K/A/message expressions are skipped, but the compile-time Ok Debug bound remains. |
| Exact text, including empty/whitespace/newline/Unicode | Equal text passes; any differing text fails at message after K/A. |
| Same outer state with any provenance/Classification | Still passes; this assertion never establishes optional-state presence/absence. |
| Wrong K and wrong M together | Kind fails first; A/M expressions are not reached. |
| Grammar/type boundary | One trailing comma is accepted. Incorrect arity, labels or unsupported types require later actual compiler controls with a matching working positive. |

## Borrowing, evaluation and limits

RS is evaluated once. An owned Result can move; &result selects borrows and preserves it. On Err, Kind is checked before Audience, then the message condition. A failed Kind comparison may evaluate K again for its diagnostic; a failed Audience comparison may evaluate A again. Preceding successful expectations run once; later expectations are skipped. Unexpected Ok skips all expected-field expressions but its Debug-formatting arm means ordinary T must implement Debug even when this call observes Err. No Clone bound is introduced. Caller effects are not rolled back; borrowed bindings can be reused after normal return or a caught mismatch under unwinding, not after an abort. This is the inherited policy, not the new entries' all-operands capture rule. Exact-message expectation M is evaluated in the comparison and again on message mismatch for formatting. Empty/whitespace/newline/Unicode exact text remains exact; nothing is trimmed.

## Compatibility and related guidance

kernel_error_eq! and error_outer_eq! are the selected exact old/short pair. They preserve the same input shape, comma forms, runtime strings, moves/borrows, bounds and expression counts. The short name does not strengthen the old semantics. All six old kernel_error_* names are selected for compiler deprecation since 0.3.0. Narrow intentional legacy test/example scopes are allowed; unsuppressed public warn/deny controls remain required. New/canonical routes must not inherit those warnings. No removal date is selected.

Related purposes: [error_outer_eq!](error_outer_eq.md), [error_matches!](error_matches.md), [error_classification_matches!](error_classification_matches.md), [error_has_message!](error_has_message.md). Use the [controlling API](../../kernel-error-assertions.md#existing-macros-assessed-individually) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later evidence must exercise both exact named routes, meaningful K/A/message and wrong-branch contrasts, inherited counts/bounds and retained borrowed Result. Do not use a new full-state pass to stand in for old/short compatibility or a runtime panic to establish compiler rejection.

[kernel_error_eq inline Rustdoc](../../../../src/assertions/kernel_error_eq/mod.rs) owns the real definition-attached comments. The [generated kernel_error_eq! page](../../../../target/doc/test_framework_oss/macro.kernel_error_eq.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
