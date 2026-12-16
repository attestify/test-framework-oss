/// Asserts actual Error.has_classification(P), its agreement with independent complete pair state, and expected bool B; returns ().
///
/// Use it when the real has_classification method/probe outcome is required. The Error may have no pair, an equal pair or a different present pair; independent typed namespace/code observations distinguish them.
///
/// A false method answer is not proof of None: a different Some also yields false. This is not complete outer Error matching, a direct pair-field matcher or aggregate Error/Class equality. Use error_classification_matches for exact held optional state.
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Later checked examples need an actual selected current dev alias or isolated consumer binding.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::error_has_classification.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: error_has_classification!(E, P, B). One trailing comma is accepted.
/// * E — immutable &Error from the selected current SDK.
/// * P — immutable &Classification for the actual probe, with valid typed namespace/code.
/// * B — required independent expected bool for that method/probe relation; not an optional state argument.
///
/// # Returns
///
/// Returns () when actual method agrees with independently observed optional pair/probe relation and equals B.
///
/// # Panics
///
/// Prefix 'kernel error assertion:'. After independent state/probe observations and the actual method call, report 'has_classification predicate disagrees with public state' if they disagree; otherwise wrong B reports 'has_classification predicate mismatch'. Relevant expected/observed bools, complete pair/presence facts and caller site are required, not platform-perfect hook/backtrace bytes. Actual operand/SDK panic propagates; success is silent.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// E, P then B are captured. The named has_classification(P) method is invoked once, with separate complete typed probe/state observations rather than aggregate Class Eq as its only oracle. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.
///
/// # Examples
///
/// Attachment establishes a fixed valid fixture before the predicate under verification; the explicit clone retains the probe. Equal present pair is true, absent pair false, and a different present code false. The final separate state assertion demonstrates that the last false probe did not mean None. No actual Error/Class equality is the only pair oracle.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{
///     Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
/// };
/// use test_framework_oss::{
///     error_classification_matches, error_has_classification,
/// };
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
///     let pair = Classification::new(namespace, code);
///     let absent = Error::for_system(Kind::Unavailable, "Read failed.");
///     let present = absent.try_with_attached_classification(pair.clone())
///         .expect("direct Error is unclassified and the fixed pair is already valid");
///     let other = Classification::new(
///         OriginNamespace::try_new("example", Origin::Kernel("error"))
///             .expect("fixed example/error slugs form a namespace within 128 ASCII bytes"),
///         OriginCode::try_new("write_failed")
///             .expect("write_failed is 1-64 valid lowercase ASCII code bytes"),
///     );
///     error_has_classification!(&present, &pair, true);
///     error_has_classification!(&absent, &pair, false);
///     error_has_classification!(&present, &other, false,);
///     error_classification_matches!(&present, Some(&pair));
///     let _: (&Error, &Error, &Classification) = (&present, &absent, &other);
/// }
/// ```
///
/// Deliberate failure: The actual Error has the matching fixed pair, so the method returns true and independent pair observations agree. Expected false is wrong; the first applicable ordinary category is has_classification predicate mismatch, expected false/observed true. Investigate the intended probe/state contract; do not weaken it to suppress a mismatch.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{
///     Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
/// };
/// use test_framework_oss::error_has_classification;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
///     let pair = Classification::new(namespace, code);
///     let error = Error::for_system(Kind::Unavailable, "Read failed.")
///         .try_with_attached_classification(pair.clone())
///         .expect("direct Error is unclassified and the fixed pair is already valid");
///     error_has_classification!(&error, &pair, false);
/// }
/// ```
///
/// Related contract: This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. The selected name/purpose does not establish source availability. Future 0.3.0 is selected for both Framework libraries and warns for all six old names. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. Current one-pair probing is not a rename of 0.4 provenance/schema/history or an absence-only assertion.
/// See the full `error_has_classification!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [error_has_classification!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/error_has_classification.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! error_has_classification {
    ($error:expr, $probe:expr, $expected:expr $(,)?) => {{
        let __error: &_ = $error;
        let __probe: &_ = $probe;
        let __expected: bool = $expected;
        let __observed_pair = __error.classification().map(|__p| (__p.namespace(), __p.code()));
        let __probe_pair = (__probe.namespace(), __probe.code());
        let __independent = match __observed_pair {
            ::core::option::Option::None => false,
            ::core::option::Option::Some((__n, __c)) => __n == __probe_pair.0 && __c == __probe_pair.1,
        };
        let __actual = __error.has_classification(__probe);
        if __actual != __independent { ::core::panic!("kernel error assertion: has_classification predicate disagrees with public state; expected {:?}, observed {:?}; pair {:?}, probe {:?}", __independent, __actual, __observed_pair, __probe_pair); }
        if __actual != __expected { ::core::panic!("kernel error assertion: has_classification predicate mismatch; expected {:?}, observed {:?}; pair {:?}, probe {:?}", __expected, __actual, __observed_pair, __probe_pair); }
    }};
}

#[cfg(test)]
mod tests;
