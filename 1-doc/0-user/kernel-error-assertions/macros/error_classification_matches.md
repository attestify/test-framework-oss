# error_classification_matches!

Matches only an Error's exact optional Classification state against None or an independently expected complete pair; returns ().

## Purpose and choice

Use it when optional pair state is promised but an exact outer message is deliberately not part of that assertion. It distinguishes absence, a matching Some and different Some by typed namespace/code. Compose partial-message checking on the same stored Err Result when needed.

It does not assert Kind/Audience/message, aggregate Error/Class equality or call has_classification. False has_classification(probe) can mean a different present pair and cannot prove None. It does not make inherited partial-message helpers accept direct Error or Ok(Error).

## Availability and setup

This addition is implemented in provider 0.3.0. TF-O 0.2.5 and TF-P 0.2.2 do not supply it. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Checked inline examples bind kernel_oss_current as kernel_oss; isolated usage-example binaries bind the same actual current SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{error_classification_matches, error_contains, is_error, is_ok};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
error_classification_matches!(E, C);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- E — immutable &Error; select a real stored Err/Ok(Error) borrow explicitly if needed.
- C — required Option<&Classification>: None expects absence, Some(&pair) expects complete typed namespace/code. Bare None must infer; optional state does not make this operand omittable.

Returns () when the optional presence agrees and, for Some, namespace then code agree independently.

## Complete normal example

The direct source has None; a genuine attachment Ok(Error) has the fixed pair, with the source unchanged. The ordinary failure producer then returns one original Err whose partial substring and absent pair are checked separately. No exact-M expectation is invented and no outcome is reversed/replayed. The explicit SDK-input clone retains the expected pair.

```rust,ignore
use kernel_oss::error::{
    Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::{
    error_classification_matches, error_contains, is_error, is_ok,
};

fn try_read_record() -> Result<(), Error> {
    Err(Error::for_system(Kind::Unavailable, "Read detail 42 failed."))
}

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
    let pair = Classification::new(namespace, code);
    let source = Error::for_system(Kind::Unavailable, "Variable detail");
    error_classification_matches!(&source, None);
    let attached = source.try_with_attached_classification(pair.clone());
    error_classification_matches!(is_ok!(&attached), Some(&pair),);
    error_classification_matches!(&source, None);

    let result = try_read_record();
    error_contains!(&result, Kind::Unavailable, Audience::System, "detail");
    error_classification_matches!(is_error!(&result), None);
    let _: (&Result<(), Error>, &Result<Error, Error>, &Classification) =
        (&result, &attached, &pair);
}
```

## Meaningful failure

Expected Some(pair), observed None on the direct Error. The first category is classification presence mismatch; no outer text is compared. Inspect the actual classification construction/attachment contract, not an arbitrary negative probe.

```rust,ignore
use kernel_oss::error::{
    Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::error_classification_matches;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
    let pair = Classification::new(namespace, code);
    let error = Error::for_system(Kind::Unavailable, "Variable detail");
    error_classification_matches!(&error, Some(&pair));
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Prefix 'kernel error assertion:'. Presence mismatch first, then 'classification namespace mismatch', then 'classification code mismatch'. Presence facts use None/Some, with relevant expected/observed typed components and caller site for later differences. No outer-field/message category is introduced. Whole hook/backtrace/platform bytes are not promised; operand/SDK panic propagates and success is silent.

| Contrast | Expected meaning |
| --- | --- |
| Expected None and observed None | Matches without any outer-text expectation. |
| None/Some in either direction | Presence mismatch first. |
| Both Some with changed namespace only or code only | Namespace mismatch precedes code mismatch. |
| Different outer fields/text alone | Must not fail this state-only assertion. |
| False probe with a different present pair | Does not establish None. A None expectation here would fail against that Some. |
| Real Result composition | Borrow the stored Err/Ok(Error) via the actual selector; selector wrong branch fails before C evaluates. |
| Grammar/typing | C is required, must be typed None/Some, and only one optional comma is supported; invalid cases need actual compiler controls. |

## Borrowing, evaluation and limits

E then C are captured; bare None inference and borrowed Some are required. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement. In the composition example, error_contains still has its inherited Err/Ok-Debug/reevaluation/no-trailing-comma limits.

## Compatibility and related guidance

This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. Local source availability does not establish a published release. Provider 0.3.0 marks all six old names deprecated. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. This is the current optional-state purpose; neither a legacy provenance alias nor a replacement for actual has_classification method coverage.

Related purposes: [error_matches!](error_matches.md), [error_has_classification!](error_has_classification.md), [classification_matches!](classification_matches.md), [error_contains!](error_contains.md), [is_error!](is_error.md), [is_ok!](is_ok.md). Use the [controlling API](../../kernel-error-assertions.md#selected-purpose-specific-family) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Later cases must independently distinguish both presence directions, namespace/code changes and different-Some/false-probe absence. Verify state-only noninterference from outer message changes, real preserved Results, None inference and each supplied operand count; do not add an exact message just to inspect Classification.

[error_classification_matches inline Rustdoc](../../../../src/assertions/error_classification_matches/mod.rs) owns the real definition-attached comments. The [generated error_classification_matches! page](../../../../target/doc/test_framework_oss/macro.error_classification_matches.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
