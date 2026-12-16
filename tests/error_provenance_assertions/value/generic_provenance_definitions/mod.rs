//! Test-owned fixed descriptor fixture through its narrow test-crate interface.
//! Role: implementation; technical API compatibility at sha256:6a009ccc8dbf0c2458f18ca1ee231fba7dc3aa30511dc6cd4d9cd776d1ac4937.

use kernel_oss::error::{
    Error, ErrorProvenanceCode, ErrorProvenanceDescriptor, ErrorProvenanceNamespace,
    ErrorProvenanceSchemaVersion,
};

/// Fixed test-owned namespace/schema/current/derived/contrasting descriptors.
pub(crate) struct GenericProvenanceDefinitions {
    current: ErrorProvenanceDescriptor,
    derived: ErrorProvenanceDescriptor,
    unexpected: ErrorProvenanceDescriptor,
}

impl GenericProvenanceDefinitions {
    #[allow(clippy::question_mark)]
    /// Constructs the fixed valid namespace, schema and three independent fixture codes.
    /// Returns the actual public Kernel construction failure if fixed setup is rejected.
    pub(crate) fn try_new() -> Result<Self, Error> {
        let namespace_result = ErrorProvenanceNamespace::try_new("example.framework");
        let namespace = match namespace_result {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let version_result = ErrorProvenanceSchemaVersion::try_new(1);
        let version = match version_result {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let current_code_result = ErrorProvenanceCode::try_new("current_fault");
        let current_code = match current_code_result {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let derived_code_result = ErrorProvenanceCode::try_new("derived_fault");
        let derived_code = match derived_code_result {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let unexpected_code_result = ErrorProvenanceCode::try_new("unexpected_fault");
        let unexpected_code = match unexpected_code_result {
            Ok(value) => value,
            Err(error) => return Err(error),
        };

        Ok(Self {
            current: ErrorProvenanceDescriptor::new(namespace.clone(), version, current_code),
            derived: ErrorProvenanceDescriptor::new(namespace.clone(), version, derived_code),
            unexpected: ErrorProvenanceDescriptor::new(namespace, version, unexpected_code),
        })
    }

    /// Borrows the independently fixed current descriptor.
    pub(crate) fn current(&self) -> &ErrorProvenanceDescriptor {
        &self.current
    }

    /// Borrows the independently fixed derived descriptor.
    pub(crate) fn derived(&self) -> &ErrorProvenanceDescriptor {
        &self.derived
    }

    /// Borrows the independently fixed contrasting descriptor.
    pub(crate) fn unexpected(&self) -> &ErrorProvenanceDescriptor {
        &self.unexpected
    }
}

#[cfg(test)]
mod tests;
