/// Asserts actual SDK Error != and its agreement with independent complete public observations; returns ().
///
/// Use error_ne! when the selected claim is the real Error != relation. The macro name selects the operator; there is no expected-bool/relation argument. Both operands' public outer fields/getters and complete optional namespace/code state are observed independently of aggregate Error/Class equality.
///
/// This is not a constructor's only independent oracle, a field-expectation matcher, an outer-only check or a public-predicate assertion. Two Errors from the same faulty constructor can agree; verify independently expected constructor fields with error_matches when that is the actual claim. No private inconsistent SDK state is fabricated.
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Later checked examples need an actual selected current dev alias or isolated consumer binding.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::error_ne.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: error_ne!(L, R). One trailing comma is accepted.
/// * L — immutable &Error for the actual left operand from the selected 0.8 SDK.
/// * R — immutable &Error for the actual right operand, same SDK type identity.
///
/// # Returns
///
/// Returns () only when the actual != is true, it agrees with the independent complete relation, and both operands' fields/getters are consistent.
///
/// # Panics
///
/// Prefix 'kernel error assertion:'. Capture observations and invoke actual != once. First report left then right field/getter inconsistency, in Kind/Audience/message order; then 'error ne operator disagrees with public state'; otherwise 'error ne relation mismatch'. An equality relation failure identifies the first difference in Kind/Audience/message/presence/namespace/code order; an inequality failure reports equal state. Relevant expected/observed relation bools, public facts and caller location are required, not whole platform hook/backtrace bytes. Actual operand/SDK/operator panic propagates; success is silent.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// L then R are captured. The actual != must be invoked once; negating == or only observing a differing field is not a substitute. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.
///
/// # Examples
///
/// The left fixture is unclassified; the right has the independently fixed valid pair but the same outer fields. Attachment constructs fixture state before the relation under verification, with a specific known-valid setup reason. The classification-only difference must make actual != true, agreeing with independent complete observations. No macro clone or synthetic Err is needed.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{
///     Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
/// };
/// use test_framework_oss::error_ne;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
///     let pair = Classification::new(namespace, code);
///     let left = Error::for_system(Kind::Unavailable, "Read failed.");
///     let right = left.try_with_attached_classification(pair)
///         .expect("direct Error is unclassified and the fixed pair is already valid");
///     let _: () = error_ne!(&left, &right,);
///     let _: (&Error, &Error) = (&left, &right);
/// }
/// ```
///
/// Deliberate failure: The fixed operands have equal complete outer state and both lack Classification. Actual != is false, agreeing with independent equality; the requested inequality fails at error ne relation mismatch, expected true/observed false. Inspect whether an independently required difference was actually produced instead of inventing one for a pass.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Error, Kind};
/// use test_framework_oss::error_ne;
///
/// fn main() {
///     let left = Error::for_system(Kind::Unavailable, "Read failed.");
///     let right = Error::for_system(Kind::Unavailable, "Read failed.");
///     error_ne!(&left, &right);
/// }
/// ```
///
/// Related contract: This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. The selected name/purpose does not establish source availability. Future 0.3.0 is selected for both Framework libraries and warns for all six old names. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. This name is not the four-argument kernel_error_eq alias: that old outer purpose maps to error_outer_eq. No Classification-ne entry is selected.
/// See the full `error_ne!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [error_ne!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/error_ne.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! error_ne {
    ($left:expr, $right:expr $(,)?) => {{
        let __left: &_ = $left;
        let __right: &_ = $right;
        let __left_kind = &__left.kind;
        let __left_kind_accessor = __left.kind();
        let __left_audience = &__left.audience;
        let __left_audience_accessor = __left.audience();
        let __left_message = __left.message.as_str();
        let __left_message_accessor = __left.message();
        let __left_pair = __left.classification().map(|__p| (__p.namespace(), __p.code()));
        let __right_kind = &__right.kind;
        let __right_kind_accessor = __right.kind();
        let __right_audience = &__right.audience;
        let __right_audience_accessor = __right.audience();
        let __right_message = __right.message.as_str();
        let __right_message_accessor = __right.message();
        let __right_pair = __right.classification().map(|__p| (__p.namespace(), __p.code()));
        let __actual = (*__left) != (*__right);
        if __left_kind != &__left_kind_accessor { ::core::panic!("kernel error assertion: left kind field/accessor inconsistency; field {:?}, accessor {:?}", __left_kind, __left_kind_accessor); }
        if __left_audience != &__left_audience_accessor { ::core::panic!("kernel error assertion: left audience field/accessor inconsistency; field {:?}, accessor {:?}", __left_audience, __left_audience_accessor); }
        if __left_message != __left_message_accessor { ::core::panic!("kernel error assertion: left message field/accessor inconsistency; field {:?}, accessor {:?}", __left_message, __left_message_accessor); }
        if __right_kind != &__right_kind_accessor { ::core::panic!("kernel error assertion: right kind field/accessor inconsistency; field {:?}, accessor {:?}", __right_kind, __right_kind_accessor); }
        if __right_audience != &__right_audience_accessor { ::core::panic!("kernel error assertion: right audience field/accessor inconsistency; field {:?}, accessor {:?}", __right_audience, __right_audience_accessor); }
        if __right_message != __right_message_accessor { ::core::panic!("kernel error assertion: right message field/accessor inconsistency; field {:?}, accessor {:?}", __right_message, __right_message_accessor); }
        let __pair_equal = match (__left_pair, __right_pair) {
            (::core::option::Option::None, ::core::option::Option::None) => true,
            (::core::option::Option::Some((__ln, __lc)), ::core::option::Option::Some((__rn, __rc))) => __ln == __rn && __lc == __rc,
            _ => false,
        };
        let __public_equal = __left_kind == __right_kind && __left_audience == __right_audience && __left_message == __right_message && __pair_equal;
        let __independent = !__public_equal;
        if __actual != __independent { ::core::panic!("kernel error assertion: error ne operator disagrees with public state; expected {:?}, observed {:?}; left {:?}, right {:?}", __independent, __actual, (__left_kind, __left_audience, __left_message, __left_pair), (__right_kind, __right_audience, __right_message, __right_pair)); }
        if !__actual {
            let __difference = if __public_equal { "observed equal state" } else if __left_kind != __right_kind { "kind" } else if __left_audience != __right_audience { "audience" } else if __left_message != __right_message { "message" } else { match (__left_pair, __right_pair) { (::core::option::Option::Some((__ln, _)), ::core::option::Option::Some((__rn, _))) => if __ln != __rn { "namespace" } else { "code" }, (::core::option::Option::None, ::core::option::Option::None) => "observed equal state", _ => "presence" } };
            ::core::panic!("kernel error assertion: error ne relation mismatch; expected true, observed false; first independent difference: {}; left {:?}, right {:?}", __difference, (__left_kind, __left_audience, __left_message, __left_pair), (__right_kind, __right_audience, __right_message, __right_pair));
        }
    }};
}

#[cfg(test)]
mod tests;
