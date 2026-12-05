//! `.3vpl` graph and `.3vplproj` project files — Phase 0.2.

mod model;
mod project;
mod sample;
mod validate;

pub use sample::{example_graph, example_project};

pub use model::*;
pub use project::{
    load_project_bundle, load_vpl, load_vplproj, save_vpl, save_vplproj, validate_project,
    ProjectBundle, ValidateOptions,
};
pub use validate::{validate_vpl, validate_vplproj, ValidationError};