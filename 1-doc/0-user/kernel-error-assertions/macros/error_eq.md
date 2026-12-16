# error_eq!

Asserts actual SDK Error == and its agreement with independent complete public observations; returns ().

## Purpose and choice

Use error_eq! when the selected claim is the real Error == relation. The macro name selects the operator; there is no expected-bool/relation argument. Both operands' public outer fields/getters and complete optional namespace/code state are observed independently of aggregate Error/Class equality.

This is not a constructor's only independent oracle, a field-expectation matcher, an outer-only check or a public-predicate assertion. Two Errors from the same faulty constructor can agree; verify independently expected constructor fields with error_matches when that is the actual claim. No private inconsistent SDK state is fabricated.

## Availability and setup

This addition is implemented in provider 0.3.0. TF-O 0.2.5 and TF-P 0.2.2 do not supply it. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Checked inline examples bind kernel_oss_current as kernel_oss; isolated usage-example binaries bind the same actual current SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{error_eq};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
error_eq!(L, R);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- L — immutable &Error for the actual left operand from the selected 0.8 SDK.
- R — immutable &Error for the actual right operand, same SDK type identity.

Returns () only when the actual == is true, it agrees with the independent complete relation, and both operands' fields/getters are consistent.

## Complete normal example

The fixed inputs specify equal System/Unavailable, Read failed. and absent Classification. Actual == and independent complete observations must agree. These fixture constructors are not being verified solely through aggregate equality; constructor scenarios need their independent fields separately. Unit return and both retained borrows are shown.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_eq;

fn main() {
    let left = Error::for_system(Kind::Unavailable, "Read failed.");
    let right = Error::for_system(Kind::Unavailable, "Read failed.");
    let _: () = error_eq!(&left, &right,);
    let _: (&Error, &Error) = (&left, &right);
}
```

## Meaningful failure

Expected actual equality, but the observed messages differ (Read failed. versus Write failed.). Independent state difference and actual == false agree, so the ordinary error eq relation mismatch reports expected true/observed false and the first meaningful message difference. Inspect the intended state/reconstruction contract, not just the diagnostic string.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_eq;

fn main() {
    let left = Error::for_system(Kind::Unavailable, "Read failed.");
    let right = Error::for_system(Kind::Unavailable, "Write failed.");
    error_eq!(&left, &right);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Prefix 'kernel error assertion:'. Capture observations and invoke actual == once. First report left then right field/getter inconsistency, in Kind/Audience/message order; then 'error eq operator disagrees with public state'; otherwise 'error eq relation mismatch'. An equality relation failure identifies the first difference in Kind/Audience/message/presence/namespace/code order; an inequality failure reports equal state. Relevant expected/observed relation bools, public facts and caller location are required, not whole platform hook/backtrace bytes. Actual operand/SDK/operator panic propagates; success is silent.

| Contrast | Expected meaning |
| --- | --- |
| Equal complete states | Passes actual == if independent state agrees. |
| Only Kind, Audience or exact message differs | Fails equality with first independent difference. |
| Only presence, namespace or code differs | Still fails; equal outer fields cannot hide pair state. |
| Error snapshot/reconstruction | Preserve both operands and independently expected state; same-constructor aggregate equality alone is insufficient. |
| SDK field/getter or operator inconsistency | Inspect actual public source and real observations. Do not forge private state or demand unreachable broken-SDK cases merely for coverage. |
| Two operands and grammar | Name selects relation. Extra bool/labels/wrong types or more than one trailing comma need actual compiler controls, not runtime panic tests. |

## Borrowing, evaluation and limits

L then R are captured. The actual == must be invoked once; full field matching alone is not a substitute. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.

## Compatibility and related guidance

This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. Local source availability does not establish a published release. Provider 0.3.0 marks all six old names deprecated. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. This name is not the four-argument kernel_error_eq alias: that old outer purpose maps to error_outer_eq. No Classification-ne entry is selected.

Related purposes: [error_ne!](error_ne.md), [error_matches!](error_matches.md), [error_outer_eq!](error_outer_eq.md), [classification_eq!](classification_eq.md). Use the [controlling API](../../kernel-error-assertions.md#selected-purpose-specific-family) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later unit/public evidence observes normal/caught relation failure, every meaningful single-coordinate difference, source call inspection for actual ==, preserved inputs and counters. Expression counts alone cannot prove the named operator call; aggregate equality cannot be its own only oracle.

[error_eq inline Rustdoc](../../../../src/assertions/error_eq/mod.rs) owns the real definition-attached comments. The [generated error_eq! page](../../../../target/doc/test_framework_oss/macro.error_eq.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
