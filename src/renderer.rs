use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use anyhow::Context;
use crate::{Result, MarkupStream, error::errors};

/// Configuration options for rendering
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Path to the Waavy executable (defaults to "waavy")
    pub executable_path: String,
    /// Working directory for the Waavy process
    pub working_directory: Option<PathBuf>,
    /// Timeout for the rendering process
    pub timeout: Option<Duration>,
    /// Additional arguments to pass to Waavy
    pub additional_args: Vec<String>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            executable_path: "waavy".to_string(),
            working_directory: None,
            timeout: Some(Duration::from_secs(30)),
            additional_args: Vec::new(),
        }
    }
}

/// Main interface for rendering React components with Waavy
#[derive(Debug, Clone)]
pub struct WaavyRenderer {
    options: RenderOptions,
}

impl WaavyRenderer {
    /// Create a new renderer with default options
    pub fn new() -> Self {
        Self {
            options: RenderOptions::default(),
        }
    }
    
    /// Create a new renderer with custom options
    pub fn with_options(options: RenderOptions) -> Self {
        Self { options }
    }
    
    /// Set the path to the Waavy executable
    pub fn executable_path<P: AsRef<str>>(mut self, path: P) -> Self {
        self.options.executable_path = path.as_ref().to_string();
        self
    }
    
    /// Set the working directory for the Waavy process
    pub fn working_directory<P: AsRef<Path>>(mut self, dir: P) -> Self {
        self.options.working_directory = Some(dir.as_ref().to_path_buf());
        self
    }
    
    /// Set a timeout for the rendering process
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.options.timeout = Some(timeout);
        self
    }
    
    /// Add additional arguments to pass to Waavy
    pub fn with_args<I, S>(mut self, args: I) -> Self 
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.options.additional_args = args
            .into_iter()
            .map(|s| s.as_ref().to_string())
            .collect();
        self
    }
    
    /// Render a React component and return a stream of markup chunks
    /// 
    /// # Arguments
    /// 
    /// * `component_path` - Path to the React component file (e.g., "./App.tsx")
    /// 
    /// # Returns
    /// 
    /// A `MarkupStream` that yields chunks of rendered HTML as they become available
    /// 
    /// # Examples
    /// 
    /// ```rust,no_run
    /// use waavy_rs::WaavyRenderer;
    /// use futures::StreamExt;
    /// 
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let renderer = WaavyRenderer::new();
    ///     let mut stream = renderer.render("./App.tsx").await?;
    ///     
    ///     while let Some(chunk) = stream.next().await {
    ///         print!("{}", chunk?);
    ///     }
    ///     
    ///     Ok(())
    /// }
    /// ```
    pub async fn render<P: AsRef<str>>(&self, component_path: P) -> Result<MarkupStream> {
        let component_path = component_path.as_ref();
        
        // Verify component file exists
        if let Some(working_dir) = &self.options.working_directory {
            let full_path = working_dir.join(component_path);
            if !full_path.exists() {
                return Err(errors::component_not_found(component_path));
            }
        } else if !Path::new(component_path).exists() {
            return Err(errors::component_not_found(component_path));
        }
        
        // Build command
        let mut cmd = Command::new(&self.options.executable_path);
        cmd.arg("render")
           .arg(component_path)
           .stdout(Stdio::piped())
           .stderr(Stdio::piped());
           
        // Add additional arguments
        for arg in &self.options.additional_args {
            cmd.arg(arg);
        }
        
        // Set working directory if specified
        if let Some(working_dir) = &self.options.working_directory {
            cmd.current_dir(working_dir);
        }
        
        // Spawn the process
        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                errors::executable_not_found()
            } else {
                anyhow::Error::from(e).context(errors::process_start_context())
            }
        })?;
        
        // Take stdout for streaming
        let stdout = child.stdout.take()
            .ok_or_else(|| anyhow::anyhow!("Failed to capture stdout")
                .context(errors::process_start_context()))?;
            
        Ok(MarkupStream::new(stdout, child, self.options.timeout))
    }
    
    /// Render a component and collect all output into a single String
    /// 
    /// This is a convenience method for cases where you want the complete rendered output
    /// rather than streaming chunks.
    /// 
    /// # Examples
    /// 
    /// ```rust,no_run
    /// use waavy_rs::WaavyRenderer;
    /// 
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let renderer = WaavyRenderer::new();
    ///     let html = renderer.render_to_string("./App.tsx").await?;
    ///     println!("Rendered HTML: {}", html);
    ///     Ok(())
    /// }
    /// ```
    pub async fn render_to_string<P: AsRef<str>>(&self, component_path: P) -> Result<String> {
        use futures::StreamExt;
        
        let mut stream = self.render(component_path).await?;
        let mut result = String::new();
        
        while let Some(chunk) = stream.next().await {
            result.push_str(&chunk?);
        }
        
        Ok(result)
    }
}

impl Default for WaavyRenderer {
    fn default() -> Self {
        Self::new()
    }
}