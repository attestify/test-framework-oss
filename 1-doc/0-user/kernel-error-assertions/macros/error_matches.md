# error_matches!

`error_matches!` checks an Error against independently expected Kind, Audience,
exact message and optional complete Classification. A successful call returns
`()`. A mismatch produces the specified assertion panic.

This is the intended usage page and selected golden documentation reference.
Selection approves its documentation pattern, not identical behavior for every
macro or source/example execution. The remaining pages apply the guide to their
own actual contracts.
The macro is implemented in provider 0.3.0. All complete
programs below have been compiled and run with the stated SDK profile using
installed Rust 1.98.0. Deliberate failures were checked for their intended
assertion category, separately from fixture setup. This is local evidence,
separate from immutable distribution identity and source acceptance. The [technical API specification](../../kernel-error-assertions.md)
owns behavior; this page explains it.

## Availability and example setup

The examples use Kernel OSS **0.8.0**, the public profile identified by the
specification at revision `1db126f95ec6ab07ba1454079dae266560cfb2ec`.
They require the local implementing Framework with its `assertions` feature
enabled. Assertions are the default or may be explicitly enabled without
defaults. An assertions-disabled consumer must not have this macro available.
The independent filesystem feature supplies no assertion availability.

The observed Framework inputs, TF-O 0.2.5 and TF-P 0.2.2, do not implement
`error_matches!`. The [provider README](../../../../README.md) identifies the
signed `0.3.0` tag and dependency coordinates; verify actual upstream
availability. TF-P 0.3.0 distribution availability remains separate.

Before any example can receive compilation/run credit, its actual setup must:

1. Supply the implementing Framework and enabled assertions through the public
   route being exercised.
2. Bind the displayed `kernel_oss` import to the real selected **0.8** SDK.
   The Framework's retained dev dependency with that name is **0.4**, which is
   not this example's profile. The inline examples use kernel_oss_current as kernel_oss, and the isolated
   usage-example runner binds that actual 0.8 SDK explicitly.
3. Establish the actual source identities, dependencies, features and example
   runner. An ignored Markdown block does not establish a checked doctest.

Each program contains all Rust imports and fixture construction it uses.
There is no hidden setup function. Every target invocation uses its actual
public macro name. SDK crate aliases that distinguish real versions are valid;
they change the SDK import spelling, not the macro name or SDK type identity.

The bodies show TF-O imports. The actual TF-P route uses these named imports:

```rust,ignore
use test_framework::{error_matches, is_error, is_ok};
```

Use only the names needed by that program, replacing its TF-O import with the
corresponding TF-P import, and still invoke `error_matches!`, `is_error!` and
`is_ok!` normally. A TF-P-only receiving consumer must not depend directly on
TF-O to make this route appear available. SDK profiles stay dev-only in the
Framework crates; an isolated ordinary binary's normal SDK dependency is a
separately governed consumer setup.

## Terms and independent expectations

- **Kind** is the broad failure category, such as InvalidInput or Unavailable.
- **Audience** identifies the recipient: User or System. It is a separate field
  from the failure category.
- **Classification** is an optional complete typed namespace/code pair. None
  means no pair; Some means both namespace and code are present.
- **Independent expected values** come from the contract or independently
  established fixed inputs. An **oracle** means that independent expected
  outcome, not a value read from the actual Error or another Error produced by
  the same operation as its only evidence.

For example, a contract can require InvalidInput/User, a particular literal
message and no Classification. Reading actual.message() back into the expected
message would not independently check that promise.

## Purpose and choice

Use this matcher when the contract promises independently known complete Error
state: a constructor's result, an Error returned in Err, or a genuine builder/
attachment Error returned in Ok. Obtain expected fields from the contract or
fixed independent fixture inputs, never by reading the actual Error into its
own expected arguments.

| Needed claim | Choose | Why |
| --- | --- | --- |
| Complete expected Error fields/getters and optional pair | error_matches! | This page's independent full-state assertion. |
| Actual Error == or != | error_eq! or error_ne! | Full matching does not invoke those operators. |
| A direct Classification's expected namespace/code | classification_matches! | No Error wrapper or outer-message expectation is needed. |
| Only the Error's exact None/Some pair state | error_classification_matches! | Outer fields/text can deliberately remain outside that assertion. |
| Actual Classification == | classification_eq! | Direct component matching alone makes no aggregate operator claim. |
| Actual user/system/probe method | error_is_user!, error_is_system! or error_has_classification! | Full matching does not call these predicates. A false probe can mean a different present pair, not absence. |
| Only nonempty/prefix/substring text plus outer Kind/Audience on Err | error_has_message!, error_starts_with! or error_contains! | Those narrower inherited contracts do not require an invented exact message or establish pair state. |

The [selected family](../../kernel-error-assertions.md#selected-purpose-specific-family)
and [existing contracts](../../kernel-error-assertions.md#existing-macros-assessed-individually)
give exact signatures and bounds for these alternatives. These are selected
choices. All 13 additions exist in provider 0.3.0; source presence alone does
not establish the upstream signed distribution identity.
A second Error produced
by the same constructor is insufficient as the constructor's only oracle, even
if an operator comparison succeeds.

## Invocation and operands

All operands and labels are supplied in this exact order:

```text
error_matches!(E, kind: K, audience: A, message: M, classification: C);
```

One trailing comma after C is accepted. The example grammar is not a pattern
matcher: there are no wildcards, omitted labels, defaults or text patterns.

| Operand | Type and role | Required meaning |
| --- | --- | --- |
| E | Immutable &Error from the selected 0.8 SDK | The actual occurrence; a Result is not selected automatically. |
| kind: K | Expected Kind value | Exact Kind, against its public field and getter. |
| audience: A | Expected Audience value | Exact Audience, against its public field and getter. |
| message: M | Exact &str, String or &String | Borrow the supplied text; a String lvalue is not moved or converted to an owned expectation. |
| classification: C | Option<&Classification> | None means no pair; Some(&expected_pair) means a present pair with both typed namespace/code matching. |

Classification is optional **state**, not an optional macro argument.
`classification: None` must be written when absence is expected; bare None
must infer without a caller type annotation or injected SDK path.
Ordinary reference reborrowing/coercions are permitted. Distinct SDK versions'
types are not silently converted.

## What a pass establishes

The matcher compares independently expected K/A/M with both public
`kind`/`audience`/`message` fields and `kind()`/`audience()`/`message()`.
It then distinguishes Classification None from Some. For Some it compares the
complete typed namespace and code separately, using the public observations.
It does not use aggregate Error equality, Classification equality or enclosing
Option equality as its oracle.

Messages are exact: empty text, spaces, tabs, newlines and Unicode are valid.
There is no trimming, normalization, nonempty requirement or prefix/substring
substitution. Classification expectations are typed values, not parsed messages,
raw namespace/code strings or stringified composite Errors.

Passing does not establish an actual Error/Class equality operator or public
predicate call. It does not validate SDK namespace/code construction anew,
prove implementation availability or prove that a broader operation returned
the expected Result branch unless the corresponding selector is also used.

## Normal examples

### Direct constructor and reusable message

The independently promised state is User/InvalidInput, the literal message below
and no Classification. The first call demonstrates unit return and a String
lvalue expectation; the second uses &String. Both original bindings remain usable.
No expected Error is constructed by the same constructor as the oracle.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_matches;

fn main() {
    let expected_message = String::from("Missing field: name.\n");
    let error = Error::for_user(Kind::InvalidInput, "Missing field: name.\n");
    let _: () = error_matches!(
        &error,
        kind: Kind::InvalidInput,
        audience: Audience::User,
        message: expected_message,
        classification: None,
    );
    error_matches!(
        &error,
        kind: Kind::InvalidInput,
        audience: Audience::User,
        message: &expected_message,
        classification: None
    );
    let _: (&Error, &String) = (&error, &expected_message);
}
```

### Original Err Result

The actual SDK builder rejects absent audience first with the specified
System/InvalidInput, exact message and no Classification. The operation runs
once. `is_error!(&result)` selects its real Err borrow; it does not reverse or
unwrap the Result. The original Result remains accessible.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::{error_matches, is_error};

fn main() {
    let result = Error::builder().try_build();
    error_matches!(
        is_error!(&result),
        kind: Kind::InvalidInput,
        audience: Audience::System,
        message: "Error audience is required.",
        classification: None,
    );
    let _: &Result<Error, Error> = &result;
}
```

An unexpected Ok would fail in the selector before later expectation
expressions run. That is the selector's existing wrong-branch diagnostic,
not an error_matches field mismatch.

### Classified builder and attachment results

The fixed namespace inputs satisfy the actual ASCII slug grammar, and their
assembled namespace fits the 128-byte bound. The fixed code matches
`[a-z][a-z0-9_]*` within 1–64 ASCII bytes. Their .expect calls establish only
valid fixtures before the Error operations under verification.

The expected pair comes from those fixed inputs, not from the actual returned
Error. Pair construction itself is not the behavior under verification here;
when it is, use an independent typed-component oracle. The actual builder and
attachment each run once and retain their genuine Ok(Error) Results.

```rust,ignore
use kernel_oss::error::{
    Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::{error_matches, is_ok};

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed example/error slugs form a namespace under 128 ASCII bytes");
    let code = OriginCode::try_new("lookup_failed")
        .expect("lookup_failed is 1-64 ASCII bytes matching the code grammar");
    let expected_pair = Classification::new(namespace, code);

    let built = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("Lookup failed. λ")
        .classification(&expected_pair)
        .try_build();
    error_matches!(
        is_ok!(&built),
        kind: Kind::Unavailable,
        audience: Audience::System,
        message: "Lookup failed. λ",
        classification: Some(&expected_pair),
    );

    let source = Error::for_system(Kind::Unavailable, "Lookup failed. λ");
    let attached = source.try_with_attached_classification(expected_pair.clone());
    error_matches!(
        is_ok!(&attached),
        kind: Kind::Unavailable,
        audience: Audience::System,
        message: "Lookup failed. λ",
        classification: Some(&expected_pair),
    );
    error_matches!(
        &source,
        kind: Kind::Unavailable,
        audience: Audience::System,
        message: "Lookup failed. λ",
        classification: None,
    );
    let _: (&Result<Error, Error>, &Result<Error, Error>, &Classification) =
        (&built, &attached, &expected_pair);
}
```

The explicit clone supplies the SDK attachment method's owned Classification
while retaining the independent expected pair. The matcher itself requires no
clone. The last assertion checks that attachment leaves the original source
unclassified; it does not manufacture Err to use an old Result-only helper.
An unexpected Err in either intended success case is the existing `is_ok!`
failure, including Error's Debug payload, before matcher expectations run.

### Exact text boundaries

Each literal below is independently supplied fixture input. These calls keep
empty/whitespace/control/Unicode text exact rather than reading actual.message()
into the expectation. This illustrates matching, not a substitute for separate
meaningful unit cases when actual tests are authored.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_matches;

fn main() {
    for expected_message in ["", " ", "\t", "\n", "Lookup failed. λ\n"] {
        let error = Error::for_system(Kind::Unavailable, expected_message);
        error_matches!(
            &error,
            kind: Kind::Unavailable,
            audience: Audience::System,
            message: expected_message,
            classification: None,
        );
    }
}
```

## Meaningful failing examples

These programs deliberately end in assertion panic. Their actual local runs
confirmed the stated mismatch categories after successful fixed setup; no
.expect or unwrap discards the operation being verified.

### Wrong exact message

Kind and Audience agree; expected message names email while the actual Error
names name. The first mismatch is `message field mismatch`, before its accessor
comparison or Classification checks.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_matches;

fn main() {
    let error = Error::for_user(Kind::InvalidInput, "Missing field: name.");
    error_matches!(
        &error,
        kind: Kind::InvalidInput,
        audience: Audience::User,
        message: "Missing field: email.",
        classification: None,
    );
}
```

Illustrative contract facts, **not captured panic output**:

```text
kernel error assertion: message field mismatch
expected message: "Missing field: email."
observed message: "Missing field: name."
caller location: the error_matches! invocation
```

Investigate the independently promised field and the operation that selected its
message. Establish whether the operation or the expectation violates that
contract. Changing the expectation merely to obtain a pass hides that question.

### Expected pair is absent

All outer expectations agree. The independently expected Some(pair) meets an
unclassified Error, so `classification presence mismatch` occurs before any
namespace/code comparison. It is not a negative has_classification predicate.

```rust,ignore
use kernel_oss::error::{
    Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::error_matches;

fn main() {
    let expected_pair = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("fixed example/error slugs form a namespace under 128 ASCII bytes"),
        OriginCode::try_new("lookup_failed")
            .expect("lookup_failed is 1-64 ASCII bytes matching the code grammar"),
    );
    let error = Error::for_system(Kind::Unavailable, "Lookup failed.");
    error_matches!(
        &error,
        kind: Kind::Unavailable,
        audience: Audience::System,
        message: "Lookup failed.",
        classification: Some(&expected_pair),
    );
}
```

The useful facts are expected Some and observed None, plus the caller site.
Check the selected contract and the actual construction/attachment path.
The opposite direction, expected None versus actual Some, is also a presence
mismatch; it does not require an arbitrary probe merely to inspect absence.

## Diagnostic order and failure channels

All five supplied operands are captured before comparisons. The first applicable
assertion mismatch follows this order:

| Order | Stable category | Facts that distinguish the mismatch |
| --- | --- | --- |
| 1 | kind field mismatch | Expected Kind versus public kind field. |
| 2 | kind accessor mismatch | Expected Kind versus kind(). |
| 3 | audience field mismatch | Expected Audience versus public audience field. |
| 4 | audience accessor mismatch | Expected Audience versus audience(). |
| 5 | message field mismatch | Exact expected text versus public message field. |
| 6 | message accessor mismatch | Exact expected text versus message(). |
| 7 | classification presence mismatch | Expected None/Some versus observed None/Some. |
| 8 | classification namespace mismatch | Complete expected typed namespace versus observed namespace. |
| 9 | classification code mismatch | Complete expected typed code versus observed code. |

The new assertion prefix is `kernel error assertion:`. Diagnostics include the
relevant expected/observed public facts and caller invocation location. Exact
message values are quoted/escaped so empty text, spaces and controls remain
distinguishable. No whole panic-hook/backtrace byte sequence, indentation or
platform-perfect location formatting is promised, and no new message cap exists.

Unsupported labels/arity/types and a missing export/profile are compiler
problems, not catchable assertion mismatches. A negative control requires a
valid setup and the intended compiler cause; an unavailable dependency, tool
or implementation cannot supply that evidence. A wrong Result branch belongs to its
selector. Operand or SDK panics propagate without being relabeled as matcher
failures. Success is silent; caller-expression effects remain their own.

## Boundary and error matrix

Use these contrasts to assess the relevant claim without duplicating large
programs or forcing impossible SDK state.

| Contrast | Required matcher meaning |
| --- | --- |
| Kind differs while other expectations agree | First failure is kind field mismatch. |
| Audience differs with matching Kind | Audience field mismatch; later message/pair checks do not mask it. |
| Exact message differs with matching Kind/Audience | Message field mismatch, including added newline or whitespace. |
| Empty, whitespace, newline or Unicode expected text equals actual | Valid exact match; no nonempty/trim/normalization rule. For example, `"\u{00e9}"` and `"e\u{301}"` remain distinct text without normalization. |
| Both classifications None | Absence matches; classification argument is still supplied. |
| Expected None, observed Some | Presence mismatch, regardless of pair contents. |
| Expected Some, observed None | Presence mismatch before namespace/code comparison. |
| Both Some, only namespace differs | Namespace mismatch; compare complete typed values, not a role/contract substring. |
| Both Some, namespace matches and code differs | Code mismatch; a matching message cannot conceal it. |
| Public field and getter observations | Both are checked in order. Current SDK getters read their corresponding fields, so a getter-only disagreement needs an actual SDK defect, not forged private state or a fake SDK. Source inspection is a legitimate limit on reachable example cases. |
| Wrong Result branch | Borrowed selector fails first with its inherited diagnostic/bounds; do not synthesize or reverse a Result. |
| Omitted classification label, wrong field order/type or more than one trailing comma | Unsupported grammar/type must be rejected by actual later compiler controls; a valid setup is required before negative credit. |
| False has_classification on a different present pair | Can be a valid predicate result but does not prove None; use this matcher or the state-only matcher for absence. |

## Borrowing, evaluation and bounds

Supply `&error`, `is_error!(&result)` or `is_ok!(&result)` as E. A direct Error or
Result is not moved into this new assertion; the actual inputs are borrowed.
Store the operation once, then select its original branch. No synthetic Err,
reversed outcome, forced Error clone or operation replay is needed.

For this new entry, reached expressions evaluate once in written order:
E, K, A, M, then C. All are captured before comparisons, including when an early
comparison will fail. A panic while evaluating an operand stops later operands
and propagates; diagnostics never repeat a supplied expression. A wrong-branch
selector in E therefore prevents K/A/M/C evaluation.

Original Error/pair/namespace/code/message/Result bindings remain usable after
success or an assertion mismatch caught under an unwinding strategy. The macro
retains no reference or state after the call. Caller effects are not rolled
back. Aborting panic cannot be caught, and a catch_unwind harness's own bounds
do not become macro requirements. The failing programs above leave the panic
uncaught; they are not demonstrations of abort recovery.

The matcher imposes no Clone/Copy/Default/Hash requirement on SDK values and no
Debug requirement on an unrelated ordinary Ok payload. The `is_error!(&result)`
route supports non-Debug/non-Clone ordinary T. `is_ok!` keeps its own Err Debug
bound; Error supplies Debug in these builder/attachment examples. Old exact
shorter equivalents retain their inherited bounds, repeated expectation
evaluation and diagnostics; this entry's guarantees do not strengthen them.

## Compatibility and related guidance

This is a new 0.8 matcher, not a renamed 0.4 provenance helper or the old
four-argument `kernel_error_eq!`. That old name maps exactly to
`error_outer_eq!` with its Err/outer-only behavior. Legacy provenance has
descriptor/schema/history meaning; current one-pair Classification is a real
semantic migration. Provider 0.3.0 deprecates all six old names; this new
matcher must not inherit those warnings. Only intentional legacy test/example
scopes may allow them, with separate unsuppressed public warn/deny controls.
No implementing release or removal date is claimed.

For exact related contracts, use
[relations and predicates](../../kernel-error-assertions.md#actual-relations-and-predicates),
[borrowing/evaluation](../../kernel-error-assertions.md#results-borrowing-and-evaluation),
[diagnostics](../../kernel-error-assertions.md#diagnostics-and-failure-precedence),
[features and public re-export](../../kernel-error-assertions.md#features-re-export-and-hygiene)
and [compatibility](../../kernel-error-assertions.md#old-name-compatibility-and-deprecation-direction).
The [documentation guide](../documentation-guide.md) explains assessment;
the [inline Rustdoc](../../../../src/assertions/error_matches/mod.rs) contains
the actual definition-attached comments. The [generated error_matches! page](../../../../target/doc/test_framework_oss/macro.error_matches.html)
is produced locally by `cargo doc --no-deps`. The temporary comment draft was
retired after transfer, real example outcomes and source/generated/usage-link
verification. The [family index](../README.md) links all actual source and usage
pages. Generated-page links require local documentation output.
