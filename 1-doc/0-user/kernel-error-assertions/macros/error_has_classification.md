# error_has_classification!

Asserts actual Error.has_classification(P), its agreement with independent complete pair state, and expected bool B; returns ().

## Purpose and choice

Use it when the real has_classification method/probe outcome is required. The Error may have no pair, an equal pair or a different present pair; independent typed namespace/code observations distinguish them.

A false method answer is not proof of None: a different Some also yields false. This is not complete outer Error matching, a direct pair-field matcher or aggregate Error/Class equality. Use error_classification_matches for exact held optional state.

## Availability and setup

This addition is implemented in provider 0.3.0. TF-O 0.2.5 and TF-P 0.2.2 do not supply it. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Checked inline examples bind kernel_oss_current as kernel_oss; isolated usage-example binaries bind the same actual current SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{error_has_classification, error_classification_matches};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
error_has_classification!(E, P, B);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- E — immutable &Error from the selected current SDK.
- P — immutable &Classification for the actual probe, with valid typed namespace/code.
- B — required independent expected bool for that method/probe relation; not an optional state argument.

Returns () when actual method agrees with independently observed optional pair/probe relation and equals B.

## Complete normal example

Attachment establishes a fixed valid fixture before the predicate under verification; the explicit clone retains the probe. Equal present pair is true, absent pair false, and a different present code false. The final separate state assertion demonstrates that the last false probe did not mean None. No actual Error/Class equality is the only pair oracle.

```rust,ignore
use kernel_oss::error::{
    Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::{
    error_classification_matches, error_has_classification,
};

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
    let pair = Classification::new(namespace, code);
    let absent = Error::for_system(Kind::Unavailable, "Read failed.");
    let present = absent.try_with_attached_classification(pair.clone())
        .expect("direct Error is unclassified and the fixed pair is already valid");
    let other = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("fixed example/error slugs form a namespace within 128 ASCII bytes"),
        OriginCode::try_new("write_failed")
            .expect("write_failed is 1-64 valid lowercase ASCII code bytes"),
    );
    error_has_classification!(&present, &pair, true);
    error_has_classification!(&absent, &pair, false);
    error_has_classification!(&present, &other, false,);
    error_classification_matches!(&present, Some(&pair));
    let _: (&Error, &Error, &Classification) = (&present, &absent, &other);
}
```

## Meaningful failure

The actual Error has the matching fixed pair, so the method returns true and independent pair observations agree. Expected false is wrong; the first applicable ordinary category is has_classification predicate mismatch, expected false/observed true. Investigate the intended probe/state contract; do not weaken it to suppress a mismatch.

```rust,ignore
use kernel_oss::error::{
    Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::error_has_classification;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
    let pair = Classification::new(namespace, code);
    let error = Error::for_system(Kind::Unavailable, "Read failed.")
        .try_with_attached_classification(pair.clone())
        .expect("direct Error is unclassified and the fixed pair is already valid");
    error_has_classification!(&error, &pair, false);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Prefix 'kernel error assertion:'. After independent state/probe observations and the actual method call, report 'has_classification predicate disagrees with public state' if they disagree; otherwise wrong B reports 'has_classification predicate mismatch'. Relevant expected/observed bools, complete pair/presence facts and caller site are required, not platform-perfect hook/backtrace bytes. Actual operand/SDK panic propagates; success is silent.

| Contrast | Expected meaning |
| --- | --- |
| Some equal probe | Actual method and independent N/D relation are true. |
| No Classification | Actual method and independent relation are false. |
| Different Some namespace only or code only | Method can correctly return false while Classification is present. |
| B is opposite the real independent relation | Ordinary predicate mismatch. |
| Method/state inconsistency | Inspect actual source/observations; do not forge private SDK state to force a branch. |
| Syntax/type/Result boundary | Three operands E/P/B, actual pair not raw strings/Option, one optional comma. Borrow a real Result via its correct selector; unsupported shapes need actual compiler controls. |

## Borrowing, evaluation and limits

E, P then B are captured. The named has_classification(P) method is invoked once, with separate complete typed probe/state observations rather than aggregate Class Eq as its only oracle. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.

## Compatibility and related guidance

This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. Local source availability does not establish a published release. Provider 0.3.0 marks all six old names deprecated. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. Current one-pair probing is not a rename of 0.4 provenance/schema/history or an absence-only assertion.

Related purposes: [error_classification_matches!](error_classification_matches.md), [classification_matches!](classification_matches.md), [error_matches!](error_matches.md), [error_is_user!](error_is_user.md), [error_is_system!](error_is_system.md). Use the [controlling API](../../kernel-error-assertions.md#selected-purpose-specific-family) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later cases separate absent, equal, namespace-only and code-only probes, wrong B and false-but-present counterexample. Source inspection must establish the actual method call and independent pair relation; counters alone do not. Fixed fixture setup is distinct from an attachment operation under verification, whose original Result must instead be preserved and selected.

[error_has_classification inline Rustdoc](../../../../src/assertions/error_has_classification/mod.rs) owns the real definition-attached comments. The [generated error_has_classification! page](../../../../target/doc/test_framework_oss/macro.error_has_classification.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
