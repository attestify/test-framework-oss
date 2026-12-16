/// Asserts an original Err Error has exact complete current and optional origin legacy 0.4 provenance descriptors; returns ().
///
/// Use it for independently known 0.4 descriptor state: each descriptor includes namespace, nonzero schema version and code; provenance has a current descriptor and zero or one origin. It uses public accessors and typed descriptor equality, without parsing Error messages or Debug text.
///
/// It does not check outer fields, invoke complete Error equality or model current 0.8 Classification. It is an Err-Result helper, not a direct Error/Ok(Error) matcher. Raw namespace/code strings cannot replace complete typed descriptors.
///
/// Availability: Present in provider 0.3.0 and the earlier TF-O 0.2.5 / TF-P 0.2.2 exports. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means real Kernel OSS 0.4.0, the retained Framework dev profile. Do not silently replace its Error/Kind or provenance types with the current 0.8 SDK.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::kernel_error_provenance_eq.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: kernel_error_provenance_eq!(RS, CURRENT, ORIGIN). One trailing comma is accepted.
/// * RS — original Result<T, legacy Error> expected Err with present provenance; &result preserves it.
/// * CURRENT — &ErrorProvenanceDescriptor for the expected complete current namespace/schema/code.
/// * ORIGIN — Option<&ErrorProvenanceDescriptor>; None is expected absence, Some(&descriptor) is complete expected origin. The argument is required.
///
/// # Returns
///
/// Returns () after Err/present provenance and both complete descriptor comparisons match.
///
/// # Panics
///
/// Order: wrong Ok -> 'kernel error provenance assertion expected Err(Error), received Ok.'; absent provenance -> 'kernel error provenance assertion expected provenance, but provenance was absent.'; wrong complete current -> 'kernel error provenance assertion current descriptor does not match.'; wrong optional origin -> 'kernel error provenance assertion origin descriptor does not match.'. Those are inherited fixed messages, not a new expected/observed renderer or kernel error assertion prefix. The example explains actual differing facts; whole hook/backtrace/location bytes are not promised.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// RS is evaluated once. CURRENT then ORIGIN are each captured once only after Err and present provenance are established; both captures occur before comparing current, even if current will mismatch. Wrong branch or absent provenance skips both. Owned Result can move, but &result and explicit descriptor borrows retain original bindings on normal or caught mismatch under unwinding. No unrelated Ok Debug or macro Clone bound; no caller-effect rollback or abort recovery.
///
/// # Examples
///
/// Fixed namespace/schema/code constructors use specific validity reasons. Attachment and one-step derivation establish fixtures inside an ordinary failure-producing operation. The first original Err has current/no-origin; the second has current/Some-origin. Clones satisfy SDK ownership of fixture descriptors while retaining independent expectations; the macro does not clone them.
///
/// ```rust
/// use kernel_oss::error::{
///     Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
///     ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
/// };
/// # #[allow(deprecated)]
/// use test_framework_oss::kernel_error_provenance_eq;
///
/// fn try_read_record(
///     current: ErrorProvenanceDescriptor,
///     origin: Option<ErrorProvenanceDescriptor>,
/// ) -> Result<(), Error> {
///     let source = Error::for_system(Kind::GatewayError, "Read failed.");
///     let failure = match origin {
///         None => source.try_with_attached_provenance(current)
///             .expect("direct Error has no provenance; the supplied descriptor is already valid"),
///         Some(origin) => source.try_with_attached_provenance(origin)
///             .expect("direct Error has no provenance; the supplied origin is already valid")
///             .try_with_derived_provenance(current)
///             .expect("attached Error has one current and no origin, so one derivation is allowed"),
///     };
///     Err(failure)
/// }
///
/// # #[allow(deprecated)]
/// fn main() {
///     let namespace = ErrorProvenanceNamespace::try_new("example.framework")
///         .expect("example.framework has two valid lowercase segments and fits 3-128 ASCII bytes");
///     let schema = ErrorProvenanceSchemaVersion::try_new(1)
///         .expect("schema one is nonzero");
///     let current = ErrorProvenanceDescriptor::new(
///         namespace.clone(), schema,
///         ErrorProvenanceCode::try_new("current_fault")
///             .expect("current_fault is 1-64 lowercase ASCII code bytes"),
///     );
///     let origin = ErrorProvenanceDescriptor::new(
///         namespace, schema,
///         ErrorProvenanceCode::try_new("origin_fault")
///             .expect("origin_fault is 1-64 lowercase ASCII code bytes"),
///     );
///     let attached_result = try_read_record(current.clone(), None);
///     kernel_error_provenance_eq!(&attached_result, &current, None);
///     let derived_result = try_read_record(current.clone(), Some(origin.clone()));
///     kernel_error_provenance_eq!(&derived_result, &current, Some(&origin),);
///     let _: (&Result<(), Error>, &Result<(), Error>) =
///         (&attached_result, &derived_result);
/// }
/// ```
///
/// Deliberate failure: Current descriptor matches, but Some(origin) was expected while the actual attached provenance has no origin. The fixed origin-descriptor mismatch is first. Check the independently promised derivation path; do not make expected origin None merely to suppress a real contract failure.
///
/// ```rust,should_panic
/// use kernel_oss::error::{
///     Error, ErrorProvenanceCode, ErrorProvenanceDescriptor,
///     ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
/// };
/// # #[allow(deprecated)]
/// use test_framework_oss::kernel_error_provenance_eq;
///
/// fn try_read_record(
///     current: ErrorProvenanceDescriptor,
///     origin: Option<ErrorProvenanceDescriptor>,
/// ) -> Result<(), Error> {
///     let source = Error::for_system(Kind::GatewayError, "Read failed.");
///     let failure = match origin {
///         None => source.try_with_attached_provenance(current)
///             .expect("direct Error has no provenance; the supplied descriptor is already valid"),
///         Some(origin) => source.try_with_attached_provenance(origin)
///             .expect("direct Error has no provenance; the supplied origin is already valid")
///             .try_with_derived_provenance(current)
///             .expect("attached Error has one current and no origin, so one derivation is allowed"),
///     };
///     Err(failure)
/// }
///
/// # #[allow(deprecated)]
/// fn main() {
///     let namespace = ErrorProvenanceNamespace::try_new("example.framework")
///         .expect("example.framework has two valid lowercase segments and fits 3-128 ASCII bytes");
///     let schema = ErrorProvenanceSchemaVersion::try_new(1)
///         .expect("schema one is nonzero");
///     let current = ErrorProvenanceDescriptor::new(
///         namespace.clone(), schema,
///         ErrorProvenanceCode::try_new("current_fault")
///             .expect("current_fault is 1-64 lowercase ASCII code bytes"),
///     );
///     let origin = ErrorProvenanceDescriptor::new(
///         namespace, schema,
///         ErrorProvenanceCode::try_new("origin_fault")
///             .expect("origin_fault is 1-64 lowercase ASCII code bytes"),
///     );
///     let result = try_read_record(current.clone(), None);
///     kernel_error_provenance_eq!(&result, &current, Some(&origin));
/// }
/// ```
///
/// Related contract: Retain the old name with real descriptor/schema/history meaning. No new short provenance alias is selected. Migrating to current Classification requires deciding the actual one-pair contract, not renaming these arguments; this old name is selected for compiler deprecation since 0.3.0, including valid 0.4 calls. Narrow intentional legacy test/example scopes are allowed, with unsuppressed public warn/deny controls; no removal date is selected.
/// See the full `kernel_error_provenance_eq!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [kernel_error_provenance_eq!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/kernel_error_provenance_eq.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[deprecated(
    since = "0.3.0",
    note = "Legacy Kernel OSS 0.4 schema/current/origin assertion. Migrate explicitly to Kernel OSS 0.8 one-pair Classification semantics; no drop-in alias is supplied."
)]
#[macro_export]
macro_rules! kernel_error_provenance_eq {
    ($result:expr, $expected_current:expr, $expected_origin:expr $(,)?) => {
        match $result {
            Ok(_) => panic!(
                "kernel error provenance assertion expected Err(Error), received Ok."
            ),
            Err(error) => match error.provenance() {
                None => panic!(
                    "kernel error provenance assertion expected provenance, but provenance was absent."
                ),
                Some(provenance) => {
                    let expected_current = $expected_current;
                    let expected_origin = $expected_origin;
                    if provenance.current() != expected_current {
                        panic!(
                            "kernel error provenance assertion current descriptor does not match."
                        );
                    }
                    if provenance.origin() != expected_origin {
                        panic!(
                            "kernel error provenance assertion origin descriptor does not match."
                        );
                    }
                },
            },
        }
    };
}

#[cfg(test)]
mod tests;
