use glium::{Surface, implement_vertex, uniform};
use winit::keyboard::Key;
use rand;
use winit::event::{ElementState, Event};

#[derive(Copy, Clone)]
struct Vertex {
    position: [f32; 3],
}
implement_vertex!(Vertex, position);

// fn to_2D (_3D_vec: &Vec<[f32; 3]>, camera_coords: [f32;3], fov_distance: f32) -> Vec<[f32; 2]> {
//     let mut result: Vec<[f32; 2]> = Vec::new();
//     for value in _3D_vec.iter() {
//         if value[2]-camera_coords[2] >= fov_distance {
//             result.push([(fov_distance*(value[0]-camera_coords[0]))/(value[2]-camera_coords[2]),(fov_distance*(value[1]-camera_coords[1]))/(value[2]-camera_coords[2]) ]);
//         }
//     }
//     result
// }
struct Quaternion {
    s: f32,
    i: f32,
    j: f32,
    k: f32,
}
impl Quaternion {
    fn new(vector: [f32; 4]) -> Self {
        Quaternion { s: vector[0], i: vector[1], j: vector[2], k: vector[3] }
    }
    fn norm(&self) -> f32 {
        (self.s*self.s + self.i*self.i + self.j*self.j + self.k*self.k).sqrt()
    }
    fn sum(&self, rhs: Quaternion) -> Quaternion {
        Quaternion {s:self.s+rhs.s, i:self.i+rhs.i, j:self.j+rhs.j, k:self.k + rhs.k}
    }
    fn multi(&self, rhs: &Quaternion) -> Quaternion {
        Quaternion {s:self.s*rhs.s-self.i*rhs.i-self.j*rhs.j-self.k*rhs.k,
            i:self.s*rhs.i+self.i*rhs.s+self.j*rhs.k-self.k*rhs.j,
            j:self.s*rhs.j-self.i*rhs.k+self.j*rhs.s+self.k*rhs.i,
            k:self.s*rhs.k+self.i*rhs.j-self.j*rhs.i+self.k*rhs.s}
    }
    fn print(&self) {
        println!("Quaternion({}, {}, {}, {})", self.s, self.i, self.j, self.k);
    }
    fn rotated(&self,theta: f32, u:&Quaternion) -> Quaternion {
        let q=f32_to_quaternion(theta.cos()).sum(f32_to_quaternion(theta.sin()).multi(u));
        q.multi(self).multi(&q.conjugate())
    }
    fn unitary(&self) -> Quaternion {
        let norm: f32=self.norm();
        Quaternion { s:self.s/norm, i:self.i/norm, j:self.j/norm, k:self.k/norm }
    }
    fn conjugate(&self) -> Quaternion {
        Quaternion {s: self.s, i:-self.i, j:-self.j, k:-self.k}
    }
}

fn f32_to_quaternion(a: f32) -> Quaternion {
    Quaternion { s: a, i:0., j:0., k:0. }
}

fn random_points(n: u32) -> Vec<[f32;3]> {
    let mut result: Vec<[f32;3]> = Vec::new();
    for _ in 0..n {
        result.push([rand::random::<f32>()*10., rand::random::<f32>()*10., rand::random::<f32>()*10.]);
    }
    result
}

fn to_vertex(input: &Vec<[f32;3]>) -> Vec<Vertex> {
    let mut result: Vec<Vertex> = Vec::with_capacity(input.len());
    for i in input.iter() {
        result.push(Vertex { position: [ i[0], i[1], i[2]] } );
    }
    result
}

// fn change (input: Vec<[f32;3]>, x: f32, y: f32, z: f32) -> Vec<[f32;3]> {
//     let mut result: Vec<[f32;3]> = Vec::new();
//     for i in input.iter() {
//         result.push([i[0]+x, i[1]+y, i[2]+z] );
//     }
//     result
// }

fn main() {
    let points = random_points(300);
    let mut camera_coords = [0., 0., 0.];
    let points_3d = to_vertex(&points);
    let event_loop = winit::event_loop::EventLoopBuilder::new().build().expect("Failed to build event loop");
    let (_window, display) = glium::backend::glutin::SimpleWindowBuilder::new().build(&event_loop);
    _window.set_cursor_grab(winit::window::CursorGrabMode::None).unwrap();
    let vertex_shader_src = r#"
        #version 140
        in vec3 position;

        vec4 qmul(vec4 a, vec4 b) {
            vec4 c = vec4(a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
                      a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
                      a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
                      a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]);
            return c;
        }

        float qnorm (vec4 a) {
            return sqrt(dot(a, a));
        }

        vec4 qconj (vec4 a) {
            return vec4(a[0], -a[1], -a[2], -a[3]);
        }

        vec4 quinv (vec4 a) {
            return qconj(a) / dot(a,a);
        }

        // vec3 rotate(vec3 u, vec3 v, float theta) {
        //     //theta /= 2;
        //     vec4 q = vec4(cos(theta), sin(theta)*u);
        //     return qmul(vec4(0,q),qmul(vec4(0,v),qconj(q))).yzw;
        // }

        vec3 rotate(vec3 u, vec3 v, float theta) {
            u = normalize(u);
            float h = theta * 0.5;

            vec4 q = vec4(
                cos(h),
                sin(h) * u.x,
                sin(h) * u.y,
                sin(h) * u.z
            );

            vec4 rq = qmul(q, qmul(vec4(0.0, v), qconj(q)));

            return rq.yzw;
        }

        uniform vec3 camera;
        uniform float fov;
        uniform float xang;
        uniform float yang;
        uniform vec2 camera_orientation;

        void main() {
            vec3 relative = position;
            relative = rotate(vec3(1,0,0), relative, -yang);
            relative = rotate(vec3(0,1,0), relative, -xang);
            relative -= camera;
            float z = relative.z;

            if (z <= 0.01) {
                gl_Position = vec4(0.0, 0.0, 0.0, 0.0);
                return;
            }

            vec2 projected = vec2(
                (fov * relative.x) / z,
                (fov * relative.y) / z
            );

            gl_Position = vec4(projected, 0.0, 1.0);
        }
    "#;
    _window.set_cursor_visible(true);
    let vertex_buffer = glium::VertexBuffer::new(&display, &points_3d ).unwrap();
    let index_buffer = glium::index::NoIndices(glium::index::PrimitiveType::Points);
    let fragment_shader_src = r#"
        #version 140
        out vec4 color;

        void main() {
            color = vec4(0.5, 1.0, 0.0, 1.0);
        }
    "#;
    let program = glium::Program::from_source(&display, vertex_shader_src, fragment_shader_src, None).expect("Failed to compile program");
    let mut rotation: [f32;2] = [0f32,0f32];
    let mut mouse_held: bool = false;
    let mut w_down = false;
    let mut s_down = false;
    let mut d_down = false;
    let mut a_down = false;
    let mut camera_orientation: [f32;2] = [0.,0.];
    event_loop.run(move | event, window_target| {
        match event {
            Event::WindowEvent { event, ..} => match event {
                winit::event::WindowEvent::KeyboardInput { event, .. } => {
                    if let Key::Character(ref s) = event.logical_key {
                        let pressed = event.state == ElementState::Pressed;

                        match s.as_str() {
                            "w" => w_down = pressed,
                            "s" => s_down = pressed,
                            "a" => a_down = pressed,
                            "d" => d_down = pressed,
                            _ => {}
                        }
                    }
                }
                winit::event::WindowEvent::CloseRequested => { window_target.exit() }
                winit::event::WindowEvent::MouseInput { state, button, .. } => {
                    if button == winit::event::MouseButton::Left {
                        mouse_held = state == winit::event::ElementState::Pressed;
                    }
                }
                _ => {}
            }
            Event::DeviceEvent {event, ..} => match event {
                winit::event::DeviceEvent::MouseMotion {delta} => {
                    if mouse_held {
                        rotation[0] += delta.0 as f32 * 0.002;
                        rotation[1] += delta.1 as f32 * 0.002;
                        rotation[1] = rotation[1].clamp(-1.5, 1.5);
                        camera_orientation[0] += rotation[0];
                        camera_orientation[1] += rotation[1];
                    }
                }
                _ => {}
            }

            Event::AboutToWait => {

                    if w_down { camera_coords[2] += 0.2 };
                    if s_down { camera_coords[2] -= 0.2 };
                    if a_down { camera_coords[0] -= 0.2 };
                    if d_down { camera_coords[0] += 0.2 };


                let uniforms = uniform! {
                    camera: (camera_coords[0] as f32, camera_coords[1] as f32, camera_coords[2] as f32),
                    fov: 0.1f32,
                    xang: rotation[0],
                    yang: rotation[1],
                    camera_orientation: camera_orientation,
                };
                let mut frame = display.draw();
                frame.clear_color(0.0, 0.0, 0.0, 1.0);
                frame.draw(&vertex_buffer, index_buffer, &program, &uniforms, &Default::default()).expect("Failed to draw");
                frame.finish().expect("Failed to swap");
            }
            _ => {}
        }
    }).expect("Error during loop run");
}