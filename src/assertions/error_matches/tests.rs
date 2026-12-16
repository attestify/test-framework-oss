//! Verifies `error_matches!` through its public crate-root interface.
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

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-normal_capture. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Every supplied operand reached once in written order before comparison; normal unit return; use test-owned order/counters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_normal_capture_success() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let _: () = crate::error_matches!(tracked(&trace,"E",&value), kind: tracked(&trace,"K",Kind::InvalidInput), audience: tracked(&trace,"A",Audience::User), message: tracked(&trace,"M",TEXT), classification: tracked(&trace,"C",None::<&Classification>));
    assert_eq!(*trace.borrow(), vec!["E", "K", "A", "M", "C"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-mismatch_capture. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Intended mismatch still captures all supplied operands once before comparison; formatting never repeats them.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_mismatch_capture_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_matches!(tracked(&trace,"E",&value), kind: tracked(&trace,"K",Kind::NotFound), audience: tracked(&trace,"A",Audience::User), message: tracked(&trace,"M",TEXT), classification: tracked(&trace,"C",None::<&Classification>));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("kind field mismatch"), "{p}");
    assert_eq!(*trace.borrow(), vec!["E", "K", "A", "M", "C"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-panic_in_e. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Panic in operand E propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_panic_in_e_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_matches!(operand_panic(&trace,"E",&value), kind: tracked(&trace,"K",Kind::InvalidInput), audience: tracked(&trace,"A",Audience::User), message: tracked(&trace,"M",TEXT), classification: tracked(&trace,"C",None::<&Classification>));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-panic_in_k. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Panic in operand K propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_panic_in_k_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_matches!(tracked(&trace,"E",&value), kind: operand_panic(&trace,"K",Kind::InvalidInput), audience: tracked(&trace,"A",Audience::User), message: tracked(&trace,"M",TEXT), classification: tracked(&trace,"C",None::<&Classification>));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "K"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-panic_in_a. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Panic in operand A propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_panic_in_a_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_matches!(tracked(&trace,"E",&value), kind: tracked(&trace,"K",Kind::InvalidInput), audience: operand_panic(&trace,"A",Audience::User), message: tracked(&trace,"M",TEXT), classification: tracked(&trace,"C",None::<&Classification>));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "K", "A"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-panic_in_m. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Panic in operand M propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_panic_in_m_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_matches!(tracked(&trace,"E",&value), kind: tracked(&trace,"K",Kind::InvalidInput), audience: tracked(&trace,"A",Audience::User), message: operand_panic(&trace,"M",TEXT), classification: tracked(&trace,"C",None::<&Classification>));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "K", "A", "M"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-panic_in_c. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Panic in operand C propagates unchanged, prevents later operands and any assertion conversion.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_panic_in_c_error() {
    let value = error();
    let _probe = pair("example", "failure");
    let trace = RefCell::new(Vec::new());
    let p = panic_text(|| {
        crate::error_matches!(tracked(&trace,"E",&value), kind: tracked(&trace,"K",Kind::InvalidInput), audience: tracked(&trace,"A",Audience::User), message: tracked(&trace,"M",TEXT), classification: operand_panic(&trace,"C",None::<&Classification>));
    });
    assert_eq!(p, "operand marker");
    assert_eq!(*trace.borrow(), vec!["E", "K", "A", "M", "C"]);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-borrow_preserved. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Actual Error/pair/typed expected bindings and String where applicable remain usable after normal return and caught mismatch; no forced macro clone.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_borrow_preserved_success() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let expected_message = String::from(TEXT);
    let expected_kind = Kind::InvalidInput;
    let expected_audience = Audience::User;
    let expected_classification = Some(&probe);
    crate::error_matches!(&value, kind: expected_kind, audience: expected_audience, message: expected_message, classification: expected_classification);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "wrong", classification: Some(&probe));
    });
    assert!(p.contains("message field mismatch"));
    assert_eq!(value.kind, Kind::InvalidInput);
    assert_eq!(value.audience, Audience::User);
    assert_eq!(value.message, TEXT);
    assert_eq!(expected_message, TEXT);
    assert_eq!(probe.code().as_str(), "failure");
    assert_eq!(
        value
            .classification()
            .expect("known attached fixture")
            .code(),
        probe.code()
    );
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-kind_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent kind mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_kind_mismatch_error() {
    let value = error();
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::NotFound, audience: Audience::User, message: TEXT, classification: None);
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("kind field mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-audience_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent audience mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_audience_mismatch_error() {
    let value = error();
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::System, message: TEXT, classification: None);
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("audience field mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-message_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent message mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_message_mismatch_error() {
    let value = error();
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "wrong", classification: None);
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("message field mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-presence_expected_none_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent presence_expected_none mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_presence_expected_none_mismatch_error() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: None);
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification presence mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-presence_expected_some_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent presence_expected_some mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_presence_expected_some_mismatch_error() {
    let probe = pair("example", "failure");
    let value = error();
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: Some(&probe));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification presence mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-namespace_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent namespace mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_namespace_mismatch_error() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let wrong = pair("other", "failure");
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: Some(&wrong));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification namespace mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-code_mismatch. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Independent code mismatch yields first specified field/presence/pair label and expected/observed values.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_code_mismatch_error() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    let wrong = pair("example", "other");
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: Some(&wrong));
    });
    assert!(p.starts_with("kernel error assertion:"));
    assert!(p.contains("classification code mismatch"), "{p}");
    assert!(p.contains("expected") && p.contains("observed"));
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-complete_none. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Actual direct Error matches independently fixed K/A/M and none state through public fields and getters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_complete_none_success() {
    let value = error();
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: None);
    assert_eq!(value.kind, Kind::InvalidInput);
    assert_eq!(value.audience, Audience::User);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-complete_some. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Actual direct Error matches independently fixed K/A/M and some state through public fields and getters.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_complete_some_success() {
    let probe = pair("example", "failure");
    let value = classified(&probe);
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: Some(&probe));
    assert_eq!(value.kind, Kind::InvalidInput);
    assert_eq!(value.audience, Audience::User);
    assert_eq!(value.message, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-original_err. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Select borrow from real retained original_err once, compare independent expectations and retain original result.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_original_err_success() {
    let original = Error::builder().try_build();
    let selected = crate::is_error!(&original);
    crate::error_matches!(selected, kind: Kind::InvalidInput, audience: Audience::System, message: "Error audience is required.", classification: None);
    assert!(original.is_err());
    assert_eq!(
        crate::is_error!(&original).message(),
        "Error audience is required."
    );
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-builder_ok. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Select borrow from real retained builder_ok once, compare independent expectations and retain original result.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_builder_ok_success() {
    let probe = pair("example", "failure");
    let original = Error::builder()
        .user()
        .kind(Kind::InvalidInput)
        .message(TEXT)
        .classification(&probe)
        .try_build();
    let selected = crate::is_ok!(&original);
    crate::error_matches!(selected, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: Some(&probe));
    assert!(original.is_ok());
    assert_eq!(crate::is_ok!(&original).message(), TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-attachment_ok. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Select borrow from real retained attachment_ok once, compare independent expectations and retain original result.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_attachment_ok_success() {
    let probe = pair("example", "failure");
    let source = error();
    let original = source.try_with_attached_classification(probe.clone());
    assert!(source.classification().is_none());
    let selected = crate::is_ok!(&original);
    crate::error_matches!(selected, kind: Kind::InvalidInput, audience: Audience::User, message: TEXT, classification: Some(&probe));
    assert!(original.is_ok());
    assert_eq!(crate::is_ok!(&original).message(), TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-exact_empty. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Exact empty message preserved/escaped and not normalized.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_exact_empty_success() {
    let value = Error::for_user(Kind::InvalidInput, "");
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "", classification: None);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert!(p.contains("observed"));
    assert_eq!(value.message, "");
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-exact_whitespace. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Exact whitespace message preserved/escaped and not normalized.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_exact_whitespace_success() {
    let value = Error::for_user(Kind::InvalidInput, " \t ");
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: " \t ", classification: None);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert!(p.contains("observed"));
    assert_eq!(value.message, " \t ");
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-exact_control_newline. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Exact control_newline message preserved/escaped and not normalized.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_exact_control_newline_success() {
    let value = Error::for_user(Kind::InvalidInput, "line\n\t\0\u{1}");
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "line\n\t\0\u{1}", classification: None);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert!(p.contains("observed"));
    assert_eq!(value.message, "line\n\t\0\u{1}");
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-exact_unicode. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Exact unicode message preserved/escaped and not normalized.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_exact_unicode_success() {
    let value = Error::for_user(Kind::InvalidInput, "café 🦀");
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "café 🦀", classification: None);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert!(p.contains("observed"));
    assert_eq!(value.message, "café 🦀");
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-expected_str. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Expected str accepted without moving/converting the caller String lvalue.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_expected_str_success() {
    let value = error();
    let expected = String::from(TEXT);
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: expected.as_str(), classification: None);
    assert_eq!(expected, TEXT);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert_eq!(expected, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-expected_string_lvalue. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Expected string_lvalue accepted without moving/converting the caller String lvalue.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_expected_string_lvalue_success() {
    let value = error();
    let expected = String::from(TEXT);
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: expected, classification: None);
    assert_eq!(expected, TEXT);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert_eq!(expected, TEXT);
}

/// Technical API: assertion entry error_matches; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-U-11-expected_string_borrow. Role: test. Test size: SM.
/// Public interface: crate::error_matches!.
/// Logical path: Expected string_borrow accepted without moving/converting the caller String lvalue.
/// Expected: independently selected return/panic, typed public values and supplied-expression observations; no source-review verdict.
#[test]
fn error_matches_expected_string_borrow_success() {
    let value = error();
    let expected = String::from(TEXT);
    crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: &expected, classification: None);
    assert_eq!(expected, TEXT);
    let p = panic_text(|| {
        crate::error_matches!(&value, kind: Kind::InvalidInput, audience: Audience::User, message: "different", classification: None);
    });
    assert!(p.contains("message field mismatch"));
    assert_eq!(expected, TEXT);
}
