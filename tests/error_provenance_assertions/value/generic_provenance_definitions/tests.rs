//! Verifies the fixed fixture's test-crate interface and independently known descriptors.
use crate::error_provenance_assertions::value::generic_provenance_definitions::GenericProvenanceDefinitions;
use kernel_oss::error::ErrorProvenanceSchemaVersion;

/// Technical API: legacy provenance fixture; revision sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.
/// Case: TFO-FIXTURE-01; Role: test; Test size: SM.
/// Interface: fixed constructor/getters. Expected: independent namespace/schema/code values.
#[test]
fn generic_provenance_definitions_preserve_typed_descriptors_success() {
    let value = GenericProvenanceDefinitions::try_new()
        .expect("fixed namespace, nonzero schema and bounded codes are valid");
    let version = ErrorProvenanceSchemaVersion::try_new(1).expect("fixed schema one is nonzero");
    for (observed, expected_code) in [
        (value.current(), "current_fault"),
        (value.derived(), "derived_fault"),
        (value.unexpected(), "unexpected_fault"),
    ] {
        assert_eq!(observed.namespace().as_str(), "example.framework");
        assert_eq!(observed.schema_version(), version);
        assert_eq!(observed.code().as_str(), expected_code);
    }
}
