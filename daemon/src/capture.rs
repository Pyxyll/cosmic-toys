//! Screen capture via the `grim` CLI tool.
//!
//! Phase 1 wraps grim because it already works on COSMIC and frees us from
//! implementing `ext-image-copy-capture-v1` directly. Phase 2 (later) can
//! replace this with a native protocol implementation for live frame capture.

use std::io;
use std::process::Command;

pub fn screenshot() -> io::Result<image::RgbaImage> {
    let out = match Command::new("grim").args(["-t", "png", "-"]).output() {
        Ok(out) => out,
        // grim isn't installed (or isn't on PATH). Launched from the panel
        // there's no terminal to see this, so make it a visible notification.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let msg = "grim is not installed. cosmic-toys needs grim 1.5.0 or \
                       newer to capture the screen.";
            notify_failure(msg);
            return Err(io::Error::new(io::ErrorKind::NotFound, msg));
        }
        Err(e) => return Err(e),
    };

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        // COSMIC only speaks ext-image-copy-capture-v1, not the old wlroots
        // protocol. grim gained ext-image-copy-capture support in 1.5.0, so an
        // older grim fails here with a confusing "compositor doesn't support
        // wlr-screencopy" message. Point people at the real fix.
        let msg = if stderr.contains("wlr-screencopy") {
            "grim is too old to capture the screen on COSMIC. cosmic-comp only \
             implements ext-image-copy-capture-v1, supported by grim 1.5.0 and \
             newer. Please upgrade grim."
                .to_string()
        } else {
            format!("grim failed to capture the screen: {}", stderr.trim())
        };
        notify_failure(&msg);
        return Err(io::Error::other(msg));
    }

    let img = image::load_from_memory(&out.stdout)
        .map_err(|e| io::Error::other(format!("decode: {e}")))?;
    Ok(img.to_rgba8())
}

/// Surface a capture failure as a desktop notification. When a tool is launched
/// from the panel/applet there's no terminal attached, so stderr alone leaves
/// the user with a button that silently does nothing. Best-effort: if
/// `notify-send` is missing too, we just fall back to the returned error.
fn notify_failure(body: &str) {
    let _ = Command::new("notify-send")
        .args([
            "--app-name",
            "cosmic-toys",
            "--icon",
            "dialog-error-symbolic",
            "--expire-time",
            "8000",
            "Screen capture failed",
            body,
        ])
        .status();
}
