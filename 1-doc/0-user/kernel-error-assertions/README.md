# Kernel Error assertion usage

This family documents how to choose and use the selected shared Kernel Error
assertions. The [technical API specification](../kernel-error-assertions.md) owns
behavior. These usage pages explain it without adding another API.

Provider version 0.3.0 implements all 21 public names: six retained
Kernel Error macros, four exact shorter equivalents, nine current-profile
assertions and two selectors. TF-O 0.2.5 and TF-P 0.2.2 supply only the eight
retained names. The [provider README](../../../README.md) identifies the
upstream signed `0.3.0` tag and dependency coordinates; verify actual upstream
availability before use. TF-P 0.3.0 distribution availability remains separate.

The corrected [error_matches! usage page](macros/error_matches.md) and guide are
the selected documentation pattern. Every macro now owns its actual inline
Rustdoc beside its definition. All 42 inline examples and all 46 complete usage
programs were compiled and run against the local provider using installed Rust
1.98.0 and their actual SDK profiles. Deliberate failures were checked for their
stated assertion category after valid setup. These are local author checks,
separate from receiving evidence, independent source review and acceptance.

The 21 temporary Markdown comment drafts were retired after verified transfer,
example outcomes and source/generated/usage-link checks. Long usage guides stay.

## Usage and source documentation

Generated links below require a local `cargo doc --no-deps` build. Each source
link points to the real macro declaration and its inline comments.
The full-guide links in Rustdoc use the provider's actual source directory for
the local build. They resolve independently of a receiving crate's output depth.
They require that source checkout to remain available; hosted or relocated HTML
needs its own verified destination. No published guide URL is invented.

| Public name and usage | Inline source Rustdoc | Generated local page | Example profile |
| --- | --- | --- | --- |
| [classification_eq!](macros/classification_eq.md) | [classification_eq source](../../../src/assertions/classification_eq/mod.rs) | [classification_eq!](../../../target/doc/test_framework_oss/macro.classification_eq.html) | Current 0.8 |
| [classification_matches!](macros/classification_matches.md) | [classification_matches source](../../../src/assertions/classification_matches/mod.rs) | [classification_matches!](../../../target/doc/test_framework_oss/macro.classification_matches.html) | Current 0.8 |
| [error_classification_matches!](macros/error_classification_matches.md) | [error_classification_matches source](../../../src/assertions/error_classification_matches/mod.rs) | [error_classification_matches!](../../../target/doc/test_framework_oss/macro.error_classification_matches.html) | Current 0.8 |
| [error_contains!](macros/error_contains.md) | [error_contains source](../../../src/assertions/error_contains/mod.rs) | [error_contains!](../../../target/doc/test_framework_oss/macro.error_contains.html) | Legacy 0.4 |
| [error_eq!](macros/error_eq.md) | [error_eq source](../../../src/assertions/error_eq/mod.rs) | [error_eq!](../../../target/doc/test_framework_oss/macro.error_eq.html) | Current 0.8 |
| [error_has_classification!](macros/error_has_classification.md) | [error_has_classification source](../../../src/assertions/error_has_classification/mod.rs) | [error_has_classification!](../../../target/doc/test_framework_oss/macro.error_has_classification.html) | Current 0.8 |
| [error_has_message!](macros/error_has_message.md) | [error_has_message source](../../../src/assertions/error_has_message/mod.rs) | [error_has_message!](../../../target/doc/test_framework_oss/macro.error_has_message.html) | Legacy 0.4 |
| [error_is_system!](macros/error_is_system.md) | [error_is_system source](../../../src/assertions/error_is_system/mod.rs) | [error_is_system!](../../../target/doc/test_framework_oss/macro.error_is_system.html) | Current 0.8 |
| [error_is_user!](macros/error_is_user.md) | [error_is_user source](../../../src/assertions/error_is_user/mod.rs) | [error_is_user!](../../../target/doc/test_framework_oss/macro.error_is_user.html) | Current 0.8 |
| [error_matches!](macros/error_matches.md) | [error_matches source](../../../src/assertions/error_matches/mod.rs) | [error_matches!](../../../target/doc/test_framework_oss/macro.error_matches.html) | Current 0.8 |
| [error_ne!](macros/error_ne.md) | [error_ne source](../../../src/assertions/error_ne/mod.rs) | [error_ne!](../../../target/doc/test_framework_oss/macro.error_ne.html) | Current 0.8 |
| [error_outer_eq!](macros/error_outer_eq.md) | [error_outer_eq source](../../../src/assertions/error_outer_eq/mod.rs) | [error_outer_eq!](../../../target/doc/test_framework_oss/macro.error_outer_eq.html) | Legacy 0.4 |
| [error_starts_with!](macros/error_starts_with.md) | [error_starts_with source](../../../src/assertions/error_starts_with/mod.rs) | [error_starts_with!](../../../target/doc/test_framework_oss/macro.error_starts_with.html) | Legacy 0.4 |
| [is_error!](macros/is_error.md) | [is_error source](../../../src/assertions/is_error/mod.rs) | [is_error!](../../../target/doc/test_framework_oss/macro.is_error.html) | Generic Result; no SDK |
| [is_ok!](macros/is_ok.md) | [is_ok source](../../../src/assertions/is_ok/mod.rs) | [is_ok!](../../../target/doc/test_framework_oss/macro.is_ok.html) | Generic Result; no SDK |
| [kernel_error_contains!](macros/kernel_error_contains.md) | [kernel_error_contains source](../../../src/assertions/kernel_error_contains/mod.rs) | [kernel_error_contains!](../../../target/doc/test_framework_oss/macro.kernel_error_contains.html) | Legacy 0.4 |
| [kernel_error_eq!](macros/kernel_error_eq.md) | [kernel_error_eq source](../../../src/assertions/kernel_error_eq/mod.rs) | [kernel_error_eq!](../../../target/doc/test_framework_oss/macro.kernel_error_eq.html) | Legacy 0.4 |
| [kernel_error_has_message!](macros/kernel_error_has_message.md) | [kernel_error_has_message source](../../../src/assertions/kernel_error_has_message/mod.rs) | [kernel_error_has_message!](../../../target/doc/test_framework_oss/macro.kernel_error_has_message.html) | Legacy 0.4 |
| [kernel_error_has_no_provenance!](macros/kernel_error_has_no_provenance.md) | [kernel_error_has_no_provenance source](../../../src/assertions/kernel_error_has_no_provenance/mod.rs) | [kernel_error_has_no_provenance!](../../../target/doc/test_framework_oss/macro.kernel_error_has_no_provenance.html) | Legacy 0.4 |
| [kernel_error_provenance_eq!](macros/kernel_error_provenance_eq.md) | [kernel_error_provenance_eq source](../../../src/assertions/kernel_error_provenance_eq/mod.rs) | [kernel_error_provenance_eq!](../../../target/doc/test_framework_oss/macro.kernel_error_provenance_eq.html) | Legacy 0.4 |
| [kernel_error_starts_with!](macros/kernel_error_starts_with.md) | [kernel_error_starts_with source](../../../src/assertions/kernel_error_starts_with/mod.rs) | [kernel_error_starts_with!](../../../target/doc/test_framework_oss/macro.kernel_error_starts_with.html) | Legacy 0.4 |

## How to read and assess the pages

- The [documentation guide](documentation-guide.md) owns common authoring and
  assessment instructions, with a concrete review matrix, worked golden-page
  crosswalk and category-specific applicability.
- The [selected golden page](macros/error_matches.md) demonstrates comprehensive
  documentation for a full Error matcher. Its behavior is not a template for
  selectors, operators, predicates, narrower matchers or legacy helpers.
- The [technical specification](../kernel-error-assertions.md) remains the sole
  behavior authority; the golden and new pages are explanations, not new rules.

Current typed examples require the actual selected 0.8 SDK. The Framework's
retained dev import named kernel_oss is 0.4, so checked examples bind
the displayed import to the correct actual SDK via kernel_oss_current in source tests or
an actual isolated consumer binding. Legacy provenance examples deliberately remain 0.4. Generic
selectors require no Kernel SDK. Assertions must be enabled on the actual TF-O
or TF-P public route; the independent filesystem feature does not enable them.

The common pages `getting-started.md`, `choosing-a-macro.md`,
`combining-assertions.md` and `migration.md` remain future paths, not links.
Each existing macro page supplies its necessary due-now guidance. No new common
page is created merely for symmetry.

## Selected warning policy

The local 0.3.0 candidate deprecates all six old names. Four notices name the exact shorter
entry; the two provenance notices explain explicit 0.4-to 0.8 semantic migration.
The 13 new entries and two selectors must remain clean of inherited deprecation.
Only intentional legacy compatibility tests and old-name source examples may
use narrow lint allowances; normal source and unrelated warnings remain strict.
Unsuppressed public warn/deny controls establish compiler behavior separately
from the examples. No published implementing release or removal date is claimed.
Intentional old-name source examples have narrow allowances without changing
the displayed actual macro names or pass/fail meanings.
