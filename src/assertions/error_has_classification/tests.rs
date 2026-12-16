//! Verifies `error_has_classification!` through its public crate-root interface.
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
use kernel_oss_current::error::{Classification, Error, Kind, Origin, OriginCode, OriginNamespace};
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

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_normal_capture_success() {
    let value = error();
    let probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let _: () = crate::error_has_classification!(
        tracked(&trace, "E", &value),
        tracked(&trace, "P", &probe),
        tracked(&trace, "B", false)
    );
    assert_eq!(*trace.borrow(), vec!["E", "P", "B"]);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_mismatch_capture_error() {
    let value = error();
    let probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_has_classification!(
            tracked(&trace, "E", &value),
            tracked(&trace, "P", &probe),
            tracked(&trace, "B", true)
        );
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("has_classification predicate mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["E", "P", "B"]);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-panic_in_e. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Panic in operand E propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_panic_in_e_error() {
    let value = error();
    let probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_has_classification!(
            operand_panic(&trace, "E", &value),
            tracked(&trace, "P", &probe),
            tracked(&trace, "B", false)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E"]);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-panic_in_p. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Panic in operand P propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_panic_in_p_error() {
    let value = error();
    let probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_has_classification!(
            tracked(&trace, "E", &value),
            operand_panic(&trace, "P", &probe),
            tracked(&trace, "B", false)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "P"]);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-panic_in_b. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Panic in operand B propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_panic_in_b_error() {
    let value = error();
    let probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_has_classification!(
            tracked(&trace, "E", &value),
            tracked(&trace, "P", &probe),
            operand_panic(&trace, "B", false)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "P", "B"]);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_borrow_preserved_success() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    crate::error_has_classification!(&value, &actual_pair, true);
    let panic = panic_text(|| crate::error_has_classification!(&value, &actual_pair, false));
    assert!(panic.contains("has_classification predicate mismatch"));
    assert_eq!(value.message, TEXT);
    assert_eq!(
        value.classification().expect("known fixture").code(),
        actual_pair.code()
    );
    assert_eq!(actual_pair.code().as_str(), "failure");
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-equal_some. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Actual method and independent optional pair observations agree for equal_some; B fixed independently.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_equal_some_success() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("example", "failure");
    let _: () = crate::error_has_classification!(&value, &probe, true);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-equal_some_wrong_bool. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Opposite B fails named predicate condition for equal_some.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_equal_some_wrong_bool_error() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("example", "failure");
    let panic = panic_text(|| crate::error_has_classification!(&value, &probe, false));
    assert!(panic.contains("has_classification predicate mismatch"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-none. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Actual method and independent optional pair observations agree for none; B fixed independently.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_none_success() {
    let _actual_pair = pair("example", "failure");
    let value = error();
    let probe = pair("example", "failure");
    let _: () = crate::error_has_classification!(&value, &probe, false);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-none_wrong_bool. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Opposite B fails named predicate condition for none.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_none_wrong_bool_error() {
    let _actual_pair = pair("example", "failure");
    let value = error();
    let probe = pair("example", "failure");
    let panic = panic_text(|| crate::error_has_classification!(&value, &probe, true));
    assert!(panic.contains("has_classification predicate mismatch"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-different_namespace. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Actual method and independent optional pair observations agree for different_namespace; B fixed independently.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_different_namespace_success() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("other", "failure");
    let _: () = crate::error_has_classification!(&value, &probe, false);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-different_namespace_wrong_bool. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Opposite B fails named predicate condition for different_namespace.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_different_namespace_wrong_bool_error() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("other", "failure");
    let panic = panic_text(|| crate::error_has_classification!(&value, &probe, true));
    assert!(panic.contains("has_classification predicate mismatch"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-different_code. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Actual method and independent optional pair observations agree for different_code; B fixed independently.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_different_code_success() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("example", "other");
    let _: () = crate::error_has_classification!(&value, &probe, false);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-different_code_wrong_bool. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Opposite B fails named predicate condition for different_code.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_different_code_wrong_bool_error() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("example", "other");
    let panic = panic_text(|| crate::error_has_classification!(&value, &probe, true));
    assert!(panic.contains("has_classification predicate mismatch"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_has_classification; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-19-negative_probe_is_present. Role: test. Test size: SM.
/// Public interface: crate::error_has_classification!.
/// Logical path: Different Some yields false probe while exact optional state is still Some; no absence claim.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_has_classification_negative_probe_is_present_success() {
    let actual_pair = pair("example", "failure");
    let value = classified(&actual_pair);
    let probe = pair("example", "other");
    crate::error_has_classification!(&value, &probe, false);
    crate::error_classification_matches!(&value, Some(&actual_pair));
    assert!(value.classification().is_some());
}
