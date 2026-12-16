//! Verifies `error_classification_matches!` through its public crate-root interface.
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

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_normal_capture_success() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let _: () = crate::error_classification_matches!(
        tracked(&trace, "E", &value),
        tracked(&trace, "C", None::<&Classification>)
    );
    assert_eq!(*trace.borrow(), vec!["E", "C"]);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_mismatch_capture_error() {
    let value = error();
    let probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_classification_matches!(
            tracked(&trace, "E", &value),
            tracked(&trace, "C", Some(&probe))
        );
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification presence mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["E", "C"]);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-panic_in_e. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Panic in operand E propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_panic_in_e_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_classification_matches!(
            operand_panic(&trace, "E", &value),
            tracked(&trace, "C", None::<&Classification>)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E"]);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-panic_in_c. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Panic in operand C propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_panic_in_c_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_classification_matches!(
            tracked(&trace, "E", &value),
            operand_panic(&trace, "C", None::<&Classification>)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "C"]);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_borrow_preserved_success() {
    let probe = pair("example", "failure");
    let mut value = classified(&probe);
    crate::error_classification_matches!(&value, Some(&probe));
    value.message = "changed outer text
    "
    .to_owned();
    crate::error_classification_matches!(&value, Some(&probe));
    assert_eq!(
        value
            .classification()
            .expect("known attached fixture")
            .code(),
        probe.code()
    );
    let p = panic_text(|| crate::error_classification_matches!(&value, None));
    assert!(p.contains("classification presence mismatch"));
    assert_eq!(
        value.message,
        "changed outer text
    "
    );
    assert_eq!(probe.code().as_str(), "failure");
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-optional_none. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Exact optional none state without an outer-message expectation.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_optional_none_success() {
    let value = error();
    crate::error_classification_matches!(&value, None);
    assert!(value.classification().is_none());
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-optional_some. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Exact optional some state without an outer-message expectation.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_optional_some_success() {
    let probe = pair("example", "failure");
    let mut value = classified(&probe);
    crate::error_classification_matches!(&value, Some(&probe));
    value.message = "changed outer text
    "
    .to_owned();
    crate::error_classification_matches!(&value, Some(&probe));
    assert_eq!(
        value
            .classification()
            .expect("known attached fixture")
            .code(),
        probe.code()
    );
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-presence_expected_none_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Independent presence_expected_none mismatch, presence before pair components.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_presence_expected_none_mismatch_error() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let p = panic_text(|| crate::error_classification_matches!(&value, None));
    assert!(p.contains("classification presence mismatch"), "{p}");
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-presence_expected_some_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Independent presence_expected_some mismatch, presence before pair components.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_presence_expected_some_mismatch_error() {
    let probe = pair("example", "failure");
    let value = error();
    let p = panic_text(|| crate::error_classification_matches!(&value, Some(&probe)));
    assert!(p.contains("classification presence mismatch"), "{p}");
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-namespace_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Independent namespace mismatch, presence before pair components.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_namespace_mismatch_error() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let wrong = pair("other", "failure");
    let p = panic_text(|| crate::error_classification_matches!(&value, Some(&wrong)));
    assert!(p.contains("classification namespace mismatch"), "{p}");
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-code_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Independent code mismatch, presence before pair components.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_code_mismatch_error() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let wrong = pair("example", "other");
    let p = panic_text(|| crate::error_classification_matches!(&value, Some(&wrong)));
    assert!(p.contains("classification code mismatch"), "{p}");
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-outer_text_irrelevant. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Changing outer message alone does not affect this state-only purpose.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_outer_text_irrelevant_success() {
    let probe = pair("example", "failure");
    let mut value = classified(&probe);
    crate::error_classification_matches!(&value, Some(&probe));
    value.message = "changed outer text
    "
    .to_owned();
    crate::error_classification_matches!(&value, Some(&probe));
    assert_eq!(
        value
            .classification()
            .expect("known attached fixture")
            .code(),
        probe.code()
    );
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-original_err. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Direct/selected actual original_err borrow retains its original branch; no conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_original_err_success() {
    let original = Error::builder().try_build();
    crate::error_classification_matches!(crate::is_error!(&original), None);
    assert!(original.is_err());
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-builder_ok. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Direct/selected actual builder_ok borrow retains its original branch; no conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_builder_ok_success() {
    let probe = pair("example", "failure");
    let original = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("not an exact-message assertion")
        .classification(&probe)
        .try_build();
    crate::error_classification_matches!(crate::is_ok!(&original), Some(&probe));
    assert!(original.is_ok());
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-composed_nonempty. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Partial nonempty check and None/Some state check use the same retained actual Err without invented exact text.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_composed_nonempty_success() {
    let probe = pair("example", "failure");
    for present in [false, true] {
        let occurrence = if present { classified(&probe) } else { error() };
        let original: Result<(), Error> = Err(occurrence);
        crate::error_has_message!(&original, Kind::InvalidInput, Audience::User);
        crate::error_classification_matches!(
            crate::is_error!(&original),
            if present { Some(&probe) } else { None }
        );
        assert!(original.is_err());
    }
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-composed_prefix. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Partial prefix check and None/Some state check use the same retained actual Err without invented exact text.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_composed_prefix_success() {
    let probe = pair("example", "failure");
    for present in [false, true] {
        let occurrence = if present { classified(&probe) } else { error() };
        let original: Result<(), Error> = Err(occurrence);
        crate::error_starts_with!(&original, Kind::InvalidInput, Audience::User, "prefix");
        crate::error_classification_matches!(
            crate::is_error!(&original),
            if present { Some(&probe) } else { None }
        );
        assert!(original.is_err());
    }
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-composed_substring. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: Partial substring check and None/Some state check use the same retained actual Err without invented exact text.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_composed_substring_success() {
    let probe = pair("example", "failure");
    for present in [false, true] {
        let occurrence = if present { classified(&probe) } else { error() };
        let original: Result<(), Error> = Err(occurrence);
        crate::error_contains!(&original, Kind::InvalidInput, Audience::User, "body");
        crate::error_classification_matches!(
            crate::is_error!(&original),
            if present { Some(&probe) } else { None }
        );
        assert!(original.is_err());
    }
}

/// Technical API: assertion entry error_classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-13-different_probe_not_absence. Role: test. Test size: SM.
/// Public interface: crate::error_classification_matches!.
/// Logical path: False has_classification for a different present pair contrasts with exact Some state; it cannot establish None.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_classification_matches_different_probe_not_absence_success() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let different = pair("other", "failure");
    crate::error_has_classification!(&value, &different, false);
    crate::error_classification_matches!(&value, Some(&probe));
    let p = panic_text(|| crate::error_classification_matches!(&value, None));
    assert!(p.contains("classification presence mismatch"));
    assert!(value.classification().is_some());
}
