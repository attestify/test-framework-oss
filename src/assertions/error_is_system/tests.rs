//! Verifies `error_is_system!` through its public crate-root interface.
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
use kernel_oss_current::error::{Audience, Error, Kind};
const TEXT: &str = "prefix body suffix";
/// Builds an unclassified 0.8 User/InvalidInput Error with the fixed TEXT message.
/// The public infallible constructor supplies deterministic setup; test expectations
/// and the assertion outcome remain visible in each test.
fn error() -> Error {
    Error::for_user(Kind::InvalidInput, TEXT)
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_normal_capture_success() {
    let value = error();
    let trace = RefCell::new(Vec::new());
    let _: () = crate::error_is_system!(tracked(&trace, "E", &value), tracked(&trace, "B", false));
    assert_eq!(*trace.borrow(), vec!["E", "B"]);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_mismatch_capture_error() {
    let value = error();
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_is_system!(tracked(&trace, "E", &value), tracked(&trace, "B", true));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("is_system predicate mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["E", "B"]);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-panic_in_e. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Panic in operand E propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_panic_in_e_error() {
    let value = error();
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_is_system!(
            operand_panic(&trace, "E", &value),
            tracked(&trace, "B", false)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E"]);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-panic_in_b. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Panic in operand B propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_panic_in_b_error() {
    let value = error();
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_is_system!(
            tracked(&trace, "E", &value),
            operand_panic(&trace, "B", false)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "B"]);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_borrow_preserved_success() {
    let value = error();
    crate::error_is_system!(&value, false);
    let panic = panic_text(|| crate::error_is_system!(&value, true));
    assert!(panic.contains("predicate mismatch"));
    assert_eq!(value.kind, Kind::InvalidInput);
    assert_eq!(value.audience, Audience::User);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-expected_true. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Actual named method returns independently expected true for corresponding User/System audience.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_expected_true_success() {
    let value = Error::new(Audience::System, Kind::InvalidInput, TEXT);
    assert_eq!(value.audience, Audience::System);
    let _: () = crate::error_is_system!(&value, true);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-opposite_true. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Opposite expected bool fails with correct named predicate label.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_opposite_true_error() {
    let value = Error::new(Audience::User, Kind::InvalidInput, TEXT);
    assert_eq!(value.audience, Audience::User);
    let panic = panic_text(|| crate::error_is_system!(&value, true));
    assert!(panic.contains("is_system predicate mismatch"));
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-expected_false. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Actual named method returns independently expected false for corresponding User/System audience.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_expected_false_success() {
    let value = Error::new(Audience::User, Kind::InvalidInput, TEXT);
    assert_eq!(value.audience, Audience::User);
    let _: () = crate::error_is_system!(&value, false);
}

/// Technical API: assertion entry error_is_system; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-18-opposite_false. Role: test. Test size: SM.
/// Public interface: crate::error_is_system!.
/// Logical path: Opposite expected bool fails with correct named predicate label.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_is_system_opposite_false_error() {
    let value = Error::new(Audience::System, Kind::InvalidInput, TEXT);
    assert_eq!(value.audience, Audience::System);
    let panic = panic_text(|| crate::error_is_system!(&value, false));
    assert!(panic.contains("is_system predicate mismatch"));
}
