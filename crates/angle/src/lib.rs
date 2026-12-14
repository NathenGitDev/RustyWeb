#[cfg(windows)]
mod egl;
#[cfg(windows)]
mod loader;

#[cfg(windows)]
pub use egl::AngleContext;
#[cfg(windows)]
pub use loader::AngleRuntime;
