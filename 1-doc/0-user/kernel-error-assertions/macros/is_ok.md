# is_ok!

Selects the actual Ok payload of a generic Result and returns that value or its borrow; panics on Err.

## Purpose and choice

Use is_ok! when the Result branch and selected payload matter. Store the operation once and select its original result. This is a generic selector, not an Error-state assertion; the payload need not be Kernel Error.

It does not return unit as an assertion contract, validate Error fields/Classification, invoke an Error operator/predicate or inspect an inner Result. A selected payload may itself be Result; that is returned unchanged, not selected again.

## Availability and setup

This macro is retained in provider 0.3.0. It was also present in TF-O 0.2.5 and the TF-P 0.2.2 public re-export. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

These programs use ordinary standard-library Result values and require no Kernel SDK. An Error payload is optional; selecting it never creates a Kernel conversion or full-state check.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{is_ok};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
is_ok!(RS);
```

The actual one-operand macro has no trailing-comma arm. All listed operands are required; no defaults or hidden Result selection are supplied.

- RS — required Result<T, E> expression. Owned input may move T; &result returns &T. The unselected Err type E must be Debug even for an Ok fixture because that failure arm is compiled. T needs no unrelated Debug or Clone; E is a type parameter, not another macro operand.

Returns T for an owned Result<T,E>, or &T for a borrowed Result. It is not Result wrapping or unit unless T itself is that type.

## Complete normal example

The first Ok Receipt is selected by reference and scalar text/count assertions establish the returned payload independently. The original Result remains accessible. The second selection returns an owned String, demonstrating an intentional move; the owned Result is not reused.

```rust,ignore
use test_framework_oss::is_ok;

struct Receipt { count: u8 } // Deliberately no Debug or Clone.

fn main() {
    let result: Result<Receipt, &str> = Ok(Receipt { count: 7 });
    let selected: &Receipt = is_ok!(&result);
    assert_eq!(selected.count, 7);
    let _: &Result<Receipt, &str> = &result;

    let owned: Result<String, &str> = Ok(String::from("saved"));
    let value: String = is_ok!(owned);
    assert_eq!(value.as_str(), "saved");
}
```

## Meaningful failure

Expected Ok, observed Err with not ready. The macro panics with its inherited wrong-branch message and Debug-formatted Err payload. Inspect the operation's promised outcome; do not reverse/discard it or change the expectation merely for a pass.

```rust,ignore
use test_framework_oss::is_ok;

fn main() {
    let wrong: Result<u8, &str> = Err("not ready");
    is_ok!(&wrong);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

The actual prefix is 'An Ok was expected, although an Error was returned:' followed by Debug formatting of the actual E. It does not acquire kernel error assertion labels. Rust hook/backtrace/location bytes are not a new stable format here.

| Contrast | Expected meaning |
| --- | --- |
| Ok payload is non-Debug/non-Clone | Valid; the bound concerns E, not T. |
| Owned versus borrowed | Owned non-Copy payload moves; &result returns a reference and preserves the original. |
| Nested Result payload | Only the outer branch is selected; use a separate explicit selection for an inner Result if the contract requires it. |
| Wrong branch or operand panic | Wrong branch is an assertion panic; an operand panic propagates. Neither is a compiler/type error. |
| Unsupported shape/bounds | No trailing comma, wrong arity or non-Debug E requires actual later compiler controls, not caught-panic evidence. |

## Borrowing, evaluation and limits

RS is evaluated exactly once. Only the matched branch is executed. There are no expected-field operands or new full-state capture/diagnostic guarantees. Owned input can move; borrowing preserves the original on success or a caught wrong-branch panic under unwinding. Caller-expression effects are not rolled back, an abort cannot be caught, and a catch_unwind harness has its own constraints.

## Compatibility and related guidance

Keep this already-short generic name and its value/borrow contract. No selector rename or deprecation was selected. For real Err Error or genuine Ok(Error), compose the corresponding borrowed selector with an explicit shared Error assertion; do not assume state from branch selection.

Related purposes: [is_error!](is_error.md), [error_matches!](error_matches.md), [error_classification_matches!](error_classification_matches.md). Use the [controlling API](../../kernel-error-assertions.md#existing-macros-assessed-individually) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Future selector evidence observes actual returned type/value/reference identity, retained borrowed results and wrong-branch payload/bounds separately. Ordinary scalar assertions in these examples are not a handwritten complete-Error fallback. No Errors section is invented just because a generic selected payload could itself be a Result.

[is_ok inline Rustdoc](../../../../src/assertions/is_ok/mod.rs) owns the real definition-attached comments. The [generated is_ok! page](../../../../target/doc/test_framework_oss/macro.is_ok.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
