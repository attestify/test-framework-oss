# Writing and reviewing macro usage pages

A useful macro page lets a reader choose the right assertion, supply valid
inputs, understand a pass or failure and preserve the observations the test
actually needs. Review those meanings against the
[technical API specification](../kernel-error-assertions.md), the applicable
SDK profile and source available at the page's stage.

An independent expected outcome, sometimes called an oracle, comes from the
contract or independently established fixture inputs. Reading the observed
value back into its own expectation does not establish that outcome.

The corrected [error_matches! page](macros/error_matches.md) is the selected golden
reference for documentation quality. It demonstrates depth and precision for a
full Error matcher. It is
neither the behavior template for every macro nor proof that its examples run.
Reviewers should report any contradiction or missing required meaning in it.

The documentation principles below apply the agreed macro-page requirements and
the cited [Rust13 documentation rules](https://github.com/attestify/attestify-engineering-standards/blob/cc70e78c84b3419d525e37f57ddbfe76c3a1fbe9/7-specifications/rust/13-rust-documentation.md)
and [Rust06 testing rules](https://github.com/attestify/attestify-engineering-standards/blob/cc70e78c84b3419d525e37f57ddbfe76c3a1fbe9/7-specifications/rust/06-testing.md)
where behavior makes them applicable. This guide selects no new Standards
baseline, annotation form, test quota or release gate.

## Start with the controlling contract

Identify the exact public name and its SDK/profile and availability. Read its
contract instead of copying the golden page's signatures, unit return or
evaluation rules. For implemented behavior, inspect the actual owning source.
For a designed but unimplemented macro, describe the specified behavior as
planned and leave implementation/example evidence explicitly unverified.

If a usage page reveals a necessary semantic change, identify the discrepancy
and return it to the API owner. Do not silently invent the change in prose,
remove an inconvenient guarantee or rewrite the specification to match a sample.
An existing clean review does not certify subsequently authored documentation.

Re-exported Rustdoc and custom target directories do not share the provider
repository root. For this provider source, each full-guide hyperlink is built
from the provider's actual Cargo manifest directory and its own guide path.
Verify the rendered link, including spaces/encoding, in both provider and
receiving output trees. This supplies a usable local link without copying guides
or inventing a hosted URL. Hosted or relocated HTML needs a separately verified
destination before a release can claim it works there.

## Reusable page structure

Use these subjects in an order that helps the reader. Equivalent organization
is acceptable when every applicable subject remains explicit.

1. Name the macro and state exactly what it checks, with when-to-use guidance.
2. State availability, SDK profile, features, real Framework imports and the
   example's dependency/binding assumptions.
3. Give exact invocation shape and operand roles/types, required values, comma
   rules, defaults if any, return and ownership.
4. Explain what passing establishes and which specifically named alternative
   checks a different claim.
5. Show complete realistic normal use and explain the observations retained.
6. Show meaningful failure, the expected/observed difference, its actual
   diagnostic subject and the next contract or operation to investigate.
7. Cover material boundaries, unsupported grammar/types and failure precedence.
8. Explain borrowing, evaluation, bounds, caller effects and panic limits.
9. Give profile-accurate compatibility/migration and existing related links.

Use actual public macro names in titles, imports and invocations. Each old/short
pair must expose both names clearly. Keep SDK crate aliases when they distinguish
real versions; keep separately planned renamed-import hygiene controls.
Every example supplies its own imports and fixture construction. Shared setup
may be explicitly linked when it really exists and is sufficient to use the
example; no hidden fixture or unnamed assertion wrapper may carry its meaning.
Do not add an installation command or version for an unavailable implementation.

## Review matrix

Inspect content and examples, not just headings or check boxes. The expected
content below is observable document meaning. It is not a demand that every
designed example has already compiled.

| Criterion | Inspect and expected content | Material wrong/missing content | Conditional applicability |
| --- | --- | --- | --- |
| Target and purpose | Correct public name, one clear claim, intended reader and useful use case. | A vague equality claim hides outer-only matching or state is confused with an operator. | All pages; scope the actual macro. |
| Availability and evidence | Distinguish released source, designed behavior, unexecuted examples and an actual implementing release if one exists. | A nonexistent macro/version/install command or ignored example is advertised as available or checked. | All pages; distinguish the actual local candidate checks from published availability and independent source acceptance. |
| Profile and imports | Actual SDK identity/binding, assertions requirement, TF-O root and TF-P root route, complete public imports. | A 0.8 sample resolves silently to the retained 0.4 dev binding; a direct TF-O edge masks a TF-P-only claim. | Both Framework routes; SDK-free generic selector examples may use ordinary Result types. |
| Shape and operands | Exact labels/order/arity/comma rules and each value's type, role and constraints. Distinguish optional state from an omitted argument. | Missing classification label, raw strings instead of typed pairs, invented overload or universal trailing comma. | Describe the macro's own grammar; do not transfer the new-entry grammar to legacy entries. |
| Passing claim and oracle | Explain the independent expected facts and what the pass proves; name remaining operator/predicate/state claims separately. | Same-constructor aggregate Error or aggregate Class Eq is its own only oracle; a negative probe is called absence. | Full state, direct state, relations and predicates have different required observations. |
| Return and Result branch | Explicit unit or selected value/borrow; real Err/Ok(Error) selection where needed, preserving original Results. | A selector is documented as unit, a matcher automatically unwraps Result, or a synthetic Err replaces a genuine Ok(Error). | Selectors return values/borrows; new assertions return unit. |
| Normal example | Complete realistic public setup, independently known expectations and explained normal result. Use .expect(...) only for independently valid fixed setup; its message explains why the input is valid. | Hidden setup, an unwrap/expect that hides failure of the operation under verification, invented SDK method or repeated operation. | Relevant direct/Err/Ok contexts; no fixed number of programs is required. |
| Meaningful failure | A complete or fully linked failing case identifies expected/observed facts, first relevant category and useful investigation. | A failure is unexplained, setup fails first, or the advice is simply to change expectations until it passes. | Assertion mismatch, selector wrong branch and compiler rejection are distinct channels. |
| Boundaries | Relevant independent fields, None/Some directions, namespace/code, text boundaries, wrong branches and comma/type limits. | Missing necessary contrast, whitespace/prefix/substring treated as exactness, or omitted invalid grammar called a runtime panic. | Only observations actually checked by this macro; no unrelated outer fields on a pair/state-only matcher. |
| Diagnostics | Actual stable label/prefix at this stage, relevant values and caller-location scope; illustrative excerpts labeled honestly. | Captured output claimed without a run, invented platform bytes or new-prefix promise on an old helper. | Retained helper/selector diagnostics stay their own contracts. |
| Evaluation and caller effects | Reached-expression counts/order, comparison/formatting behavior, early-panic cutoff and effects not rolled back. | New once-only capture is promised on an old exact equivalent with repeated expectations. | Nine new entries have the new policy; old entries/selectors retain their exact inherited rules. |
| Borrowing and bounds | Owned/moved versus borrowed input, retained bindings, relevant Debug/Clone constraints and unwind/abort limits. | Unrelated Ok Debug/Clone required for a new borrowed matcher, or old bounds silently erased. | An SDK fixture clone and a macro-imposed bound are different; catch_unwind has its own harness constraints. |
| Actual methods/operators | Clearly state which real SDK operator or method is invoked, with independent observations. | Full matching is advertised as exercising Eq; field comparison replaces a promised method or actual !=. | Only selected operator/predicate entries; no Class-ne entry is invented. |
| Compatibility/migration | Four exact mappings preserve old shape/bounds/evaluation/strings; two legacy helpers need a real semantic migration. | Provenance/schema/history is renamed into current one-pair Classification; guessed deprecation metadata/removal. | Relevant old/short/legacy pages; current matcher does not gain 0.4 compatibility. |
| Links and plain English | Existing useful targets, consistent terms, self-contained explanations and readable expected/observed consequences. | Broken links to uncreated pages, delivery-record backlinks or a competing normative contract. | Future paths may be plain text; syntax/typed roles may use necessary Rust terminology. |
| Source rustdoc | Faithful triple-slash draft/actual comment, applicable Arguments/Returns/Panics/examples and a usable full-guide link. | A unit panic assertion receives invented Result Errors, a Markdown draft is presented as shipped rustdoc, or a re-export shifts a guide hyperlink to a nonexistent receiving path. | Result-returning APIs require actual Errors conditions; this macro does not return Result. |
| Tests and example evidence | Distinguish planned macro unit oracles, SDK fixture meaning, external compile/feature controls, receiving evidence and checked examples. | Caught panic is used as compile-failure evidence; no-default empty gating or Markdown checks stand in for behavior. | Rust06 individual-test documentation applies when actual tests are authored; this page creates no test/source task. |
| Contradictions and scope | Cross-check signature, prose, programs, tables and links against the same controlling contract. | A sample subtly weakens a requirement or adds a new helper/trait/normal Kernel dependency. | All pages; necessary semantic corrections go to the actual API authority. |

Normal return, mismatch, boundary and preservation observations must be
decidable where applicable. Share explanations instead of repeating large
programs or inventing example/test counts. A boundary matrix may cover remaining
contrasts when a representative complete failure shows how to interpret them.

## Worked crosswalk of the golden page

Use these actual locations to inspect the selected model content. Each row
states an observable satisfaction condition and a concrete failure condition;
it is not an independent review verdict on this draft. Apply the corresponding
conditional limits in the matrix above and family map below.

| Criterion | Actual golden location and content to verify | Observable pass/failure condition |
| --- | --- | --- |
| Target and purpose | [Purpose and choice](macros/error_matches.md#purpose-and-choice), [terms](macros/error_matches.md#terms-and-independent-expectations) and opening summary identify independent complete state. | Pass if the reader can choose error_matches for promised fields and distinguish Kind, Audience and optional Classification; fail if the page implies actual Eq or automatic Result selection. |
| Availability and evidence | [Availability/setup](macros/error_matches.md#availability-and-example-setup) names provider 0.3.0, the actual upstream identity/availability boundary, earlier Framework inputs and actual 0.8 profile. | Pass if no implementing version/run is invented; fail if ignored bodies or existing 0.2.5/0.2.2 are called implementing evidence. |
| Profile and imports | [Setup](macros/error_matches.md#availability-and-example-setup) distinguishes the 0.4 dev binding and shows the real TF-P named import; each complete body supplies public imports. | Pass if actual 0.8 binding/features/runner remain explicit and the TF-P-only route has no masking provider edge; fail if an old SDK can silently supply the displayed types. |
| Shape and operands | [Invocation](macros/error_matches.md#invocation-and-operands) gives E/K/A/M/C, labels/order/types and one optional comma. | Pass if classification: None is a supplied state value; fail if the label/argument can be omitted or a raw string stands in for a pair. |
| Passing claim and oracle | [What a pass establishes](macros/error_matches.md#what-a-pass-establishes) plus [direct construction](macros/error_matches.md#direct-constructor-and-reusable-message) use independent literals and typed state. | Pass if both fields/getters and separate pair components are required; fail if actual.message() or a second same-SUT Error supplies the only expectation. |
| Return and branch | [Direct construction](macros/error_matches.md#direct-constructor-and-reusable-message), [Err](macros/error_matches.md#original-err-result) and [classified results](macros/error_matches.md#classified-builder-and-attachment-results) show unit and borrowed real branches. | Pass if let _: () and original stored Results fit the contract; fail if a selector is made unit or a genuine Ok(Error) is wrapped into synthetic Err. |
| Normal setup | [Classified results](macros/error_matches.md#classified-builder-and-attachment-results) explains the namespace/code grammar and fixture expects before actual builder/attachment Results. | Pass if expects have fixed-input reasons and the operations are selected through public helpers; fail if an operation under verification is discarded by unwrap/expect. |
| Meaningful failure | [Wrong message](macros/error_matches.md#wrong-exact-message) expects email and observes name; [absent pair](macros/error_matches.md#expected-pair-is-absent) expects Some and observes None. | Pass if correct outer facts lead to the stated first differing category and investigation; fail if setup fails earlier or advice merely changes expectations to pass. |
| Boundaries | [Boundary matrix](macros/error_matches.md#boundary-and-error-matrix) and [text program](macros/error_matches.md#exact-text-boundaries) distinguish both presence directions, namespace/code and exact text. | Pass if none are collapsed into aggregate Eq, substring or false-probe absence; fail if empty/whitespace is rejected or a required contrast disappears. |
| Diagnostics | [Diagnostic order](macros/error_matches.md#diagnostic-order-and-failure-channels) lists all nine categories; the message excerpt is explicitly illustrative. | Pass if message field precedes message accessor and pair checks, with useful facts/caller scope; fail if captured/platform-perfect output is claimed without evidence. |
| Evaluation and effects | [Borrowing/evaluation](macros/error_matches.md#borrowing-evaluation-and-bounds) states E/K/A/M/C once-only capture before comparisons and earlier-panic cutoff. | Pass if diagnostics cannot reevaluate and caller effects are not rolled back; fail if later operands run after an operand panic or old helpers acquire the new policy. |
| Borrowing and bounds | [Direct String reuse](macros/error_matches.md#direct-constructor-and-reusable-message), [retained results](macros/error_matches.md#classified-builder-and-attachment-results) and [bounds](macros/error_matches.md#borrowing-evaluation-and-bounds). | Pass if message/Results/pair remain usable and the SDK-input clone is distinguished from macro bounds; fail if unrelated Ok Debug/Clone or abort recovery is promised/required incorrectly. |
| Actual operators/methods | [Choice table](macros/error_matches.md#purpose-and-choice) names error_eq/ne, classification_eq and the actual predicate helpers. | Pass if full matching makes no actual Error/Class equality-operator or public-predicate claim; fail if a false probe is treated as None or another family inherits the golden's field grammar. |
| Compatibility/migration | [Compatibility](macros/error_matches.md#compatibility-and-related-guidance) distinguishes old outer, legacy descriptors and current matching. | Pass if old kernel_error_eq maps to error_outer_eq and no legacy schema/history alias or warning date is invented; fail if the new matcher is advertised as ordinary 0.4 support. |
| Links and clarity | [Related guidance](macros/error_matches.md#compatibility-and-related-guidance), complete programs and the entry/choice tables use existing targets and visible names. | Pass if a reader can find the exact contract and interpret each differing fact; fail if hidden wrappers, broken future-page links or a delivery backlink carry necessary meaning. |
| Source rustdoc | [Inline source Rustdoc](../../../src/assertions/error_matches/mod.rs) contains definition-attached Arguments/Returns/Panics and normal/failing bodies; the [generated page](../../../target/doc/test_framework_oss/macro.error_matches.html) is local output. | Pass if the real comments, actual profile and generated/usage links agree; fail if a temporary Markdown draft substitutes for source Rustdoc or local checks are advertised as a published release or acceptance. |
| Test/example evidence | [Setup](macros/error_matches.md#availability-and-example-setup), [failure channels](macros/error_matches.md#diagnostic-order-and-failure-channels) and the companion distinguish planned checks from actual execution. | Pass if later compiler/feature/example controls need actual setup; fail if a panic, Markdown check or author readback is offered as compilation or unit execution. Rust06 test docs remain a later actual-test duty. |
| Whole-page consistency | Compare invocation, all normal/failing bodies, diagnostic/boundary tables, borrowing and inline source Rustdoc with the same API anchors. | Pass only if the described call, outcome and limits agree across those locations; report an exact contradiction rather than accepting headings or the golden label as proof. |

## Apply the guide to the actual family

These are applicability instructions, not additional macro names or behaviors.
The specification's [individual old contracts](../kernel-error-assertions.md#existing-macros-assessed-individually)
and [selected family](../kernel-error-assertions.md#selected-purpose-specific-family)
control the exact entries.

| Family and actual names | Required emphasis | Golden subjects that must change or do not apply |
| --- | --- | --- |
| Full Error match: error_matches! | Independent Kind/Audience/exact message against public fields/getters, optional complete typed pair, real borrowed outcomes. | Golden directly applies; no actual Error/Class operator or predicate claim. |
| Direct pair: classification_matches! | Direct Classification and independent typed namespace/code; no second definition retrieval. | No Error, outer message, Error getters or artificial Result required. |
| Held state: error_classification_matches! | Error's exact None/Some/ns/code independently of outer text; false-probe counterexample. | No outer-field/message expectation or has_classification method claim. |
| Relations: error_eq!, error_ne!, classification_eq! | The macro name selects the actual operator: error_eq and classification_eq use ==; error_ne uses !=. Compare its result with independent complete state/components and preserve both operands. | Each takes its two actual operands, not a bool/relation argument or field-expectation grammar. Constructor correctness still needs external expectations. No classification_ne is selected. |
| Predicates: error_is_user!, error_is_system!, error_has_classification! | Actual named method once, independent expected bool; has_classification also checks independent probe/state relation. | User/system are not full-field oracles. False has_classification can mean a different Some pair, not None. |
| Exact outer: kernel_error_eq!, error_outer_eq! | Err Result, Kind/Audience/exact message getters, optional trailing comma, old diagnostics and Ok Debug/evaluation limits. | No Classification/provenance check/absence promise, direct Error or automatic Ok(Error) support. |
| Nonempty: kernel_error_has_message!, error_has_message! | Err, Kind/Audience and nonempty message; whitespace can pass; three operands and no trailing-comma arm. | No expected-message argument or exact-text/pair claim; preserve old Debug/reevaluation behavior. |
| Prefix: kernel_error_starts_with!, error_starts_with! | Err, Kind/Audience and starts_with; empty needle boundary, inherited diagnostics/bounds/reevaluation. | No exact/nonempty/pair claim or trailing-comma arm; do not extend to direct/Ok(Error). |
| Substring: kernel_error_contains!, error_contains! | Err, Kind/Audience and contains; empty needle and absent phrase contrasts, inherited diagnostics/bounds/reevaluation. | No exact/nonempty/pair claim or trailing-comma arm. |
| Ok selector: is_ok! | Generic real Result; return selected owned Ok or borrow, one Result evaluation, wrong Err Debug formatting. | No unit/full Error claim; Err Debug is its own bound. An Error-specific example is optional. |
| Err selector: is_error! | Return actual Err value/borrow, one Result evaluation; wrong Ok unformatted with no unrelated Ok Debug bound. | No unit/full Error claim; no extra is_err synonym/deprecation. |
| Legacy absence: kernel_error_has_no_provenance! | Real 0.4 Err and provenance absence; fixed diagnostics, no Ok Debug or trailing-comma arm. | Current Classification absence is a different purpose; no new short legacy alias. |
| Legacy descriptors: kernel_error_provenance_eq! | Real 0.4 current/optional origin complete typed descriptors including schema/history; captured expectations after Err/presence, optional comma. | No 0.8 one-pair substitution or forced new-entry evaluation/prefix. Warning timing and semantic migration remain explicit. |

## Record an assessment with evidence

The current review request identifies the coordinator, the actual existing
result record and the owner who decides benchmark/page selection. The reviewer
records evidence, findings, limits and a recommendation in that result record.
The coordinator routes the recommendation to that owner through the existing
decision record.

For each applicable criterion, use the existing review activity's record and
identify the page/section, controlling rule, observed content and conclusion:

- **Satisfied:** the document answers the applicable question accurately;
  example/body/contract evidence supports that specific conclusion.
- **Unsatisfied:** a demonstrated contradiction, missing required meaning or
  materially unusable example exists. State the smallest sufficient correction.
- **Unverified:** necessary evidence for the claimed stage has not been
  established. Name it and its impact; do not convert a planned run into a pass.
- **N/A with reason:** the behavior does not trigger the criterion. For example,
  a generic selector has no Classification expectation, and a unit-return
  assertion has no Result Errors section. Missing required content is not N/A.

Keep three questions separate: is the document accurate at this stage, is its
implementation/test plan adequate, and has an example actually compiled/run?
For unimplemented macros, honest unexecuted examples are compatible with a
satisfied document-quality criterion; execution itself remains unverified.
Compiler-negative/feature/warning claims later need real working positive
setup and actual external controls. No new review file scheme is mandated.

Native Markdown and link checks establish formatting/navigation only. Author
feedback establishes its attributed scope, not an independent verdict or
acceptance. A future reviewer must inspect the actual page, examples, applicable
contract and source/evidence instead of certifying headings or copying the
golden page's result.
