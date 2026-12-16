//! Verifies `kernel_error_has_no_provenance!` through its public crate-root interface.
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

/// Technical API: assertion entry kernel_error_has_no_provenance; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-05-absent. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_has_no_provenance!.
/// Logical path: Real0.4 Err with no provenance passes; outer fields irrelevant.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_has_no_provenance_absent_success() {
    let result: Result<(), Error> = Err(error("outer text is irrelevant"));
    let _: () = crate::kernel_error_has_no_provenance!(&result);
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_has_no_provenance; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-05-present. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_has_no_provenance!.
/// Logical path: Present provenance yields inherited fixed presence failure.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_has_no_provenance_present_error() {
    let current = descriptor("example.framework", 1, "current_fault");
    let _origin = descriptor("example.framework", 1, "origin_fault");
    let result: Result<(), Error> = Err(attached(&current));
    let p = panic_text(|| crate::kernel_error_has_no_provenance!(&result));
    assert_eq!(
        p,
        "kernel error provenance assertion expected no provenance, but provenance was present."
    );
    assert!(result.is_err());
}

/// Technical API: assertion entry kernel_error_has_no_provenance; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-05-wrong_ok. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_has_no_provenance!.
/// Logical path: Wrong Ok preserves fixed unformatted branch panic and supports ordinary non-Debug/non-Clone payload.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_has_no_provenance_wrong_ok_error() {
    let result: Result<Box<dyn FnOnce()>, Error> = Ok(Box::new(|| {}));
    let p = panic_text(|| crate::kernel_error_has_no_provenance!(&result));
    assert_eq!(
        p,
        "kernel error provenance assertion expected Err(Error), received Ok."
    );
    assert!(result.is_ok());
}

/// Technical API: assertion entry kernel_error_has_no_provenance; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-05-result_once. Role: test. Test size: SM.
/// Public interface: crate::kernel_error_has_no_provenance!.
/// Logical path: Exactly one RS evaluation; original borrowed Result retained on success/caught mismatch.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
#[allow(deprecated)]
fn kernel_error_has_no_provenance_result_once_success() {
    let current = descriptor("example.framework", 1, "current_fault");
    let _origin = descriptor("example.framework", 1, "origin_fault");
    let trace = RefCell::new(Vec::new());
    let absent: Result<(), Error> = Err(error(TEXT));
    crate::kernel_error_has_no_provenance!(tracked(&trace, "R", &absent));
    assert_eq!(*trace.borrow(), vec!["R"]);
    trace.borrow_mut().clear();
    let present: Result<(), Error> = Err(attached(&current));
    let p = panic_text(|| crate::kernel_error_has_no_provenance!(tracked(&trace, "R", &present)));
    assert_eq!(*trace.borrow(), vec!["R"]);
    assert!(p.contains("provenance was present"));
    assert!(absent.is_err() && present.is_err());
}
