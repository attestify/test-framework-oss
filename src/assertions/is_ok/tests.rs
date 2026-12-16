//! Verifies `is_ok!` through its public crate-root interface.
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

/// Technical API: assertion entry is_ok; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-20-owned_value. Role: test. Test size: SM.
/// Public interface: crate::is_ok!.
/// Logical path: Owned Ok returns exact generic scalar/payload value and type, rather than unit.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn is_ok_owned_value_success() {
    let result: Result<u8, u8> = Ok(7);
    let selected: u8 = crate::is_ok!(result);
    assert_eq!(selected, 7);
}

/// Technical API: assertion entry is_ok; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-20-borrowed_identity. Role: test. Test size: SM.
/// Public interface: crate::is_ok!.
/// Logical path: Borrowed original Result yields identical selected borrow and original Result stays usable.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn is_ok_borrowed_identity_success() {
    let result: Result<String, String> = Ok(String::from("payload"));
    let expected = match &result {
        Ok(v) => v,
        _ => panic!("fixed fixture branch"),
    };
    let selected: &String = crate::is_ok!(&result);
    assert!(std::ptr::eq(selected, expected));
    assert_eq!(selected, "payload");
    assert!(result.is_ok());
}

/// Technical API: assertion entry is_ok; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-20-wrong_branch. Role: test. Test size: SM.
/// Public interface: crate::is_ok!.
/// Logical path: Opposite branch panics with own old prefix; Err payload Debug rendered.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn is_ok_wrong_branch_error() {
    let result: Result<Box<dyn FnOnce()>, &str> = Err("diagnostic payload");
    let p = panic_text(|| {
        let _ = crate::is_ok!(&result);
    });
    assert!(p.starts_with("An Ok was expected, although an Error was returned:"));
    assert!(p.contains("diagnostic payload"));
    assert!(p.contains('"'));
    assert!(result.is_err());
}

/// Technical API: assertion entry is_ok; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-20-result_once. Role: test. Test size: SM.
/// Public interface: crate::is_ok!.
/// Logical path: Only RS evaluated once on either branch; no inner Result selection/conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn is_ok_result_once_success() {
    let trace = RefCell::new(Vec::new());
    let success: Result<u8, u8> = Ok(7);
    assert_eq!(*crate::is_ok!(tracked(&trace, "R", &success)), 7);
    assert_eq!(*trace.borrow(), vec!["R"]);
    trace.borrow_mut().clear();
    let wrong: Result<u8, u8> = Err(8);
    let _ = panic_text(|| {
        let _ = crate::is_ok!(tracked(&trace, "R", &wrong));
    });
    assert_eq!(*trace.borrow(), vec!["R"]);
}

/// Technical API: assertion entry is_ok; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-20-nested_payload. Role: test. Test size: SM.
/// Public interface: crate::is_ok!.
/// Logical path: Selected payload may itself be Result and is returned unchanged.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn is_ok_nested_payload_success() {
    let inner: Result<u8, &str> = Err("inner");
    let outer: Result<Result<u8, &str>, Result<u8, &str>> = Ok(inner);
    let selected: Result<u8, &str> = crate::is_ok!(outer);
    assert_eq!(selected, Err("inner"));
}
