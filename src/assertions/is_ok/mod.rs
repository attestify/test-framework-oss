/// Selects the actual Ok payload of a generic Result and returns that value or its borrow; panics on Err.
///
/// Use is_ok! when the Result branch and selected payload matter. Store the operation once and select its original result. This is a generic selector, not an Error-state assertion; the payload need not be Kernel Error.
///
/// It does not return unit as an assertion contract, validate Error fields/Classification, invoke an Error operator/predicate or inspect an inner Result. A selected payload may itself be Result; that is returned unchanged, not selected again.
///
/// Availability: Present in provider 0.3.0 and the earlier TF-O 0.2.5 / TF-P 0.2.2 exports. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: These programs use ordinary standard-library Result values and require no Kernel SDK. An Error payload is optional; selecting it never creates a Kernel conversion or full-state check.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::is_ok.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: is_ok!(RS). The actual one-operand macro has no trailing-comma arm.
/// * RS — required Result<T, E> expression. Owned input may move T; &result returns &T. The unselected Err type E must be Debug even for an Ok fixture because that failure arm is compiled. T needs no unrelated Debug or Clone; E is a type parameter, not another macro operand.
///
/// # Returns
///
/// Returns T for an owned Result<T,E>, or &T for a borrowed Result. It is not Result wrapping or unit unless T itself is that type.
///
/// # Panics
///
/// The actual prefix is 'An Ok was expected, although an Error was returned:' followed by Debug formatting of the actual E. It does not acquire kernel error assertion labels. Rust hook/backtrace/location bytes are not a new stable format here.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// RS is evaluated exactly once. Only the matched branch is executed. There are no expected-field operands or new full-state capture/diagnostic guarantees. Owned input can move; borrowing preserves the original on success or a caught wrong-branch panic under unwinding. Caller-expression effects are not rolled back, an abort cannot be caught, and a catch_unwind harness has its own constraints.
///
/// # Examples
///
/// The first Ok Receipt is selected by reference and scalar text/count assertions establish the returned payload independently. The original Result remains accessible. The second selection returns an owned String, demonstrating an intentional move; the owned Result is not reused.
///
/// ```rust
/// use test_framework_oss::is_ok;
///
/// struct Receipt { count: u8 } // Deliberately no Debug or Clone.
///
/// fn main() {
///     let result: Result<Receipt, &str> = Ok(Receipt { count: 7 });
///     let selected: &Receipt = is_ok!(&result);
///     assert_eq!(selected.count, 7);
///     let _: &Result<Receipt, &str> = &result;
///
///     let owned: Result<String, &str> = Ok(String::from("saved"));
///     let value: String = is_ok!(owned);
///     assert_eq!(value.as_str(), "saved");
/// }
/// ```
///
/// Deliberate failure: Expected Ok, observed Err with not ready. The macro panics with its inherited wrong-branch message and Debug-formatted Err payload. Inspect the operation's promised outcome; do not reverse/discard it or change the expectation merely for a pass.
///
/// ```rust,should_panic
/// use test_framework_oss::is_ok;
///
/// fn main() {
///     let wrong: Result<u8, &str> = Err("not ready");
///     is_ok!(&wrong);
/// }
/// ```
///
/// Related contract: Keep this already-short generic name and its value/borrow contract. No selector rename or deprecation was selected. For real Err Error or genuine Ok(Error), compose the corresponding borrowed selector with an explicit shared Error assertion; do not assume state from branch selection.
/// See the full `is_ok!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [is_ok!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/is_ok.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! is_ok {
    ($result:expr) => {
        match $result {
            Ok(val) => val,
            Err(e) => panic!(
                "An Ok was expected, although an Error was returned:\n\t{:?}",
                e
            ),
        }
    };
}

#[cfg(test)]
mod tests;
