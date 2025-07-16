# Waavy-RS

A Rust interface for [Waavy v0.1.6](https://github.com/nicholasgalante1997/waavy) - Server-side React rendering from non-JS environments.

Waavy allows you to render React components server-side without requiring a JavaScript runtime in your application. This crate provides both async and blocking interfaces for invoking the Waavy CLI and streaming the rendered markup directly into your Rust application.

## Features

- **Async streaming interface** - Stream rendered markup as it's generated
- **Props support** - Pass JSON props to React components with optional loaders
- **Caching** - Built-in support for Waavy's caching (bunfs/bunsqlite3)
- **Client-side hydration** - Bootstrap files and prop injection for seamless hydration
- **Error handling** - Comprehensive error types and fallback components
- **Multiple output formats** - Stream, string collection, JSON, or named pipes
- **Component loaders** - Support for Waavy's data loading patterns

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
waavy-rs = "0.1"
```

## Prerequisites

You need to have the `waavy` executable (v0.1.6+) installed and available in your PATH. You can install it from [the Waavy repository](https://github.com/nicholasgalante1997/waavy).

## Quick Start

### Basic Rendering

```rust
use waavy_rs::WaavyRenderer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new();
    let html = renderer.render_to_string("./App.tsx").await?;
    println!("Rendered: {}", html);
    Ok(())
}
```

### With Props

```rust
use waavy_rs::WaavyRenderer;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new()
        .props(json!({
            "title": "Hello from Rust!",
            "items": ["React", "Rust", "Waavy"],
            "count": 42
        }))?;
    
    let html = renderer.render_to_string("./components/Page.tsx").await?;
    println!("Rendered: {}", html);
    Ok(())
}
```

### Streaming Interface

Perfect for web servers where you want to stream the response:

```rust
use waavy_rs::WaavyRenderer;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new();
    let mut stream = renderer.render("./App.tsx").await?;
    
    // Stream chunks as they become available
    while let Some(chunk) = stream.next().await {
        print!("{}", chunk?);
        // In a web server: response.write_chunk(chunk?).await?;
    }
    
    Ok(())
}
```

### With Caching and Hydration

```rust
use waavy_rs::WaavyRenderer;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new()
        .props(json!({ "userId": 123, "theme": "dark" }))?
        .cache("bunfs", "my-encryption-key")
        .bootstrap(["./client/hydration.js", "./client/app.js"])
        .selector("#app-root");
    
    let html = renderer.render_to_string("./pages/Dashboard.tsx").await?;
    Ok(())
}
```

### JSON Response

Get structured output including HTML, props, and exit code:

```rust
use waavy_rs::WaavyRenderer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new();
    let response = renderer.render_to_json("./App.tsx").await?;
    
    println!("HTML: {}", response.html);
    println!("Exit Code: {}", response.exit_code);
    println!("Props: {}", response.props);
    Ok(())
}
```

## Advanced Configuration

### Custom Options

```rust
use waavy_rs::{WaavyRenderer, RenderOptions, OutputFormat};
use std::time::Duration;

let renderer = WaavyRenderer::new()
    .executable_path("/usr/local/bin/waavy")
    .working_directory("/app/components")
    .timeout(Duration::from_secs(45))
    .component_name("MySpecialComponent")
    .error_component("./ErrorPage.tsx", Some("ErrorBoundary"))
    .output_format(OutputFormat::Json);
```

### Component Loaders

Waavy supports component loaders for server-side data fetching:

```rust
use waavy_rs::WaavyRenderer;
use serde_json::json;

// Pass request data that your component's loader can use
let renderer = WaavyRenderer::new()
    .request(json!({
        "url": "/api/users/123",
        "headers": { "Authorization": "Bearer token" }
    }))?;
    
let html = renderer.render_to_string("./UserProfile.tsx").await?;
```

Your `UserProfile.tsx` component can export a loader:

```typescript
// UserProfile.tsx
export const waavy = {
  dataLoader: async (request, ctx) => {
    const response = await fetch(request.url, {
      headers: request.headers
    });
    const user = await response.json();
    return { data: { user } };
  }
};

export default function UserProfile({ user }) {
  return <div>Hello, {user.name}!</div>;
}
```

## Integration Examples

### Axum Web Server

```rust
use axum::{response::Html, routing::get, Router};
use waavy_rs::WaavyRenderer;
use serde_json::json;

async fn render_page() -> Result<Html<String>, String> {
    let renderer = WaavyRenderer::new()
        .props(json!({ "page": "home", "timestamp": 1234567890 }))
        .map_err(|e| e.to_string())?;
    
    let html = renderer
        .render_to_string("./pages/HomePage.tsx")
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(Html(html))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(render_page));
    // Run server...
}
```

### Actix Web with Streaming

```rust
use actix_web::{web, HttpResponse, Result};
use waavy_rs::WaavyRenderer;
use# Waavy-RS

A Rust interface for [Waavy](https://github.com/yourusername/waavy) - Server-side React rendering from non-JS environments.

Waavy allows you to render React components server-side without requiring a JavaScript runtime in your application. This crate provides both async and blocking interfaces for invoking the Waavy CLI and streaming the rendered markup directly into your Rust application.

## Features

- **Async streaming interface** - Stream rendered markup as it's generated
- **Simple string collection** - Get complete rendered output as a single String  
- **Configurable timeouts** - Prevent hanging processes
- **Custom working directories** - Render components from any location
- **Additional CLI arguments** - Pass custom flags to Waavy
- **Proper error handling** - Comprehensive error types for different failure modes

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
waavy-rs = "0.1"
```

## Prerequisites

You need to have the `waavy` executable installed and available in your PATH. You can install it from [the Waavy repository](https://github.com/yourusername/waavy).

## Quick Start

### Streaming Interface

Perfect for web servers where you want to stream the response:

```rust
use waavy_rs::WaavyRenderer;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new();
    let mut stream = renderer.render("./App.tsx").await?;
    
    // Stream chunks as they become available
    while let Some(chunk) = stream.next().await {
        print!("{}", chunk?);
        // In a web server: response.write_chunk(chunk?).await?;
    }
    
    Ok(())
}
```

### String Collection

When you need the complete rendered output:

```rust
use waavy_rs::WaavyRenderer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = WaavyRenderer::new();
    let html = renderer.render_to_string("./App.tsx").await?;
    
    println!("Rendered HTML: {}", html);
    Ok(())
}
```

## Configuration

### Custom Options

```rust
use waavy_rs::{WaavyRenderer, RenderOptions};
use std::time::Duration;

let options = RenderOptions {
    executable_path: "waavy".to_string(),
    working_directory: Some("/path/to/components".into()),
    timeout: Some(Duration::from_secs(30)),
    additional_args: vec!["--production".to_string()],
};

let renderer = WaavyRenderer::with_options(options);
```

### Builder Pattern

```rust
use waavy_rs::WaavyRenderer;
use std::time::Duration;

let renderer = WaavyRenderer::new()
    .executable_path("/usr/local/bin/waavy")
    .working_directory("/app/components")
    .timeout(Duration::from_secs(45))
    .with_args(["--verbose", "--production"]);
```

## Integration Examples

### Axum Web Server

```rust
use axum::{response::Html, routing::get, Router};
use waavy_rs::WaavyRenderer;

async fn render_page() -> Result<Html<String>, String> {
    let renderer = WaavyRenderer::new();
    let html = renderer
        .render_to_string("./pages/HomePage.tsx")
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(Html(html))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(render_page));
    
    // Run server...
}
```

use actix_web::{web, HttpResponse, Result};
use waavy_rs::WaavyRenderer;
use futures::StreamExt;

async fn stream_page() -> Result<HttpResponse> {
    let renderer = WaavyRenderer::new();
    let stream = renderer.render("./pages/HomePage.tsx")
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("Render failed"))?;
    
    let body_stream = stream.map(|chunk| {
        chunk.map_err(|_| std::io::Error::new(std::io::ErrorKind::Other, "Stream error"))
    });
    
    Ok(HttpResponse::Ok()
        .content_type("text/html")
        .streaming(body_stream))
}
```

### Warp with Caching

```rust
use warp::Filter;
use waavy_rs::WaavyRenderer;
use serde_json::json;

async fn render_with_cache() -> Result<impl warp::Reply, warp::Rejection> {
    let renderer = WaavyRenderer::new()
        .props(json!({ "cached": true, "version": "1.0" }))
        .unwrap()
        .cache("bunsqlite3", "production-key");
    
    let html = renderer
        .render_to_string("./CachedPage.tsx")
        .await
        .map_err(|_| warp::reject::custom(RenderError))?;
    
    Ok(warp::reply::html(html))
}
```

## Error Handling

The crate uses `anyhow` for simple and ergonomic error handling:

```rust
use waavy_rs::WaavyRenderer;

match renderer.render("./App.tsx").await {
    Ok(stream) => { /* handle stream */ }
    Err(e) => {
        // Print the error chain
        eprintln!("Error: {:?}", e);
        
        // Check for specific error types
        if e.to_string().contains("not found") {
            eprintln!("Make sure Waavy is installed and the component exists");
        }
    }
}
```

## Component Patterns

### Server-Side Data Loading

```typescript
// BlogPost.tsx
export const waavy = {
  dataLoader: async (request, ctx) => {
    const postId = request.params?.id;
    const post = await fetchPost(postId);
    return { data: { post } };
  }
};

export default function BlogPost({ post }) {
  return (
    <article>
      <h1>{post.title}</h1>
      <div>{post.content}</div>
    </article>
  );
}
```

```rust
// Rust side
let renderer = WaavyRenderer::new()
    .request(json!({ "params": { "id": "123" } }))?;

let html = renderer.render_to_string("./BlogPost.tsx").await?;
```

### Client-Side Hydration

```typescript
// HydratedApp.tsx
export default function HydratedApp({ initialData }) {
  const [data, setData] = useState(initialData);
  
  useEffect(() => {
    // This will only run on the client
    console.log("Component hydrated!");
  }, []);
  
  return <div>Data: {JSON.stringify(data)}</div>;
}
```

```rust
// Rust side - enables client-side hydration
let renderer = WaavyRenderer::new()
    .props(json!({ "initialData": { "key": "value" } }))?
    .bootstrap(["./client/hydration.js"])
    .selector("#app");

let html = renderer.render_to_string("./HydratedApp.tsx").await?;
```

### Error Boundaries

```rust
let renderer = WaavyRenderer::new()
    .error_component("./ErrorPage.tsx", Some("ServerErrorBoundary"));

// If rendering fails, Waavy will render ErrorPage.tsx instead
let html = renderer.render_to_string("./MightFailComponent.tsx").await?;
```

## Caching

Waavy supports two caching backends:

### File System Caching (`bunfs`)
```rust
let renderer = WaavyRenderer::new()
    .cache("bunfs", "encryption-key")
    .props(json!({ "page": "about" }))?;

// First render: generates and caches
// Subsequent renders with same props: serves from cache
let html = renderer.render_to_string("./AboutPage.tsx").await?;
```

### SQLite Caching (`bunsqlite3`)
```rust
let renderer = WaavyRenderer::new()
    .cache("bunsqlite3", "encryption-key")
    .props(json!({ "userId": 123 }))?;

// Cached based on component path + name + props hash
let html = renderer.render_to_string("./UserDashboard.tsx").await?;
```

## Performance Tips

1. **Use caching** for components that don't change frequently
2. **Stream responses** for better perceived performance
3. **Minimize props size** - only pass what the component needs
4. **Use component loaders** for server-side data fetching instead of large props
5. **Enable hydration** only when you need client-side interactivity

## Features

- `default`: Includes async/tokio support and JSON handling
- `blocking`: Adds blocking/synchronous API (coming soon)  
- `json`: Enables JSON serialization support for props and responses

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Changelog

### 0.1.0
- Initial release supporting Waavy v0.1.6
- Async streaming interface
- Props and component loader support
- Caching integration (bunfs/bunsqlite3)
- Client-side hydration support
- Multiple output formats
- JSON serialization
- Comprehensive error handling