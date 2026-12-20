pub mod dirs;
pub mod paths;
use std::path::PathBuf;

pub type PathResult = Result<PathBuf, std::io::Error>;
