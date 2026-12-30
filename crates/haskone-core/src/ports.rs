//! Fixed port numbers that more than one module needs. A leaf module, so a
//! low layer (such as `freellmapi`'s brand script) can name the port of a
//! higher one (`share`) without a dependency cycle.

/// The sharing gateway's port when the settings name none (`share::DEFAULT_PORT`).
pub const SHARE: u16 = 31416;
