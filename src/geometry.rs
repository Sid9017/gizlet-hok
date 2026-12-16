use r::{Color, Model, Texture2D, Vector3};
use raylib_sys as r;
use riftwatch::battle::Point;
use std::{ffi::CString, path::Path};

pub fn filename(path: &Path) -> CString {
    CString::new(path.to_string_lossy().as_bytes()).unwrap()
}

pub fn load_texture(path: &Path) -> Texture2D {
    unsafe {
        let mut texture = r::LoadTexture(filename(path).as_ptr());
        assert!(texture.id != 0, "Missing texture {}", path.display());
        filter(&mut texture);
        texture
    }
}
pub fn load_model(path: &Path) -> Model {
    let model = unsafe { r::LoadModel(filename(path).as_ptr()) };
    assert!(model.meshCount > 0, "Missing geometry {}", path.display());
    // Every model owns the diffuse texture embedded in its GLB. Minification
    // filtering keeps embroidery readable as the camera pulls back.
    for_each_texture(model, filter);
    model
}

fn for_each_texture(model: Model, mut apply: impl FnMut(&mut Texture2D)) {
    // The default map is shared by all untextured primitives and belongs to raylib.
    unsafe {
        let mut seen = vec![0, r::rlGetTextureIdDefault()];
        for i in 0..model.materialCount as usize {
            let albedo = &mut (*(*model.materials.add(i)).maps).texture;
            if !seen.contains(&albedo.id) {
                seen.push(albedo.id);
                apply(albedo);
            }
        }
    }
}

pub fn release_model(model: Model) {
    for_each_texture(model, |texture| unsafe { r::UnloadTexture(*texture) });
    unsafe {
        r::UnloadModel(model);
    }
}

pub struct Actor {
    pub model: Model,
    clips: *mut r::ModelAnimation,
    count: i32,
    // Only the animation call needs the compatibility view. The original
    // mesh and VBO layout are still used for drawing and unloading.
    animation_meshes: Vec<r::Mesh>,
    _animation_buffers: Vec<[u32; 4]>,
}
impl Actor {
    pub fn load(path: &Path) -> Self {
        let model = load_model(path);
        let mut count = 0;
        let clips = unsafe { r::LoadModelAnimations(filename(path).as_ptr(), &mut count) };
        assert!(
            count > 0 && !clips.is_null() && unsafe { r::IsModelAnimationValid(model, *clips) },
            "Missing skeleton {}",
            path.display()
        );
        // raylib 6.0 indexes vboId by shader location in its animation
        // updater. NORMAL is location 3 there, but the actual VBO slot is 2.
        // Provide a private table with both normal slots mapped correctly.
        let mut animation_meshes =
            unsafe { std::slice::from_raw_parts(model.meshes, model.meshCount as usize).to_vec() };
        let mut buffers = vec![[0; 4]; animation_meshes.len()];
        for (mesh, slots) in animation_meshes.iter_mut().zip(&mut buffers) {
            assert!(!mesh.vboId.is_null());
            let ids = unsafe { std::slice::from_raw_parts(mesh.vboId, 4) };
            slots.copy_from_slice(ids);
            slots[r::ShaderLocationIndex::SHADER_LOC_VERTEX_NORMAL as usize] =
                ids[r::RL_DEFAULT_SHADER_ATTRIB_LOCATION_NORMAL as usize];
            mesh.vboId = slots.as_mut_ptr();
        }
        Self {
            model,
            clips,
            count,
            animation_meshes,
            _animation_buffers: buffers,
        }
    }
    pub fn draw(&self, at: Point, angle: f32, size: f32, pose: f32, tint: Color) {
        self.draw_at(at, 0., angle, size, pose, tint);
    }
    pub fn draw_at(
        &self,
        at: Point,
        elevation: f32,
        angle: f32,
        size: f32,
        pose: f32,
        tint: Color,
    ) {
        // The 24 fps Blender timeline is resampled at 60 fps by raylib.
        unsafe {
            let animation = r::Model {
                meshes: self.animation_meshes.as_ptr().cast_mut(),
                ..self.model
            };
            r::UpdateModelAnimation(
                animation,
                *self.clips,
                (pose * 2.5).min((*self.clips).keyframeCount as f32 - 1.),
            );
        }
        draw_model(self.model, at, elevation, angle, size, tint);
    }
}
impl Drop for Actor {
    fn drop(&mut self) {
        unsafe {
            r::UnloadModelAnimations(self.clips, self.count);
            release_model(self.model);
        }
    }
}
pub fn draw_model(model: Model, at: Point, y: f32, angle: f32, size: f32, tint: Color) {
    unsafe {
        r::DrawModelEx(
            model,
            Vector3 {
                x: at.0,
                y,
                z: at.1,
            },
            Vector3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
            angle,
            Vector3 {
                x: size,
                y: size,
                z: size,
            },
            tint,
        );
    }
}

fn filter(texture: &mut Texture2D) {
    let pot = (texture.width as u32).is_power_of_two() && (texture.height as u32).is_power_of_two();
    unsafe {
        if pot || r::rlGetVersion() != r::rlGlVersion::RL_OPENGL_ES_20 as i32 {
            r::GenTextureMipmaps(texture);
        }
        let mode = if texture.mipmaps > 1 {
            r::TextureFilter::TEXTURE_FILTER_TRILINEAR
        } else {
            r::TextureFilter::TEXTURE_FILTER_BILINEAR
        };
        r::SetTextureFilter(*texture, mode as i32);
    }
}
