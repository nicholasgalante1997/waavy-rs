//! # Waavy-RS
//!
//! A Rust interface for [Waavy](https://github.com/yourusername/waavy) - Server-side React rendering from non-JS environments.
//! 
//! Waavy allows you to render React components server-side without requiring a JavaScript runtime in your 
//! application. This crate provides both async and blocking interfaces for invoking the Waavy CLI and 
//! streaming the rendered markup.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use waavy_rs::WaavyRenderer;
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let renderer = WaavyRenderer::new();
//!     
//!     // Render a React component
//!     let mut stream = renderer.render("./App.tsx").await?;
//!     
//!     // Stream the rendered markup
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
pub use renderer::{WaavyRenderer, RenderOptions};
pub use stream::MarkupStream;

#[cfg(feature = "blocking")]
pub use blocking::BlockingRenderer;