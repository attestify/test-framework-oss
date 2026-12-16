/// Matches only an Error's exact optional Classification state against None or an independently expected complete pair; returns ().
///
/// Use it when optional pair state is promised but an exact outer message is deliberately not part of that assertion. It distinguishes absence, a matching Some and different Some by typed namespace/code. Compose partial-message checking on the same stored Err Result when needed.
///
/// It does not assert Kind/Audience/message, aggregate Error/Class equality or call has_classification. False has_classification(probe) can mean a different present pair and cannot prove None. It does not make inherited partial-message helpers accept direct Error or Ok(Error).
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Later checked examples need an actual selected current dev alias or isolated consumer binding.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::error_classification_matches.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: error_classification_matches!(E, C). One trailing comma is accepted.
/// * E — immutable &Error; select a real stored Err/Ok(Error) borrow explicitly if needed.
/// * C — required Option<&Classification>: None expects absence, Some(&pair) expects complete typed namespace/code. Bare None must infer; optional state does not make this operand omittable.
///
/// # Returns
///
/// Returns () when the optional presence agrees and, for Some, namespace then code agree independently.
///
/// # Panics
///
/// Prefix 'kernel error assertion:'. Presence mismatch first, then 'classification namespace mismatch', then 'classification code mismatch'. Presence facts use None/Some, with relevant expected/observed typed components and caller site for later differences. No outer-field/message category is introduced. Whole hook/backtrace/platform bytes are not promised; operand/SDK panic propagates and success is silent.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// E then C are captured; bare None inference and borrowed Some are required. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement. In the composition example, error_contains still has its inherited Err/Ok-Debug/reevaluation/no-trailing-comma limits.
///
/// # Examples
///
/// The direct source has None; a genuine attachment Ok(Error) has the fixed pair, with the source unchanged. The ordinary failure producer then returns one original Err whose partial substring and absent pair are checked separately. No exact-M expectation is invented and no outcome is reversed/replayed. The explicit SDK-input clone retains the expected pair.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{
///     Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
/// };
/// use test_framework_oss::{
///     error_classification_matches, error_contains, is_error, is_ok,
/// };
///
/// fn try_read_record() -> Result<(), Error> {
///     Err(Error::for_system(Kind::Unavailable, "Read detail 42 failed."))
/// }
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
///     let pair = Classification::new(namespace, code);
///     let source = Error::for_system(Kind::Unavailable, "Variable detail");
///     error_classification_matches!(&source, None);
///     let attached = source.try_with_attached_classification(pair.clone());
///     error_classification_matches!(is_ok!(&attached), Some(&pair),);
///     error_classification_matches!(&source, None);
///
///     let result = try_read_record();
///     error_contains!(&result, Kind::Unavailable, Audience::System, "detail");
///     error_classification_matches!(is_error!(&result), None);
///     let _: (&Result<(), Error>, &Result<Error, Error>, &Classification) =
///         (&result, &attached, &pair);
/// }
/// ```
///
/// Deliberate failure: Expected Some(pair), observed None on the direct Error. The first category is classification presence mismatch; no outer text is compared. Inspect the actual classification construction/attachment contract, not an arbitrary negative probe.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{
///     Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
/// };
/// use test_framework_oss::error_classification_matches;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
///     let pair = Classification::new(namespace, code);
///     let error = Error::for_system(Kind::Unavailable, "Variable detail");
///     error_classification_matches!(&error, Some(&pair));
/// }
/// ```
///
/// Related contract: This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. The selected name/purpose does not establish source availability. Future 0.3.0 is selected for both Framework libraries and warns for all six old names. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. This is the current optional-state purpose; neither a legacy provenance alias nor a replacement for actual has_classification method coverage.
/// See the full `error_classification_matches!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [error_classification_matches!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/error_classification_matches.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! error_classification_matches {
    ($error:expr, $classification:expr $(,)?) => {{
        let __error: &_ = $error;
        fn __tf_optional<'o, 'e, T: 'o>(
            _: impl ::core::ops::FnOnce() -> ::core::option::Option<&'o T>,
            expected: ::core::option::Option<&'e T>,
        ) -> ::core::option::Option<&'e T> { expected }
        let __expected_classification = __tf_optional(|| __error.classification(), $classification);
        let __observed_pair = __error.classification().map(|__p| (__p.namespace(), __p.code()));
        let __expected_pair = __expected_classification.map(|__p| (__p.namespace(), __p.code()));
        match (__observed_pair, __expected_pair) {
            (::core::option::Option::None, ::core::option::Option::None) => {},
            (::core::option::Option::Some((__on, __oc)), ::core::option::Option::Some((__en, __ec))) => {
                if __on != __en { ::core::panic!("kernel error assertion: classification namespace mismatch; expected {:?}, observed {:?}; expected pair {:?}, observed pair {:?}", __en, __on, __expected_pair, __observed_pair); }
                if __oc != __ec { ::core::panic!("kernel error assertion: classification code mismatch; expected {:?}, observed {:?}; expected pair {:?}, observed pair {:?}", __ec, __oc, __expected_pair, __observed_pair); }
            },
            _ => ::core::panic!("kernel error assertion: classification presence mismatch; expected {:?}, observed {:?} (None/Some)", __expected_pair, __observed_pair),
        }
    }};
}

#[cfg(test)]
mod tests;
