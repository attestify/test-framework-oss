//! Verifies `classification_matches!` through its public crate-root interface.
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

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_normal_capture_success() {
    let value = pair("example", "failure");
    let _other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let _: () = crate::classification_matches!(tracked(&trace,"P",&value), namespace: tracked(&trace,"N",value.namespace()), code: tracked(&trace,"D",value.code()));
    assert_eq!(*trace.borrow(), vec!["P", "N", "D"]);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_mismatch_capture_error() {
    let value = pair("example", "failure");
    let _other = pair("example", "failure");
    let wrong = pair("other", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_matches!(tracked(&trace,"P",&value), namespace: tracked(&trace,"N",wrong.namespace()), code: tracked(&trace,"D",value.code()));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification namespace mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["P", "N", "D"]);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-panic_in_p. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Panic in operand P propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_panic_in_p_error() {
    let value = pair("example", "failure");
    let _other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_matches!(operand_panic(&trace,"P",&value), namespace: tracked(&trace,"N",value.namespace()), code: tracked(&trace,"D",value.code()));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["P"]);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-panic_in_n. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Panic in operand N propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_panic_in_n_error() {
    let value = pair("example", "failure");
    let _other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_matches!(tracked(&trace,"P",&value), namespace: operand_panic(&trace,"N",value.namespace()), code: tracked(&trace,"D",value.code()));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["P", "N"]);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-panic_in_d. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Panic in operand D propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_panic_in_d_error() {
    let value = pair("example", "failure");
    let _other = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::classification_matches!(tracked(&trace,"P",&value), namespace: tracked(&trace,"N",value.namespace()), code: operand_panic(&trace,"D",value.code()));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["P", "N", "D"]);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_borrow_preserved_success() {
    let value = pair("example", "failure");
    let expected_namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed namespace/component are valid");
    let expected_code = OriginCode::try_new("failure").expect("fixed code is valid");
    crate::classification_matches!(&value,namespace:&expected_namespace,code:&expected_code);
    let p = panic_text(
        || crate::classification_matches!(&value,namespace:&expected_namespace,code:&OriginCode::try_new("other").expect("fixed contrast code is valid")),
    );
    assert!(p.contains("classification code mismatch"));
    assert_eq!(value.namespace(), &expected_namespace);
    assert_eq!(value.code(), &expected_code);
    assert_eq!(expected_code.as_str(), "failure");
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-direct_pair. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Direct actual constructor/static/definition pair against separately fixed typed namespace/code; no synthetic Error.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_direct_pair_success() {
    let value = pair("example", "failure");
    let expected_namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed namespace/component are valid");
    let expected_code = OriginCode::try_new("failure").expect("fixed code is valid");
    crate::classification_matches!(&value,namespace:&expected_namespace,code:&expected_code);
    let p = panic_text(
        || crate::classification_matches!(&value,namespace:&expected_namespace,code:&OriginCode::try_new("other").expect("fixed contrast code is valid")),
    );
    assert!(p.contains("classification code mismatch"));
    assert_eq!(value.namespace(), &expected_namespace);
    assert_eq!(value.code(), &expected_code);
    assert_eq!(expected_code.as_str(), "failure");
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-witness_once. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Definition/witness output retrieval occurs once; use retained returned pair with independent N/D, not a second retrieval.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_witness_once_success() {
    let value = pair("example", "failure");
    let expected_namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed namespace/component are valid");
    let expected_code = OriginCode::try_new("failure").expect("fixed code is valid");
    let calls = std::cell::Cell::new(0);
    let witness = || {
        calls.set(calls.get() + 1);
        &value
    };
    crate::classification_matches!(witness(),namespace:&expected_namespace,code:&expected_code);
    assert_eq!(calls.get(), 1);
    assert_eq!(value.namespace(), &expected_namespace);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-namespace_mismatch. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Only namespace differs; correct specified label/precedence.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_namespace_mismatch_error() {
    let value = pair("example", "failure");
    let expected_namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed namespace/component are valid");
    let expected_code = OriginCode::try_new("failure").expect("fixed code is valid");
    let wrong = OriginNamespace::try_new("other", Origin::Kernel("error"))
        .expect("fixed contrast namespace is valid");
    let p =
        panic_text(|| crate::classification_matches!(&value,namespace:&wrong,code:&expected_code));
    assert!(p.contains("classification namespace mismatch"));
    assert_eq!(value.namespace(), &expected_namespace);
    assert_eq!(value.code(), &expected_code);
}

/// Technical API: assertion entry classification_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-12-code_mismatch. Role: test. Test size: SM.
/// Public interface: crate::classification_matches!.
/// Logical path: Only code differs; correct specified label/precedence.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn classification_matches_code_mismatch_error() {
    let value = pair("example", "failure");
    let expected_namespace = OriginNamespace::try_new("example", Origin::Kernel("error"))
        .expect("fixed namespace/component are valid");
    let expected_code = OriginCode::try_new("failure").expect("fixed code is valid");
    let wrong = OriginCode::try_new("other").expect("fixed contrast code is valid");
    let p = panic_text(
        || crate::classification_matches!(&value,namespace:&expected_namespace,code:&wrong),
    );
    assert!(p.contains("classification code mismatch"));
    assert_eq!(value.namespace(), &expected_namespace);
    assert_eq!(value.code(), &expected_code);
}
