# classification_matches!

Matches a direct Classification against independent typed namespace and code expectations; returns ().

## Purpose and choice

Use it for a Classification constructor, an infallible ErrorDefinition/witness output or a static/runtime pair. P is the actual pair; N/D are independently established complete bounded values. This is direct component matching, not aggregate Classification equality.

It needs no Error, outer Kind/Audience/message, synthetic Err or pair wrapper. It does not invoke aggregate Classification ==, call a definition again, validate raw Origin strings or establish a predicate/operator outcome.

## Availability and setup

This addition is implemented in provider 0.3.0. TF-O 0.2.5 and TF-P 0.2.2 do not supply it. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Checked inline examples bind kernel_oss_current as kernel_oss; isolated usage-example binaries bind the same actual current SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{classification_matches};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
classification_matches!(P, namespace: N, code: D);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- P — immutable &Classification from the selected 0.8 SDK.
- namespace: N — independent &OriginNamespace; the complete validated namespace, not a role/contract substring.
- code: D — independent &OriginCode; the complete validated code.

Returns () when namespace() equals N and code() equals D in that order.

## Complete normal example

Independent fixed typed inputs establish the expected components. Fixture clones let the SDK constructor own its inputs while retaining the expectations. The definition is retrieved once and its direct returned pair is compared without manufacturing Error or retrieving it again.

```rust,ignore
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use kernel_oss::error::ErrorDefinition;
use test_framework_oss::classification_matches;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 valid lowercase ASCII code bytes");
    let pair = Classification::new(namespace.clone(), code.clone());
    classification_matches!(&pair, namespace: &namespace, code: &code);
    let returned = ErrorDefinition::error(&pair);
    classification_matches!(&returned, namespace: &namespace, code: &code,);
    let _: (&Classification, &OriginNamespace, &OriginCode) =
        (&returned, &namespace, &code);
}
```

## Meaningful failure

The namespace matches but expected write_failed differs from observed lookup_failed. The classification code mismatch is first. Inspect the independent pair contract and the constructor/definition that supplied the actual code; do not replace the expectation by actual.code() merely to pass.

```rust,ignore
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use test_framework_oss::classification_matches;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let actual_code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 valid lowercase ASCII code bytes");
    let expected_code = OriginCode::try_new("write_failed")
        .expect("write_failed is 1-64 valid lowercase ASCII code bytes");
    let actual = Classification::new(namespace.clone(), actual_code);
    classification_matches!(&actual, namespace: &namespace, code: &expected_code);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

The specified prefix is 'kernel error assertion:'. Namespace mismatch precedes code mismatch, with stable labels 'classification namespace mismatch' and 'classification code mismatch'. Relevant complete expected/observed typed values and caller invocation location must be intelligible. Whole hook/backtrace/platform bytes are not promised. Operand/SDK panic propagates; successful matching is silent.

| Contrast | Expected meaning |
| --- | --- |
| Only namespace differs | Namespace mismatch; code comparison does not replace it. |
| Only code differs | Code mismatch after namespace matches. |
| Owned/static/returned pair with equal complete typed components | Matches irrespective of establishment mode; originals remain borrowable. |
| Wrong type, missing/reordered label or extra trailing comma | A compiler/control boundary, not an assertion panic; only one optional trailing comma is supported. |
| Pair constructor or retrieval is under verification | Expected N/D come from independent inputs, not another call to that same operation or aggregate pair Eq. |

## Borrowing, evaluation and limits

P, N and D are captured in that written order. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.

## Compatibility and related guidance

This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. Local source availability does not establish a published release. Provider 0.3.0 marks all six old names deprecated. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. Use classification_eq when the actual aggregate operator is the selected claim; use error_classification_matches for Error-held optional state.

Related purposes: [classification_eq!](classification_eq.md), [error_classification_matches!](error_classification_matches.md), [error_matches!](error_matches.md). Use the [controlling API](../../kernel-error-assertions.md#selected-purpose-specific-family) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later macro-unit evidence needs independent component contrasts, unit return, caught semantic panic facts and retained P/N/D/counters. Source inspection establishes actual separate component observations; no fake private pair or aggregate Eq as the only oracle. Definition retrieval counts/lifetimes remain that real scenario's separate responsibility.

[classification_matches inline Rustdoc](../../../../src/assertions/classification_matches/mod.rs) owns the real definition-attached comments. The [generated classification_matches! page](../../../../target/doc/test_framework_oss/macro.classification_matches.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
