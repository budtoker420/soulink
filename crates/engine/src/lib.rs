//! Window, input, game loop and renderer for the game.
//!
//! The engine exists for one game. It knows nothing about dungeons: the game
//! hands it meshes, texture layers and a camera, and gets back input and a
//! steady fixed-rate update tick.

pub mod app;
pub mod camera;
pub mod gpu;
pub mod image;
pub mod input;
pub mod mesh;
pub mod offscreen;
pub mod renderer;
pub mod timestep;

pub use app::{AppConfig, Game, run};
pub use camera::Camera;
pub use gpu::Gpu;
pub use image::Image;
pub use input::InputState;
pub use mesh::{MeshData, Vertex};
pub use renderer::{FrameParams, Lighting, Renderer};
pub use timestep::FixedTimestep;

/// Physical key codes, re-exported so the game does not depend on `winit`.
pub use winit::keyboard::KeyCode;

/// Maths types, re-exported so the game uses the same `glam` as the engine.
pub use glam;
