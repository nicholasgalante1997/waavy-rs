//! # Waavy-RS
//!
//! A Rust interface for [Waavy v0.1.6](https://github.com/nicholasgalante1997/waavy) - Server-side React rendering from non-JS environments.
//! 
//! Waavy allows you to render React components server-side without requiring a JavaScript runtime in your 
//! application. This crate provides both async and blocking interfaces for invoking the Waavy CLI and 
//! streaming the rendered markup.
//!
//! ## Quick Start
//!
//! ### Basic Rendering
//!
//! ```rust,no_run
//! use waavy_rs::WaavyRenderer;
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let renderer = WaavyRenderer::new();
//!     
//!     // Render a React component
//!     let html = renderer.render_to_string("./App.tsx").await?;
//!     println!("Rendered: {}", html);
//!     
//!     Ok(())
//! }
//! ```
//!
//! ### With Props and Caching
//!
//! ```rust,no_run
//! use waavy_rs::{WaavyRenderer, RenderOptions};
//! use serde_json::json;
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let renderer = WaavyRenderer::new()
//!         .props(json!({ "title": "Hello Rust!", "items": ["a", "b", "c"] }))?
//!         .cache("bunfs", "my-secret-key")
//!         .bootstrap(["./hydration.js"]);
//!     
//!     let html = renderer.render_to_string("./components/Page.tsx").await?;
//!     println!("Rendered: {}", html);
//!     
//!     Ok(())
//! }
//! ```
//!
//! ### Streaming
//!
//! ```rust,no_run
//! use waavy_rs::WaavyRenderer;
//! use futures::StreamExt;
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let renderer = WaavyRenderer::new();
//!     let mut stream = renderer.render("./App.tsx").await?;
//!     
//!     while let Some(chunk) = stream.next().await {
//!         print!("{}", chunk?);
//!     }
//!     
//!     Ok(())
//! }
//! ```

pub mod error;
pub mod renderer;
pub mod stream;

#[cfg(feature = "blocking")]
pub mod blocking;

// Re-export commonly used items
pub use error::{Error, Result};
pub use renderer::{WaavyRenderer, RenderOptions, OutputFormat, ErrorComponentConfig};
pub use stream::MarkupStream;

#[cfg(feature = "json")]
pub use renderer::WaavyJsonResponse;

#[cfg(feature = "blocking")]
pub use blocking::BlockingRenderer;