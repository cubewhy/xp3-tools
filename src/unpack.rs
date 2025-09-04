use std::{
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::PathBuf,
};

use xp3::XP3Reader;

pub fn unpack_one(input: &PathBuf, output_dir: &PathBuf, callback: impl Fn(f32, &str) -> ()) -> anyhow::Result<()> {
    let stream = BufReader::new(File::open(input)?);

    let xp3 = XP3Reader::open_archive(stream)
        .map_err(|err| anyhow::anyhow!("Failed to open xp3 archive: {err:?}"))?;

    let entries = xp3.entries();
    let entries_size = entries.len();

    for (i, (name, _)) in xp3.entries().enumerate() {
        // calculate progress
        let progress: f32 = (i as f32 + 1.0) / entries_size as f32;
        callback(progress, name);

        let path = output_dir.join(name.replace("\\", "/"));
        fs::create_dir_all(path.parent().ok_or_else(|| {
            anyhow::anyhow!(
                "Failed to get parent dir of file {}",
                path.to_string_lossy()
            )
        })?)?;

        xp3.unpack(
            &name.into(),
            &mut BufWriter::new(File::create(path)?),
        ).map_err(|err| anyhow::anyhow!("Failed to unpack file {name}: {err:?}"))?;
    }

    Ok(())
}
