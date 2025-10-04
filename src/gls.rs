use std::{ffi::CString, fmt::Debug, marker::PhantomData};

use cgmath::{vec3, Decomposed, InnerSpace, Matrix, Quaternion, SquareMatrix, Vector3};
use image::{DynamicImage, EncodableLayout, ImageBuffer, Rgba};

pub struct Buffer<T> {
    target: u32,
    id: u32,
    data: PhantomData<T>,
}

impl<T> Buffer<T> {
    pub fn new(target: u32) -> Self {
        let mut yo = Buffer {
            target: target,
            id: 0,
            data: PhantomData,
        };
        unsafe {
            gl::GenBuffers(1, &mut yo.id);
        }
        yo
    }
    pub fn bind(&self) {
        unsafe {
            gl::BindBuffer(self.target, self.id);
        }
    }
    pub fn unbind(&self) {
        unsafe {
            gl::BindBuffer(self.target, 0);
        }
    }
    pub fn upload(&self, data: &[T], usage: u32) {
        self.bind();
        unsafe {
            gl::BufferData(
                self.target,
                data.len() as isize * size_of::<T>() as isize,
                data.as_ptr().cast(),
                usage,
            );
        }
    }
}
impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteBuffers(1, &mut self.id);
        }
    }
}
pub struct Shader {
  pub program: u32,
  pub vertex: u32,
  pub frag: u32,  
}

impl Shader {
    fn glgetproglog(prog: u32) {
     let mut v: Vec<u8> = Vec::with_capacity(1024);
        let mut log_len = 0_i32;
        unsafe {
            gl::GetProgramInfoLog(prog, 1024, &mut log_len, v.as_mut_ptr().cast());
            v.set_len(log_len.try_into().unwrap()); }
            println!("opengl log: {}", String::from_utf8_lossy(&v));
        
    }
    fn glgetshadlog(shader: u32) {
        let mut v: Vec<u8> = Vec::with_capacity(1024);
        let mut log_len = 0_i32;
        unsafe {
            gl::GetShaderInfoLog(shader, 1024, &mut log_len, v.as_mut_ptr().cast());
            v.set_len(log_len.try_into().unwrap());
            println!("opengl log: {}", String::from_utf8_lossy(&v));
        }
    }
    fn compile_shader(s: &str, types: u32) -> u32 {
        unsafe {
            let hs = gl::CreateShader(types) as u32;
            gl::ShaderSource(
                hs,
                1,
                &s.as_bytes().as_ptr().cast(),
                &s.len().try_into().unwrap(),
            );
            gl::CompileShader(hs);
            let mut success = 0;
            gl::GetShaderiv(hs, gl::COMPILE_STATUS, &mut success);
            println!("compile status: {}", hs);
            if success == 0 {
                Shader::glgetshadlog(hs);
                panic!("m")
            }
            hs
        }
    }
    fn new(vertsrc: &str, fragsrc: &str) -> Self {
        let vert = Shader::compile_shader(vertsrc, gl::VERTEX_SHADER);
        let frag = Shader::compile_shader(fragsrc, gl::FRAGMENT_SHADER);
        let prog = unsafe {
        gl::CreateProgram() 
        };
        unsafe {
            gl::AttachShader(prog, vert);
            gl::AttachShader(prog, frag);
            gl::LinkProgram(prog);
            let mut success = 0;
            gl::GetProgramiv(prog, gl::LINK_STATUS, &mut success);
            if success == 0 {
                Shader::glgetproglog(prog);
            }
            gl::DeleteShader(vert);
            gl::DeleteShader(frag);
        }
        Shader {
            program: prog,
            vertex: vert,
            frag: frag
        }
    }
    pub fn enable(&self) {
        unsafe {
            gl::UseProgram(self.program);
        }
    }
    pub fn disable(&self) {
        unsafe {
            gl::UseProgram(0);
        }
    }
}
pub struct VertexArray(u32);

pub struct Attribute {
    pub index: u32,
    pub size: i32,
    pub typ: u32,
    pub normalized: u8,
    pub stride: i32,
    pub offset: isize
}
impl Debug for VertexArray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple(self.0.to_string().as_str()).finish()
    }
}
impl VertexArray {
    pub fn new() -> Self {
        let mut maybeid = 0;
        unsafe {
            gl::GenVertexArrays(1, &mut maybeid);
        }
        Self(maybeid)
    }
    pub fn bind(&self) {
        unsafe {
            gl::BindVertexArray(self.0);
        }
    }
    pub fn unbind(&self) {
        unsafe {
            gl::BindVertexArray(0);
        }
    }
    pub fn enable_attribs(&self, attrs: &[Attribute]) {
        self.bind();
        for i in attrs {
            unsafe {
                gl::EnableVertexAttribArray(i.index);
                gl::VertexAttribPointer(
                    i.index,
                    i.size,
                    i.typ,
                    i.normalized,
                    i.stride,
                    i.offset as *const _
                )
            }
        }
    }
}
impl Drop for VertexArray {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.0);
        }
    }
}
pub struct Texture {
    id: u32,
    data: ImageBuffer<Rgba<u8>, Vec<u8>>,
    unit: u32,
}


impl Texture {
    pub fn new(image: DynamicImage, unit: u32, prog: u32) -> Self {
        let mut y: u32 = 0;
        unsafe {
            gl::GenTextures(1, &mut y);
            gl::ActiveTexture(gl::TEXTURE0 + unit);
            gl::BindTexture(gl::TEXTURE_2D, y);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::REPEAT as i32);
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::LINEAR_MIPMAP_LINEAR as i32,
            );
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            let real = image.flipv().into_rgba8();

            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                real.width() as i32,
                real.height() as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                real.as_bytes().as_ptr() as *const _,
            );
            gl::GenerateMipmap(gl::TEXTURE_2D);
            gl::BindTexture(gl::TEXTURE_2D, 0);
            let mut yo = String::from("texture");
            let yea = (unit + 1).to_string();
            yo.push_str(&yea);
            println!("location: {}", yo);
            let location = gl::GetUniformLocation(
                prog,
                CString::new(yo)
                    .unwrap()
                    .as_bytes_with_nul()
                    .as_ptr()
                    .cast(),
            );
            gl::UseProgram(prog);
            gl::Uniform1i(location, unit as i32);
            gl::UseProgram(0);
            Texture {
                id: y,
                data: real,
                unit: unit,
            }
        }
    }
    fn draw(&self) {
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0 + self.unit);
            gl::BindTexture(gl::TEXTURE_2D, self.id);
        }
    }
}
impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, 0);
            gl::DeleteTextures(1, &self.id);
        }
    }
}
pub struct BasicMesh {
    pub vao: VertexArray,
    pub ebo: Option<Buffer<u32>>,
    pub vbo: Buffer<f32>,
    pub verticesorindices: i32,
    pub model: cgmath::Matrix4<f32>,
    pub shad: Shader,
    pub textures: Vec<Texture>
}
pub struct Camera {
    pub projection: cgmath::Matrix4<f32>,
    pub view: cgmath::Matrix4<f32>,
}
impl Camera {
    pub fn with_perspective(position: cgmath::Matrix4<f32>, aspect: f32, near: f32, far: f32, fov: f32) -> Self{
        let projecction = cgmath::perspective(cgmath::Deg(fov), aspect, near, far);
        Camera {
            projection: projecction,
            view: position
        }
    }
    pub fn get_position(&self) -> Vector3<f32> {
        let wah = self.view.invert().unwrap();
        let cam_pos = wah.w.truncate();
        cam_pos
    }
    pub fn get_direction(&self, origin: Vector3<f32>) -> Vector3<f32>{
        let wah = self.get_position();
        (origin - wah).normalize()
    }
    pub fn get_rightvec(&self, origin: Vector3<f32>) -> Vector3<f32> {
        let ok = self.get_direction(origin);
        (vec3(0.0, 1.0, 0.0).cross(ok)).normalize()
    }
    pub fn get_upvec(&self, origin: Vector3<f32>) -> Vector3<f32> {
        let d = self.get_direction(origin);
        d.cross(vec3(0.0, 1.0, 0.0).cross(d).normalize())
    }
}
impl BasicMesh {
    // @brief position is in model space
    pub fn from_vertices(vert: &[f32], usage: u32, position: cgmath::Matrix4<f32>, vertsrc: &str, fragsrc: &str) -> Self {
        let o = VertexArray::new();
        let b = Buffer::<f32>::new(gl::ARRAY_BUFFER);
        o.bind();
        
        b.bind();
        b.upload(vert, usage);
o.enable_attribs(&[Attribute {
                index: 0,
                size: 3,
                typ: gl::FLOAT,
                normalized: gl::FALSE,
                stride: 5 * size_of::<f32>() as i32,
                offset: 0 as isize
            }, Attribute {
                index: 1,
                size: 2,
                typ: gl::FLOAT,
                normalized: gl::FALSE,
                stride: 5 * size_of::<f32>() as i32,
                offset: (3 * size_of::<f32>()) as isize
            }]);
        let vro = Shader::new(vertsrc, fragsrc);
        BasicMesh {
            model: position,
            vao: o,
            ebo: None,
            vbo: b,
            verticesorindices: vert.len() as i32,
            shad: vro,
            textures: vec![]
        }
    }
    pub fn upload_matrix(&self, world: cgmath::Matrix4<f32>, view: cgmath::Matrix4<f32>, projection: cgmath::Matrix4<f32>) {
        self.shad.enable();
        unsafe {
        let loc = gl::GetUniformLocation(
                self.shad.program,
                CString::new("model")
                    .unwrap()
                    .as_bytes_with_nul()
                    .as_ptr()
                    .cast(),
            );
            gl::UniformMatrix4fv(loc, 1, gl::FALSE, self.model.as_ptr().cast());
            gl::UniformMatrix4fv(
                gl::GetUniformLocation(
                    self.shad.program,
                    CString::new("view")
                        .unwrap()
                        .as_bytes_with_nul()
                        .as_ptr()
                        .cast(),
                ),
                1,
                gl::FALSE,
                view.as_ptr().cast(),
            );
            gl::UniformMatrix4fv(
                gl::GetUniformLocation(
                    self.shad.program,
                    CString::new("projection")
                        .unwrap()
                        .as_bytes_with_nul()
                        .as_ptr()
                        .cast(),
                ),
                1,
                gl::FALSE,
                projection.as_ptr().cast(),
            );
            self.shad.disable(); }
    }
    pub fn with_indices(mut self, ind: &[u32], usage: u32) -> Self {
        let ebo = Buffer::<u32>::new(gl::ELEMENT_ARRAY_BUFFER);
        ebo.bind();
        ebo.upload(ind, usage);
        self.ebo = Some(ebo);
        self.verticesorindices = ind.len() as i32;
        self
    }
    pub fn draw(&self) {
        if let Some(_) = self.ebo.as_ref() {
            self.shad.enable();
            self.vao.bind();
            for i in &self.textures {
                i.draw();
            }
            unsafe {
                gl::DrawElements(gl::TRIANGLES, self.verticesorindices, gl::UNSIGNED_INT, 0 as *const _);
            }
            self.shad.disable();
        } else {
            self.shad.enable();
            self.vao.bind(); 
            for i in &self.textures {
                i.draw();
            }
            unsafe {
            gl::DrawArrays(gl::TRIANGLES, 0, self.verticesorindices); }
            self.shad.disable();
        }
    }

}