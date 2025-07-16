use std::pin::Pin;
use std::task::Poll;
use std::time::Duration;
use futures::{Future, Stream, StreamExt};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdout};
use tokio::time::timeout;
use tokio_stream::wrappers::LinesStream;
use anyhow::Context as AnyhowContext;
use crate::{Result, error::errors};

/// A stream that yields chunks of rendered markup from Waavy
pub struct MarkupStream {
    lines_stream: Pin<Box<LinesStream<BufReader<ChildStdout>>>>,
    child_process: Option<Child>,
    timeout_duration: Option<Duration>,
}

impl MarkupStream {
    pub(crate) fn new(
        stdout: ChildStdout, 
        child: Child, 
        timeout_duration: Option<Duration>
    ) -> Self {
        let buf_reader = BufReader::new(stdout);
        let lines_stream = Box::pin(LinesStream::new(buf_reader.lines()));
        
        Self {
            lines_stream,
            child_process: Some(child),
            timeout_duration,
        }
    }
    
    /// Convert the stream into a single String by collecting all chunks
    /// 
    /// This consumes the stream and waits for the process to complete.
    /// 
    /// # Examples
    /// 
    /// ```rust,no_run
    /// use waavy_rs::WaavyRenderer;
    /// 
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let renderer = WaavyRenderer::new();
    ///     let stream = renderer.render("./App.tsx").await?;
    ///     let html = stream.collect_string().await?;
    ///     println!("Complete HTML: {}", html);
    ///     Ok(())
    /// }
    /// ```
    pub async fn collect_string(mut self) -> Result<String> {
        let mut result = String::new();
        
        while let Some(chunk) = self.next().await {
            result.push_str(&chunk?);
            // Do we want to add newlines? I'd expect not
            // result.push('\n'); // Lines stream strips newlines
        }
        
        Ok(result)
    }
    
    /// Get a reference to the underlying child process
    /// 
    /// This can be useful for monitoring process status or sending signals.
    pub fn child_process(&mut self) -> Option<&mut Child> {
        self.child_process.as_mut()
    }
    
    /// Kill the underlying Waavy process
    /// 
    /// This will terminate the rendering process and close the stream.
    pub async fn kill(&mut self) -> Result<()> {
        if let Some(mut child) = self.child_process.take() {
            child.kill().await?;
        }
        Ok(())
    }
}

impl Stream for MarkupStream {
    type Item = Result<String>;
    
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<Option<Self::Item>> {
        let timeout_duration = self.timeout_duration;
        
        // Poll the lines stream
        let poll_result = if let Some(duration) = timeout_duration {
            // Wrap in timeout
            let future = timeout(duration, self.lines_stream.next());
            match Pin::new(&mut Box::pin(future)).poll(cx) {
                Poll::Ready(Ok(Some(result))) => {
                    Poll::Ready(Some(result.context(errors::stream_read_context())))
                }
                Poll::Ready(Ok(None)) => {
                    // Stream ended, check process status
                    self.check_process_completion()
                }
                Poll::Ready(Err(_)) => {
                    // Timeout occurred
                    Poll::Ready(Some(Err(errors::timeout())))
                }
                Poll::Pending => Poll::Pending,
            }
        } else {
            // No timeout
            match self.lines_stream.poll_next_unpin(cx) {
                Poll::Ready(Some(result)) => {
                    Poll::Ready(Some(result.context(errors::stream_read_context())))
                }
                Poll::Ready(None) => {
                    // Stream ended, check process status
                    self.check_process_completion()
                }
                Poll::Pending => Poll::Pending,
            }
        };
        
        poll_result
    }
}

impl MarkupStream {
    fn check_process_completion(&mut self) -> Poll<Option<Result<String>>> {
        // If we still have a child process, we should check its exit status
        if let Some(mut child) = self.child_process.take() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if status.success() {
                        Poll::Ready(None) // Stream completed successfully
                    } else {
                        let code = status.code().unwrap_or(-1);
                        Poll::Ready(Some(Err(errors::process_failed(code, "Process failed"))))
                    }
                }
                Ok(None) => {
                    // Process still running, put it back
                    self.child_process = Some(child);
                    Poll::Ready(None) // End stream for now
                }
                Err(e) => {
                    Poll::Ready(Some(Err(anyhow::Error::from(e).context(errors::stream_read_context()))))
                }
            }
        } else {
            Poll::Ready(None) // No process, stream is done
        }
    }
}

impl Drop for MarkupStream {
    fn drop(&mut self) {
        // Attempt to kill the child process if it's still running
        if let Some(mut child) = self.child_process.take() {
            let _ = child.try_wait(); // Check if already finished
            if child.try_wait().is_ok() {
                // Still running, attempt to kill
                tokio::spawn(async move {
                    let _ = child.kill().await;
                });
            }
        }
    }
}