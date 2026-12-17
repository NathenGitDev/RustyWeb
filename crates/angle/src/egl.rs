use std::error::Error;
use std::ffi::{c_void, CStr};
use std::io;
use std::marker::PhantomData;
use std::ptr;
use std::rc::Rc;

use crate::AngleRuntime;

type EglBoolean = u32;
type EglInt = i32;
type EglEnum = u32;
type EglDisplay = *mut c_void;
type EglConfig = *mut c_void;
type EglSurface = *mut c_void;
type EglContextHandle = *mut c_void;

const EGL_FALSE: EglBoolean = 0;
const EGL_NONE: EglInt = 0x3038;
const EGL_DEFAULT_DISPLAY: *mut c_void = ptr::null_mut();
const EGL_PLATFORM_ANGLE_ANGLE: EglEnum = 0x3202;
const EGL_PLATFORM_ANGLE_TYPE_ANGLE: EglInt = 0x3203;
const EGL_PLATFORM_ANGLE_TYPE_D3D11_ANGLE: EglInt = 0x3208;
const EGL_SURFACE_TYPE: EglInt = 0x3033;
const EGL_WINDOW_BIT: EglInt = 0x0004;
const EGL_RENDERABLE_TYPE: EglInt = 0x3040;
const EGL_OPENGL_ES3_BIT: EglInt = 0x0040;
const EGL_RED_SIZE: EglInt = 0x3024;
const EGL_GREEN_SIZE: EglInt = 0x3023;
const EGL_BLUE_SIZE: EglInt = 0x3022;
const EGL_ALPHA_SIZE: EglInt = 0x3021;
const EGL_DEPTH_SIZE: EglInt = 0x3025;
const EGL_STENCIL_SIZE: EglInt = 0x3026;
const EGL_OPENGL_ES_API: EglEnum = 0x30A0;
const EGL_CONTEXT_CLIENT_VERSION: EglInt = 0x3098;

type GetPlatformDisplay = unsafe extern "system" fn(EglEnum, *mut c_void, *const EglInt) -> EglDisplay;
type Initialize = unsafe extern "system" fn(EglDisplay, *mut EglInt, *mut EglInt) -> EglBoolean;
type ChooseConfig = unsafe extern "system" fn(EglDisplay, *const EglInt, *mut EglConfig, EglInt, *mut EglInt) -> EglBoolean;
type BindApi = unsafe extern "system" fn(EglEnum) -> EglBoolean;
type CreateWindowSurface = unsafe extern "system" fn(EglDisplay, EglConfig, *mut c_void, *const EglInt) -> EglSurface;
type CreateContext = unsafe extern "system" fn(EglDisplay, EglConfig, EglContextHandle, *const EglInt) -> EglContextHandle;
type MakeCurrent = unsafe extern "system" fn(EglDisplay, EglSurface, EglSurface, EglContextHandle) -> EglBoolean;
type SwapBuffers = unsafe extern "system" fn(EglDisplay, EglSurface) -> EglBoolean;
type SwapInterval = unsafe extern "system" fn(EglDisplay, EglInt) -> EglBoolean;
type DestroySurface = unsafe extern "system" fn(EglDisplay, EglSurface) -> EglBoolean;
type DestroyContext = unsafe extern "system" fn(EglDisplay, EglContextHandle) -> EglBoolean;
type Terminate = unsafe extern "system" fn(EglDisplay) -> EglBoolean;
type GetError = unsafe extern "system" fn() -> EglInt;
type GlViewport = unsafe extern "system" fn(i32, i32, i32, i32);
type GlClearColor = unsafe extern "system" fn(f32, f32, f32, f32);
type GlClear = unsafe extern "system" fn(u32);
const GL_COLOR_BUFFER_BIT: u32 = 0x0000_4000;

struct EglApi {
    get_platform_display: GetPlatformDisplay,
    initialize: Initialize,
    choose_config: ChooseConfig,
    bind_api: BindApi,
    create_window_surface: CreateWindowSurface,
    create_context: CreateContext,
    make_current: MakeCurrent,
    swap_buffers: SwapBuffers,
    swap_interval: SwapInterval,
    destroy_surface: DestroySurface,
    destroy_context: DestroyContext,
    terminate: Terminate,
    get_error: GetError,
    viewport: GlViewport,
    clear_color: GlClearColor,
    clear: GlClear,
}

unsafe fn resolve<T: Copy>(runtime: &AngleRuntime, name: &'static CStr) -> Result<T, Box<dyn Error>> {
    let address = runtime
        .get_proc_address(name)
        .ok_or_else(|| io::Error::other(format!("ANGLE did not expose {}", name.to_string_lossy())))?;
    if std::mem::size_of::<T>() != std::mem::size_of_val(&address.as_ptr()) {
        return Err(io::Error::other("function pointer has an unexpected size").into());
    }
    Ok(unsafe { std::mem::transmute_copy(&address.as_ptr()) })
}

impl EglApi {
    unsafe fn load(runtime: &AngleRuntime) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            get_platform_display: unsafe { resolve(runtime, c"eglGetPlatformDisplayEXT")? },
            initialize: unsafe { runtime.load_egl_function(c"eglInitialize")? },
            choose_config: unsafe { runtime.load_egl_function(c"eglChooseConfig")? },
            bind_api: unsafe { runtime.load_egl_function(c"eglBindAPI")? },
            create_window_surface: unsafe { runtime.load_egl_function(c"eglCreateWindowSurface")? },
            create_context: unsafe { runtime.load_egl_function(c"eglCreateContext")? },
            make_current: unsafe { runtime.load_egl_function(c"eglMakeCurrent")? },
            swap_buffers: unsafe { runtime.load_egl_function(c"eglSwapBuffers")? },
            swap_interval: unsafe { runtime.load_egl_function(c"eglSwapInterval")? },
            destroy_surface: unsafe { runtime.load_egl_function(c"eglDestroySurface")? },
            destroy_context: unsafe { runtime.load_egl_function(c"eglDestroyContext")? },
            terminate: unsafe { runtime.load_egl_function(c"eglTerminate")? },
            get_error: unsafe { runtime.load_egl_function(c"eglGetError")? },
            viewport: unsafe { runtime.load_gles_function(c"glViewport")? },
            clear_color: unsafe { runtime.load_gles_function(c"glClearColor")? },
            clear: unsafe { runtime.load_gles_function(c"glClear")? },
        })
    }
}

pub struct AngleContext {
    _runtime: AngleRuntime,
    api: EglApi,
    display: EglDisplay,
    surface: EglSurface,
    context: EglContextHandle,
    width: u32,
    height: u32,
    _thread_bound: PhantomData<Rc<()>>,
}

impl AngleContext {
    pub fn new(
        runtime: AngleRuntime,
        hwnd: *mut c_void,
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn Error>> {
        if hwnd.is_null() {
            return Err(io::Error::other("HWND must not be null").into());
        }

        let api = unsafe { EglApi::load(&runtime)? };
        let display_attributes = [
            EGL_PLATFORM_ANGLE_TYPE_ANGLE,
            EGL_PLATFORM_ANGLE_TYPE_D3D11_ANGLE,
            EGL_NONE,
        ];
        let display = unsafe {
            (api.get_platform_display)(
                EGL_PLATFORM_ANGLE_ANGLE,
                EGL_DEFAULT_DISPLAY,
                display_attributes.as_ptr(),
            )
        };
        if display.is_null() {
            return Err(egl_error(&api, "eglGetPlatformDisplayEXT").into());
        }

        let mut major = 0;
        let mut minor = 0;
        if unsafe { (api.initialize)(display, &mut major, &mut minor) } == EGL_FALSE {
            return Err(egl_error(&api, "eglInitialize").into());
        }

        let config_attributes = [
            EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
            EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT,
            EGL_RED_SIZE, 8,
            EGL_GREEN_SIZE, 8,
            EGL_BLUE_SIZE, 8,
            EGL_ALPHA_SIZE, 8,
            EGL_DEPTH_SIZE, 24,
            EGL_STENCIL_SIZE, 8,
            EGL_NONE,
        ];
        let mut config = ptr::null_mut();
        let mut config_count = 0;
        if unsafe {
            (api.choose_config)(display, config_attributes.as_ptr(), &mut config, 1, &mut config_count)
        } == EGL_FALSE || config_count == 0 {
            unsafe { (api.terminate)(display); }
            return Err(egl_error(&api, "eglChooseConfig").into());
        }

        if unsafe { (api.bind_api)(EGL_OPENGL_ES_API) } == EGL_FALSE {
            unsafe { (api.terminate)(display); }
            return Err(egl_error(&api, "eglBindAPI").into());
        }

        let surface = unsafe {
            (api.create_window_surface)(display, config, hwnd, ptr::null())
        };
        if surface.is_null() {
            unsafe { (api.terminate)(display); }
            return Err(egl_error(&api, "eglCreateWindowSurface").into());
        }

        let context_attributes = [EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE];
        let context = unsafe {
            (api.create_context)(display, config, ptr::null_mut(), context_attributes.as_ptr())
        };
        if context.is_null() {
            unsafe {
                (api.destroy_surface)(display, surface);
                (api.terminate)(display);
            }
            return Err(egl_error(&api, "eglCreateContext").into());
        }

        let mut result = Self {
            _runtime: runtime,
            api,
            display,
            surface,
            context,
            width: width.max(1),
            height: height.max(1),
            _thread_bound: PhantomData,
        };

        if let Err(error) = result.make_current() {
            return Err(error);
        }

        unsafe {
            (result.api.swap_interval)(result.display, 1);
            (result.api.viewport)(0, 0, result.width as i32, result.height as i32);
        }

        Ok(result)
    }

    pub fn make_current(&self) -> Result<(), Box<dyn Error>> {
        if unsafe {
            (self.api.make_current)(self.display, self.surface, self.surface, self.context)
        } == EGL_FALSE {
            return Err(egl_error(&self.api, "eglMakeCurrent").into());
        }
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), Box<dyn Error>> {
        self.width = width.max(1);
        self.height = height.max(1);
        self.make_current()?;
        unsafe {
            (self.api.viewport)(0, 0, self.width as i32, self.height as i32);
        }
        Ok(())
    }

    pub fn clear(&self, red: f32, green: f32, blue: f32, alpha: f32) -> Result<(), Box<dyn Error>> {
        self.make_current()?;
        unsafe {
            (self.api.clear_color)(red, green, blue, alpha);
            (self.api.clear)(GL_COLOR_BUFFER_BIT);
        }
        Ok(())
    }

    pub fn present(&self) -> Result<(), Box<dyn Error>> {
        if unsafe { (self.api.swap_buffers)(self.display, self.surface) } == EGL_FALSE {
            return Err(egl_error(&self.api, "eglSwapBuffers").into());
        }
        Ok(())
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Drop for AngleContext {
    fn drop(&mut self) {
        unsafe {
            (self.api.make_current)(self.display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
            (self.api.destroy_context)(self.display, self.context);
            (self.api.destroy_surface)(self.display, self.surface);
            (self.api.terminate)(self.display);
        }
    }
}

fn egl_error(api: &EglApi, operation: &str) -> io::Error {
    let code = unsafe { (api.get_error)() };
    io::Error::other(format!("{operation} failed with EGL error 0x{code:04X}"))
}
