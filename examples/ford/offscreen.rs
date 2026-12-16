//! macOS frame exports use a private offscreen context. They do not
//! present a window or require a display to be connected to the builder.
use raylib_sys as r;
use std::ffi::{c_char, c_void};

type Handle = *mut c_void;
#[link(name = "OpenGL", kind = "framework")]
unsafe extern "C" {
    fn CGLChoosePixelFormat(attrs: *const i32, pixel: *mut Handle, count: *mut i32) -> i32;
    fn CGLCreateContext(pixel: Handle, share: Handle, context: *mut Handle) -> i32;
    fn CGLSetCurrentContext(context: Handle) -> i32;
    fn CGLReleasePixelFormat(pixel: Handle);
    fn CGLReleaseContext(context: Handle);
    fn dlsym(handle: Handle, name: *const c_char) -> Handle;
}

unsafe extern "C" fn symbol(name: *const c_char) -> Handle {
    unsafe { dlsym(-2_isize as Handle, name) }
}

pub struct Context(Handle);
impl Context {
    pub fn new() -> Self {
        let mut pixel = std::ptr::null_mut();
        let mut count = 0;
        let mut gl = std::ptr::null_mut();
        // kCGLPFAOpenGLProfile, kCGLOGLPVersion_3_2_Core, color, depth.
        let format = [99, 0x3200, 8, 24, 12, 24, 0];
        unsafe {
            assert_eq!(
                CGLChoosePixelFormat(format.as_ptr(), &mut pixel, &mut count),
                0
            );
            assert!(!pixel.is_null());
            let result = CGLCreateContext(pixel, std::ptr::null_mut(), &mut gl);
            CGLReleasePixelFormat(pixel);
            assert_eq!(result, 0);
            assert_eq!(CGLSetCurrentContext(gl), 0);
            r::rlLoadExtensions(symbol as Handle);
            r::rlglInit(640, 480);
            let white = r::Texture2D {
                id: r::rlGetTextureIdDefault(),
                width: 1,
                height: 1,
                mipmaps: 1,
                format: r::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            };
            r::SetShapesTexture(white, crate::render::rect(0., 0., 1., 1.));
        }
        Self(gl)
    }
}
impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            r::rlglClose();
            CGLSetCurrentContext(std::ptr::null_mut());
            CGLReleaseContext(self.0);
        }
    }
}
