# classification_eq!

Asserts actual Classification == and agreement with independently observed complete typed components; returns ().

## Purpose and choice

Use it for actual pair/static/runtime or returned-pair equality. Both namespace and code are observed independently; actual aggregate == is still called once. This two-operand assertion has no expected bool or field-label grammar.

It does not require an Error wrapper, check outer fields, validate a constructor/definition solely through itself or invoke Classification inequality. Use classification_matches with independent N/D when construction/retrieval is the claim.

## Availability and setup

This addition is implemented in provider 0.3.0. TF-O 0.2.5 and TF-P 0.2.2 do not supply it. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Checked inline examples bind kernel_oss_current as kernel_oss; isolated usage-example binaries bind the same actual current SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{classification_eq};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
classification_eq!(L, R);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- L — immutable &Classification for the actual left pair.
- R — immutable &Classification for the actual right pair, same selected SDK identity.

Returns () when actual == and independent namespace/code equality both hold and agree.

## Complete normal example

The known fixed pair and its fixture clone have equal complete typed namespace/code. The macro must actually call == and independently observe those components. The clone belongs to fixture construction, not a macro bound; use the field matcher separately when that constructor is under verification.

```rust,ignore
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use test_framework_oss::classification_eq;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
    let pair = Classification::new(namespace, code);
    let equal = pair.clone();
    let _: () = classification_eq!(&pair, &equal,);
    let _: (&Classification, &Classification) = (&pair, &equal);
}
```

## Meaningful failure

Namespace agrees; code lookup_failed differs from write_failed. Independent component difference and actual == false agree, so the requested equality fails at classification eq relation mismatch, expected true/observed false. Investigate the independently promised pair instead of using one aggregate comparison as its own oracle.

```rust,ignore
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use test_framework_oss::classification_eq;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let left = Classification::new(
        namespace.clone(),
        OriginCode::try_new("lookup_failed")
            .expect("lookup_failed is 1-64 valid lowercase ASCII code bytes"),
    );
    let right = Classification::new(
        namespace,
        OriginCode::try_new("write_failed")
            .expect("write_failed is 1-64 valid lowercase ASCII code bytes"),
    );
    classification_eq!(&left, &right);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Prefix 'kernel error assertion:'. After independent observations and actual ==, report 'classification eq operator disagrees with public state' if they disagree; otherwise failed requested equality is 'classification eq relation mismatch'. Relevant complete components, relation bools and caller location must be intelligible. Whole hook/backtrace/platform output is not fixed; operand/SDK/operator panics propagate and success is silent.

| Contrast | Expected meaning |
| --- | --- |
| Same complete pair across owned/static/runtime establishment | Equality should hold and agree with independent N/D observations. |
| Only namespace differs or only code differs | Requested equality fails; compare complete typed values. |
| Constructor/definition return under verification | Retrieve once, then use independent N/D expectations; two same-SUT pairs alone are not an external oracle. |
| Unavailable inconsistency branch | Inspect real source; no private/fake SDK or Class-ne symmetry requirement. |
| Grammar/type boundary | Two actual pair borrows, no bool argument; one optional comma, with actual later compiler controls for invalid shapes. |

## Borrowing, evaluation and limits

L then R are captured and actual == invoked once; independent N/D comparison is not its aggregate Eq oracle. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.

## Compatibility and related guidance

This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. Local source availability does not establish a published release. Provider 0.3.0 marks all six old names deprecated. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. Classification has one namespace/code pair, unlike legacy current/origin/schema provenance. No classification_ne macro is selected.

Related purposes: [classification_matches!](classification_matches.md), [error_classification_matches!](error_classification_matches.md), [error_eq!](error_eq.md). Use the [controlling API](../../kernel-error-assertions.md#selected-purpose-specific-family) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later proof needs real equal and namespace/code-different pairs, independent component expectations, actual == source inspection, unit/panic/caller facts and retained input/counter controls. A constructor's own second output does not independently establish its correctness.

[classification_eq inline Rustdoc](../../../../src/assertions/classification_eq/mod.rs) owns the real definition-attached comments. The [generated classification_eq! page](../../../../target/doc/test_framework_oss/macro.classification_eq.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
