use std::error::Error;
use std::ffi::{c_char, c_void, CStr};
use std::io;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;

use libloading::{Library, Symbol};

type EglGetProcAddress = unsafe extern "system" fn(*const c_char) -> *const c_void;

pub struct AngleRuntime {
    egl: Library,
    gles: Library,
    library_directory: PathBuf,
}

impl AngleRuntime {
    pub fn load_from_dir(directory: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let directory = directory.as_ref();
        let egl_path = directory.join("libEGL.dll");
        let gles_path = directory.join("libGLESv2.dll");

        let egl = unsafe { Library::new(&egl_path) }.map_err(|error| {
            io::Error::other(format!("failed to load {}: {error}", egl_path.display()))
        })?;
        let gles = unsafe { Library::new(&gles_path) }.map_err(|error| {
            io::Error::other(format!("failed to load {}: {error}", gles_path.display()))
        })?;

        Ok(Self {
            egl,
            gles,
            library_directory: directory.to_path_buf(),
        })
    }

    pub fn library_directory(&self) -> &Path {
        &self.library_directory
    }

    /// Loads an exported EGL function using the caller-provided ABI and signature.
    ///
    /// # Safety
    /// T must be the exact function-pointer type, including its calling convention,
    /// for the named EGL export. The caller must not invoke it after this runtime is dropped.
    pub unsafe fn load_egl_function<T: Copy>(&self, name: &CStr) -> Result<T, libloading::Error> {
        let symbol: Symbol<T> = unsafe { self.egl.get(name.to_bytes_with_nul())? };
        Ok(*symbol)
    }

    /// Loads an exported OpenGL ES function using the caller-provided ABI and signature.
    ///
    /// # Safety
    /// T must be the exact function-pointer type, including its calling convention,
    /// for the named GLES export. The caller must not invoke it after this runtime is dropped.
    pub unsafe fn load_gles_function<T: Copy>(&self, name: &CStr) -> Result<T, libloading::Error> {
        let symbol: Symbol<T> = unsafe { self.gles.get(name.to_bytes_with_nul())? };
        Ok(*symbol)
    }

    pub fn get_proc_address(&self, name: &CStr) -> Option<NonNull<c_void>> {
        let get_proc_address: Symbol<EglGetProcAddress> =
            unsafe { self.egl.get(b"eglGetProcAddress\0").ok()? };

        let address = unsafe { get_proc_address(name.as_ptr()) };
        NonNull::new(address.cast_mut())
    }
}
