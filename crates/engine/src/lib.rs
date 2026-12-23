//! Window, input, game loop, renderer and sound output for the game.
//!
//! The engine exists for one game. It knows nothing about dungeons: the game
//! hands it meshes, texture layers, a camera, the moving instances to draw
//! ([`Scene`]) and a 2D overlay draw list, and gets back input and a steady
//! fixed-rate update tick.

pub mod app;
pub mod audio;
pub mod camera;
pub mod discord;
mod font;
pub mod gpu;
pub mod image;
pub mod input;
pub mod mesh;
pub mod offscreen;
pub mod pacing;
pub mod renderer;
pub mod scene;
pub mod timestep;
pub mod ui;
mod ui_pass;
mod upscale;

pub use app::{AppConfig, Game, run};
pub use audio::Audio;
pub use camera::Camera;
pub use gpu::{Gpu, MAX_TEXTURE_LAYERS};
pub use image::Image;
pub use input::{InputState, MouseButton};
pub use mesh::{MeshData, Vertex};
pub use pacing::FrameCap;
pub use renderer::{ActorFill, FrameParams, Lighting, Renderer, Sky};
pub use scene::{Instance, MAX_LIGHTS, MeshId, PointLight, Scene};
pub use timestep::FixedTimestep;
pub use ui::{Color, Ui};

/// Physical key codes, re-exported so the game does not depend on `winit`.
pub use winit::keyboard::KeyCode;

/// Maths types, re-exported so the game uses the same `glam` as the engine.
pub use glam;
