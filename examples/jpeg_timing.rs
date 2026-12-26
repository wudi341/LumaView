//! Compare the decoder's streaming and in-memory inputs on a known test JPEG.
use std::{
    fs,
    io::{BufRead, BufReader, Cursor, Seek},
    path::PathBuf,
    time::Instant,
};
use zune_jpeg::{
    JpegDecoder, JpegScale,
    zune_core::{colorspace::ColorSpace, options::DecoderOptions},
};

fn measure(source: impl BufRead + Seek, scale: Option<JpegScale>) -> anyhow::Result<usize> {
    let mut decoder = JpegDecoder::new_with_options(
        source,
        DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::BGRA),
    );
    decoder.decode_headers()?;
    let size = match scale {
        Some(s) => decoder.scaled_output_buffer_size(s),
        None => decoder.output_buffer_size(),
    }
    .filter(|&bytes| bytes <= 256 * 1024 * 1024)
    .ok_or_else(|| anyhow::anyhow!("Bad size"))?;
    let mut output = vec![0; size];
    if let Some(s) = scale {
        decoder.decode_scaled_into(s, &mut output)?;
    } else {
        decoder.decode_into(&mut output)?;
    }
    Ok(std::hint::black_box(output).len())
}

fn main() -> anyhow::Result<()> {
    let path = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Expected a JPEG fixture"))?,
    );
    anyhow::ensure!(fs::metadata(&path)?.len() < 128 * 1024 * 1024);
    for scale in [Some(JpegScale::Quarter), Some(JpegScale::Half), None] {
        let timer = Instant::now();
        let size = measure(
            BufReader::with_capacity(65536, fs::File::open(&path)?),
            scale,
        )?;
        let streamed = timer.elapsed();
        let timer = Instant::now();
        let bytes = measure(Cursor::new(fs::read(&path)?), scale)?;
        let buffered = timer.elapsed();
        anyhow::ensure!(size == bytes);
        println!("{scale:?} {bytes} bytes, file {streamed:?}, memory {buffered:?}");
    }
    Ok(())
}
