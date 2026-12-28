use skia_safe::Image;

use meme_generator_core::error::Error;
use meme_generator_utils::{
    builder::InputImage, encoder::make_png_or_gif, image::ImageExt, tools::local_date,
};

use crate::{options::NoOptions, register_meme};

fn flip_horizontal(
    images: Vec<InputImage>,
    _: Vec<String>,
    _: NoOptions,
) -> Result<Vec<u8>, Error> {
    let func = |images: Vec<Image>| Ok(images[0].flip_horizontal());
    make_png_or_gif(images, func)
}

fn flip_vertical(images: Vec<InputImage>, _: Vec<String>, _: NoOptions) -> Result<Vec<u8>, Error> {
    let func = |images: Vec<Image>| Ok(images[0].flip_vertical());
    make_png_or_gif(images, func)
}

register_meme!(
    "image_flip_horizontal",
    flip_horizontal,
    min_images = 1,
    max_images = 1,
    min_texts = 0,
    max_texts = 0,
    keywords = &[
        "镜像",
        "镜像图片",
        "水平镜像",
        "左右镜像",
        "水平翻转",
        "左右翻转",
    ],
    date_created = local_date(2026, 12, 28),
    date_modified = local_date(2026, 12, 28),
);

register_meme!(
    "image_flip_vertical",
    flip_vertical,
    min_images = 1,
    max_images = 1,
    min_texts = 0,
    max_texts = 0,
    keywords = &["垂直镜像", "上下镜像", "垂直翻转", "上下翻转"],
    date_created = local_date(2026, 12, 28),
    date_modified = local_date(2026, 12, 28),
);

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use skia_safe::{Codec, Color, Data, Image, Rect};

    use meme_generator_core::meme::{self, Meme};
    use meme_generator_utils::{
        decoder::CodecExt,
        encoder::{GifEncoder, encode_png},
        tools::{new_paint, new_surface},
    };

    use crate::registry::MemeDeclaration;

    fn sample_image() -> Image {
        let mut surface = new_surface((40, 20));
        let canvas = surface.canvas();
        canvas.clear(Color::RED);
        canvas.draw_rect(
            Rect::from_ltrb(20.0, 0.0, 40.0, 10.0),
            &new_paint(Color::GREEN),
        );
        canvas.draw_rect(
            Rect::from_ltrb(0.0, 10.0, 20.0, 20.0),
            &new_paint(Color::BLUE),
        );
        canvas.draw_rect(
            Rect::from_ltrb(20.0, 10.0, 40.0, 20.0),
            &new_paint(Color::YELLOW),
        );
        surface.image_snapshot()
    }

    fn decode(data: &[u8]) -> Codec<'static> {
        Codec::from_data(Data::new_copy(data)).unwrap()
    }

    fn assert_pixel(image: &Image, x: i32, y: i32, expected: Color) {
        let pix = image.peek_pixels().unwrap();
        let c = pix.get_color((x, y));
        assert!(
            (c.r() as i16 - expected.r() as i16).abs() <= 10
                && (c.g() as i16 - expected.g() as i16).abs() <= 10
                && (c.b() as i16 - expected.b() as i16).abs() <= 10,
            "pixel ({x}, {y}) mismatch: got {c:?}, expected {expected:?}"
        );
    }

    fn get_meme(name: &str) -> Box<dyn Meme> {
        inventory::iter::<MemeDeclaration>
            .into_iter()
            .find(|d| d.name == name)
            .map(|d| (d.builder)())
            .unwrap_or_else(|| panic!("{name} should be registered"))
    }

    fn generate(meme: &dyn Meme, data: Vec<u8>) -> Vec<u8> {
        meme.generate(
            vec![meme::Image {
                name: "test.png".to_string(),
                data,
            }],
            vec![],
            HashMap::new(),
        )
        .unwrap()
    }

    #[test]
    fn test_image_flip_horizontal_and_vertical() {
        let horizontal = get_meme("image_flip_horizontal");
        let info = horizontal.info();
        assert_eq!(
            info.keywords,
            vec![
                "镜像",
                "镜像图片",
                "水平镜像",
                "左右镜像",
                "水平翻转",
                "左右翻转",
            ]
        );
        assert!(info.params.options.is_empty());
        assert_eq!(info.params.min_images, 1);
        assert_eq!(info.params.max_images, 1);
        assert_eq!(info.params.min_texts, 0);
        assert_eq!(info.params.max_texts, 0);

        let png = encode_png(sample_image()).unwrap();

        let out = generate(horizontal.as_ref(), png.clone());
        let mut codec = decode(&out);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (40, 20)
        );
        let frame = codec.get_frame(0).unwrap();
        assert_pixel(&frame, 5, 5, Color::GREEN);
        assert_pixel(&frame, 35, 5, Color::RED);
        assert_pixel(&frame, 5, 15, Color::YELLOW);
        assert_pixel(&frame, 35, 15, Color::BLUE);

        let preview = horizontal.generate_preview(HashMap::new()).unwrap();
        let mut preview_codec = decode(&preview);
        assert_eq!(preview_codec.get_frame_count(), 1);
        assert_eq!(
            (
                preview_codec.dimensions().width,
                preview_codec.dimensions().height
            ),
            (500, 500)
        );

        let vertical = get_meme("image_flip_vertical");
        let info = vertical.info();
        assert_eq!(
            info.keywords,
            vec!["垂直镜像", "上下镜像", "垂直翻转", "上下翻转"]
        );
        assert!(info.params.options.is_empty());
        assert_eq!(info.params.min_images, 1);
        assert_eq!(info.params.max_images, 1);

        let out = generate(vertical.as_ref(), png);
        let mut codec = decode(&out);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (40, 20)
        );
        let frame = codec.get_frame(0).unwrap();
        assert_pixel(&frame, 5, 5, Color::BLUE);
        assert_pixel(&frame, 35, 5, Color::YELLOW);
        assert_pixel(&frame, 5, 15, Color::RED);
        assert_pixel(&frame, 35, 15, Color::GREEN);

        let preview = vertical.generate_preview(HashMap::new()).unwrap();
        let mut preview_codec = decode(&preview);
        assert_eq!(preview_codec.get_frame_count(), 1);
        assert_eq!(
            (
                preview_codec.dimensions().width,
                preview_codec.dimensions().height
            ),
            (500, 500)
        );
    }

    #[test]
    fn test_image_flip_gif_preserves_frames() {
        let horizontal = get_meme("image_flip_horizontal");

        let colors = [Color::RED, Color::GREEN, Color::BLUE];
        let mut encoder = GifEncoder::new();
        for &color in &colors {
            let mut surface = new_surface((16, 8));
            let canvas = surface.canvas();
            canvas.clear(Color::BLACK);
            canvas.draw_rect(Rect::from_ltrb(8.0, 0.0, 16.0, 8.0), &new_paint(color));
            encoder.add_frame(surface.image_snapshot(), 0.1).unwrap();
        }
        let gif = encoder.finish().unwrap();

        let out = generate(horizontal.as_ref(), gif);
        let mut codec = decode(&out);
        assert_eq!(codec.get_frame_count(), 3);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (16, 8)
        );
        for (i, &color) in colors.iter().enumerate() {
            let frame = codec.get_frame(i).unwrap();
            assert_pixel(&frame, 4, 4, color);
            assert_pixel(&frame, 12, 4, Color::BLACK);
        }
    }
}
