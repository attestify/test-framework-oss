/// Asserts actual Classification == and agreement with independently observed complete typed components; returns ().
///
/// Use it for actual pair/static/runtime or returned-pair equality. Both namespace and code are observed independently; actual aggregate == is still called once. This two-operand assertion has no expected bool or field-label grammar.
///
/// It does not require an Error wrapper, check outer fields, validate a constructor/definition solely through itself or invoke Classification inequality. Use classification_matches with independent N/D when construction/retrieval is the claim.
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Later checked examples need an actual selected current dev alias or isolated consumer binding.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::classification_eq.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: classification_eq!(L, R). One trailing comma is accepted.
/// * L — immutable &Classification for the actual left pair.
/// * R — immutable &Classification for the actual right pair, same selected SDK identity.
///
/// # Returns
///
/// Returns () when actual == and independent namespace/code equality both hold and agree.
///
/// # Panics
///
/// Prefix 'kernel error assertion:'. After independent observations and actual ==, report 'classification eq operator disagrees with public state' if they disagree; otherwise failed requested equality is 'classification eq relation mismatch'. Relevant complete components, relation bools and caller location must be intelligible. Whole hook/backtrace/platform output is not fixed; operand/SDK/operator panics propagate and success is silent.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// L then R are captured and actual == invoked once; independent N/D comparison is not its aggregate Eq oracle. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.
///
/// # Examples
///
/// The known fixed pair and its fixture clone have equal complete typed namespace/code. The macro must actually call == and independently observe those components. The clone belongs to fixture construction, not a macro bound; use the field matcher separately when that constructor is under verification.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
/// use test_framework_oss::classification_eq;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let code = OriginCode::try_new("lookup_failed")
///         .expect("lookup_failed is 1-64 ASCII bytes matching the lowercase code grammar");
///     let pair = Classification::new(namespace, code);
///     let equal = pair.clone();
///     let _: () = classification_eq!(&pair, &equal,);
///     let _: (&Classification, &Classification) = (&pair, &equal);
/// }
/// ```
///
/// Deliberate failure: Namespace agrees; code lookup_failed differs from write_failed. Independent component difference and actual == false agree, so the requested equality fails at classification eq relation mismatch, expected true/observed false. Investigate the independently promised pair instead of using one aggregate comparison as its own oracle.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
/// use test_framework_oss::classification_eq;
///
/// fn main() {
///     let namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
///         .expect("fixed example/error slugs form a namespace within 128 ASCII bytes");
///     let left = Classification::new(
///         namespace.clone(),
///         OriginCode::try_new("lookup_failed")
///             .expect("lookup_failed is 1-64 valid lowercase ASCII code bytes"),
///     );
///     let right = Classification::new(
///         namespace,
///         OriginCode::try_new("write_failed")
///             .expect("write_failed is 1-64 valid lowercase ASCII code bytes"),
///     );
///     classification_eq!(&left, &right);
/// }
/// ```
///
/// Related contract: This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. The selected name/purpose does not establish source availability. Future 0.3.0 is selected for both Framework libraries and warns for all six old names. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. Classification has one namespace/code pair, unlike legacy current/origin/schema provenance. No classification_ne macro is selected.
/// See the full `classification_eq!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [classification_eq!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/classification_eq.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! classification_eq {
    ($left:expr, $right:expr $(,)?) => {{
        let __left: &_ = $left;
        let __right: &_ = $right;
        let __left_namespace = __left.namespace();
        let __left_code = __left.code();
        let __right_namespace = __right.namespace();
        let __right_code = __right.code();
        let __independent = __left_namespace == __right_namespace && __left_code == __right_code;
        let __actual = (*__left) == (*__right);
        if __actual != __independent { ::core::panic!("kernel error assertion: classification eq operator disagrees with public state; expected {:?}, observed {:?}; left {:?}, right {:?}", __independent, __actual, (__left_namespace, __left_code), (__right_namespace, __right_code)); }
        if !__actual { ::core::panic!("kernel error assertion: classification eq relation mismatch; expected true, observed false; first independent difference: {}; left {:?}, right {:?}", if __left_namespace != __right_namespace { "namespace" } else { "code" }, (__left_namespace, __left_code), (__right_namespace, __right_code)); }
    }};
}

#[cfg(test)]
mod tests;
