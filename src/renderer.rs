use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use anyhow::Context;
use crate::{Result, MarkupStream, error::errors};

#[cfg(feature = "json")]
use serde::{Deserialize, Serialize};

/// # Render Options
/// 
/// Used to configure the `waavy` executable's render action.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Path to the Waavy executable
    pub executable_path: String,
    /// Working directory for the Waavy process
    pub working_directory: Option<PathBuf>,
    /// Timeout for the rendering process
    pub timeout: Option<Duration>,
    /// Props to pass to the component
    pub props: Option<serde_json::Value>,
    /// Component name (defaults to "default")
    pub component_name: String,
    /// Bootstrap files for client-side hydration
    pub bootstrap: Vec<String>,
    /// Enable caching
    pub cache: bool,
    /// Cache type ("bunfs" or "bunsqlite3")
    pub cache_type: Option<String>,
    /// Cache key for encryption
    pub cache_key: Option<String>,
    /// Selector for client-side hydration
    pub selector: Option<String>,
    /// Props cache key for window assignment
    pub pcache_key: Option<String>,
    /// Output format
    pub output_format: OutputFormat,
    /// Error handling options
    pub error_component: Option<ErrorComponentConfig>,
    /// Maximum timeout in seconds
    pub max_timeout: Option<u32>,
    /// Progressive chunk size
    pub chunk_size: Option<u32>,
    /// Request object for loaders
    pub request: Option<serde_json::Value>,
}

/// Output format options
#[derive(Debug, Clone)]
pub enum OutputFormat {
    /// Stream output directly
    Stream,
    /// Collect output as string
    String,
    /// JSON serialized output
    Json,
    /// Named pipe output
    NamedPipe(PathBuf),
}

/// Error component configuration
#[derive(Debug, Clone)]
pub struct ErrorComponentConfig {
    pub path: String,
    pub component_name: Option<String>,
}

/// JSON response from Waavy when using serialized output
#[cfg(feature = "json")]
#[derive(Debug, Deserialize)]
pub struct WaavyJsonResponse {
    pub html: String,
    #[serde(rename = "exitCode")]
    pub exit_code: i32,
    pub props: serde_json::Value,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            executable_path: "waavy".to_string(),
            working_directory: std::env::current_dir().ok(),
            timeout: Some(Duration::from_secs(30)),
            props: None,
            component_name: "default".to_string(),
            bootstrap: Vec::new(),
            cache: false,
            cache_type: None,
            cache_key: None,
            selector: None,
            pcache_key: None,
            output_format: OutputFormat::Stream,
            error_component: None,
            max_timeout: None,
            chunk_size: None,
            request: None,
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
    
    /// Set props to pass to the component
    #[cfg(feature = "json")]
    pub fn props<T: Serialize>(mut self, props: T) -> Result<Self> {
        self.options.props = Some(serde_json::to_value(props)?);
        Ok(self)
    }
    
    /// Set props from a JSON string
    pub fn props_json<S: AsRef<str>>(mut self, props_json: S) -> Result<Self> {
        #[cfg(feature = "json")]
        {
            self.options.props = Some(serde_json::from_str(props_json.as_ref())?);
        }
        #[cfg(not(feature = "json"))]
        {
            anyhow::bail!("JSON feature not enabled");
        }
        Ok(self)
    }
    
    /// Set the component name to render
    pub fn component_name<S: AsRef<str>>(mut self, name: S) -> Self {
        self.options.component_name = name.as_ref().to_string();
        self
    }
    
    /// Add bootstrap files for client-side hydration
    pub fn bootstrap<I, S>(mut self, files: I) -> Self 
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.options.bootstrap = files
            .into_iter()
            .map(|s| s.as_ref().to_string())
            .collect();
        self
    }
    
    /// Enable caching with specified type and key
    pub fn cache<S: AsRef<str>>(mut self, cache_type: S, cache_key: S) -> Self {
        self.options.cache = true;
        self.options.cache_type = Some(cache_type.as_ref().to_string());
        self.options.cache_key = Some(cache_key.as_ref().to_string());
        self
    }
    
    /// Set the selector for client-side hydration
    pub fn selector<S: AsRef<str>>(mut self, selector: S) -> Self {
        self.options.selector = Some(selector.as_ref().to_string());
        self
    }
    
    /// Set output format
    pub fn output_format(mut self, format: OutputFormat) -> Self {
        self.options.output_format = format;
        self
    }
    
    /// Configure error component
    pub fn error_component<S: AsRef<str>>(mut self, path: S, component_name: Option<S>) -> Self {
        self.options.error_component = Some(ErrorComponentConfig {
            path: path.as_ref().to_string(),
            component_name: component_name.map(|s| s.as_ref().to_string()),
        });
        self
    }
    
    /// Set request data for component loaders
    #[cfg(feature = "json")]
    pub fn request<T: Serialize>(mut self, request: T) -> Result<Self> {
        self.options.request = Some(serde_json::to_value(request)?);
        Ok(self)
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
        
        if let Some(working_dir) = &self.options.working_directory {
            let full_path = working_dir.join(component_path);
            if !full_path.exists() {
                return Err(errors::component_not_found(component_path));
            }
        } else if !Path::new(component_path).exists() {
            return Err(errors::component_not_found(component_path));
        }
        
        // Setup command
        let mut cmd = Command::new(&self.options.executable_path);
        cmd.arg("render")
           .arg(component_path)
           .stdout(Stdio::piped())
           .stderr(Stdio::piped());
           
        // Add component name
        if self.options.component_name != "default" {
            cmd.arg("--name").arg(&self.options.component_name);
        }
        
        // Add props
        #[cfg(feature = "json")]
        if let Some(ref props) = self.options.props {
            cmd.arg("--props").arg(props.to_string());
        }
        
        // Add bootstrap files
        if !self.options.bootstrap.is_empty() {
            for file in &self.options.bootstrap {
                cmd.arg("--bootstrap");
                cmd.arg(file);
            }
        }
        
        // Add caching options
        if self.options.cache {
            cmd.arg("--cache");
            if let Some(ref cache_type) = self.options.cache_type {
                cmd.arg("--cache-type").arg(cache_type);
            }
            if let Some(ref cache_key) = self.options.cache_key {
                cmd.arg("--cache-key").arg(cache_key);
            }
        }
        
        // Add selector
        if let Some(ref selector) = self.options.selector {
            cmd.arg("--selector").arg(selector);
        }
        
        // Add props cache key
        if let Some(ref pcache_key) = self.options.pcache_key {
            cmd.arg("--pcache-key").arg(pcache_key);
        }
        
        // Add request data
        #[cfg(feature = "json")]
        if let Some(ref request) = self.options.request {
            cmd.arg("--request").arg(request.to_string());
        }
        
        // Add error component
        if let Some(ref error_config) = self.options.error_component {
            cmd.arg("--error-page-path").arg(&error_config.path);
            if let Some(ref component_name) = error_config.component_name {
                cmd.arg("--error-page-component-name").arg(component_name);
            }
        }
        
        // Add timeout
        if let Some(timeout) = self.options.max_timeout {
            cmd.arg("--max-timeout").arg(timeout.to_string());
        }
        
        // Add chunk size
        if let Some(chunk_size) = self.options.chunk_size {
            cmd.arg("--chunk").arg(chunk_size.to_string());
        }
        
        // Add output format specific options
        match &self.options.output_format {
            OutputFormat::String => {
                cmd.arg("--await");
            }
            OutputFormat::Json => {
                cmd.arg("--serialize").arg("json");
            }
            OutputFormat::NamedPipe(path) => {
                cmd.arg("--pipe").arg(path);
            }
            OutputFormat::Stream => {
                // Default streaming behavior
            }
        }
        
        // Set working directory if specified
        if let Some(working_dir) = &self.options.working_directory {
            cmd.current_dir(working_dir);
        }
        
        // Spawn the command process and capture stdout
        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                errors::executable_not_found(&self.options.executable_path)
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
    
    /// Render a component and return structured JSON response
    /// 
    /// This method uses Waavy's `--serialize json` option to get structured output
    /// including the HTML, exit code, and props.
    /// 
    /// # Examples
    /// 
    /// ```rust,no_run
    /// use waavy_rs::WaavyRenderer;
    /// 
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let renderer = WaavyRenderer::new();
    ///     let response = renderer.render_to_json("./App.tsx").await?;
    ///     println!("HTML: {}", response.html);
    ///     println!("Props: {}", response.props);
    ///     Ok(())
    /// }
    /// ```
    #[cfg(feature = "json")]
    pub async fn render_to_json<P: AsRef<str>>(&self, component_path: P) -> Result<WaavyJsonResponse> {
        // Create a temporary renderer with JSON output format
        let mut json_renderer = self.clone();
        json_renderer.options.output_format = OutputFormat::Json;
        
        let json_string = json_renderer.render_to_string(component_path).await?;
        let response: WaavyJsonResponse = serde_json::from_str(&json_string)
            .context("Failed to parse JSON response from Waavy")?;
        
        Ok(response)
    }
}

impl Default for WaavyRenderer {
    fn default() -> Self {
        Self::new()
    }
}