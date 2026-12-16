# error_is_system!

Asserts actual Error.is_system() equals the independently expected bool B; returns ().

## Purpose and choice

Use it when the real is_system method answer is the observation required. Audience is the User/System recipient field. The expected bool comes from the scenario's independent contract, not a fresh call to the same method.

It does not compare complete Error fields/getters, Classification or actual Error equality. Matching an Audience field alone cannot replace this named-method claim; conversely a predicate-only pass is not a complete constructor oracle. Use error_matches when independently expected fields also matter.

## Availability and setup

This addition is implemented in provider 0.3.0. TF-O 0.2.5 and TF-P 0.2.2 do not supply it. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Checked inline examples bind kernel_oss_current as kernel_oss; isolated usage-example binaries bind the same actual current SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{error_is_system};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
error_is_system!(E, B);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- E — immutable &Error from the selected current SDK; explicitly select any real Result borrow.
- B — required independent bool expected from is_system(). It is not optional and not a Kind/Audience enum argument.

Returns () when the actual is_system result equals B, including a correct false expectation.

## Complete normal example

User and System fixture constructors establish independently known recipient cases. The actual is_system method must return false then true respectively. Both positive and negative expectations are real method observations, not field substitutions; the original Errors remain usable.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_is_system;

fn main() {
    let user = Error::for_user(Kind::InvalidInput, "Bad input.");
    let system = Error::for_system(Kind::Unavailable, "Read failed.");
    error_is_system!(&user, false);
    error_is_system!(&system, true,);
    let _: (&Error, &Error) = (&user, &system);
}
```

## Meaningful failure

The fixture's System recipient makes actual is_system true; expected false is deliberately wrong. The is_system predicate mismatch reports expected false/observed true. Inspect the independent audience/method contract, and verify full fields separately when that is the actual scenario rather than changing B to force a pass.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_is_system;

fn main() {
    let error = Error::for_system(Kind::InvalidInput, "Bad input.");
    error_is_system!(&error, false);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Prefix 'kernel error assertion:', with 'is_system predicate mismatch', relevant expected/observed bool and caller site. Invoke the actual method once. No complete-field/order category or platform-perfect hook/backtrace output is added. Operand/SDK panic propagates and success is silent.

| Contrast | Expected meaning |
| --- | --- |
| Correct true and correct false expectations | Both pass by comparing the actual named method with independent B. |
| Opposite expected bool | Fails the method-specific predicate category. |
| Kind/message/Classification differs with same recipient | This assertion makes no full-state claim; use the full matcher if those expectations matter. |
| Real stored Err or Ok(Error) | Borrow via the appropriate existing selector; wrong branch fails there before B evaluates. |
| Type/grammar boundary | B must be bool; E must be the actual supported Error borrow, with one optional comma. Unsupported cases require actual future compiler controls. |

## Borrowing, evaluation and limits

E then B are captured; actual is_system is invoked once. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.

## Compatibility and related guidance

This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. Local source availability does not establish a published release. Provider 0.3.0 marks all six old names deprecated. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. The public predicate purpose is distinct from old outer getter assertions and current full matching.

Related purposes: [error_is_user!](error_is_user.md), [error_has_classification!](error_has_classification.md), [error_matches!](error_matches.md), [is_error!](is_error.md), [is_ok!](is_ok.md). Use the [controlling API](../../kernel-error-assertions.md#selected-purpose-specific-family) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later evidence covers true/false and wrong B, source inspection of actual is_system exactly once, independent expected booleans, retained original Error/Result and E/B counts. A direct Audience-field computation cannot substitute for the method.

[error_is_system inline Rustdoc](../../../../src/assertions/error_is_system/mod.rs) owns the real definition-attached comments. The [generated error_is_system! page](../../../../target/doc/test_framework_oss/macro.error_is_system.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
