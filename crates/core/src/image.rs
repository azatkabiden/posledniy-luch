use std::{fs::File, io::BufWriter, path::Path};

pub fn save_rgba8(path: impl AsRef<Path>, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.as_ref().parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut e = png::Encoder::new(BufWriter::new(File::create(path)?), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    e.write_header()?.write_image_data(rgba)?;
    Ok(())
}
