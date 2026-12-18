use std::path::{Path, PathBuf};

use aquilum_core::Core;
use aquilum_core::files::gate;
use aquilum_core::files::error::FileCommandError;

use aquilum_core::files::names::{attachments_dir, split_name};
pub use aquilum_core::files::names::{normalize_folder, resolve};

use crate::file_ops::{first_free, sanitize_file_name};

pub fn notes_dir(core: &Core, workspace: &Path) -> PathBuf {
    crate::paths::absolute(workspace, &normalize_folder(&core.settings.get_config().files.notes, ""))
}

#[derive(Clone, Copy)]
pub enum Source<'a> {
    Path(&'a Path),
    Bytes(&'a [u8], &'a str),
}

pub fn import(core: &Core, workspace: &Path, beside: Option<&Path>, source: Source<'_>, fallback_name: &str, fallback_ext: &str) -> Result<String, FileCommandError> {
    let folder = attachments_dir(&core.settings.get_config().files.folder, workspace, beside);
    std::fs::create_dir_all(&folder)?;
    let original = match &source {
        Source::Path(path) => path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        Source::Bytes(_, name) => (*name).to_owned(),
    };
    let (stem, ext) = split_name(&original, fallback_ext);
    let base = match sanitize_file_name(&stem) {
        name if name.is_empty() => fallback_name.to_owned(),
        name => name,
    };
    let name = |i: usize| if i == 0 { format!("{base}.{ext}") } else { format!("{base} {i}.{ext}") };
    let target = first_free(|i| folder.join(name(i)), |target| match &source {
        Source::Path(path) => gate::copy(core, path, target),
        Source::Bytes(bytes, _) => gate::create_binary(core, target, bytes).map(drop),
    })?;
    Ok(crate::paths::relative(workspace, &target).unwrap_or_default())
}
