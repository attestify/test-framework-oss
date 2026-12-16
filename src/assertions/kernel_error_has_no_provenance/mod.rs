/// Asserts an original Err Error has no legacy 0.4 provenance; returns ().
///
/// Use this only when legacy provenance absence is independently promised. It checks Error::provenance(), not outer Kind/Audience/message. A separate kernel_error_eq assertion is needed when those outer fields also belong to the scenario.
///
/// It does not compare current/origin descriptors, check outer fields or establish 0.8 Classification absence. A false current has_classification probe is not an alias for this legacy contract.
///
/// Availability: Present in provider 0.3.0 and the earlier TF-O 0.2.5 / TF-P 0.2.2 exports. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::kernel_error_has_no_provenance.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: kernel_error_has_no_provenance!(RS). The one-operand macro has no trailing-comma arm.
/// * RS — required Result<T, legacy Error> expression expected to be Err. Borrow &result to retain it; the unformatted Ok arm imposes no T Debug bound.
///
/// # Returns
///
/// Returns () for Err with provenance() == None; returns no Error or descriptor.
///
/// # Panics
///
/// Wrong Ok first produces exactly 'kernel error provenance assertion expected Err(Error), received Ok.'. Err with present provenance produces exactly 'kernel error provenance assertion expected no provenance, but provenance was present.'. These fixed legacy diagnostics do not print descriptors/outer fields or acquire the new prefix. No platform-perfect hook/backtrace/location output is promised.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// RS is evaluated once. No expected descriptor expression exists. Passing an owned Result may move it; &result preserves it on success or caught mismatch under unwinding. No unrelated Ok Debug/Clone bound is added. Caller effects remain; no rollback or abort recovery is promised.
///
/// # Examples
///
/// The visible failure producer returns the original Err of a direct 0.4 constructor, whose provenance is absent. The success payload type is deliberately non-Debug/non-Clone. The macro returns unit and preserves the borrowed result.
///
/// ```rust
/// use kernel_oss::error::{Error, Kind};
/// # #[allow(deprecated)]
/// use test_framework_oss::kernel_error_has_no_provenance;
///
/// struct Receipt; // No Debug or Clone.
///
/// fn try_read_record() -> Result<Receipt, Error> {
///     Err(Error::for_system(Kind::GatewayError, "Read failed."))
/// }
///
/// # #[allow(deprecated)]
/// fn main() {
///     let result = try_read_record();
///     let _: () = kernel_error_has_no_provenance!(&result);
///     let _: &Result<Receipt, Error> = &result;
/// }
/// ```
///
/// Deliberate failure: The original operation's Err has present provenance from the fixed valid descriptor. Absence was expected, so the present-provenance assertion fails. Attachment is explicit fixture construction, not the operation under verification or an adapter reversing a tested Ok(Error). Inspect the contract and the original operation's provenance path.
///
/// ```rust,should_panic
/// use kernel_oss::error::{
///     Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
///     ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
/// };
/// # #[allow(deprecated)]
/// use test_framework_oss::kernel_error_has_no_provenance;
///
/// fn try_read_record(descriptor: ErrorProvenanceDescriptor) -> Result<(), Error> {
///     let failure = Error::for_system(Kind::GatewayError, "Read failed.")
///         .try_with_attached_provenance(descriptor)
///         .expect("direct constructor has no provenance, so attaching the valid descriptor is allowed");
///     Err(failure)
/// }
///
/// # #[allow(deprecated)]
/// fn main() {
///     let descriptor = ErrorProvenanceDescriptor::new(
///         ErrorProvenanceNamespace::try_new("example.framework")
///             .expect("two lowercase segments fit the legacy 3-128 byte namespace grammar"),
///         ErrorProvenanceSchemaVersion::try_new(1).expect("schema one is nonzero"),
///         ErrorProvenanceCode::try_new("read_failed")
///             .expect("read_failed is 1-64 lowercase ASCII code bytes"),
///     );
///     let result = try_read_record(descriptor);
///     kernel_error_has_no_provenance!(&result);
/// }
/// ```
///
/// Related contract: Retain this actual legacy name without a new short synonym. Moving to 0.8 is a semantic/type migration to error_classification_matches!(E,None) or the full matcher with independently expected fields. Deprecation since 0.3.0 applies to this old name even for valid 0.4 use; it does not distinguish SDK versions. Narrow intentional legacy test/example scopes are allowed, with unsuppressed public warn/deny controls; no removal date is selected.
/// See the full `kernel_error_has_no_provenance!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [kernel_error_has_no_provenance!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/kernel_error_has_no_provenance.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[deprecated(
    since = "0.3.0",
    note = "Legacy Kernel OSS 0.4 provenance assertion. Migrate explicitly to the selected 0.8 Classification state API; this is not a drop-in type or schema conversion."
)]
#[macro_export]
macro_rules! kernel_error_has_no_provenance {
    ($result:expr) => {
        match $result {
            Ok(_) => panic!(
                "kernel error provenance assertion expected Err(Error), received Ok."
            ),
            Err(error) => match error.provenance() {
                None => {},
                Some(_) => panic!(
                    "kernel error provenance assertion expected no provenance, but provenance was present."
                ),
            },
        }
    };
}

#[cfg(test)]
mod tests;
