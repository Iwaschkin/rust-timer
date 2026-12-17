//! The Afterglow tile. Two hand-drawn sprites keep the clock hands and eyes
//! legible all the way down to the small Windows title-bar icon.

use ico::{IconDir, IconDirEntry, IconImage, ResourceType};
use rust_quality::Result;
use std::{fs, path::Path};

const SIZES: [u32; 10] = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];

const SMALL: [&str; 16] = [
    "....aaaaaaaa....",
    "..aaaaaaaaaaaa..",
    ".aaa*aaaaaa*aaa.",
    ".abbbbbbyyyybbb.",
    "bbbbbbbyyyyyybbb",
    "bb*bbbyyyynyyybb",
    "cccccwyyyynyyywc",
    "cncccnwwwwnwnwwc",
    "dnnnnnwwwwnnwwwd",
    "dnynyndddddddddn",
    "ennnnneeeeeeeenn",
    "nrnnnnnerrrrrrnn",
    "nnnnnnnnrryyynnn",
    ".nnnnnnnnnnnnnn.",
    "..nnnnnnnnnnnn..",
    "....nnnnnnnn....",
];

const LARGE: [&str; 32] = [
    "......aaaaaaaaaaaaaaaaaaaa......",
    "....aaaaaaaaaaaaaaaaaaaaaaaa....",
    "...aaaaaaaaaaaaaaaaaaaaaaaaaa...",
    "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa..",
    ".aaaaaaa*aaaaaaaaayyyyyyaaaaaaa.",
    ".aaaaaa***aaaaaayyyyyyyyyyaaaaa.",
    "aaaaaaaawaaaaaayyyyyyyyyyyyaaaaa",
    "bbbbbbbbbbbbbbyyyyyyyyyyyyyybbbb",
    "bbb*bbbbbbbbbyyyyyynnyyyyyyyybbb",
    "bbbbbbbbbbbbbyyyyyynnyyyyyyyybbb",
    "bbbbbbbbb*bbwwwwwwwnnwwwnnwwwbbb",
    "ccccccccccccwwwwwwwnnwwnnwwwwwcc",
    "ccccccccccccwwwwwwwnnwnnwwwwwwcc",
    "ccccccccccccwwwwwwwnnnnwwwwwwwcc",
    "dddddndddddddndddddnnwwwwwwwwddd",
    "dddddnnndddnnndddddddddddddddddd",
    "dddddnnnnnnnnndwwwwwwwwwwwwwwddd",
    "eeeeennnnnnnnneeeeeeeeeeeeeeeeee",
    "eeeeennynnnynneeeewwwwwwwwweeeee",
    "eeeeennnnnnnnneeeeeeeeeeeeeeeenn",
    "rrnnrrnnnnnnnerrrrrrrrrrrrrrnnnn",
    "rrnrrrrnnnnnrrrrrrrryyyyyrrnnnnn",
    "rrnrrrnnnnnnnrrrrrrrrrrrrnnnnnnn",
    "rrnnrrnnnnnnnneeerryyyyyrrrnnnnn",
    "rrrnnnnnnnnnnnnrrrrrrrrrrnnnnnnn",
    "nnnnnnnnnnnnnnnnnrrryyyrrrrnnnnn",
    ".nnnnnnnnnnnnnnnnnnrrrrrrnnnnnn.",
    ".nnnnnnnnnnnnnnnnnnnnrrrnnnnnnn.",
    "..nnnnnnnnnnnnnnnnnnnnnnnnnnnn..",
    "...nnnnnnnnnnnnnnnnnnnnnnnnnn...",
    "....nnnnnnnnnnnnnnnnnnnnnnnn....",
    "......nnnnnnnnnnnnnnnnnnnn......",
];

fn image(size: u32) -> Result<IconImage> {
    let sprite: &[&str] = if size < 32 { &SMALL } else { &LARGE };
    let grid = sprite.len();
    if sprite.iter().any(|row| row.len() != grid) {
        return Err("Icon sprite must be square".into());
    }
    let side = usize::try_from(size)?;
    let sample = |i| (2 * i + 1) * grid / (2 * side);
    let mut pixels = Vec::new();
    for y in 0..side {
        let row = sprite.get(sample(y)).ok_or("Missing icon row")?;
        for x in 0..side {
            let color: u32 = match row.as_bytes().get(sample(x)) {
                Some(b'.') => 0,
                Some(b'a') => 0x282043ff,
                Some(b'b') => 0x49306fff,
                Some(b'c') => 0x8e417aff,
                Some(b'd') => 0xe76679ff,
                Some(b'e') => 0xff9967ff,
                Some(b'r') => 0xa13e68ff,
                Some(b'y') => 0xffefaaff,
                Some(b'w') => 0xffca78ff,
                Some(b'n') => 0x110f29ff,
                Some(b'*') => 0xfff4dfff,
                _ => return Err("Unknown icon pixel".into()),
            };
            pixels.extend(color.to_be_bytes());
        }
    }
    Ok(IconImage::from_rgba_data(size, size, pixels))
}

fn files() -> Result<(Vec<u8>, Vec<u8>)> {
    let mut icon = IconDir::new(ResourceType::Icon);
    for size in SIZES {
        icon.add_entry(IconDirEntry::encode(&image(size)?)?);
    }
    let mut ico = Vec::new();
    icon.write(&mut ico)?;
    let mut png = Vec::new();
    image(512)?.write_png(&mut png)?;
    Ok((ico, png))
}

pub(super) fn generate(root: &Path) -> Result<()> {
    let dir = root.join("assets");
    let (ico, png) = files()?;
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("pomodoro.ico"), ico)?;
    fs::write(dir.join("pomodoro.png"), png)?;
    Ok(())
}

#[test]
fn shipped_icons_match_artwork_at_every_size() -> Result<()> {
    use std::io::Cursor;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let (ico, png) = files()?;
    assert!(fs::read(root.join("pomodoro.ico"))? == ico);
    assert!(fs::read(root.join("pomodoro.png"))? == png);
    let decoded = IconDir::read(Cursor::new(ico))?;
    assert_eq!(decoded.entries().len(), SIZES.len());
    for (entry, size) in decoded.entries().iter().zip(SIZES) {
        let tile = entry.decode()?;
        assert_eq!((tile.width(), tile.height()), (size, size));
        assert!(tile.rgba_data() == image(size)?.rgba_data());
    }
    Ok(())
}
