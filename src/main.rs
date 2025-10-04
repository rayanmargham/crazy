#![allow(unused_variables)]
#![allow(non_upper_case_globals)]
use std::{
    cell::RefCell, ffi::{c_void, CString}, fmt::Debug, fs::read_to_string, io::Cursor, rc::Rc
};

use cgmath::{vec3, Matrix, Matrix4, One, Point3, Rad, Vector3};
use crazy::gls::{Attribute, BasicMesh, Buffer, Camera, Texture, VertexArray};
use image::{DynamicImage, EncodableLayout, GenericImageView, ImageBuffer, ImageReader, Rgba};
use sdl2::{
    Sdl, TimerSubsystem, VideoSubsystem,
    event::{Event, WindowEvent},
    video::{GLContext, Window},
};

struct Engine {
    drawables: Vec<BasicMesh>,
    camera: Option<Camera>,
    focus: bool,
    time: Option<TimerSubsystem>,
    video: Option<VideoSubsystem>,
    glctx: Option<GLContext>,
    sdl_context: Option<Sdl>,
    window: Option<Window>,
}
const cube: [f32;20] = [
 // positions          // texture coords
         0.5,  0.5, 0.0,   1.0, 1.0, // top right
         0.5, -0.5, 0.0,   1.0, 0.0, // bottom right
        -0.5, -0.5, 0.0,   0.0, 0.0, // bottom left
        -0.5,  0.5, 0.0,   0.0, 1.0  // top left 
];
const cubepos: [cgmath::Vector3<f32>; 10] = [
    cgmath::vec3(0.0 as f32, 0.0 as f32, -5.0 as f32),
     cgmath::vec3(2.0 as f32, 5.0 as f32, -15.0 as f32),
      cgmath::vec3(-1.5 as f32, -2.2 as f32,-2.5 as f32),
     cgmath::vec3(-3.8 as f32, -2.0 as f32,-12.3 as f32),
    cgmath::vec3(2.4 as f32, -0.4 as f32, -3.5 as f32),
    cgmath::vec3(-1.7 as f32, 3.0 as f32, -7.5 as f32),
    cgmath::vec3(1.3 as f32, -2.0 as f32, -2.5 as f32),
    cgmath::vec3(1.5 as f32, 2.0 as f32, -2.5 as f32),
    cgmath::vec3(1.5 as f32, 0.2 as f32, -1.5 as f32),
    cgmath::vec3(-1.3 as f32, 0.0 as f32, -1.5 as f32),

];
const indices: [u32; 6] = [0, 1, 3, // first triangle
        1, 2, 3  ];
fn todo() {}

impl Engine {
    fn new() -> Self {
        let sdl_context = sdl2::init().unwrap();
        let video = sdl_context.video().unwrap();

        let gl_attr = video.gl_attr();
        gl_attr.set_context_profile(sdl2::video::GLProfile::Core);
        gl_attr.set_context_version(4, 6);

        let window = video
            .window("eboy window", 600, 600)
            .opengl()
            .resizable()
            // .allow_highdpi()
            .build()
            .unwrap();
        let (dw, dh) = window.drawable_size();
        let glctx = window.gl_create_context().unwrap();
        gl::load_with(|s| video.gl_get_proc_address(s) as *const _);
        unsafe {
            let s = |e| std::ffi::CStr::from_ptr(e as *const i8).to_string_lossy();
            println!("GL_VENDOR   = {}", s(gl::GetString(gl::RENDERER)));
        }

        unsafe { gl::Viewport(0, 0, dw as i32, dh as i32) };
        let tt = sdl_context.timer().unwrap();
        Engine {
            sdl_context: Some(sdl_context),
            video: Some(video),
            time: Some(tt),
            glctx: Some(glctx),
            window: Some(window),
            camera: None,
            drawables: Vec::new(),
            focus: true,
        }
    }
    fn shutdown(&mut self) {
        println!("bai bai");
    }

    fn load_object(&mut self, vertexsrc: &str, fragmentsrc: &str) {

           
            
            let yk = self.window.as_ref().unwrap().drawable_size();
            let model = cgmath::Matrix4::from_translation(vec3(0.0, 0.0, 0.0));
            
            let view = cgmath::Matrix4::from_translation(vec3(0.0, 0.0, -1.5f32));

            let yyyy = Camera::with_perspective(cgmath::Matrix4::from_translation(vec3(0.0, 0.0, -1.5f32)), yk.0 as f32 / yk.1 as f32, 0.3, 100.0, 90.0);
            let mut mesh = BasicMesh::from_vertices(cube.as_slice(),gl::STATIC_DRAW,model, vertexsrc, fragmentsrc).with_indices(indices.as_slice(), gl::STATIC_DRAW);
            let img = ImageReader::new(Cursor::new(include_bytes!("shaders/q.jpg"))).with_guessed_format().unwrap().decode().unwrap();
            let newone = ImageReader::new(Cursor::new(include_bytes!("shaders/w.jpg"))).with_guessed_format().unwrap().decode().unwrap();
            let te = Texture::new(img, 0,mesh.shad.program);
            let n = Texture::new(newone, 1,mesh.shad.program);
            mesh.textures = vec![te, n];

            mesh.upload_matrix(Matrix4::one(), view,yyyy.projection);
            self.drawables.push(mesh);
            self.camera = Some(yyyy);
    }

    fn run_loop(&mut self) {
        let mut event_pump = self.sdl_context.as_mut().unwrap().event_pump().unwrap();
        self.sdl_context.as_ref().unwrap();
        let o = read_to_string("frag.glsl").unwrap_or_else(|w| String::from_utf8_lossy(include_bytes!("shaders/frag.glsl")).to_string());
        let k = read_to_string("vertex.glsl").unwrap_or_else(|w| String::from_utf8_lossy(include_bytes!("shaders/vertex.glsl")).to_string());
        self.load_object(&k, &o);
        unsafe {
            gl::PolygonMode(gl::FRONT_AND_BACK, gl::FILL);
            gl::Enable(gl::DEPTH_TEST);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }

        'running: loop {
            unsafe {
                gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
            }
            for i in event_pump.poll_iter() {
                match i {
                    Event::Quit { timestamp } => {
                        self.shutdown();
                        println!("Shutdown at {}", timestamp);
                        break 'running;
                    }
                    _ => {}
                }
                if i.is_window() {
                    match i {
                        Event::Window {
                            timestamp,
                            window_id,
                            win_event,
                        } => match win_event {
                            WindowEvent::None => todo(),
                            WindowEvent::Shown => todo(),
                            WindowEvent::Hidden => todo(),
                            WindowEvent::Exposed => todo(),
                            WindowEvent::Moved(_, _) => todo(),
                            WindowEvent::Resized(_, _) => {
                                let (w, h) = self.window.as_ref().unwrap().drawable_size();
                                unsafe {
                                    gl::Viewport(0, 0, w as i32, h as i32);
if let Some(cam) = self.camera.as_mut() {
        cam.projection = cgmath::perspective(cgmath::Deg(90.0), w  as f32 / h as f32, 0.3, 100.0);
    }
                                }
                            }
                            WindowEvent::SizeChanged(_, _) => todo(),
                            WindowEvent::Minimized => todo(),
                            WindowEvent::Maximized => todo(),
                            WindowEvent::Restored => todo(),
                            WindowEvent::Enter => todo(),
                            WindowEvent::Leave => todo(),
                            WindowEvent::FocusGained => {
                                self.focus = true;
                            }
                            WindowEvent::FocusLost => {
                                self.focus = false;
                            }
                            WindowEvent::Close => {
                                self.shutdown();
                                break 'running;
                            }
                            WindowEvent::TakeFocus => todo(),
                            WindowEvent::HitTest => todo(),
                            WindowEvent::ICCProfChanged => todo(),
                            WindowEvent::DisplayChanged(_) => todo(),
                        },
                        _ => {}
                    }
                }
            }

            for i in &mut self.drawables {
                let ticks = self.time.as_mut().unwrap().ticks64() as f32;
                for r in 0..10 {
                    i.model = Matrix4::from_translation(cubepos[r]);
                    let meow = Rad(20.0 * r as f32);
                    i.model = i.model * Matrix4::from_axis_angle(vec3(1.0, 0.3, 0.5), meow);
                    let real = self.camera.as_mut().unwrap();
                    let pos = real.get_position();
                    
                    real.view = Matrix4::look_at_rh(Point3::new((self.time.as_ref().unwrap().ticks64() as f32 / 1000.0).sin() * 10.0, 0.0, (self.time.as_ref().unwrap().ticks64() as f32 / 1000.0).cos() * 10.0), Point3::new(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
                    i.upload_matrix(Matrix4::one() as Matrix4<f32>,self.camera.as_ref().unwrap().view, self.camera.as_ref().unwrap().projection);
                    i.draw();

                }

                
            }

            // if self.focus == true {
            self.window.as_ref().unwrap().gl_swap_window();

            // }
        }
    }
}

fn main() {
    let mut eng = Engine::new();
    eng.run_loop();
}
