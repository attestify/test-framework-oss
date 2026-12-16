//! Verifies `classification_eq!` through its public crate-root interface.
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
use kernel_oss_current::error::{Classification, Origin, OriginCode, OriginNamespace};
/// Builds a real 0.8 Classification from a Kernel("error") namespace and code.
/// Callers supply fixed valid namespace/code literals; public try_new validation
/// must succeed for those fixtures. It makes no assertion about a tested macro.
fn pair(namespace: &str, code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new(namespace, Origin::Kernel("error")).expect("every test namespace literal and fixed Kernel error component obey the public bounded format"),
        OriginCode::try_new(code).expect("every test code literal obeys the public bounded format"),
    )
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_normal_capture_success() {
    let value = pair("example", "failure");
    let other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let _: () =
        crate::classification_eq!(tracked(&trace, "L", &value), tracked(&trace, "R", &other));
    assert_eq!(*trace.borrow(), vec!["L", "R"]);
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_mismatch_capture_error() {
    let value = pair("example", "failure");
    let other = pair("other", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_eq!(tracked(&trace, "L", &value), tracked(&trace, "R", &other));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification eq relation mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["L", "R"]);
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-panic_in_l. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Panic in operand L propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_panic_in_l_error() {
    let value = pair("example", "failure");
    let other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_eq!(
            operand_panic(&trace, "L", &value),
            tracked(&trace, "R", &other)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["L"]);
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-panic_in_r. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Panic in operand R propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_panic_in_r_error() {
    let value = pair("example", "failure");
    let other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_eq!(
            tracked(&trace, "L", &value),
            operand_panic(&trace, "R", &other)
        );
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["L", "R"]);
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_borrow_preserved_success() {
    let p = pair("example", "failure");
    let right = pair("example", "failure");
    assert_eq!(p.namespace().as_str(), right.namespace().as_str());
    assert_eq!(p.code().as_str(), "failure");
    crate::classification_eq!(&p, &right);
    let other = pair("other", "failure");
    let panic = panic_text(|| crate::classification_eq!(&p, &other));
    assert!(panic.contains("classification eq relation mismatch"));
    assert_eq!(p.code().as_str(), "failure");
    assert_eq!(right.code().as_str(), "failure");
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-equal_pairs. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Actual == on equal independently observed N/D, including static/runtime or returned pair.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_equal_pairs_success() {
    let p = pair("example", "failure");
    let right = pair("example", "failure");
    assert_eq!(p.namespace().as_str(), right.namespace().as_str());
    assert_eq!(p.code().as_str(), "failure");
    crate::classification_eq!(&p, &right);
    let other = pair("other", "failure");
    let panic = panic_text(|| crate::classification_eq!(&p, &other));
    assert!(panic.contains("classification eq relation mismatch"));
    assert_eq!(p.code().as_str(), "failure");
    assert_eq!(right.code().as_str(), "failure");
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-difference_namespace. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Only typed namespace differs; actual equality assertion fails.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_difference_namespace_error() {
    let p = pair("example", "failure");
    let right = pair("other", "failure");
    let panic = panic_text(|| crate::classification_eq!(&p, &right));
    assert!(panic.contains("classification eq relation mismatch"));
    assert!(panic.contains("first independent difference: namespace"));
}

/// Technical API: assertion entry classification_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-16-difference_code. Role: test. Test size: SM.
/// Public interface: crate::classification_eq!.
/// Logical path: Only typed code differs; actual equality assertion fails.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_eq_difference_code_error() {
    let p = pair("example", "failure");
    let right = pair("example", "other");
    let panic = panic_text(|| crate::classification_eq!(&p, &right));
    assert!(panic.contains("classification eq relation mismatch"));
    assert!(panic.contains("first independent difference: code"));
}
