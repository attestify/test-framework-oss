# kernel_error_provenance_eq!

Asserts an original Err Error has exact complete current and optional origin legacy 0.4 provenance descriptors; returns ().

## Purpose and choice

Use it for independently known 0.4 descriptor state: each descriptor includes namespace, nonzero schema version and code; provenance has a current descriptor and zero or one origin. It uses public accessors and typed descriptor equality, without parsing Error messages or Debug text.

It does not check outer fields, invoke complete Error equality or model current 0.8 Classification. It is an Err-Result helper, not a direct Error/Ok(Error) matcher. Raw namespace/code strings cannot replace complete typed descriptors.

## Availability and setup

This macro is retained in provider 0.3.0. It was also present in TF-O 0.2.5 and the TF-P 0.2.2 public re-export. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{kernel_error_provenance_eq};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
kernel_error_provenance_eq!(RS, CURRENT, ORIGIN);
```

One trailing comma is accepted. All listed operands are required; no defaults or hidden Result selection are supplied.

- RS — original Result<T, legacy Error> expected Err with present provenance; &result preserves it.
- CURRENT — &ErrorProvenanceDescriptor for the expected complete current namespace/schema/code.
- ORIGIN — Option<&ErrorProvenanceDescriptor>; None is expected absence, Some(&descriptor) is complete expected origin. The argument is required.

Returns () after Err/present provenance and both complete descriptor comparisons match.

## Complete normal example

Fixed namespace/schema/code constructors use specific validity reasons. Attachment and one-step derivation establish fixtures inside an ordinary failure-producing operation. The first original Err has current/no-origin; the second has current/Some-origin. Clones satisfy SDK ownership of fixture descriptors while retaining independent expectations; the macro does not clone them.

```rust,ignore
use kernel_oss::error::{
    Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
    ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
};
use test_framework_oss::kernel_error_provenance_eq;

fn try_read_record(
    current: ErrorProvenanceDescriptor,
    origin: Option<ErrorProvenanceDescriptor>,
) -> Result<(), Error> {
    let source = Error::for_system(Kind::GatewayError, "Read failed.");
    let failure = match origin {
        None => source.try_with_attached_provenance(current)
            .expect("direct Error has no provenance; the supplied descriptor is already valid"),
        Some(origin) => source.try_with_attached_provenance(origin)
            .expect("direct Error has no provenance; the supplied origin is already valid")
            .try_with_derived_provenance(current)
            .expect("attached Error has one current and no origin, so one derivation is allowed"),
    };
    Err(failure)
}

fn main() {
    let namespace = ErrorProvenanceNamespace::try_new("example.framework")
        .expect("example.framework has two valid lowercase segments and fits 3-128 ASCII bytes");
    let schema = ErrorProvenanceSchemaVersion::try_new(1)
        .expect("schema one is nonzero");
    let current = ErrorProvenanceDescriptor::new(
        namespace.clone(), schema,
        ErrorProvenanceCode::try_new("current_fault")
            .expect("current_fault is 1-64 lowercase ASCII code bytes"),
    );
    let origin = ErrorProvenanceDescriptor::new(
        namespace, schema,
        ErrorProvenanceCode::try_new("origin_fault")
            .expect("origin_fault is 1-64 lowercase ASCII code bytes"),
    );
    let attached_result = try_read_record(current.clone(), None);
    kernel_error_provenance_eq!(&attached_result, &current, None);
    let derived_result = try_read_record(current.clone(), Some(origin.clone()));
    kernel_error_provenance_eq!(&derived_result, &current, Some(&origin),);
    let _: (&Result<(), Error>, &Result<(), Error>) =
        (&attached_result, &derived_result);
}
```

## Meaningful failure

Current descriptor matches, but Some(origin) was expected while the actual attached provenance has no origin. The fixed origin-descriptor mismatch is first. Check the independently promised derivation path; do not make expected origin None merely to suppress a real contract failure.

```rust,ignore
use kernel_oss::error::{
    Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
    ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
};
use test_framework_oss::kernel_error_provenance_eq;

fn try_read_record(
    current: ErrorProvenanceDescriptor,
    origin: Option<ErrorProvenanceDescriptor>,
) -> Result<(), Error> {
    let source = Error::for_system(Kind::GatewayError, "Read failed.");
    let failure = match origin {
        None => source.try_with_attached_provenance(current)
            .expect("direct Error has no provenance; the supplied descriptor is already valid"),
        Some(origin) => source.try_with_attached_provenance(origin)
            .expect("direct Error has no provenance; the supplied origin is already valid")
            .try_with_derived_provenance(current)
            .expect("attached Error has one current and no origin, so one derivation is allowed"),
    };
    Err(failure)
}

fn main() {
    let namespace = ErrorProvenanceNamespace::try_new("example.framework")
        .expect("example.framework has two valid lowercase segments and fits 3-128 ASCII bytes");
    let schema = ErrorProvenanceSchemaVersion::try_new(1)
        .expect("schema one is nonzero");
    let current = ErrorProvenanceDescriptor::new(
        namespace.clone(), schema,
        ErrorProvenanceCode::try_new("current_fault")
            .expect("current_fault is 1-64 lowercase ASCII code bytes"),
    );
    let origin = ErrorProvenanceDescriptor::new(
        namespace, schema,
        ErrorProvenanceCode::try_new("origin_fault")
            .expect("origin_fault is 1-64 lowercase ASCII code bytes"),
    );
    let result = try_read_record(current.clone(), None);
    kernel_error_provenance_eq!(&result, &current, Some(&origin));
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Order: wrong Ok -> 'kernel error provenance assertion expected Err(Error), received Ok.'; absent provenance -> 'kernel error provenance assertion expected provenance, but provenance was absent.'; wrong complete current -> 'kernel error provenance assertion current descriptor does not match.'; wrong optional origin -> 'kernel error provenance assertion origin descriptor does not match.'. Those are inherited fixed messages, not a new expected/observed renderer or kernel error assertion prefix. The example explains actual differing facts; whole hook/backtrace/location bytes are not promised.

| Contrast | Expected meaning |
| --- | --- |
| Attached current with expected None origin | Passes when the complete current descriptor matches. |
| Derived current plus expected Some origin | Both complete descriptors must match. |
| Only current namespace/schema/code differs | Current diagnostic first; origin comparison is skipped. |
| Unexpected/missing/wrong origin namespace/schema/code | Origin diagnostic after current matches; None/Some is exact. |
| Err without provenance or wrong Ok | Fails before CURRENT/ORIGIN expressions are evaluated; no Ok Debug bound. |
| Profile and grammar | 0.4 provenance is not a one-pair 0.8 alias; required operands and optional comma retain their actual shape. |

## Borrowing, evaluation and limits

RS is evaluated once. CURRENT then ORIGIN are each captured once only after Err and present provenance are established; both captures occur before comparing current, even if current will mismatch. Wrong branch or absent provenance skips both. Owned Result can move, but &result and explicit descriptor borrows retain original bindings on normal or caught mismatch under unwinding. No unrelated Ok Debug or macro Clone bound; no caller-effect rollback or abort recovery.

## Compatibility and related guidance

Retain the old name with real descriptor/schema/history meaning. No new short provenance alias is selected. Migrating to current Classification requires deciding the actual one-pair contract, not renaming these arguments; this old name is selected for compiler deprecation since 0.3.0, including valid 0.4 calls. Narrow intentional legacy test/example scopes are allowed, with unsuppressed public warn/deny controls; no removal date is selected.

Related purposes: [kernel_error_has_no_provenance!](kernel_error_has_no_provenance.md), [kernel_error_eq!](kernel_error_eq.md), [classification_matches!](classification_matches.md), [error_classification_matches!](error_classification_matches.md). Use the [controlling API](../../kernel-error-assertions.md#existing-macros-assessed-individually) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Retain separate namespace/schema/code and origin-presence contrasts, actual descriptor capture cutoff, typed expectations, no unrelated Ok Debug and old fixed diagnostic paths. No 0.8 state guarantee follows from this legacy evidence.

[kernel_error_provenance_eq inline Rustdoc](../../../../src/assertions/kernel_error_provenance_eq/mod.rs) owns the real definition-attached comments. The [generated kernel_error_provenance_eq! page](../../../../target/doc/test_framework_oss/macro.kernel_error_provenance_eq.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
