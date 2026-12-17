//! Fixed entry order, permissions and timestamps, independent of the host.
use flate2::{Compression, write::GzEncoder};
use rust_quality::Result;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

pub(super) fn zip(folder: &str, files: &[(&str, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for (name, contents) in files {
        archive.start_file(format!("{folder}/{name}"), options)?;
        archive.write_all(contents)?;
    }
    Ok(archive.finish()?.into_inner())
}

pub(super) fn tar_gz(folder: &str, files: &[(&str, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (name, contents) in files {
        let mut header = tar::Header::new_ustar();
        header.set_mode(if *name == "pomodoro" { 0o755 } else { 0o644 });
        header.set_size(u64::try_from(contents.len())?);
        archive.append_data(&mut header, format!("{folder}/{name}"), contents.as_slice())?;
    }
    Ok(archive.into_inner()?.finish()?)
}

#[test]
fn linux_archive_preserves_the_executable_bit_only_for_the_program() -> Result<()> {
    let files = [("pomodoro", vec![1, 2]), ("NOTICE", vec![3])];
    let data = tar_gz("timer", &files)?;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(data.as_slice()));
    let mut entries = archive.entries()?;
    for (name, mode) in [("timer/pomodoro", 0o755), ("timer/NOTICE", 0o644)] {
        let entry = entries.next().ok_or("missing archive member")??;
        assert_eq!(entry.path()?.to_string_lossy(), name);
        assert_eq!(entry.header().mode()?, mode);
    }
    assert!(entries.next().is_none());
    Ok(())
}

#[test]
fn windows_archive_round_trips_nested_files() -> Result<()> {
    use std::io::Read;
    let files = [("pomodoro.exe", vec![1, 2]), ("rust/notice", vec![3])];
    let data = zip("timer", &files)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(data))?;
    assert_eq!(archive.len(), files.len());
    for (name, expected) in files {
        let mut actual = Vec::new();
        archive
            .by_name(&format!("timer/{name}"))?
            .read_to_end(&mut actual)?;
        assert_eq!(actual, expected);
    }
    Ok(())
}
