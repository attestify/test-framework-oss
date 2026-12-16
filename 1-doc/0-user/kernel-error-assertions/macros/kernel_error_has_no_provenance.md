# kernel_error_has_no_provenance!

Asserts an original Err Error has no legacy 0.4 provenance; returns ().

## Purpose and choice

Use this only when legacy provenance absence is independently promised. It checks Error::provenance(), not outer Kind/Audience/message. A separate kernel_error_eq assertion is needed when those outer fields also belong to the scenario.

It does not compare current/origin descriptors, check outer fields or establish 0.8 Classification absence. A false current has_classification probe is not an alias for this legacy contract.

## Availability and setup

This macro is retained in provider 0.3.0. It was also present in TF-O 0.2.5 and the TF-P 0.2.2 public re-export. Provider distribution identity and dependency coordinates are in the [repository README](../../../../README.md); verify upstream signed-tag availability. TF-P 0.3.0 availability remains separate.

Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK.

Assertions must be enabled, by default or explicitly. An assertions-disabled consumer must not expose this macro; filesystem alone does not enable it. Programs import actual public names from test_framework_oss. The corresponding TF-P imports are:

```rust,ignore
use test_framework::{kernel_error_has_no_provenance};
```

Use the same needed names from that root in each complete body and invoke the original macro names. A TF-P-only consumer must not depend directly on TF-O to mask re-export availability. SDK profiles belong to Framework dev roots, not Framework normal dependencies; an isolated ordinary binary's normal SDK edge has its own consumer setup. Reading this page runs no code. Its complete programs and the inline source examples are checked separately against the stated actual profiles.

## Invocation, operands and return

```text
kernel_error_has_no_provenance!(RS);
```

The one-operand macro has no trailing-comma arm. All listed operands are required; no defaults or hidden Result selection are supplied.

- RS — required Result<T, legacy Error> expression expected to be Err. Borrow &result to retain it; the unformatted Ok arm imposes no T Debug bound.

Returns () for Err with provenance() == None; returns no Error or descriptor.

## Complete normal example

The visible failure producer returns the original Err of a direct 0.4 constructor, whose provenance is absent. The success payload type is deliberately non-Debug/non-Clone. The macro returns unit and preserves the borrowed result.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::kernel_error_has_no_provenance;

struct Receipt; // No Debug or Clone.

fn try_read_record() -> Result<Receipt, Error> {
    Err(Error::for_system(Kind::GatewayError, "Read failed."))
}

fn main() {
    let result = try_read_record();
    let _: () = kernel_error_has_no_provenance!(&result);
    let _: &Result<Receipt, Error> = &result;
}
```

## Meaningful failure

The original operation's Err has present provenance from the fixed valid descriptor. Absence was expected, so the present-provenance assertion fails. Attachment is explicit fixture construction, not the operation under verification or an adapter reversing a tested Ok(Error). Inspect the contract and the original operation's provenance path.

```rust,ignore
use kernel_oss::error::{
    Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
    ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
};
use test_framework_oss::kernel_error_has_no_provenance;

fn try_read_record(descriptor: ErrorProvenanceDescriptor) -> Result<(), Error> {
    let failure = Error::for_system(Kind::GatewayError, "Read failed.")
        .try_with_attached_provenance(descriptor)
        .expect("direct constructor has no provenance, so attaching the valid descriptor is allowed");
    Err(failure)
}

fn main() {
    let descriptor = ErrorProvenanceDescriptor::new(
        ErrorProvenanceNamespace::try_new("example.framework")
            .expect("two lowercase segments fit the legacy 3-128 byte namespace grammar"),
        ErrorProvenanceSchemaVersion::try_new(1).expect("schema one is nonzero"),
        ErrorProvenanceCode::try_new("read_failed")
            .expect("read_failed is 1-64 lowercase ASCII code bytes"),
    );
    let result = try_read_record(descriptor);
    kernel_error_has_no_provenance!(&result);
}
```

These complete programs were compiled and run against the local provider candidate with installed Rust 1.98.0 and the stated SDK profile; deliberate failures were checked for their stated assertion category. The failure description names the contract category and differing facts; it is not captured panic output or a promise of platform-perfect hook/backtrace bytes. Runtime mismatch, operand panic and compiler rejection remain distinct.

## Diagnostics and boundaries

Wrong Ok first produces exactly 'kernel error provenance assertion expected Err(Error), received Ok.'. Err with present provenance produces exactly 'kernel error provenance assertion expected no provenance, but provenance was present.'. These fixed legacy diagnostics do not print descriptors/outer fields or acquire the new prefix. No platform-perfect hook/backtrace/location output is promised.

| Contrast | Expected meaning |
| --- | --- |
| Err without provenance | Passes regardless of outer Kind/Audience/message. |
| Err with attached or derived provenance | Fails; present is present even if outer text matches. |
| Wrong Ok with non-Debug T | Compiles under the stated type contract; panics without formatting T. |
| 0.8 Error or omitted/wrong grammar | Removed provenance accessor/profile is not a current Classification assertion; actual unsupported-profile/grammar controls are compiler evidence, not panic tests. |

## Borrowing, evaluation and limits

RS is evaluated once. No expected descriptor expression exists. Passing an owned Result may move it; &result preserves it on success or caught mismatch under unwinding. No unrelated Ok Debug/Clone bound is added. Caller effects remain; no rollback or abort recovery is promised.

## Compatibility and related guidance

Retain this actual legacy name without a new short synonym. Moving to 0.8 is a semantic/type migration to error_classification_matches!(E,None) or the full matcher with independently expected fields. Deprecation since 0.3.0 applies to this old name even for valid 0.4 use; it does not distinguish SDK versions. Narrow intentional legacy test/example scopes are allowed, with unsuppressed public warn/deny controls; no removal date is selected.

Related purposes: [kernel_error_provenance_eq!](kernel_error_provenance_eq.md), [kernel_error_eq!](kernel_error_eq.md), [error_classification_matches!](error_classification_matches.md), [error_matches!](error_matches.md). Use the [controlling API](../../kernel-error-assertions.md#existing-macros-assessed-individually) for exact authority; this usage page explains that contract without adding another behavior owner.

## Source documentation and verification

Future evidence retains the real 0.4 provenance path, wrong branch, non-Debug success-payload type and original result. It must not manufacture 0.8 history or count legacy passes as current one-pair support.

[kernel_error_has_no_provenance inline Rustdoc](../../../../src/assertions/kernel_error_has_no_provenance/mod.rs) owns the real definition-attached comments. The [generated kernel_error_has_no_provenance! page](../../../../target/doc/test_framework_oss/macro.kernel_error_has_no_provenance.html) is produced locally by `cargo doc --no-deps`; its link is for a checkout with generated documentation. The temporary Markdown comment draft was retired after transfer, SDK-correct example execution and source/generated/usage-link verification. The normal program and deliberately failing program were checked separately, including the intended panic category rather than an earlier fixture failure. Compiler/feature/warning controls, per-entry unit observations and source review remain distinct evidence; documentation execution does not establish a release or acceptance.

The [documentation guide](../documentation-guide.md) applies its criteria to this family's actual return, profile and bounds. The [family index](../README.md) links the available pages. Shared common guides remain future; this page supplies its own setup and outcome explanations.
