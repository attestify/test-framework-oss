# test-framework-oss

The open source testing framework for Attestify OSS.

## Version 0.3.0

Version 0.3.0 implements the 21-name Kernel Error assertion family. Its immutable
distribution identity is the signed annotated `0.3.0` tag in the upstream
repository. An untagged checkout is source, not a released distribution.
The [family index](1-doc/0-user/kernel-error-assertions/README.md) links every
macro's usage page, real inline source Rustdoc and locally generated page.

After the upstream tag is available and verified, tests can use:

```toml
[dev-dependencies]
test_framework_oss = { git = "ssh://git@github.com/attestify/test-framework-oss.git", tag = "0.3.0", version = "=0.3.0" }
kernel_oss_current = { package = "kernel_oss", git = "ssh://git@github.com/attestify/kernel-oss.git", tag = "0.8.0", version = "=0.8.0" }
```

The SDK entry supplies the real 0.8 types used by the example below; generic
selectors do not require it. An ordinary test-only binary uses `[dependencies]`
for its actual binary inputs. TF-P 0.3.0 availability is a separate distribution.
See the [0.3.0 notes](docs/CHANGELOG-0.3.0.md) for the retained filesystem lint
limitation; this version does not claim a clean all-features strict Clippy check.

Assertions are enabled by default, or with `default-features = false` and
`features = ["assertions"]`. The independent `nape_filesystem` feature does
not enable assertions. All macros remain at the crate root; the public
`assertions` module remains available when that feature is enabled.

- `error_matches!` checks independently expected complete Error fields, getters
  and optional typed Classification. `classification_matches!` and
  `error_classification_matches!` check pair fields and optional state directly.
- `error_eq!`, `error_ne!` and `classification_eq!` invoke the actual selected
  operators and compare independent public observations. `error_is_user!`,
  `error_is_system!` and `error_has_classification!` check the actual predicates.
- `error_outer_eq!`, `error_has_message!`, `error_starts_with!` and
  `error_contains!` preserve their corresponding old helpers' Err-Result shapes,
  bounds, evaluation and runtime diagnostics. They are narrower than a complete
  Error match. `is_ok!` and `is_error!` select generic Result payloads or borrows.
- All six `kernel_error_*` names remain callable and are deprecated since
  0.3.0. Four notices point to the exact shorter names. The two provenance
  helpers retain real Kernel OSS 0.4 descriptor/schema/current/origin semantics;
  migration to 0.8 Classification requires a semantic and type change.

The nine current assertions use actual Kernel OSS 0.8 types. The Framework
retains its 0.4 dev binding and adds the distinct dev-only `kernel_oss_current`
0.8 binding for current tests and Rustdoc. The library itself has no normal
Kernel dependency. An ordinary isolated test binary owns its required SDK edges.

This complete program uses the explicit 0.8 SDK binding described above and
checks fixed, independently expected fields. The borrowed message remains usable.

```rust
use kernel_oss_current::error::{Audience, Error, Kind};
use test_framework_oss::error_matches;

fn main() {
    let error = Error::for_user(Kind::InvalidInput, "Missing name.");
    let expected_message = String::from("Missing name.");
    let _: () = error_matches!(
        &error,
        kind: Kind::InvalidInput,
        audience: Audience::User,
        message: expected_message,
        classification: None,
    );
    assert_eq!(expected_message, "Missing name.");
}
```

Use `cargo doc --no-deps` to generate local API pages and `cargo test --doc` to
run the inline examples with the recorded profiles. Long usage pages remain
available; the verified temporary Markdown comment drafts have been retired.
Local checks do not establish independent source review, acceptance or release.

## Historical release identity

The released Test Framework OSS `0.2.5` distribution is identified solely by
the separately authorized, signed immutable `0.2.5` tag. An untagged checkout
is source and is not a released distribution. Creating or pushing that tag is
outside this finalization authority.
