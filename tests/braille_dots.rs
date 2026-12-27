#![cfg(feature = "braille")]

use image::{GrayImage, Luma};
use tapciify::renderers::braille::BrailleArtConverter;

#[test]
fn renders_each_braille_dot_at_its_own_pixel() {
    let positions = [
        (0, 0),
        (0, 1),
        (0, 2),
        (1, 0),
        (1, 1),
        (1, 2),
        (0, 3),
        (1, 3),
    ];
    for (dot, (x, y)) in positions.into_iter().enumerate() {
        let mut image = GrayImage::new(4, 8);
        image.put_pixel(x, y, Luma([255]));
        let art = image.braille_art(false).unwrap();
        assert_eq!(
            art.characters[0].character,
            char::from_u32(0x2800 | (1 << dot)).unwrap(),
            "dot {}",
            dot + 1
        );
        assert!(
            art.characters[1..]
                .iter()
                .all(|p| p.character == '\u{2800}')
        );
    }
}
