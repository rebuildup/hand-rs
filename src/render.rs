//! Renderer-neutral snapshots. No GPU, camera, global player or display clock.
//!
//! ```
//! use hand_motion::render::{Clip, Model, Side};
//! let model = Model::default(); // keep it across frames
//! let frame = model.sample(Clip::Typing, 0.57).unwrap();
//! let left = frame.hand(Side::Left).unwrap();
//! let index_tip_mm = left.joints[1][3];
//! assert_eq!(left.indices.len() % 3, 0);
//! ```
use crate::{
    contact, folds::FineSkin, gestures, live, motion, pen, studies, typing, Body, Pen, Skeleton,
    State, Surface, V,
};
use glam::Vec3;
use std::sync::{Arc, OnceLock};

/// Triangle indices are local to one hand. Both sides face outwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Side {
    Left = 0,
    Right = 1,
}

/// Subdivision steps. Studio matches the reference viewer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Detail {
    Preview,
    #[default]
    Studio,
    High,
}

/// Interleaved GPU input, 40 bytes. Location 2 is in the original right-hand
/// material chart even for a mirrored hand. It does not move with the pose.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Undeformed XYZ in mm, then palmar weight in `[0,1]`.
    pub rest_palm: [f32; 4],
}
/// Five finger chains. Each row contains three joint centers and the terminal pad.
pub type Joints = [[[f32; 3]; 4]; 5];

/// Joint-only path. Does not construct a surface or require a Model.
pub fn joints(rig: &Skeleton, side: Side) -> Joints {
    rig.fingers.map(|f| {
        f.joint.map(|mut p| {
            if side == Side::Left {
                p.x = -p.x;
            }
            point(p)
        })
    })
}

#[derive(Clone, Debug)]
pub struct HandMesh {
    pub side: Side,
    pub joints: Joints,
    pub vertices: Vec<Vertex>,
    /// Three u32 values per triangle. Shared across frames of one model and side.
    pub indices: Arc<[u32]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Clip {
    Study = 0,
    Grip = 1,
    Opposition = 2,
    ThumbAround = 3,
    Typing = 4,
    Writing = 5,
    Phone = 6,
    Piano = 7,
    Pads = 8,
    Mixer = 9,
    Wave = 10,
}
impl Clip {
    pub const ALL: [Self; 11] = [
        Self::Study,
        Self::Grip,
        Self::Opposition,
        Self::ThumbAround,
        Self::Typing,
        Self::Writing,
        Self::Phone,
        Self::Piano,
        Self::Pads,
        Self::Mixer,
        Self::Wave,
    ];
    pub fn duration(self) -> f64 {
        match self {
            Self::Study => 6.,
            Self::Grip | Self::Opposition => 5.,
            Self::ThumbAround => 1.88,
            Self::Typing => typing::DURATION,
            _ => studies::DURATION,
        }
    }
}

/// Contact and tool data keep their original meanings. Study activations are
/// authored values, not measured forces.
pub enum Interaction {
    None,
    Keyboard {
        keys: Vec<typing::Key>,
        active: Option<typing::Strike>,
        entered: usize,
        force_n: f64,
    },
    Pen(Box<PenState>),
    Study {
        activation: [f64; 5],
        triangles: Vec<[f32; 4]>,
    },
}

pub struct PenState {
    pub rod: pen::Rod,
    pub barrel: V,
    pub patches: [live::Patch; 3],
    pub supports: [pen::Contact; 5],
}

/// An owned frame. Sampling again never invalidates a Rust frame.
pub struct Frame {
    pub seconds: f64,
    pub hands: Vec<HandMesh>,
    pub interaction: Interaction,
}
impl Frame {
    pub fn hand(&self, side: Side) -> Option<&HandMesh> {
        self.hands.iter().find(|h| h.side == side)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Time,
    Wrinkles,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Time => "expected seconds within the clip",
            Self::Wrinkles => "expected wrinkle strength in 0..=1.5",
        })
    }
}
impl std::error::Error for Error {}

pub struct Model {
    skin: Surface,
    fine: FineSkin,
    indices: [Arc<[u32]>; 2],
    wrinkles: f64,
    spin: OnceLock<live::Performance>,
}
impl Default for Model {
    fn default() -> Self {
        Self::new(Detail::Studio)
    }
}
fn point(v: V) -> [f32; 3] {
    v.as_vec3().to_array()
}
impl Model {
    pub fn new(detail: Detail) -> Self {
        let skin = Surface::default();
        let fine = FineSkin::new(
            &skin,
            match detail {
                Detail::Preview => 1,
                Detail::Studio => 2,
                Detail::High => 3,
            },
        );
        let indices = std::array::from_fn(|side| {
            fine.faces
                .iter()
                .flat_map(|&[a, b, c, d]| {
                    if side == 0 {
                        [a, c, b, c, a, d]
                    } else {
                        [a, b, c, c, d, a]
                    }
                })
                .collect()
        });
        Self {
            skin,
            fine,
            indices,
            wrinkles: 1.,
            spin: OnceLock::new(),
        }
    }
    pub fn set_wrinkles(&mut self, value: f64) -> Result<(), Error> {
        if !(0.0..=1.5).contains(&value) {
            return Err(Error::Wrinkles);
        }
        self.wrinkles = value;
        Ok(())
    }
    /// Upload once for each side. Indices have no offsets into other hands.
    pub fn indices(&self, side: Side) -> &[u32] {
        &self.indices[side as usize]
    }
    pub fn vertex_count(&self) -> usize {
        self.fine.material.len()
    }
    fn finish(&self, side: Side, joints: Joints, points: Vec<[f32; 3]>) -> HandMesh {
        let indices = self.indices[side as usize].clone();
        let mut normals = vec![Vec3::ZERO; points.len()];
        for tri in indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from_array(points[i as usize]));
            let n = (b - a).cross(c - a);
            for &i in tri {
                normals[i as usize] += n;
            }
        }
        let vertices = points
            .into_iter()
            .zip(normals)
            .zip(&self.fine.material)
            .map(|((position, n), &rest_palm)| Vertex {
                position,
                normal: n.normalize_or_zero().to_array(),
                rest_palm,
            })
            .collect();
        HandMesh {
            side,
            joints,
            vertices,
            indices,
        }
    }
    /// Sample any existing skeleton. A left hand mirrors local X.
    pub fn pose(&self, rig: &Skeleton, side: Side) -> HandMesh {
        self.surface(rig, side, None)
    }
    fn surface(&self, rig: &Skeleton, side: Side, grip: Option<f64>) -> HandMesh {
        let mut pts = self.fine.pose(
            &self.skin.deform(rig),
            self.wrinkles,
            rig.body.size(),
            rig.opposition,
        );
        if let Some(t) = grip {
            gestures::settle(&self.fine.material, &mut pts, t);
        }
        if side == Side::Left {
            for p in &mut pts {
                p[0] = -p[0];
            }
        }
        self.finish(side, joints(rig, side), pts)
    }
    /// Custom parameters and motor commands can use their own forward simulation.
    pub fn from_live(&self, f: &live::Frame) -> Frame {
        let rig = f.skeleton();
        let mut pts = self.fine.pose(
            &f.vertices(&self.skin, &rig),
            self.wrinkles,
            1.,
            rig.opposition,
        );
        let s = &f.state;
        contact::fit(
            &self.fine.faces,
            &mut pts,
            s.barrel(),
            s.rod.axis,
            &f.hits(),
        );
        let hand = self.finish(Side::Right, joints(&rig, Side::Right), pts);
        Frame {
            seconds: f.time,
            hands: vec![hand],
            interaction: Interaction::Pen(Box::new(PenState {
                rod: s.rod,
                barrel: s.barrel(),
                patches: s.patches,
                supports: s.supports,
            })),
        }
    }
    /// Absolute seconds, both endpoints included. Physics clips round to
    /// the nearest 1/2400 s. Rewinding is independent of previous samples.
    pub fn sample(&self, clip: Clip, seconds: f64) -> Result<Frame, Error> {
        if !(0.0..=clip.duration()).contains(&seconds) {
            return Err(Error::Time);
        }
        let tick = (seconds * 2400.).round() as u32;
        let t = if clip == Clip::Study {
            tick as f64 / 2400.
        } else {
            seconds
        };
        let mut interaction = Interaction::None;
        let hands = match clip {
            Clip::ThumbAround => {
                let p = self.spin.get_or_init(|| {
                    live::Performance::new(Pen::default(), live::Material::default(), 0)
                });
                return Ok(self.from_live(p.get(tick)));
            }
            Clip::Typing => {
                let pair = typing::Pair::sample(t, &self.skin, &self.fine, self.wrinkles);
                let s = pair.pose;
                interaction = Interaction::Keyboard {
                    keys: s.keys,
                    active: s.active,
                    entered: s.entered,
                    force_n: pair.force,
                };
                pair.meshes
                    .into_iter()
                    .enumerate()
                    .map(|(i, points)| {
                        let side = [Side::Left, Side::Right][i];
                        self.finish(
                            side,
                            s.hands[i].joint_positions().map(|f| f.map(point)),
                            points,
                        )
                    })
                    .collect()
            }
            Clip::Study => {
                let mut s = State::default();
                for _ in 0..1400 {
                    s.step(Body::default(), motion::study(0.), [[0.; 3]; 5]);
                }
                s.tick = 0;
                s.advance(Body::default(), tick as u64, motion::study);
                vec![self.pose(&Skeleton::new(Body::default(), &s), Side::Right)]
            }
            Clip::Grip => vec![self.surface(&gestures::pose(t), Side::Right, Some(t))],
            Clip::Opposition => vec![self.pose(&gestures::opposition(t), Side::Right)],
            _ => {
                let id = clip as usize - Clip::Writing as usize;
                let (scene, chains) =
                    studies::Scene::with_joints(id, t, &self.skin, &self.fine, self.wrinkles);
                interaction = Interaction::Study {
                    activation: scene.contact,
                    triangles: scene.triangles,
                };
                vec![self.finish(Side::Right, chains.map(|f| f.map(point)), scene.hand)]
            }
        };
        Ok(Frame {
            seconds: t,
            hands,
            interaction,
        })
    }
}

/// Optional source strings. These examples compile in the host renderer.
pub mod shaders {
    pub const GLSL_VERTEX: &str = include_str!("../shaders/hand.vert");
    pub const GLSL_FRAGMENT: &str = include_str!("../shaders/hand.frag");
    pub const WGSL: &str = include_str!("../shaders/hand.wgsl");
}

impl HandMesh {
    /// Borrow this frame's interleaved vertex buffer for a native-endian upload.
    pub fn vertex_bytes(&self) -> &[u8] {
        const {
            assert!(std::mem::size_of::<Vertex>() == 10 * std::mem::size_of::<f32>());
        }
        // SAFETY: repr(C), all ten floats initialized, no padding. The byte
        // slice is immutable and cannot outlive this borrow.
        unsafe {
            std::slice::from_raw_parts(
                self.vertices.as_ptr().cast(),
                std::mem::size_of_val(self.vertices.as_slice()),
            )
        }
    }

    /// Borrow the local triangle list as native-endian Uint32 data.
    pub fn index_bytes(&self) -> &[u8] {
        // SAFETY: u32 contains no padding. Lifetime tied to this mesh's Arc.
        unsafe {
            std::slice::from_raw_parts(
                self.indices.as_ptr().cast(),
                std::mem::size_of_val(self.indices.as_ref()),
            )
        }
    }
}
