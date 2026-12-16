//! Verifies `error_eq!` through its public crate-root interface.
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
fn operand_panic<T>(trace: &RefCell<Vec<&'static str>>, label: &'static str, _: T) -> T {
    trace.borrow_mut().push(label);
    panic!("operand marker")
}
use kernel_oss_current::error::{
    Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
/// Builds a real 0.8 Classification from a Kernel("error") namespace and code.
/// Callers supply fixed valid namespace/code literals; public try_new validation
/// must succeed for those fixtures. It makes no assertion about a tested macro.
fn pair(namespace: &str, code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new(namespace, Origin::Kernel("error")).expect("every test namespace literal and fixed Kernel error component obey the public bounded format"),
        OriginCode::try_new(code).expect("every test code literal obeys the public bounded format"),
    )
}
const TEXT: &str = "prefix body suffix";
/// Builds an unclassified 0.8 User/InvalidInput Error with the fixed TEXT message.
/// The public infallible constructor supplies deterministic setup; test expectations
/// and the assertion outcome remain visible in each test.
fn error() -> Error {
    Error::for_user(Kind::InvalidInput, TEXT)
}
/// Attaches the supplied valid 0.8 pair to the fresh unclassified error fixture.
/// The public attachment must succeed because this source has no Classification;
/// cloning here supplies the SDK's owned input, not a macro Clone requirement.
fn classified(value: &Classification) -> Error {
    error()
        .try_with_attached_classification(value.clone())
        .expect("the fixed source has no classification and the supplied public pair is valid")
}
/// Builds a 0.8 Error with the supplied audience, kind, text and optional pair.
/// A present valid pair is attached through the public API to a fresh unclassified
/// source, so attachment succeeds. None leaves the direct source unclassified.
fn occurrence(
    audience: Audience,
    kind: Kind,
    message: &str,
    value: Option<&Classification>,
) -> Error {
    let source = Error::new(audience, kind, message);
    match value {
        None => source,
        Some(p) => source
            .try_with_attached_classification(p.clone())
            .expect("direct fixed source is unclassified"),
    }
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_normal_capture_success() {
    let value = error();
    let other = error();
    let trace = RefCell::new(Vec::new());
    let _: () = crate::error_eq!(tracked(&trace, "L", &value), tracked(&trace, "R", &other));
    assert_eq!(*trace.borrow(), vec!["L", "R"]);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_mismatch_capture_error() {
    let value = error();
    let other = Error::for_user(Kind::NotFound, TEXT);
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_eq!(tracked(&trace, "L", &value), tracked(&trace, "R", &other));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("error eq relation mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["L", "R"]);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-panic_in_l. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Panic in operand L propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_panic_in_l_error() {
    let value = error();
    let other = error();
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_eq!(
            operand_panic(&trace, "L", &value),
            tracked(&trace, "R", &other)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["L"]);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-panic_in_r. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Panic in operand R propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_panic_in_r_error() {
    let value = error();
    let other = error();
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_eq!(
            tracked(&trace, "L", &value),
            operand_panic(&trace, "R", &other)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["L", "R"]);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_borrow_preserved_success() {
    let p = pair("example", "failure");
    let left = classified(&p);
    let right = classified(&p);
    crate::error_eq!(&left, &right);
    let panic = panic_text(|| crate::error_eq!(&left, &Error::for_user(Kind::NotFound, TEXT)));
    assert!(panic.contains("relation mismatch"));
    assert_eq!(left.kind, Kind::InvalidInput);
    assert_eq!(left.audience, Audience::User);
    assert_eq!(left.message, TEXT);
    assert_eq!(
        left.classification().expect("known fixture").code(),
        p.code()
    );
    assert_eq!(p.code().as_str(), "failure");
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-equal_unclassified. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Actual == for equal unclassified plus independent full public observations.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_equal_unclassified_success() {
    let left = error();
    let right = error();
    assert_eq!(left.kind, Kind::InvalidInput);
    assert_eq!(right.audience, Audience::User);
    assert_eq!(right.message, TEXT);
    assert!(left.classification().is_none() && right.classification().is_none());
    crate::error_eq!(&left, &right);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-equal_classified_snapshot. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Actual == for equal classified_snapshot plus independent full public observations.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_equal_classified_snapshot_success() {
    let p = pair("example", "failure");
    let left = classified(&p);
    let right = left.clone();
    assert_eq!(right.kind, Kind::InvalidInput);
    assert_eq!(right.message, TEXT);
    assert_eq!(
        right.classification().expect("known cloned fixture").code(),
        p.code()
    );
    crate::error_eq!(&left, &right);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-equal_reconstruction. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Actual == for equal reconstruction plus independent full public observations.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_equal_reconstruction_success() {
    let p = pair("example", "failure");
    let left = classified(&p);
    let rebuilt = Error::builder()
        .user()
        .kind(Kind::InvalidInput)
        .message(TEXT)
        .classification(&p)
        .try_build();
    let right = crate::is_ok!(&rebuilt);
    assert_eq!(right.kind, Kind::InvalidInput);
    assert_eq!(right.audience, Audience::User);
    assert_eq!(right.message, TEXT);
    assert_eq!(
        right
            .classification()
            .expect("known rebuilt fixture")
            .code(),
        p.code()
    );
    crate::error_eq!(&left, right);
    assert!(rebuilt.is_ok());
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-difference_kind. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Independent kind difference fails actual == and reports first full-state difference.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_difference_kind_error() {
    let p = pair("example", "failure");
    let other_pair = pair("example", "failure");
    let left = classified(&p);
    let right = occurrence(Audience::User, Kind::NotFound, TEXT, Some(&other_pair));
    let panic = panic_text(|| crate::error_eq!(&left, &right));
    assert!(panic.contains("error eq relation mismatch"));
    assert!(
        panic.contains("first independent difference: kind"),
        "{panic}"
    );
    assert_eq!(left.kind, Kind::InvalidInput);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-difference_audience. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Independent audience difference fails actual == and reports first full-state difference.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_difference_audience_error() {
    let p = pair("example", "failure");
    let other_pair = pair("example", "failure");
    let left = classified(&p);
    let right = occurrence(
        Audience::System,
        Kind::InvalidInput,
        TEXT,
        Some(&other_pair),
    );
    let panic = panic_text(|| crate::error_eq!(&left, &right));
    assert!(panic.contains("error eq relation mismatch"));
    assert!(
        panic.contains("first independent difference: audience"),
        "{panic}"
    );
    assert_eq!(left.kind, Kind::InvalidInput);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-difference_message. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Independent message difference fails actual == and reports first full-state difference.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_difference_message_error() {
    let p = pair("example", "failure");
    let other_pair = pair("example", "failure");
    let left = classified(&p);
    let right = occurrence(
        Audience::User,
        Kind::InvalidInput,
        "different",
        Some(&other_pair),
    );
    let panic = panic_text(|| crate::error_eq!(&left, &right));
    assert!(panic.contains("error eq relation mismatch"));
    assert!(
        panic.contains("first independent difference: message"),
        "{panic}"
    );
    assert_eq!(left.kind, Kind::InvalidInput);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-difference_presence. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Independent presence difference fails actual == and reports first full-state difference.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_difference_presence_error() {
    let p = pair("example", "failure");
    let _other_pair = pair("example", "failure");
    let left = classified(&p);
    let right = occurrence(Audience::User, Kind::InvalidInput, TEXT, None);
    let panic = panic_text(|| crate::error_eq!(&left, &right));
    assert!(panic.contains("error eq relation mismatch"));
    assert!(
        panic.contains("first independent difference: presence"),
        "{panic}"
    );
    assert_eq!(left.kind, Kind::InvalidInput);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-difference_namespace. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Independent namespace difference fails actual == and reports first full-state difference.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_difference_namespace_error() {
    let p = pair("example", "failure");
    let other_pair = pair("other", "failure");
    let left = classified(&p);
    let right = occurrence(Audience::User, Kind::InvalidInput, TEXT, Some(&other_pair));
    let panic = panic_text(|| crate::error_eq!(&left, &right));
    assert!(panic.contains("error eq relation mismatch"));
    assert!(
        panic.contains("first independent difference: namespace"),
        "{panic}"
    );
    assert_eq!(left.kind, Kind::InvalidInput);
}

/// Technical API: assertion entry error_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-14-difference_code. Role: test. Test size: SM.
/// Public interface: crate::error_eq!.
/// Logical path: Independent code difference fails actual == and reports first full-state difference.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_eq_difference_code_error() {
    let p = pair("example", "failure");
    let other_pair = pair("example", "other");
    let left = classified(&p);
    let right = occurrence(Audience::User, Kind::InvalidInput, TEXT, Some(&other_pair));
    let panic = panic_text(|| crate::error_eq!(&left, &right));
    assert!(panic.contains("error eq relation mismatch"));
    assert!(
        panic.contains("first independent difference: code"),
        "{panic}"
    );
    assert_eq!(left.kind, Kind::InvalidInput);
}
