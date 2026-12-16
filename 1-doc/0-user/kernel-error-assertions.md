# Shared Kernel Error assertions — focused-family design

This design specifies the selected 21-name assertion family: retain six existing
Kernel Error macros and two selectors, add four exact shorter equivalents and
nine separate current-profile assertions. Provider 0.3.0 and the local TF-P
0.3.0 candidate implement all 21 names and have author verification of their public
behavior, warning/deny controls, examples and feature profiles. All six old
kernel_error_* names are deprecated since 0.3.0, with narrow intentional legacy
test/example allowances and separate unsuppressed public controls. Independent
source review has follow-up findings; component acceptance and released immutable
availability remain separate. Provider distribution identity is its upstream
signed `0.3.0` tag, described in the [provider README](../../README.md); verify
actual availability. TF-P published availability and removal timing remain separate.

This current-status correction preserves the normative grammar and behavior of
the governing semantic input SHA-256
`6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937`.
Exact design fragments in this document keep their own execution limits below;
author verification of source Rustdoc and usage guides does not execute every
fragment here.

## Purpose and scope

Test authors need complete shared Error checks with independent expectations,
real SDK operators and predicates, and original values/Results preserved. The
Framework owns assertion behavior; Kernel owns Error/Classification semantics.
One entry checks one stated purpose. An outer-field check, exact full-state
match, actual equality relation and public predicate are different purposes.

The current semantic input is the public Kernel OSS 0.8.0 guide at
`attestify/kernel-oss/docs/error/README.md#verification-boundary`, Git revision
`1db126f95ec6ab07ba1454079dae266560cfb2ec`; complete-file SHA-256
`e34bb1c1a119692b9169bde09b8ce9360e814722a746112ba5341ff1e422a068`.
This identifies the selected SDK profile, not implemented Framework compatibility
or a normal dependency. The real legacy 0.4 provenance profile remains separate.
No SDK validator, production error mapping, product dictionary, adapter,
expectation structure or local consumer assertion framework is introduced.

## Existing macros assessed individually

These are source observations of TF-O 0.2.5, not guarantees attributed to the new
current-profile assertions. Every existing Kernel Error macro expects a Result
containing an Err Error. It evaluates that Result expression once; passing an
owned Result can move it, while passing `&result` preserves it. None checks an
Error held in the Ok branch or accepts a direct Error in place of that Result.

| Existing macro and actual accepted shape | Exact current purpose | Bounds, diagnostics and limits | Selected naming treatment |
| --- | --- | --- | --- |
| `kernel_error_eq!(RS, K, A, M)`; optional trailing comma | Require Err; compare public kind(), audience() and exact message(). Classification/provenance is not checked or implied absent. | An unexpected Ok is Debug-formatted, imposing Debug on its payload. Kind/audience/expected-message expressions can run again while formatting mismatches. Existing kind/audience/message and wrong-Ok diagnostics retain their meanings. | Add `error_outer_eq!(RS, K, A, M)` with the same shape and optional trailing comma. `error_eq!` is a different actual-operator assertion. |
| `kernel_error_has_message!(RS, K, A)`; no trailing-comma arm | Require Err, exact kind/audience and a nonempty message. Any whitespace-only nonempty message satisfies the message condition. | Wrong Ok formats its payload; expected K/A can repeat on mismatch. Source has three operands despite its stale argument documentation mentioning expected_message. It does not prove exact text or complete state. | `error_has_message!(RS, K, A)`, with the same nonempty condition and accepted shape. |
| `kernel_error_starts_with!(RS, K, A, S)`; no trailing-comma arm | Require Err, exact kind/audience and a message beginning with S. | Wrong Ok formats its payload; expected expressions can repeat. Empty S follows the existing starts_with behavior and is not a nonempty-message assertion. Preserve current diagnostic prefixes, including existing spelling. | `error_starts_with!(RS, K, A, S)`. |
| `kernel_error_contains!(RS, K, A, S)`; no trailing-comma arm | Require Err, exact kind/audience and a message containing S. | Wrong Ok formats its payload; expected expressions can repeat. Empty S is not an exact or nonempty-message assertion. Preserve current prefixes/spelling. | `error_contains!(RS, K, A, S)`. |
| `kernel_error_has_no_provenance!(RS)`; no trailing-comma arm | Require Err and absence from the legacy provenance() accessor. | Wrong Ok is not formatted, so its payload need not implement Debug. Retain fixed wrong-branch/present-provenance diagnostics. This is a legacy 0.4 assertion, not current Classification absence. | Retain this old name for legacy use, without a new short alias. Its migration note explains explicit current-profile migration. |
| `kernel_error_provenance_eq!(RS, CURRENT, ORIGIN)`; optional trailing comma | Require Err and a present legacy provenance value; compare complete typed current descriptor and optional origin descriptor, including namespace/schema/code. | No Ok-payload Debug bound. Expected descriptors are captured once only after Err/present provenance is established. Preserve fixed wrong-branch/absent/current/origin mismatch diagnostics and that evaluation behavior. | Retain this old name and old meaning. Current one-pair Classification is a semantic migration, not a drop-in shorter equivalent. |

The first four use outer accessors also present in 0.8, so their shapes are
compatible by source inspection; that is not a newly executed 0.8 compatibility
pass. Their released tests use the old SDK profile. The latter two call removed
provenance APIs and cannot be renamed into 0.8 Classification assertions. A new
short name does not add complete-state checking to any of these six purposes.

| Related existing selector | Actual behavior and recommendation |
| --- | --- |
| `is_ok!(RS)` | Evaluate RS once, return its Ok value; an Err payload is Debug-formatted on failure. Owned RS can move; `&result` returns a borrow. Keep this already-short name and value-return contract. |
| `is_error!(RS)` | Evaluate RS once, return its Err value; wrong Ok panics without formatting the payload. It is a generic Result selector despite its name. Keep its name, borrow behavior, no unrelated Ok-payload Debug requirement and existing prefix. |

Keep both selector names and their value-return contract. No `is_err!` synonym
or selector deprecation is part of this family.

## Selected purpose-specific family

Add the four shorter outer/message equivalents shown above and retain the two
old provenance names. Do not add short legacy provenance synonyms or a tagged
dispatcher under `kernel_error_eq!`.

The nine entries below supply eight demonstrated current-profile assertion needs
plus the optional-state composability gap described below, each with one purpose.
These names and purposes are selected. Each new current-profile entry accepts one
optional trailing comma and returns `()` on success, with assertion panic on
mismatch. The existing selectors retain their value-return behavior.

```text
error_matches!(E, kind: K, audience: A, message: M, classification: C);
classification_matches!(P, namespace: N, code: D);
error_classification_matches!(E, C);
error_eq!(L, R);
error_ne!(L, R);
classification_eq!(L, R);
error_is_user!(E, B);
error_is_system!(E, B);
error_has_classification!(E, P, B);
```

| Selected new entry | One responsibility and demonstrated need |
| --- | --- |
| `error_matches!` | Match independent complete Error expectations, including public fields and getters and optional typed pair. Direct constructors and real builder/attachment outcomes need this non-circular oracle. |
| `classification_matches!` | Match a direct pair's namespace/code against independent typed inputs. Definition/witness and static/runtime pair outputs need no synthetic Error. |
| `error_classification_matches!` | Match an Error's optional complete Classification against None/Some without asserting any outer message. Retained nonempty/prefix/substring contracts can compose with current state without inventing exact text. |
| `error_eq!` | Assert actual Error `==`, cross-checking independent complete public state. Equality, snapshots and reconstruction currently make this operator claim. |
| `error_ne!` | Assert actual Error `!=`, cross-checking complete state difference. Current Error inequality includes classification-only differences. |
| `classification_eq!` | Assert actual Classification `==` and independent namespace/code equality. Actual pair/static and returned-pair comparisons supply this context. |
| `error_is_user!` | Call actual Error.is_user() once and compare with expected B. Existing public predicate observations must survive migration. |
| `error_is_system!` | Call actual Error.is_system() once and compare with expected B, preserving its separate existing observation. |
| `error_has_classification!` | Call actual Error.has_classification(P) once, compare with B and independent complete pair presence/equality. Existing equal/unequal probe observations require the real method. |

This does not generate one macro for every Kind, getter, builder setter or SDK
method. The three predicate entries correspond to actual retained observations;
field/getter correctness is covered together by the complete matcher. The optional
state matcher supplies None/Some when only a partial message contract is known.
No additional absence-only, Class-ne, err/ok, generic predicate or expected-Error-only matcher
is included in this family. `matches` means exact supplied
fields, not Rust patterns, wildcards or text matching.

The selected transition has 21 public macro names: six old names, four short
equivalents, nine current-purpose additions and two unchanged selectors. There
is no hidden exported helper in this count. Every name must follow the selected
public export/feature contract and receive actual verification at its later stage.

## Inputs and exact independent matches

E and Error-relation L/R are immutable `&Error` from the selected current SDK.
P and Classification-relation L/R are immutable `&Classification`; N/D are
independent `&OriginNamespace`/`&OriginCode`. K/A are the expected Kind/Audience
values. M is exact expected `&str`, `String` or `&String`, borrowed without moving
a caller's String lvalue or owning a conversion. C is `Option<&Classification>`;
bare `None` must infer from the actual Error type without a caller annotation or
named SDK path. B is an independently expected bool. Ordinary reference reborrowing
and coercions to these inputs are permitted; distinct SDK type identities are not
silently converted. RS in legacy/rename entries remains the original Result
expression; changing RS into E is a shape change, not an exact rename.

`error_matches!` independently compares expected Kind/Audience/message with both
public kind/audience/message fields and their corresponding getters. It checks
Classification None versus Some and, for present pairs, namespace() and code()
separately as complete typed bounded values. Aggregate Error/Class equality or
equality of the enclosing Option is not its oracle. `classification_matches!`
similarly checks N and D separately without calling a definition again or wrapping
its result in Error.

`error_classification_matches!` checks only E.classification(): distinguish None
and Some, then compare both typed namespace/code components independently. C has
the same borrowing/bare-None inference contract as the complete matcher. It does
not assert outer fields, exact message, aggregate Error/Class equality or the
has_classification predicate; callers compose those purposes explicitly.

## Composing partial-message and optional-state contracts

A nonempty/prefix/substring assertion supplies no exact expected message. Adding
`error_matches!` solely to obtain a Classification assertion would impose an
unrelated exact-M expectation. Reading actual.message() into that expectation is
not an independent oracle. Instead, compose the existing outer/message purpose
with `error_classification_matches!(is_error!(&result), None)` or
`Some(&expected_pair)`. The original Result stays available.

`error_has_classification!(E, probe, false)` does not prove absence: E may contain
a different present pair. It retains its actual method-observation purpose.
An absence-only entry could compose with that predicate's true case for Some,
but splits optional-state checking across two purposes and adds a method claim
when only field state is needed. One optional-state matcher covers both states
directly; an additional absence-only name is outside the selected family.

That composition uses the same retained Err Result accepted by the old message
helper. The optional-state matcher also accepts a direct Error borrow or
is_ok!(&built), but does not make old message helpers accept Ok(Error), remove
their Debug/evaluation limits or justify a synthetic Err. No new Error-value
partial-message overload is proposed without an actual selected need; the current
builder/direct-value scenarios retain their independent exact-message contract.

Constructor expectations must be independent of the constructor being tested.
A second Error from the same operation is not a sufficient oracle. When pair
construction/retrieval is under test, check its returned components against
independent N/D before reusing that fixture as an expected Error pair. Exact
message matching accepts empty, whitespace, control/newline and Unicode text;
there is no trimming, normalization, nonempty rule, prefix or substring substitute.
No Debug, Display or message parsing determines semantic identity.

## Actual relations and predicates

`error_eq!` invokes actual SDK L == R once; `error_ne!` invokes L != R once.
Negating equality or observing only a field difference does not replace the
actual inequality operator. Independently observe both operands' public-field/
getter consistency and complete outer/presence/namespace/code relation. The real
operator must agree with those observations and the selected relation must hold.
`classification_eq!` invokes actual equality once and separately observes both
namespace/code values. Aggregate operators do not serve as their own sole oracle.
A full match alone does not exercise these operators; an operator check alone
still cannot establish external constructor expectations when both inputs arise
from the same faulty operation.

The three predicate assertions invoke their named public method once and compare
its bool with independent B. User/system predicates do not substitute a field
comparison; verify the independently expected audience with the complete matcher
when audience correctness is part of the scenario. The Classification predicate
also independently compares the Error's optional pair with the probe's typed
components. Equal pair, absence, changed namespace and changed code are distinct
contrasts. These entries do not replace complete Error state assertions.

## Results, borrowing and evaluation

Use `is_error!(&result)` to select the original Err Error and `is_ok!(&result)`
to select a genuine Ok(Error) builder/attachment outcome. Pass those borrowed
values to the appropriate focused assertion. Do not reverse the Result, create a
synthetic Err, discard failure, force a clone or repeat the operation/build.
Direct owned Error values are supported by borrowing them.

For each of the nine new current-profile entries, supplied expressions are
evaluated once when reached, left to right as written, and all operands are
captured before comparisons. An operand panic prevents later operand evaluation
and propagates. A wrong-branch selector used first therefore prevents later
expectation expressions from running. Mismatch formatting does not repeat any
operand. Borrow inputs and public observations; retain no value, reference or
pending state after the call. Original Error/pair/namespace/code/message/Result
bindings remain usable after normal return or an assertion panic caught with an
unwinding strategy. Caller expressions retain their own effects; no rollback of
those effects is promised.

No new current-profile assertion imposes Clone/Copy/Default/Hash on SDK values
or Debug on an unrelated ordinary Ok payload. The borrowed Err-selector route
supports non-Debug, non-Clone T. Existing selectors keep their actual bounds:
is_ok! formats its Err payload, which is Error in the supported builder case.
The four exact shorter equivalents inherit their original evaluation/ownership/
diagnostic limits; they are not silently hardened by these new-entry guarantees.

## Diagnostics and failure precedence

For the nine new current-profile assertions, the stable semantic prefix is
`kernel error assertion:`. Labels, relevant expected/observed public values and
caller invocation location must be intelligible. Panic-hook/backtrace bytes,
indentation and platform location formatting are not promised. Success emits no
stdout/stderr; operand/SDK/operator panics propagate without conversion.

| Entry | Deterministic assertion precedence and stable labels |
| --- | --- |
| `error_matches!` | kind field, kind accessor, audience field, audience accessor, message field, message accessor; each uses its field/accessor name plus `mismatch`. Then `classification presence mismatch`, `classification namespace mismatch`, `classification code mismatch`. |
| `classification_matches!` | `classification namespace mismatch`, then `classification code mismatch`. |
| `error_classification_matches!` | `classification presence mismatch`, then namespace mismatch, then code mismatch, using the complete matcher labels. |
| `error_eq!` / `error_ne!` | Capture observations and call actual operator. Report left then right field/getter inconsistency in kind/audience/message order first; then `error eq operator disagrees with public state` / `error ne operator disagrees with public state`; otherwise `error eq relation mismatch` / `error ne relation mismatch`. |
| `classification_eq!` | After observations and actual operator, `classification eq operator disagrees with public state`, otherwise `classification eq relation mismatch`. |
| `error_is_user!` / `error_is_system!` | `is_user predicate mismatch` / `is_system predicate mismatch`. |
| `error_has_classification!` | After observations and actual method, `has_classification predicate disagrees with public state`, otherwise `has_classification predicate mismatch`. |

Stop at the first applicable mismatch. Relation consistency uses left/right plus
the field/accessor label. Report independent expected relation and observed
operator bool for disagreement; ordinary failed relation reports expected true
and observed false. Failed equality identifies its first independent difference
in kind/audience/message/presence/namespace/code order; failed inequality reports
observed equal state. Presence uses None/Some. Quote/escape message values so
empty text, whitespace and control characters are distinguishable; do not impose
a new SDK message-length cap. Formatting may allocate for supplied public text.
Render relevant public/primitive observations, not arbitrary Ok payloads, and
never use diagnostic strings as an oracle.

Exact renames/old names retain their existing prefixes and ordering, including
known spelling and expected-expression behavior. Existing selectors retain
`An error was expected, although one was not returned.` and
`An Ok was expected, although an Error was returned:` respectively. Neither
selector failures nor legacy failures acquire the new-prefix contract.

## Old-name compatibility and deprecation direction

An exact rename changes only the public name. Preserve the four mapped invocation
shapes, accepted comma forms, selected Err branch, return/panic behavior,
observations, evaluation limits, borrowing/move behavior, bounds and diagnostic
contracts. A short name must not mean both old outer-only checking and actual
full Error equality. Under the selected mapping, kernel_error_eq! corresponds
to error_outer_eq!, never automatically to error_eq! or error_matches!.
Both old provenance names remain true legacy-only helpers; migration to 0.8
requires an explicit semantic rewrite, not a provenance-to-Classification alias.
Retain all six old contracts, including the two without new short names. Do not
globally rename old Kind members or rewrite historical releases.

Provider version and the local TF-P candidate are 0.3.0. All six old public definitions are
deprecated once at the provider with `since = "0.3.0"`.
The four mapped names identify their actual exact shorter equivalent. The two
provenance notices explain explicit 0.4 descriptor/schema/history to 0.8 one-pair
migration and the absence of a drop-in replacement. All old runtime contracts
remain in the 0.3.0 source. No removal release or date is selected. Provider
distribution identity is its upstream signed tag; TF-P immutable availability
is separate and is not inferred from its local version.

The selected timing applies to both the four exact-name and two legacy-profile
notices. A legacy macro warning also affects valid 0.4 use; it cannot identify the
caller's SDK version. Keep that semantic migration distinct from an exact rename.
The selected policy permits narrow allowances only for intentional deprecated-
name imports/calls in dedicated compatibility tests and legacy Rustdoc examples.
Unrelated, new-name and normal-source warnings remain strict. Separate actual
public default-warning/deny controls for every old name contain no allowance.

Rust documents macro-definition deprecation, optional notes/versions and
caller-controlled lint severity. Actual author controls verify each old name
through both local Framework public routes. See the
[Rust Reference diagnostic attributes](https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-deprecated-attribute).
The local controls establish intended warning/deny causes, not fixed diagnostic
counts or platform-perfect compiler output.
Do not print runtime warnings, warn on every call through a side-effecting shim,
or promise warning emission when the consumer suppresses the lint.

Provide replacements before warning about migration. Prefer one implementation
owner, canonical public entries independent of deprecated ones and hygienic
old-name delegation where the actual compiler permits it. Avoid a new name that
merely re-exports deprecated metadata or expands through an old deprecated entry
and then unexpectedly warns; do not assume that topology works until verified.
TF-P should receive the provider's actual deprecation rather than redeprecating or
wrapping assertions. No hidden exported helper is implicitly authorized.

Warnings can become errors under consumer deny(deprecated), deny(warnings) or
strict Clippy settings. Runtime compatibility does not promise a warning-clean
old-name build under those policies. The selected narrow legacy treatment does
not permit a blanket project allow or an empty gated suite. Preserve original
legacy test entrypoints and behavior; assess actual language/type-home rules
when scoped lint handling changes an existing test file. Do not claim every
strict old-name consumer stays clean.
Retain the real 0.4 entrypoints and fixed runtime diagnostics as compatibility
evidence under the selected lint treatment. Canonical replacements must be clean
of accidental deprecation warnings in the corresponding positive controls.

## Features, re-export and hygiene

All selected names, including old names/aliases, must follow assertions gating:
default or explicit assertions makes them callable; disabling assertions makes
them absent. The independent nape_filesystem feature keeps its existing behavior.
TF-O retains zero normal dependencies and injects no SDK type/trait/import path.
TF-P's real wildcard re-export and feature forwarding expose the same selected
names/semantics through test_framework, including renamed and qualified use,
without a wrapper or normal Kernel dependency. No caller-local name or trait
import is required. Intentional delegation must be hygienic; $crate does not
waive privacy. Standard paths and local binding collisions require real public
consumer evidence. Incidental acceptance of another structural type establishes
no additional supported SDK/profile claim.

## Complete integrated consumer example

This example uses real 0.8 Kernel methods and names implemented in the local
candidates. This exact integrated design fragment has not been built or run. Explicit clones prepare owned SDK inputs/snapshots;
none is imposed by an assertion. Legacy provenance helpers are not used
with 0.8. Existing is_ok!/is_error! continue to select the real branches.

```rust,ignore
use kernel_oss::error::{
    Audience, Classification, Error, ErrorDefinition, Kind, Origin,
    OriginCode, OriginNamespace,
};
use test_framework_oss::{
    classification_eq, classification_matches, error_classification_matches, error_eq,
    error_has_classification, error_is_system, error_is_user, error_matches,
    error_ne, error_starts_with, is_error, is_ok,
};

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed scope and Kernel contract establish a valid namespace");
    let code = OriginCode::try_new("lookup_failed")
        .expect("fixed lowercase failure code is valid");
    let pair = Classification::new(namespace.clone(), code.clone());
    classification_matches!(&pair, namespace: &namespace, code: &code);

    let failure: Result<(), Error> =
        Err(Error::new(Audience::User, Kind::InvalidInput, ""));
    error_matches!(
        is_error!(&failure), kind: Kind::InvalidInput,
        audience: Audience::User, message: "", classification: None,
    );
    error_is_user!(is_error!(&failure), true);
    error_is_system!(is_error!(&failure), false);

    // Prefix-only text plus exact absence; no invented exact message oracle.
    let partial: Result<(), Error> = Err(Error::for_system(
        Kind::Unavailable, "Lookup failed. Request 42",
    ));
    error_starts_with!(
        &partial, Kind::Unavailable, Audience::System, "Lookup failed."
    );
    error_classification_matches!(is_error!(&partial), None);

    let built = Error::builder().system().kind(Kind::Unavailable)
        .message("Lookup failed. λ").classification(&pair).try_build();
    error_matches!(
        is_ok!(&built), kind: Kind::Unavailable,
        audience: Audience::System, message: "Lookup failed. λ",
        classification: Some(&pair),
    );
    error_has_classification!(is_ok!(&built), &pair, true);
    error_classification_matches!(is_ok!(&built), Some(&pair));

    let source = Error::for_system(Kind::Unavailable, "Lookup failed. λ");
    let snapshot = source.clone();
    let attached = source.try_with_attached_classification(pair.clone());
    error_matches!(
        &source, kind: Kind::Unavailable, audience: Audience::System,
        message: "Lookup failed. λ", classification: None,
    );
    error_matches!(
        is_ok!(&attached), kind: Kind::Unavailable,
        audience: Audience::System, message: "Lookup failed. λ",
        classification: Some(&pair),
    );
    error_eq!(&source, &snapshot);
    error_ne!(&source, is_ok!(&attached));
    let cleared = is_ok!(&attached).without_classification();
    error_matches!(
        &cleared, kind: Kind::Unavailable, audience: Audience::System,
        message: "Lookup failed. λ", classification: None,
    );
    error_eq!(&cleared, &snapshot);

    let rejected = Error::builder().try_build();
    error_matches!(
        is_error!(&rejected), kind: Kind::InvalidInput,
        audience: Audience::System, message: "Error audience is required.",
        classification: None,
    );

    let returned = ErrorDefinition::error(&pair);
    classification_matches!(&returned, namespace: &namespace, code: &code);
    classification_eq!(&returned, &pair);
    let other_code = OriginCode::try_new("other_failure")
        .expect("fixed different lowercase failure code is valid");
    let other_pair = Classification::new(namespace, other_code);
    error_has_classification!(is_ok!(&built), &other_pair, false);
    error_has_classification!(&source, &pair, false);
    error_is_system!(&source, true);
}
```

## Per-entry documentation and small examples

Every public macro needs its own plain-English rustdoc at implementation time.
State what it checks, when to use it, its supported profile and exact argument/
comma shape, whether it takes a Result or a borrowed value, return value, move/
borrow and evaluation behavior, bounds and mismatch/compile-failure behavior.
Explain what a pass establishes and what needs another named helper. Link to
that helper rather than implying complete Error equality from an outer or message
check. Retained names document their real shorter equivalent or legacy migration;
selectors document the selected value/borrow they return.

The entry map below assigns all 21 names an example and a specific documentation
obligation. Each example imports and invokes its actual public macro name. The
four old/short pairs have separate complete bodies with the same SDK fixtures and
expectations, making both callable names visible. All have public root routes
through both `test_framework_oss::NAME` and `test_framework::NAME`; source rustdoc
and receiving guidance must use the actual route available to their reader.

| Entry | What its own docs must make clear | Small example below |
| --- | --- | --- |
| `kernel_error_eq!` | Four-argument Err/outer-only contract; preferred shorter equivalent is error_outer_eq, not actual error_eq. | [Exact outer fields](#exact-outer-fields); kernel_error_eq body. |
| `error_outer_eq!` | Same old shapes, bounds, diagnostics and evaluation; no Classification absence claim. | [Exact outer fields](#exact-outer-fields); error_outer_eq body. |
| `kernel_error_has_message!` | Three operands only; message must be nonempty, including whitespace. Remove the stale expected_message argument documentation only when source editing is authorized. | [Nonempty message](#nonempty-message); kernel_error_has_message body. |
| `error_has_message!` | Same nonempty outer contract; use an exact/full matcher when exact text is promised. | [Nonempty message](#nonempty-message); error_has_message body. |
| `kernel_error_starts_with!` | Prefix plus Kind/Audience; empty prefix is inherited, and there is no trailing-comma arm. | [Message prefix](#message-prefix); kernel_error_starts_with body. |
| `error_starts_with!` | Same prefix semantics; optional Classification is a separate assertion. | [Message prefix](#message-prefix); error_starts_with body. |
| `kernel_error_contains!` | Substring plus Kind/Audience; no exact-text or nonempty guarantee from an empty needle. | [Message substring](#message-substring); kernel_error_contains body. |
| `error_contains!` | Same substring contract, original comma/bounds/evaluation rules. | [Message substring](#message-substring); error_contains body. |
| `kernel_error_has_no_provenance!` | Legacy 0.4 only; no outer check, no replacement by a false current Classification predicate. | [Legacy provenance absence](#legacy-provenance-absence). |
| `kernel_error_provenance_eq!` | Legacy typed current and optional origin descriptors, including schema/history; no current-pair alias. | [Legacy provenance equality](#legacy-provenance-equality). |
| `error_matches!` | Complete independent fields/getters and optional pair; it does not claim actual Error Eq. | [Complete Error fields](#complete-error-fields). |
| `classification_matches!` | Direct typed namespace/code oracle, not aggregate Eq or another definition retrieval. | [Direct Classification fields](#direct-classification-fields). |
| `error_classification_matches!` | Only exact optional state, independent of outer message; None differs from a negative probe. | [Optional Classification state](#optional-classification-state). |
| `error_eq!` | Two Error borrows; actual == plus independent complete state, not an independent constructor oracle by itself. | [Actual Error equality](#actual-error-equality). |
| `error_ne!` | Actual != plus full state difference, including pair-only difference; not negated field equality alone. | [Actual Error inequality](#actual-error-inequality). |
| `classification_eq!` | Actual pair == plus independent typed components; use classification_matches for construction expectations. | [Actual Classification equality](#actual-classification-equality). |
| `error_is_user!` | Compare the actual is_user result with B, including an expected false; it returns unit. | [User predicate](#user-predicate). |
| `error_is_system!` | Compare actual is_system with B; do not replace the method by checking a field. | [System predicate](#system-predicate). |
| `error_has_classification!` | Actual method plus independent pair relation; false does not prove None. | [Classification predicate](#classification-predicate). |
| `is_ok!` | Generic Result selector, return/move/borrow behavior and Err Debug bound; no automatic Error assertion. | [Ok selector](#ok-selector). |
| `is_error!` | Generic Err selector; no unrelated Ok-payload Debug bound; use a matcher to check the selected Error. | [Err selector](#err-selector). |

The exact programs below remain design fragments without execution credit here.
The named macros exist in the locally verified candidates. They include a normal call followed by a
deliberately failing call; running that program would panic at the latter call.
The explanation names its expected category and the differing facts, not exact
platform panic-hook/backtrace bytes. A macro argument/type/feature error is a
compiler failure, not a catchable assertion panic.

Each program needs the stated real SDK profile and assertions enabled. Current
source Rustdoc uses the selected 0.8 dev alias or an isolated consumer binding;
it must not silently resolve against the retained 0.4 dev name. Legacy examples
retain the genuine 0.4 profile. Actual source/usage-guide example runners bind
their displayed SDK name to that stated profile. Their observed outcomes do not
supply execution credit to these separate exact design fragments.

Bodies show TF-O's public route. TF-P's corresponding example uses the same
macro name through its own actual named import, for example
`use test_framework::error_matches;`, then invokes `error_matches!` as shown.
It has no direct TF-O manifest edge. The Framework path change does not change
the SDK profile or behavior.

### Exact outer fields

Profile: Kernel OSS 0.4. Use this when the contract promises exact Kind, Audience and message on Err. A pass says nothing about provenance or Classification. The final call expects InvalidInput but observes GatewayError, so it reports the inherited Kind mismatch.

`kernel_error_eq!` retains the old public name:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_eq;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, "Read failed."));
    kernel_error_eq!(&result, Kind::GatewayError, Audience::System, "Read failed.");
    kernel_error_eq!(&result, Kind::InvalidInput, Audience::System, "Read failed.");
}
```

`error_outer_eq!` is its exact shorter equivalent:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_outer_eq;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, "Read failed."));
    error_outer_eq!(&result, Kind::GatewayError, Audience::System, "Read failed.");
    error_outer_eq!(&result, Kind::InvalidInput, Audience::System, "Read failed.");
}
```

### Nonempty message

Profile: Kernel OSS 0.4. Use this when only a populated message is promised. Whitespace is nonempty. The second Error has an empty message, so the last call reports the inherited empty-message diagnostic. There is no expected-message operand.

`kernel_error_has_message!` retains the old public name:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_has_message;

fn main() {
    let present: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, " "));
    kernel_error_has_message!(&present, Kind::GatewayError, Audience::System);
    let empty: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, ""));
    kernel_error_has_message!(&empty, Kind::GatewayError, Audience::System);
}
```

`error_has_message!` is its exact shorter equivalent:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_has_message;

fn main() {
    let present: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, " "));
    error_has_message!(&present, Kind::GatewayError, Audience::System);
    let empty: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, ""));
    error_has_message!(&empty, Kind::GatewayError, Audience::System);
}
```

### Message prefix

Profile: Kernel OSS 0.4. Use this for an anchored prefix contract. Read is the actual prefix; Write is not, so the last call reports the inherited message-prefix mismatch. Do not add a trailing comma to this inherited four-operand shape.

`kernel_error_starts_with!` retains the old public name:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_starts_with;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."));
    kernel_error_starts_with!(&result, Kind::GatewayError, Audience::System, "Read");
    kernel_error_starts_with!(&result, Kind::GatewayError, Audience::System, "Write");
}
```

`error_starts_with!` is its exact shorter equivalent:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_starts_with;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."));
    error_starts_with!(&result, Kind::GatewayError, Audience::System, "Read");
    error_starts_with!(&result, Kind::GatewayError, Audience::System, "Write");
}
```

### Message substring

Profile: Kernel OSS 0.4. Use this when a phrase may occur anywhere in the message. record 42 is present; record 99 is absent. The final call reports the inherited substring mismatch, while making no claim about exact full text.

`kernel_error_contains!` retains the old public name:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::kernel_error_contains;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."));
    kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "record 42");
    kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "record 99");
}
```

`error_contains!` is its exact shorter equivalent:

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_contains;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."));
    error_contains!(&result, Kind::GatewayError, Audience::System, "record 42");
    error_contains!(&result, Kind::GatewayError, Audience::System, "record 99");
}
```

### Legacy provenance absence

Profile: Kernel OSS 0.4. Use only with the legacy SDK. The first Error has no legacy provenance; the attached Error has provenance. The final call reports that provenance was present when absence was expected. Neither call checks outer fields.

```rust,ignore
use kernel_oss::error::{
    Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
    ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
};
use test_framework_oss::kernel_error_has_no_provenance;

fn main() {
    let source = Error::for_system(Kind::GatewayError, "Read failed.");
    let absent: Result<(), Error> = Err(source.clone());
    kernel_error_has_no_provenance!(&absent);
    let pair = ErrorProvenanceDescriptor::new(
        ErrorProvenanceNamespace::try_new("example.framework")
            .expect("fixed legacy namespace is valid"),
        ErrorProvenanceSchemaVersion::try_new(1).expect("version one is valid"),
        ErrorProvenanceCode::try_new("read_failed").expect("fixed code is valid"),
    );
    let present: Result<(), Error> = Err(source.try_with_attached_provenance(pair)
        .expect("source has no legacy provenance"));
    kernel_error_has_no_provenance!(&present);
}
```

### Legacy provenance equality

Profile: Kernel OSS 0.4. Use only with complete legacy descriptors. The first call expects the actual attached current descriptor and no origin. The final call deliberately expects an origin that is absent, so it reports the fixed origin-descriptor mismatch. This is not a current Classification example.

```rust,ignore
use kernel_oss::error::{
    Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
    ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
};
use test_framework_oss::kernel_error_provenance_eq;

fn main() {
    let current = ErrorProvenanceDescriptor::new(
        ErrorProvenanceNamespace::try_new("example.framework")
            .expect("fixed legacy namespace is valid"),
        ErrorProvenanceSchemaVersion::try_new(1).expect("version one is valid"),
        ErrorProvenanceCode::try_new("read_failed").expect("fixed code is valid"),
    );
    let result: Result<(), Error> = Err(
        Error::for_system(Kind::GatewayError, "Read failed.")
            .try_with_attached_provenance(current.clone())
            .expect("source has no legacy provenance"),
    );
    kernel_error_provenance_eq!(&result, &current, None);
    kernel_error_provenance_eq!(&result, &current, Some(&current));
}
```

### Complete Error fields

Profile: Kernel OSS 0.8. Use this for independently promised complete state. The first call checks a valid empty message and absent Classification. The last expects unavailable instead of the observed InvalidInput and reports the kind-field mismatch. Use error_eq separately when the actual Eq operator is the claim.

```rust,ignore
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::error_matches;

fn main() {
    let error = Error::for_user(Kind::InvalidInput, "");
    error_matches!(&error, kind: Kind::InvalidInput, audience: Audience::User,
        message: "", classification: None);
    error_matches!(&error, kind: Kind::Unavailable, audience: Audience::User,
        message: "", classification: None);
}
```

### Direct Classification fields

Profile: Kernel OSS 0.8. Use this for a direct constructor or definition-return pair. The normal expectations come from the independent typed inputs. The last call expects another code and reports classification-code mismatch; no Error or aggregate Class Eq is involved.

```rust,ignore
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use test_framework_oss::classification_matches;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed current namespace is valid");
    let code = OriginCode::try_new("read_failed").expect("fixed code is valid");
    let actual = Classification::new(namespace.clone(), code.clone());
    classification_matches!(&actual, namespace: &namespace, code: &code);
    let other = OriginCode::try_new("other_failed").expect("other fixed code is valid");
    classification_matches!(&actual, namespace: &namespace, code: &other);
}
```

### Optional Classification state

Profile: Kernel OSS 0.8. Use this when the outer message is deliberately outside this assertion. The first call proves None. The second expects Some(pair) on the same unclassified Error and reports classification-presence mismatch. A negative has_classification probe would not prove the first assertion.

```rust,ignore
use kernel_oss::error::{Classification, Error, Kind, Origin, OriginCode, OriginNamespace};
use test_framework_oss::error_classification_matches;

fn main() {
    let error = Error::for_system(Kind::Unavailable, "Variable detail 42");
    error_classification_matches!(&error, None);
    let pair = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("fixed current namespace is valid"),
        OriginCode::try_new("read_failed").expect("fixed code is valid"),
    );
    error_classification_matches!(&error, Some(&pair));
}
```

### Actual Error equality

Profile: Kernel OSS 0.8. Use this to test the real Error == relation as well as complete observed state. The first two Errors have equal specified state. The final operand has a different message, so the last call reports an error-eq relation mismatch identifying that difference. Constructor correctness still needs independent field expectations.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_eq;

fn main() {
    let left = Error::for_system(Kind::Unavailable, "Read failed.");
    let equal = Error::for_system(Kind::Unavailable, "Read failed.");
    error_eq!(&left, &equal);
    let different = Error::for_system(Kind::Unavailable, "Write failed.");
    error_eq!(&left, &different);
}
```

### Actual Error inequality

Profile: Kernel OSS 0.8. Use this to test the real Error != relation and a complete state difference. Different messages pass. Equal state fails with the error-ne relation mismatch; the expected true relation was observed false.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_ne;

fn main() {
    let left = Error::for_system(Kind::Unavailable, "Read failed.");
    let different = Error::for_system(Kind::Unavailable, "Write failed.");
    error_ne!(&left, &different);
    let equal = Error::for_system(Kind::Unavailable, "Read failed.");
    error_ne!(&left, &equal);
}
```

### Actual Classification equality

Profile: Kernel OSS 0.8. Use this for the real Class == claim, with separate typed component observations. A clone of the established pair passes. A different code fails with classification-eq relation mismatch. The direct-field matcher is the constructor oracle.

```rust,ignore
use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use test_framework_oss::classification_eq;

fn main() {
    let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed current namespace is valid");
    let pair = Classification::new(namespace.clone(),
        OriginCode::try_new("read_failed").expect("fixed code is valid"));
    let equal = pair.clone();
    classification_eq!(&pair, &equal);
    let different = Classification::new(namespace,
        OriginCode::try_new("other_failed").expect("other fixed code is valid"));
    classification_eq!(&pair, &different);
}
```

### User predicate

Profile: Kernel OSS 0.8. Use this when the real is_user answer is under test. The User Error returns true. Expecting false on it fails with is_user predicate mismatch; matching the audience field alone would not exercise the method.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_is_user;

fn main() {
    let error = Error::for_user(Kind::InvalidInput, "Bad input.");
    error_is_user!(&error, true);
    error_is_user!(&error, false);
}
```

### System predicate

Profile: Kernel OSS 0.8. Use this when the real is_system answer is under test. The System Error returns true; the final false expectation reports is_system predicate mismatch. A separate complete matcher establishes full occurrence state.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::error_is_system;

fn main() {
    let error = Error::for_system(Kind::Unavailable, "Read failed.");
    error_is_system!(&error, true);
    error_is_system!(&error, false);
}
```

### Classification predicate

Profile: Kernel OSS 0.8. Use this for the actual has_classification method and probe relation. The Error has the established pair, so true passes and false fails with has_classification predicate mismatch. False for another probe would not prove absence.

```rust,ignore
use kernel_oss::error::{Classification, Error, Kind, Origin, OriginCode, OriginNamespace};
use test_framework_oss::error_has_classification;

fn main() {
    let pair = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("fixed current namespace is valid"),
        OriginCode::try_new("read_failed").expect("fixed code is valid"),
    );
    let error = Error::for_system(Kind::Unavailable, "Read failed.")
        .try_with_attached_classification(pair.clone())
        .expect("unclassified fixture accepts the pair");
    error_has_classification!(&error, &pair, true);
    error_has_classification!(&error, &pair, false);
}
```

### Ok selector

Profile: Kernel OSS 0.8. Use this to select a real Ok value, not to assert Error state. Borrowing result returns &u8 and leaves it available. The final Err input reports the existing Ok-expected diagnostic and formats the Error payload.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::is_ok;

fn main() {
    let result: Result<u8, Error> = Ok(7);
    let selected: &u8 = is_ok!(&result);
    assert_eq!(*selected, 7);
    let wrong: Result<u8, Error> =
        Err(Error::for_system(Kind::Unavailable, "Read failed."));
    is_ok!(&wrong);
}
```

### Err selector

Profile: Kernel OSS 0.8. Use this to select the real Err value. The type annotation shows the borrowed Error return and the original Result remains available. The final Ok input reports the existing Error-expected diagnostic without formatting its success payload. A matcher is needed to assert the selected Error's fields.

```rust,ignore
use kernel_oss::error::{Error, Kind};
use test_framework_oss::is_error;

fn main() {
    let result: Result<(), Error> =
        Err(Error::for_system(Kind::Unavailable, "Read failed."));
    let selected: &Error = is_error!(&result);
    let _borrow_is_still_usable: &Error = selected;
    let _original_is_still_usable = &result;
    let wrong: Result<(), Error> = Ok(());
    is_error!(&wrong);
}
```

## Verification obligations

Verify each purpose through its real public Framework route and actual SDK
profile. Preserve independent complete fields/public getters, direct typed pair
outputs, optional held state independently of outer message, actual Error Eq/Ne
and Class Eq, actual predicates, original borrowed
Err/Ok(Error) and wrong branches, exact empty/whitespace/Unicode messages,
supplied-expression counts/order/panic cutoff and retained inputs after normal or
caught failed calls. Verify non-Debug/non-Clone ordinary success payloads, bare
None, renamed dependencies, qualified access, caller-name hygiene and unit/value
return contracts at their actual owning entries. Actual operator invocation and
independent-oracle separation also need direct source inspection; expression
counters alone cannot prove them. No fabricated broken SDK/private state is
required to execute an unavailable inconsistency path.

Individually verify the four selected old-name/short-name pairs against their old
shapes, matching accepted/rejected outcomes, bounds, expected-expression behavior
and runtime diagnostics. Cover known legacy cases with real 0.4; cover common
outer access on 0.8 only as its bounded claim. Do not replace that evidence with
new complete-state passes or claim that a rename hardens old behavior. Preserve
the two legacy provenance contracts without requiring new aliases. Verify
partial-message plus None/Some composition, changed namespace/code and the
counterexample that false has_classification for one probe does not establish
None. Optional-state matching must not introduce an outer-field/message assertion.

Under the selected 0.3.0 six-name warning policy, public TF-O and TF-P-only consumers must show
actual old-name warnings under warn(deprecated), intended failure under a deny
policy, clean replacement positives, and continued runtime compatibility under
the explicitly chosen lint allowance. Include real imports, qualified/renamed
invocations and re-export routes; no direct TF-O manifest dependency may mask a
TF-P re-export claim. Record actual warning categories/subjects and code behavior,
not platform-perfect compiler output. These controls have actual local author
results through both packages; this document states their obligations, not a
formal independent passing disposition.

Verify default/explicit assertions, isolated no-default presence/absence,
filesystem-only and all-feature composition with independent workspaces/locks,
actual feature graphs and successful matching positive setup before negative
controls. Missing source/cache/toolchain is not the intended absence failure.
Preserve existing legacy entrypoints; avoid blanket no-default all-target testing
of unconditional imports or an empty gated-test pass. Keep both SDK profiles
dev-only in the Framework crates; isolated test-only binary consumers retain
their separately governed normal SDK dependencies.
These are semantic obligations, not source-test names, a quota, executed results
or a new formal annotation scheme.

## Remaining decisions and evidence

Family names/purposes, four exact mappings, the 0.3.0 versions, six old-name
warnings since 0.3.0 and narrow intentional legacy handling are selected. The
candidates implement them and have author source/example/feature/graph results.
Independent source review has follow-up findings; the mandatory provider
all-features strict lint retains its 12 filesystem diagnostics without a waiver.
Corrected source/test/example inputs need their affected independent review.
Component acceptance, final immutable availability and publication remain separate;
this design document grants none of them.
