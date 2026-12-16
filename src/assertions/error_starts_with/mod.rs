/// Asserts an original Err Error has the expected Kind/Audience and message().starts_with(S); returns ().
///
/// Use error_starts_with! when the promised outcome is message prefix on an Err Result. Kind is the broad failure category; Audience is User/System recipient. Supply independent expectations from the operation's contract. This helper checks the actual outer getters only, not public field/getter consistency or complete optional state.
///
/// Passing does not call actual Error ==/!=, check all Error fields/getters, compare a pair or prove provenance/Classification absence. It does not accept a direct Error or a builder's Ok(Error) as RS. Do not wrap a successful Error into synthetic Err or rerun an operation to fit this shape.
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK. The first four old outer/message contracts use accessors also present in 0.8, but that is a bounded source-inspected observation, not executed 0.8 compatibility or a Classification guarantee. These complete programs deliberately use the real 0.4 profile.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::error_starts_with.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: error_starts_with!(RS, K, A, S). No trailing-comma arm is accepted.
/// * RS — required original Result<T, Error> expression; use &result to preserve it. Its Err is the SDK Error and ordinary T must be Debug because the Ok arm formats it.
/// * K — required independent expected Kind value.
/// * A — required independent expected Audience value.
/// * S — expected anchored prefix, using &str in the supported example. It must satisfy the actual str::starts_with input and Debug-formatting requirements; this is not a new owned-String expectation contract.
///
/// # Returns
///
/// Returns () after Err selection and all stated outer conditions match. Returns no Error or Result.
///
/// # Panics
///
/// Wrong Ok preserves the actual 'An Error was expected, although one was not retured:' spelling and Debug-formatted payload. Kind mismatch precedes Audience mismatch, then 'The Error Message does not start with the expected phrase.'. Expected/actual values are inherited diagnostics, not the new-prefix contract. Inspect the actual invocation when locating failure; no whole panic-hook/backtrace byte sequence or stronger custom caller-location formatting is promised.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// RS is evaluated once. An owned Result can move; &result selects borrows and preserves it. On Err, Kind is checked before Audience, then the message condition. A failed Kind comparison may evaluate K again for its diagnostic; a failed Audience comparison may evaluate A again. Preceding successful expectations run once; later expectations are skipped. Unexpected Ok skips all expected-field expressions but its Debug-formatting arm means ordinary T must implement Debug even when this call observes Err. No Clone bound is introduced. Caller effects are not rolled back; borrowed bindings can be reused after normal return or a caught mismatch under unwinding, not after an abort. This is the inherited policy, not the new entries' all-operands capture rule. The expected prefix S is evaluated for starts_with and again for its mismatch diagnostic. An empty prefix passes even for empty actual text; that does not establish a nonempty or exact message.
///
/// # Examples
///
/// The actual message starts with Read. Its Kind/Audience and anchored prefix agree; suffix details remain outside this assertion. The visible try_read_record fixture is an ordinary failure producer, not a wrapper converting a tested Ok(Error).
///
/// ```rust
/// use kernel_oss::error::{Audience, Error, Kind};
/// use test_framework_oss::error_starts_with;
///
/// // A visible fixture operation returns its ordinary Err result.
/// fn try_read_record() -> Result<(), Error> {
///     Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."))
/// }
///
/// fn main() {
///     let result = try_read_record();
///     error_starts_with!(&result, Kind::GatewayError, Audience::System, "Read");
///     let _: &Result<(), Error> = &result;
/// }
/// ```
///
/// Deliberate failure: The actual message starts with Read, while the expected prefix is Write. With K/A matching, the message-prefix condition fails. The final macro call panics at the stated assertion; actual local checks confirmed this category. Investigate the independent promised contract and actual operation, rather than weakening expectations to obtain a pass.
///
/// ```rust,should_panic
/// use kernel_oss::error::{Audience, Error, Kind};
/// use test_framework_oss::error_starts_with;
///
/// // A visible fixture operation returns its ordinary Err result.
/// fn try_read_record() -> Result<(), Error> {
///     Err(Error::for_system(Kind::GatewayError, "Read record 42 failed."))
/// }
///
/// fn main() {
///     let result = try_read_record();
///     error_starts_with!(&result, Kind::GatewayError, Audience::System, "Write");
///     let _: &Result<(), Error> = &result;
/// }
/// ```
///
/// Related contract: error_starts_with! and kernel_error_starts_with! are the selected exact old/short pair. They preserve the same input shape, comma forms, runtime strings, moves/borrows, bounds and expression counts. The short name does not strengthen the old semantics. All six old kernel_error_* names are selected for compiler deprecation since 0.3.0. Narrow intentional legacy test/example scopes are allowed; unsuppressed public warn/deny controls remain required. New/canonical routes must not inherit those warnings. No removal date is selected.
/// See the full `error_starts_with!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [error_starts_with!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/error_starts_with.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! error_starts_with {
    ($result:expr, $expected_kind:expr, $expected_audience:expr, $expected_message:expr)=> {
        match $result {
            Ok(val) =>   panic!("An Error was expected, although one was not retured:\n\t{:?}", val),
            Err(e) => {
                assert_eq!(e.kind(), $expected_kind,  "{}", format!("Kind does not match.\n\tExpected:\t{:?}\n\tActual:\t{:?}\n", $expected_kind, e.kind()));
                assert_eq!(e.audience(), $expected_audience,  "{}", format!("Audience does not match.\n\tExpected:\t{:?}\n\tActual:\t{:?}\n ", $expected_audience, e.audience()));
                if !e.message().starts_with($expected_message) {
                    panic!("The Error Message does not start with the expected phrase.\n\tExpected:\t{:?}\n\tActual:\t{:?}\n", $expected_message, e.message());
                }
            }
        }
    };
}

#[cfg(test)]
mod tests;
