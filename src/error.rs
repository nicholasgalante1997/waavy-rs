use anyhow::anyhow;

pub type Result<T> = anyhow::Result<T>;

pub type Error = anyhow::Error;

pub mod errors {
    use super::*;
    
    /// Create an error for when the Waavy executable is not found
    pub fn executable_not_found(path: &str) -> anyhow::Error {
        anyhow!("Waavy executable not found. Path checked: {}", path)
    }
    
    /// Create an error for when a component file is not found
    pub fn component_not_found(path: &str) -> anyhow::Error {
        anyhow!("Component file not found: {}", path)
    }
    
    /// Create an error for when the Waavy process fails
    pub fn process_failed(code: i32, stderr: &str) -> anyhow::Error {
        anyhow!("Waavy process failed with exit code {}: {}", code, stderr)
    }
    
    /// Create an error for timeout situations
    pub fn timeout() -> anyhow::Error {
        anyhow!("Timeout waiting for Waavy process")
    }
    
    /// Add context about process startup failure
    pub fn process_start_context() -> &'static str {
        "Failed to start Waavy process"
    }
    
    /// Add context about stream reading failure
    pub fn stream_read_context() -> &'static str {
        "Failed to read stream from Waavy output"
    }
    
    /// Add context about UTF-8 conversion failure
    pub fn utf8_context() -> &'static str {
        "Invalid UTF-8 in Waavy output"
    }
}