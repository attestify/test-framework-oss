/// Matches an Error against independently expected complete public state.
///
/// Checks Kind, Audience and exact message against both public fields and
/// getters, then checks optional Classification presence and separate typed
/// namespace/code. Returns unit on a match; panics on the first mismatch.
///
/// This 0.8-profile assertion is implemented in provider 0.3.0. Distribution
/// identity is the upstream signed 0.3.0 tag; see the repository README and verify
/// availability. TF-P 0.3.0 availability remains separate. Enable assertions.
/// Examples require the actual selected Kernel OSS 0.8 binding; the Framework's
/// existing kernel_oss dev binding is 0.4 and cannot silently supply these types.
///
/// Expected fields come from the contract or fixed independent inputs. Do not
/// use another Error from the same operation as the only expected outcome.
/// This matcher does not invoke Error or Classification equality operators
/// or public Error predicates.
///
/// # Arguments
///
/// Invoke as error_matches!(E, kind: K, audience: A, message: M,
/// classification: C), with these required operands:
///
/// * E - Required immutable &Error; select original Err/Ok(Error) borrows with
///   is_error!(&result)/is_ok!(&result). No automatic Result selection.
/// * kind: K - Required expected Kind, checked against field and getter.
/// * audience: A - Required expected Audience, checked against field and getter.
/// * message: M - Required exact &str, String or &String, borrowed without
///   moving a String lvalue. Empty, whitespace, newline and Unicode are valid.
/// * classification: C - Required Option<&Classification>. None means absence;
///   Some(&pair) expects present complete typed namespace/code. Bare None
///   infers; optional state does not make this argument omittable.
///
/// Supply labels in that order; one trailing comma after C is accepted.
/// Unsupported grammar/types are compiler errors, not assertion panics.
///
/// # Returns
///
/// Returns (). Success emits no stdout/stderr and retains no borrowed state.
///
/// # Panics
///
/// Panics on the first applicable mismatch, in order:
/// - expected Kind differs from public kind field, then kind();
/// - expected Audience differs from public audience field, then audience();
/// - exact expected text differs from public message field, then message();
/// - expected None/Some differs from Classification presence;
/// - present pair's complete typed namespace differs;
/// - present pair's complete typed code differs.
///
/// The prefix is "kernel error assertion:" with the corresponding field/
/// accessor/presence/namespace/code mismatch label, relevant expected/observed
/// facts and caller invocation location. Text is quoted/escaped; whole
/// panic-hook/backtrace bytes and platform location formatting are not promised.
/// Operand/SDK panics propagate without conversion; a wrong-branch selector
/// keeps its own existing panic and bounds.
///
/// # Evaluation and borrowing
///
/// Reached E/K/A/M/C expressions evaluate once, left to right, and are captured
/// before comparisons. Earlier operand panic prevents later evaluation;
/// diagnostics do not reevaluate inputs. Borrowed original bindings remain
/// usable after success or a mismatch caught under unwinding. Caller effects
/// are not rolled back and aborting panic cannot be caught.
///
/// No SDK Clone/Copy/Default/Hash or unrelated Ok-payload Debug bound is imposed.
/// is_error keeps its no-Ok-Debug contract; is_ok retains its Err Debug bound.
/// This new entry does not strengthen old helpers' inherited behavior.
///
/// # Examples
///
/// Complete normal body under the local candidate/0.8 setup.
/// The literals establish independent expectations, not another Error from
/// the same operation.
///
/// ```rust
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Audience, Error, Kind};
/// use test_framework_oss::error_matches;
///
/// fn main() {
///     let expected_message = String::from("Missing field: name.\n");
///     let error = Error::for_user(Kind::InvalidInput, "Missing field: name.\n");
///     let _: () = error_matches!(
///         &error,
///         kind: Kind::InvalidInput,
///         audience: Audience::User,
///         message: expected_message,
///         classification: None,
///     );
///     let _: (&Error, &String) = (&error, &expected_message);
/// }
/// ```
///
/// Complete deliberate failure: expected "email" differs from
/// actual "name". Matching Kind/Audience makes "message field mismatch" the
/// first category, before its accessor or Classification checks. Inspect the
/// independently promised field and the operation that chose the message;
/// do not change expectations merely to obtain a pass. This is an explained
/// contract condition, not captured panic output.
///
/// ```rust,should_panic
/// # use kernel_oss_current as kernel_oss;
/// use kernel_oss::error::{Audience, Error, Kind};
/// use test_framework_oss::error_matches;
///
/// fn main() {
///     let error = Error::for_user(Kind::InvalidInput, "Missing field: name.");
///     error_matches!(
///         &error,
///         kind: Kind::InvalidInput,
///         audience: Audience::User,
///         message: "Missing field: email.",
///         classification: None,
///     );
/// }
/// ```
///
/// TF-P consumers import test_framework::error_matches and use the same name;
/// relevant is_error/is_ok selectors also come through that public root.
/// A TF-P-only consumer must not mask it with a direct TF-O dependency.
///
/// See the full `error_matches!` usage guide linked below for
/// classified state, real Err and builder/attachment Ok(Error), both presence
/// directions, namespace/code differences, diagnostics and related choices.
#[doc = concat!(
    "\n\nLocal full usage guide: [error_matches!](<",
    env!("CARGO_MANIFEST_DIR"),
    "/1-doc/0-user/kernel-error-assertions/macros/error_matches.md",
    ">). This link points into the provider source checkout for this build; ",
    "hosted or relocated HTML requires a separately verified guide destination."
)]
#[macro_export]
macro_rules! error_matches {
    ($error:expr, kind: $kind:expr, audience: $audience:expr, message: $message:expr, classification: $classification:expr $(,)?) => {{
        let __error: &_ = $error;
        let __kind = &($kind);
        let __audience = &($audience);
        let __message_value = &($message);
        fn __tf_optional<'o, 'e, T: 'o>(
            _: impl ::core::ops::FnOnce() -> ::core::option::Option<&'o T>,
            expected: ::core::option::Option<&'e T>,
        ) -> ::core::option::Option<&'e T> { expected }
        let __expected_classification = __tf_optional(|| __error.classification(), $classification);
        let __message: &str = ::core::convert::AsRef::<str>::as_ref(__message_value);
        if &__error.kind != __kind { ::core::panic!("kernel error assertion: kind field mismatch; expected {:?}, observed {:?}", __kind, &__error.kind); }
        if &__error.kind() != __kind { ::core::panic!("kernel error assertion: kind accessor mismatch; expected {:?}, observed {:?}", __kind, &__error.kind()); }
        if &__error.audience != __audience { ::core::panic!("kernel error assertion: audience field mismatch; expected {:?}, observed {:?}", __audience, &__error.audience); }
        if &__error.audience() != __audience { ::core::panic!("kernel error assertion: audience accessor mismatch; expected {:?}, observed {:?}", __audience, &__error.audience()); }
        if __error.message.as_str() != __message { ::core::panic!("kernel error assertion: message field mismatch; expected {:?}, observed {:?}", __message, __error.message.as_str()); }
        if __error.message() != __message { ::core::panic!("kernel error assertion: message accessor mismatch; expected {:?}, observed {:?}", __message, __error.message()); }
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
