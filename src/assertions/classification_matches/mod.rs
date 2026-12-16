/// Matches a direct Classification against independent typed namespace and code expectations; returns ().
///
/// Use it for a Classification constructor, an infallible ErrorDefinition/witness output or a static/runtime pair. P is the actual pair; N/D are independently established complete bounded values. This is direct component matching, not aggregate Classification equality.
///
/// It needs no Error, outer Kind/Audience/message, synthetic Err or pair wrapper. It does not invoke aggregate Classification ==, call a definition again, validate raw Origin strings or establish a predicate/operator outcome.
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Later checked examples need an actual selected current dev alias or isolated consumer binding.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::classification_matches.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: classification_matches!(P, namespace: N, code: D). One trailing comma is accepted.
/// * P — immutable &Classification from the selected 0.8 SDK.
/// * namespace: N — independent &OriginNamespace; the complete validated namespace, not a role/contract substring.
/// * code: D — independent &OriginCode; the complete validated code.
///
/// # Returns
///
/// Returns () when namespace() equals N and code() equals D in that order.
///
/// # Panics
///
/// The specified prefix is 'kernel error assertion:'. Namespace mismatch precedes code mismatch, with stable labels 'classification namespace mismatch' and 'classification code mismatch'. Relevant complete expected/observed typed values and caller invocation location must be intelligible. Whole hook/backtrace/platform bytes are not promised. Operand/SDK panic propagates; successful matching is silent.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// P, N and D are captured in that written order. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.
///
/// # Examples
///
/// Independent fixed typed inputs establish the expected components. Fixture clones let the SDK constructor own its inputs while retaining the expectations. The definition is retrieved once and its direct returned pair is compared without manufacturing Error or retrieving it again.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
/// use kernel_oss::error::ErrorDefinition;
/// use test_framework_oss::classification_matches;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 valid lowercase ASCII code bytes");
///     let pair = Classification::new(namespace.clone(), code.clone());
///     classification_matches!(&pair, namespace: &namespace, code: &code);
///     let returned = ErrorDefinition::error(&pair);
///     classification_matches!(&returned, namespace: &namespace, code: &code,);
///     let _: (&Classification, &OriginNamespace, &OriginCode) =
///         (&returned, &namespace, &code);
/// }
/// ```
///
/// Deliberate failure: The namespace matches but expected write_failed differs from observed lookup_failed. The classification code mismatch is first. Inspect the independent pair contract and the constructor/definition that supplied the actual code; do not replace the expectation by actual.code() merely to pass.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
/// use test_framework_oss::classification_matches;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let actual_code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 valid lowercase ASCII code bytes");
///     let expected_code = OriginCode::try_new("write_failed")
///         .expect("write_failed is 1-64 valid lowercase ASCII code bytes");
///     let actual = Classification::new(namespace.clone(), actual_code);
///     classification_matches!(&actual, namespace: &namespace, code: &expected_code);
/// }
/// ```
///
/// Related contract: This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. The selected name/purpose does not establish source availability. Future 0.3.0 is selected for both Framework libraries and warns for all six old names. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. Use classification_eq when the actual aggregate operator is the selected claim; use error_classification_matches for Error-held optional state.
/// See the full `classification_matches!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [classification_matches!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/classification_matches.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! classification_matches {
    ($pair:expr, namespace: $namespace:expr, code: $code:expr $(,)?) => {{
        let __pair: &_ = $pair;
        let __namespace: &_ = $namespace;
        let __code: &_ = $code;
        let __observed_namespace = __pair.namespace();
        let __observed_code = __pair.code();
        if __observed_namespace != __namespace { ::core::panic!("kernel error assertion: classification namespace mismatch; expected {:?}, observed {:?}", __namespace, __observed_namespace); }
        if __observed_code != __code { ::core::panic!("kernel error assertion: classification code mismatch; expected {:?}, observed {:?}", __code, __observed_code); }
    }};
}

#[cfg(test)]
mod tests;
