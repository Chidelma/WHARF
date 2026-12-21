use std::path::Path;

pub struct SparseBundle;

impl SparseBundle {
    const ENDING: &'static str = ".sparsebundle";
    const BANDS: &'static str = "bands";

    pub fn is_bundle(path: &Path) -> bool {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.to_lowercase().ends_with(Self::ENDING) && path.join(Self::BANDS).is_dir()
    }

    pub fn holds(path: &Path) -> bool {
        path.ancestors().any(Self::is_bundle)
    }
}
