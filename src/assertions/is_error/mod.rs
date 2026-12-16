/// Selects the actual Err payload of a generic Result and returns that value or its borrow; panics on Ok.
///
/// Use is_error! when the Result branch and selected payload matter. Store the operation once and select its original result. This is a generic selector, not an Error-state assertion; the payload need not be Kernel Error.
///
/// It does not return unit as an assertion contract, validate Error fields/Classification, invoke an Error operator/predicate or inspect an inner Result. A selected payload may itself be Result; that is returned unchanged, not selected again.
///
/// Availability: Present in provider 0.3.0 and the earlier TF-O 0.2.5 / TF-P 0.2.2 exports. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: These programs use ordinary standard-library Result values and require no Kernel SDK. An Error payload is optional; selecting it never creates a Kernel conversion or full-state check.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::is_error.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: is_error!(RS). The actual one-operand macro has no trailing-comma arm.
/// * RS — required Result<T, E> expression. Owned input may move E; &result returns &E. Neither branch payload is formatted: no unrelated Ok-type T Debug/Clone or Err-type E Debug bound is introduced. T and E are type parameters, not additional macro operands.
///
/// # Returns
///
/// Returns E for an owned Result<T,E>, or &E for a borrowed Result. It is not a new Result or unit unless E itself is that payload type.
///
/// # Panics
///
/// The actual fixed message is 'An error was expected, although one was not returned.'. It intentionally does not display the Ok payload; no new-prefix or field diagnostic is promised.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// RS is evaluated exactly once. Only the matched branch is executed. There are no expected-field operands or new full-state capture/diagnostic guarantees. Owned input can move; borrowing preserves the original on success or a caught wrong-branch panic under unwinding. Caller-expression effects are not rolled back, an abort cannot be caught, and a catch_unwind harness has its own constraints.
///
/// # Examples
///
/// The first Err String is selected by reference and scalar text/count assertions establish the returned payload independently. The original Result remains accessible. The second selection returns an owned String, demonstrating an intentional move; the owned Result is not reused.
///
/// ```rust
/// use test_framework_oss::is_error;
///
/// struct Receipt; // Deliberately no Debug or Clone.
///
/// fn main() {
///     let result: Result<Receipt, String> = Err(String::from("not ready"));
///     let selected: &String = is_error!(&result);
///     assert_eq!(selected.as_str(), "not ready");
///     let _: &Result<Receipt, String> = &result;
///
///     let owned: Result<Receipt, String> = Err(String::from("retry later"));
///     let value: String = is_error!(owned);
///     assert_eq!(value.as_str(), "retry later");
/// }
/// ```
///
/// Deliberate failure: Expected Err, observed Ok Receipt. The macro panics with its inherited wrong-branch message without formatting the success payload. Inspect the operation's promised outcome; do not reverse/discard it or change the expectation merely for a pass.
///
/// ```rust,should_panic
/// use test_framework_oss::is_error;
///
/// struct Receipt; // The wrong Ok payload is not Debug-formatted.
///
/// fn main() {
///     let wrong: Result<Receipt, &str> = Ok(Receipt);
///     is_error!(&wrong);
/// }
/// ```
///
/// Related contract: Keep this already-short generic name and its value/borrow contract. No selector rename or deprecation was selected. For real Err Error or genuine Ok(Error), compose the corresponding borrowed selector with an explicit shared Error assertion; do not assume state from branch selection.
/// See the full `is_error!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [is_error!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/is_error.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! is_error {
    ($result:expr) => {
        match $result {
            Ok(_val) => panic!("An error was expected, although one was not returned."),
            Err(e) => e,
        }
    };
}

#[cfg(test)]
mod tests;
