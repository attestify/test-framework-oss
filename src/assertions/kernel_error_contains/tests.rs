//! Verifies `kernel_error_contains!` through its public crate-root interface.
//! Technical API: attestify/test-framework-oss/1-doc/0-user/kernel-error-assertions.md
//! Revision: sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937
//! Role: test. SDK fixtures are public; no private production hooks or fake SDK shapes.

use std::cell::RefCell;

fn tracked<T>(trace: &RefCell<Vec<&'static str>>, label: &'static str, value: T) -> T {
    trace.borrow_mut().push(label);
    value
}
fn panic_text(action: impl FnOnce()) -> String {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(action)) {
        Ok(()) => panic!("the independently selected mismatch must panic"),
        Err(payload) => {
            if let Some(value) = payload.downcast_ref::<String>() {
                value.clone()
            } else if let Some(value) = payload.downcast_ref::<&str>() {
                (*value).to_owned()
            } else {
                panic!("expected a string assertion or explicit operand marker")
            }
        }
    }
}
use kernel_oss::error::{Audience, Error, Kind};
const TEXT: &str = "prefix body suffix";
/// Builds an unclassified legacy 0.4 System/GatewayError with the supplied text.
/// The public Error constructor accepts any message; this sets up the Err payload
/// while each test independently chooses its expected fields and message rule.
fn error(message: &str) -> Error {
    Error::for_system(Kind::GatewayError, message)
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-normal. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Correct independent Kind/Audience and own exact/nonempty/prefix/substring condition; unit return; RS once.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_normal_success() {
    let result: Result<(), Error> = Err(error(TEXT));
    let trace = RefCell::new(Vec::new());
    let _: () = crate::kernel_error_contains!(
        tracked(&trace, "R", &result),
        tracked(&trace, "K", Kind::GatewayError),
        tracked(&trace, "A", Audience::System),
        tracked(&trace, "M", "body")
    );
    assert_eq!(*trace.borrow(), vec!["R", "K", "A", "M"]);
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-kind_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Intended kind mismatch: exact inherited prefix, expected expression twice; preceding once, later not reached; RS retained.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_kind_mismatch_error() {
    let result: Result<(), Error> = Err(error(TEXT));
    let trace = RefCell::new(Vec::new());
    let panic = panic_text(|| {
        crate::kernel_error_contains!(
            tracked(&trace, "R", &result),
            tracked(&trace, "K", Kind::InvalidInput),
            tracked(&trace, "A", Audience::System),
            tracked(&trace, "M", "body")
        );
    });
    assert!(panic.contains("Kind does not match."), "{panic}");
    assert_eq!(*trace.borrow(), vec!["R", "K", "K"]);
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-audience_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Intended audience mismatch: exact inherited prefix, expected expression twice; preceding once, later not reached; RS retained.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_audience_mismatch_error() {
    let result: Result<(), Error> = Err(error(TEXT));
    let trace = RefCell::new(Vec::new());
    let panic = panic_text(|| {
        crate::kernel_error_contains!(
            tracked(&trace, "R", &result),
            tracked(&trace, "K", Kind::GatewayError),
            tracked(&trace, "A", Audience::User),
            tracked(&trace, "M", "body")
        );
    });
    assert!(panic.contains("Audience does not match."), "{panic}");
    assert_eq!(*trace.borrow(), vec!["R", "K", "A", "A"]);
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-text_condition_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Exact own text condition fails; expected needle/message twice where present; has_message has no M operand.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_text_condition_mismatch_error() {
    let result: Result<(), Error> = Err(error(TEXT));
    let trace = RefCell::new(Vec::new());
    let panic = panic_text(|| {
        crate::kernel_error_contains!(
            tracked(&trace, "R", &result),
            tracked(&trace, "K", Kind::GatewayError),
            tracked(&trace, "A", Audience::System),
            tracked(&trace, "M", "absent")
        );
    });
    assert!(panic.starts_with("The Error Message"), "{panic}");
    assert_eq!(*trace.borrow(), vec!["R", "K", "A", "M", "M"]);
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-wrong_ok. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Wrong Ok uses inherited Debug diagnostic; K/A/text operands not reached; RS once.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_wrong_ok_error() {
    let result: Result<u8, Error> = Ok(42);
    let trace = RefCell::new(Vec::new());
    let panic = panic_text(|| {
        crate::kernel_error_contains!(
            tracked(&trace, "R", &result),
            tracked(&trace, "K", Kind::GatewayError),
            tracked(&trace, "A", Audience::System),
            tracked(&trace, "M", "body")
        );
    });
    assert!(panic.starts_with("An Error was expected"), "{panic}");
    assert_eq!(*trace.borrow(), vec!["R"]);
    assert!(panic.contains("42"));
    assert!(result.is_ok());
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-retained_result. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Borrowed original Result remains reusable after success and intended caught mismatch; no replay or new-state guarantee.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_retained_result_success() {
    let result: Result<(), Error> = Err(error(TEXT));
    crate::kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "body");
    let panic = panic_text(|| {
        crate::kernel_error_contains!(&result, Kind::InvalidInput, Audience::System, "body");
    });
    assert!(panic.contains("Kind does not match."));
    let saved = crate::is_error!(&result);
    assert_eq!(saved.kind(), Kind::GatewayError);
    assert_eq!(saved.audience(), Audience::System);
    assert_eq!(saved.message(), TEXT);
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-current_outer_profile. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Separate real0.8 Err verifies only actual common-accessor purpose, including classified Error; no absence/full-state claim.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_current_outer_profile_success() {
    use kernel_oss_current::error as current;
    let p = current::Classification::new(
        current::OriginNamespace::try_new("example", current::Origin::Kernel("error"))
            .expect("fixed namespace/component are valid"),
        current::OriginCode::try_new("failure").expect("fixed code is valid"),
    );
    let occurrence = current::Error::for_user(current::Kind::InvalidInput, TEXT)
        .try_with_attached_classification(p.clone())
        .expect("fixed direct source is unclassified");
    let result: Result<(), current::Error> = Err(occurrence);
    crate::kernel_error_contains!(
        &result,
        current::Kind::InvalidInput,
        current::Audience::User,
        "body"
    );
    let selected = crate::is_error!(&result);
    assert!(selected.classification().is_some());
    assert_eq!(
        selected
            .classification()
            .expect("known attached fixture")
            .code(),
        p.code()
    );
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-substring_beginning. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Real substring at beginning passes; does not establish exact text.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_substring_beginning_success() {
    let result: Result<(), Error> = Err(error(TEXT));
    crate::kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "prefix");
    assert_eq!(crate::is_error!(&result).message(), TEXT);
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-substring_middle. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Real substring at middle passes; does not establish exact text.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_substring_middle_success() {
    let result: Result<(), Error> = Err(error(TEXT));
    crate::kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "body");
    assert_eq!(crate::is_error!(&result).message(), TEXT);
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-substring_end. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Real substring at end passes; does not establish exact text.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_substring_end_success() {
    let result: Result<(), Error> = Err(error(TEXT));
    crate::kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "suffix");
    assert_eq!(crate::is_error!(&result).message(), TEXT);
}

/// Technical API: assertion entry kernel_error_contains; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-04-empty_needle. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_contains!.
/// Logical path: Empty needle passes empty and nonempty text; no nonempty claim.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_contains_empty_needle_success() {
    for text in ["", TEXT] {
        let result: Result<(), Error> = Err(error(text));
        crate::kernel_error_contains!(&result, Kind::GatewayError, Audience::System, "");
        assert_eq!(crate::is_error!(&result).message(), text);
    }
}
