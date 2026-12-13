use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

use lutara::CpuSurface;

#[path = "shared/gallery.rs"]
mod gallery;

fn main() -> io::Result<()> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "target/gallery-screenshots".into()),
    );
    let prior = std::env::args_os().nth(2).map(PathBuf::from);
    fs::create_dir_all(&output)?;
    let mut surface = CpuSurface::new(gallery::WIDTH, gallery::HEIGHT)?;
    gallery::capture(|name, scene, changed| {
        if changed {
            surface.render(scene);
        }
        if let Some(folder) = &prior
            && !name.starts_with("reflow-")
            && !name.starts_with("collection-")
            && !name.starts_with("text-ime-")
            && !name.starts_with("overlay-")
        {
            let mut bytes = Vec::new();
            surface.write_ppm(&mut bytes)?;
            if bytes != fs::read(folder.join(format!("{name}.ppm")))? {
                return Err(io::Error::other(format!(
                    "historical frame differs: {name}"
                )));
            }
            eprintln!("verified {name} against retained PPM");
            return Ok(());
        }
        let mut writer = BufWriter::new(File::create(output.join(format!("{name}.ppm")))?);
        surface.write_ppm(&mut writer)?;
        writer.flush()
    })?;
    let mut size = None;
    gallery::capture_shell(|name, bounds, scene, changed| {
        if size != Some(bounds) {
            let [_, _, w, h] = bounds.edges();
            surface = CpuSurface::new(w as u32, h as u32)?;
            size = Some(bounds);
        }
        if changed {
            surface.render(scene)
        }
        let mut writer = BufWriter::new(File::create(output.join(format!("{name}.ppm")))?);
        surface.write_ppm(&mut writer)?;
        writer.flush()
    })
}

#[test]
fn showcase_walkthrough() -> io::Result<()> {
    let mut count = 0;
    gallery::capture_shell(|_, _, _, _| {
        count += 1;
        Ok(())
    })?;
    assert_eq!(count, 10);
    Ok(())
}
