/// Asserts actual Error.is_user() equals the independently expected bool B; returns ().
///
/// Use it when the real is_user method answer is the observation required. Audience is the User/System recipient field. The expected bool comes from the scenario's independent contract, not a fresh call to the same method.
///
/// It does not compare complete Error fields/getters, Classification or actual Error equality. Matching an Audience field alone cannot replace this named-method claim; conversely a predicate-only pass is not a complete constructor oracle. Use error_matches when independently expected fields also matter.
///
/// Availability: Implemented in provider 0.3.0; TF-O 0.2.5 and TF-P 0.2.2 do not supply it. The provider distribution identity is its upstream signed 0.3.0 tag; see the repository README and verify availability. TF-P 0.3.0 availability remains separate.
/// Profile/setup: Every displayed kernel_oss import in these programs means the selected Kernel OSS 0.8.0 public profile, identified in the technical API at revision 1db126f95ec6ab07ba1454079dae266560cfb2ec. The retained Framework dev binding named kernel_oss is 0.4; it must not silently supply these types. Later checked examples need an actual selected current dev alias or isolated consumer binding.
/// Enable assertions. Use the actual public name; TF-P uses test_framework::error_is_user.
/// The examples use the enabled assertions feature and the actual SDK profile stated above. Deliberate assertion failures are should_panic Rustdoc tests.
///
/// # Arguments
///
/// Invocation: error_is_user!(E, B). One trailing comma is accepted.
/// * E — immutable &Error from the selected current SDK; explicitly select any real Result borrow.
/// * B — required independent bool expected from is_user(). It is not optional and not a Kind/Audience enum argument.
///
/// # Returns
///
/// Returns () when the actual is_user result equals B, including a correct false expectation.
///
/// # Panics
///
/// Prefix 'kernel error assertion:', with 'is_user predicate mismatch', relevant expected/observed bool and caller site. Invoke the actual method once. No complete-field/order category or platform-perfect hook/backtrace output is added. Operand/SDK panic propagates and success is silent.
/// Operand/SDK panics propagate. Invalid grammar/types/bounds/features need actual compiler controls, not runtime panic observations.
///
/// # Borrowing and evaluation
///
/// E then B are captured; actual is_user is invoked once. Every reached operand is evaluated once, left to right as written, and all are captured before comparisons. An operand panic propagates and prevents later operands; diagnostic formatting never reevaluates an expression. Borrowed original bindings remain usable after success or a mismatch caught under unwinding; the macro retains no reference/state afterward. Caller effects are not rolled back; an abort cannot be caught, and a catch_unwind harness has its own constraints. No SDK Clone/Copy/Default/Hash or unrelated ordinary Ok-payload Debug bound is introduced. The existing is_error borrowed route requires no Ok Debug, while is_ok retains its own Err Debug bound. Any explicit fixture clone satisfies SDK ownership, not a macro requirement.
///
/// # Examples
///
/// User and System fixture constructors establish independently known recipient cases. The actual is_user method must return true then false respectively. Both positive and negative expectations are real method observations, not field substitutions; the original Errors remain usable.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Error, Kind};
/// use test_framework_oss::error_is_user;
///
/// fn main() {
///     let user = Error::for_user(Kind::InvalidInput, "Bad input.");
///     let system = Error::for_system(Kind::Unavailable, "Read failed.");
///     error_is_user!(&user, true);
///     error_is_user!(&system, false,);
///     let _: (&Error, &Error) = (&user, &system);
/// }
/// ```
///
/// Deliberate failure: The fixture's User recipient makes actual is_user true; expected false is deliberately wrong. The is_user predicate mismatch reports expected false/observed true. Inspect the independent audience/method contract, and verify full fields separately when that is the actual scenario rather than changing B to force a pass.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Error, Kind};
/// use test_framework_oss::error_is_user;
///
/// fn main() {
///     let error = Error::for_user(Kind::InvalidInput, "Bad input.");
///     error_is_user!(&error, false);
/// }
/// ```
///
/// Related contract: This is a new current-0.8 purpose, not an exact rename of an old Err/provenance helper. The selected name/purpose does not establish source availability. Future 0.3.0 is selected for both Framework libraries and warns for all six old names. This new canonical entry must remain free of inherited deprecation. Narrow intentional legacy test/example scopes and unsuppressed public warn/deny controls are selected; no removal date is selected. The public predicate purpose is distinct from old outer getter assertions and current full matching.
/// See the full `error_is_user!` usage guide linked below for its diagnostic/boundary matrix, alternatives and verification limits.
#[doc = concat!(
    "\n\nLocal full usage guide: [error_is_user!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/error_is_user.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! error_is_user {
    ($error:expr, $expected:expr $(,)?) => {{
        let __error: &_ = $error;
        let __expected: bool = $expected;
        let __observed = __error.is_user();
        if __observed != __expected {
            ::core::panic!(
                "kernel error assertion: is_user predicate mismatch; expected {:?}, observed {:?}",
                __expected,
                __observed
            );
        }
    }};
}

#[cfg(test)]
mod tests;
