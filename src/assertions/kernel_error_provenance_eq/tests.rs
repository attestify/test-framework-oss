//! Verifies `kernel_error_provenance_eq!` through its public crate-root interface.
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
use kernel_oss::error::{Error, Kind};
const TEXT: &str = "prefix body suffix";
/// Builds an unclassified legacy 0.4 System/GatewayError with the supplied text.
/// The public Error constructor accepts any message; this sets up the Err payload
/// while each test independently chooses its expected fields and message rule.
fn error(message: &str) -> Error {
    Error::for_system(Kind::GatewayError, message)
}
use kernel_oss::error::{
    ErrorProvenanceCode, ErrorProvenanceDescriptor, ErrorProvenanceNamespace,
    ErrorProvenanceSchemaVersion,
};
/// Builds a real legacy 0.4 descriptor from fixed valid namespace/schema/code inputs.
/// Callers use bounded namespace/code literals and nonzero schema values accepted
/// by the public validators; these fixture preconditions justify the expects.
fn descriptor(namespace: &str, schema: u16, code: &str) -> ErrorProvenanceDescriptor {
    ErrorProvenanceDescriptor::new(
        ErrorProvenanceNamespace::try_new(namespace)
            .expect("test namespace literals use the valid fixed dotted format"),
        ErrorProvenanceSchemaVersion::try_new(schema).expect("test schema literals are nonzero"),
        ErrorProvenanceCode::try_new(code)
            .expect("test code literals use valid bounded snake case"),
    )
}
/// Attaches the supplied valid legacy descriptor as current, with no origin.
/// The fresh public System/GatewayError has no provenance, so the public 0.4
/// attachment succeeds. Tests keep their expected current/origin values separate.
fn attached(current: &ErrorProvenanceDescriptor) -> Error {
    error(TEXT)
        .try_with_attached_provenance(current.clone())
        .expect("fixed direct source has no provenance")
}
/// Builds legacy 0.4 provenance with the supplied current and original descriptors.
/// The public attached fixture has a current descriptor but no prior origin;
/// public derivation therefore retains that original and accepts the new current.
fn derived(current: &ErrorProvenanceDescriptor, origin: &ErrorProvenanceDescriptor) -> Error {
    attached(origin)
        .try_with_derived_provenance(current.clone())
        .expect("fixed attached source has no prior origin")
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-attached. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Actual 0.4 attached current/no-origin pair matches independent complete typed descriptor.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_attached_success() {
    let current = descriptor("example.framework", 1, "current_fault");
    let _origin = descriptor("example.framework", 1, "origin_fault");
    let result: Result<(), Error> = Err(attached(&current));
    crate::kernel_error_provenance_eq!(&result, &current, None);
    assert_eq!(current.namespace().as_str(), "example.framework");
    assert_eq!(current.code().as_str(), "current_fault");
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-derived. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Actual 0.4 derived current/Some-origin matches both independent typed descriptors.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_derived_success() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    crate::kernel_error_provenance_eq!(&result, &current, Some(&origin));
    assert_eq!(current.namespace().as_str(), "example.framework");
    assert_eq!(current.code().as_str(), "current_fault");
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-current_namespace_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent current_namespace contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_current_namespace_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("other.framework", 1, "current_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &wrong, Some(&origin)));
    assert_eq!(
        p,
        "kernel error provenance assertion current descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-current_schema_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent current_schema contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_current_schema_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("example.framework", 2, "current_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &wrong, Some(&origin)));
    assert_eq!(
        p,
        "kernel error provenance assertion current descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-current_code_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent current_code contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_current_code_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("example.framework", 1, "other_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &wrong, Some(&origin)));
    assert_eq!(
        p,
        "kernel error provenance assertion current descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-origin_absent_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent origin_absent contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_origin_absent_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &current, None));
    assert_eq!(
        p,
        "kernel error provenance assertion origin descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-origin_unexpected_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent origin_unexpected contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_origin_unexpected_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("example.framework", 1, "unexpected_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &current, Some(&wrong)));
    assert_eq!(
        p,
        "kernel error provenance assertion origin descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-origin_namespace_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent origin_namespace contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_origin_namespace_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("other.framework", 1, "origin_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &current, Some(&wrong)));
    assert_eq!(
        p,
        "kernel error provenance assertion origin descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-origin_schema_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent origin_schema contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_origin_schema_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("example.framework", 2, "origin_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &current, Some(&wrong)));
    assert_eq!(
        p,
        "kernel error provenance assertion origin descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-origin_code_mismatch. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Independent origin_code contrast produces the actual fixed legacy category/order.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_origin_code_mismatch_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("example.framework", 1, "other_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let p = panic_text(|| crate::kernel_error_provenance_eq!(&result, &current, Some(&wrong)));
    assert_eq!(
        p,
        "kernel error provenance assertion origin descriptor does not match."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-missing_provenance. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Actual missing provenance fails before either expected descriptor expression.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_missing_provenance_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let result: Result<(), Error> = Err(error(TEXT));
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::kernel_error_provenance_eq!(
            tracked(&trace, "R", &result),
            tracked(&trace, "C", &current),
            tracked(&trace, "O", Some(&origin))
        )
    });
    assert_eq!(*trace.borrow(), vec!["R"]);
    assert_eq!(
        p,
        "kernel error provenance assertion expected provenance, but provenance was absent."
    );
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-wrong_ok. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: Wrong Ok fails unformatted; descriptors skipped; unrelated Ok payload needs no Debug.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_wrong_ok_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let result: Result<Box<dyn FnOnce()>, Error> = Ok(Box::new(|| {}));
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::kernel_error_provenance_eq!(
            tracked(&trace, "R", &result),
            tracked(&trace, "C", &current),
            tracked(&trace, "O", Some(&origin))
        )
    });
    assert_eq!(*trace.borrow(), vec!["R"]);
    assert_eq!(
        p,
        "kernel error provenance assertion expected Err(Error), received Ok."
    );
}

/// Technical API: assertion entry kernel_error_provenance_eq; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-06-descriptor_capture. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_provenance_eq!.
/// Logical path: After Err/presence, CURRENT then ORIGIN captured once before comparisons; current mismatch still has captured origin; original inputs retained.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_provenance_eq_descriptor_capture_success() {
    let current = descriptor("example.framework", 1, "current_fault");
    let origin = descriptor("example.framework", 1, "origin_fault");
    let wrong = descriptor("other.framework", 1, "current_fault");
    let result: Result<(), Error> = Err(derived(&current, &origin));
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::kernel_error_provenance_eq!(
            tracked(&trace, "R", &result),
            tracked(&trace, "C", &wrong),
            tracked(&trace, "O", Some(&origin))
        )
    });
    assert_eq!(*trace.borrow(), vec!["R", "C", "O"]);
    assert_eq!(
        p,
        "kernel error provenance assertion current descriptor does not match."
    );
    assert_eq!(current.code().as_str(), "current_fault");
    assert_eq!(origin.code().as_str(), "origin_fault");
    assert!(result.is_err());
}
