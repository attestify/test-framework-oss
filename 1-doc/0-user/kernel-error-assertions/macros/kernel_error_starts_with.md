# kernel_error_starts_with!

Asserts an original Err Error has the expected Kind/Audience and message().starts_with(S); returns ().

## Purpose and choice

Use kernel_error_starts_with! when the promised outcome is message prefix on an Err Result. Kind is the broad failure category; Audience is User/System recipient. Supply independent expectations from the operation's contract. This helper checks the actual outer getters only, not public field/getter consistency or complete optional state.

Passing does not call actual Error ==/!=, check all Error fields/getters, compare a pair or prove provenance/Classification absence. It does not accept a direct Error or a builder's Ok(Error) as RS. Do not wrap a successful Error into synthetic Err or rerun an operation to fit this shape.

## Availability and setup

This macro is retained in provider 0.3.0. It was also present in TF-O 0.2.5 and the TF-P 0.2.2 public re-export. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK. The first four old outer/message contracts use accessors also present in 0.8, but that is a bounded source-inspected observation, not executed 0.8 compatibility or a Classification guarantee. These complete programs deliberately use the real 0.4 profile.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{kernel_error_starts_with};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
kernel_error_starts_with!(RS, K, A, S);
```

No trailing-comma arm is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- RS — required original Result<T, Error> expression; use &result to preserve it. Its Err is the SDK Error and ordinary T must be Debug because the Ok arm formats it.
- K — required independent expected Kind value.
- A — required independent expected Audience value.
- S — expected anchored prefix, using &str in the supported example. It must satisfy the actual str::starts_with input and Debug-formatting requirements; this is not a new owned-String expectation contract.

Returns () after Err selection and all stated outer conditions match. Returns no Error or Result.

## Complete normal example

The actual message starts with Read. Its Kind/Audience and anchored prefix agree; suffix details remain outside this assertion. The visible try_read_record fixture is an ordinary failure producer, not a wrapper converting a tested Ok(Error).

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_starts_with;

// A visible fixture operation returns its ordinary Err result.
fn try_read_record() -> Result<(), Error> {
    Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."))
}

fn main() {
    let result = try_read_record();
    kernel_error_starts_with!(&result, Kind::GatewayError, Audience::System, "Read");
    let _: &Result<(), Error> = &result;
}
```

## Meaningful failure

The actual message starts with Read, while the expected prefix is Write. With K/A matching, the message-prefix condition fails. The final macro call panics at the stated assertion; actual local checks confirmed this category. Investigate the independent promised contract and actual operation, rather than weakening expectations to obtain a pass.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_starts_with;

// A visible fixture operation returns its ordinary Err result.
fn try_read_record() -> Result<(), Error> {
    Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."))
}

fn main() {
    let result = try_read_record();
    kernel_error_starts_with!(&result, Kind::GatewayError, Audience::System, "Write");
    let _: &Result<(), Error> = &result;
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Wrong Ok preserves the actual 'An Error was expected, although one was not retured:' spelling and Debug-formatted payload. Kind mismatch precedes Audience mismatch, then 'The Error Message does not start with the expected phrase.'. Expected/actual values are inherited diagnostics, not the new-prefix contract. Inspect the actual invocation when locating failure; no whole panic-hook/backtrace byte sequence or stronger custom caller-location formatting is promised.

| Contrast | Expected meaning |
| --- | --- |
| Wrong branch | Ok panics; expected K/A/message expressions are skipped, but the compile-time Ok Debug bound remains. |
| Phrase only in the middle | Fails; starts_with is anchored. |
| Empty prefix with empty or nonempty message | Passes if K/A match; not a nonempty guarantee. |
| Different case, whitespace or Unicode text | No normalization; the supplied prefix must actually match. |
| Grammar/type boundary | No trailing-comma arm is accepted. Incorrect arity, labels or unsupported types require later actual compiler controls with a matching working positive. |

## Borrowing, evaluation and limits

RS is evaluated once. An owned Result can move; &result selects borrows and preserves it. On Err, Kind is checked before Audience, then the message condition. A failed Kind comparison may evaluate K again for its diagnostic; a failed Audience comparison may evaluate A again. Preceding successful expectations run once; later expectations are skipped. Unexpected Ok skips all expected-field expressions but its Debug-formatting arm means ordinary T must implement Debug even when this call observes Err. No Clone bound is introduced. Caller effects are not rolled back; borrowed bindings can be reused after normal return or a caught mismatch under unwinding, not after an abort. This is the inherited policy, not the new entries' all-operands capture rule. The expected prefix S is evaluated for starts_with and again for its mismatch diagnostic. An empty prefix passes even for empty actual text; that does not establish a nonempty or exact message.

## Compatibility and related guidance

kernel_error_starts_with! and error_starts_with! are the selected exact old/short pair. They preserve the same input shape, comma forms, runtime strings, moves/borrows, bounds and expression counts. The short name does not strengthen the old semantics. All six old kernel_error_* names are selected for compiler deprecation since 0.3.0. Narrow intentional legacy test/example scopes are allowed; unsuppressed public warn/deny controls remain required. New/canonical routes must not inherit those warnings. No removal date is selected.

Related purposes: [error_starts_with!](error_starts_with.md), [error_matches!](error_matches.md), [error_classification_matches!](error_classification_matches.md), [error_has_message!](error_has_message.md). Use the [controlling API](../../kernel-error-assertions.md#existing-macros-assessed-individually) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later evidence must exercise both exact named routes, meaningful K/A/message and wrong-branch contrasts, inherited counts/bounds and retained borrowed Result. Do not use a new full-state pass to stand in for old/short compatibility or a runtime panic to establish compiler rejection.

[kernel_error_starts_with inline Rustdoc](../../../../src/assertions/kernel_error_starts_with/mod.rs) owns the real definition-attached comments. The [generated kernel_error_starts_with! page](../../../../target/doc/test_framework_oss/macro.kernel_error_starts_with.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
