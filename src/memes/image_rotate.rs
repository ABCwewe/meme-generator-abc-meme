use skia_safe::Image;

use meme_generator_core::error::Error;
use meme_generator_utils::{
    builder::{InputImage, MemeOptions},
    encoder::make_png_or_gif,
    image::ImageExt,
    shortcut,
    tools::local_date,
};

use crate::register_meme;

const DEFAULT_DEGREES: f32 = 90.0;

#[derive(MemeOptions)]
struct RotateOptions {
    /// 顺时针旋转角度
    #[option(
        short,
        long,
        long_aliases = ["角度", "angle"],
        default = 90.0,
    )]
    degrees: Option<f32>,
}

fn image_rotate(
    images: Vec<InputImage>,
    _: Vec<String>,
    options: RotateOptions,
) -> Result<Vec<u8>, Error> {
    let degrees = options.degrees.unwrap_or(DEFAULT_DEGREES);
    if !degrees.is_finite() {
        return Err(Error::MemeFeedback("旋转角度必须是有限数值".to_string()));
    }
    let func = |images: Vec<Image>| Ok(images[0].rotate(degrees));
    make_png_or_gif(images, func)
}

register_meme!(
    "image_rotate",
    image_rotate,
    min_images = 1,
    max_images = 1,
    min_texts = 0,
    max_texts = 0,
    keywords = &[
        "旋转",
        "旋转图片",
        "图片旋转",
        "旋转90",
        "顺时针旋转",
        "顺时针旋转90",
    ],
    shortcuts = &[
        shortcut!("旋转180", options = &[("degrees", 180.0)]),
        shortcut!("旋转270", options = &[("degrees", 270.0)]),
        shortcut!("逆时针旋转", options = &[("degrees", -90.0)]),
        shortcut!("逆时针旋转90", options = &[("degrees", -90.0)]),
    ],
    date_created = local_date(2026, 12, 28),
    date_modified = local_date(2026, 12, 28),
);

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use skia_safe::{Codec, Color, Data, Image, Rect};

    use meme_generator_core::meme::{self, Meme, MemeOption, OptionValue};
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

    fn generate(meme: &dyn Meme, data: Vec<u8>, options: HashMap<String, OptionValue>) -> Vec<u8> {
        meme.generate(
            vec![meme::Image {
                name: "test.png".to_string(),
                data,
            }],
            vec![],
            options,
        )
        .unwrap()
    }

    #[test]
    fn test_image_rotate_static() {
        let decl = inventory::iter::<MemeDeclaration>
            .into_iter()
            .find(|d| d.name == "image_rotate")
            .expect("image_rotate should be registered");
        let meme = (decl.builder)();

        let info = meme.info();
        assert_eq!(
            info.keywords,
            vec![
                "旋转",
                "旋转图片",
                "图片旋转",
                "旋转90",
                "顺时针旋转",
                "顺时针旋转90",
            ]
        );
        assert_eq!(info.params.min_images, 1);
        assert_eq!(info.params.max_images, 1);
        assert_eq!(info.params.min_texts, 0);
        assert_eq!(info.params.max_texts, 0);
        assert_eq!(info.params.options.len(), 1);
        match &info.params.options[0] {
            MemeOption::Float { name, default, .. } => {
                assert_eq!(name, "degrees");
                assert_eq!(*default, Some(90.0));
            }
            other => panic!("unexpected option: {other:?}"),
        }

        let png = encode_png(sample_image()).unwrap();

        // 默认顺时针旋转 90°
        let out = generate(meme.as_ref(), png.clone(), HashMap::new());
        let mut codec = decode(&out);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (20, 40)
        );
        let frame = codec.get_frame(0).unwrap();
        assert_pixel(&frame, 5, 10, Color::BLUE);
        assert_pixel(&frame, 15, 10, Color::RED);
        assert_pixel(&frame, 5, 30, Color::YELLOW);
        assert_pixel(&frame, 15, 30, Color::GREEN);

        // 旋转 180°
        let out = generate(
            meme.as_ref(),
            png.clone(),
            HashMap::from([("degrees".to_string(), OptionValue::Float(180.0))]),
        );
        let mut codec = decode(&out);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (40, 20)
        );
        let frame = codec.get_frame(0).unwrap();
        assert_pixel(&frame, 10, 5, Color::YELLOW);
        assert_pixel(&frame, 30, 5, Color::BLUE);
        assert_pixel(&frame, 10, 15, Color::GREEN);
        assert_pixel(&frame, 30, 15, Color::RED);

        // 逆时针旋转 90°（-90°）
        let out = generate(
            meme.as_ref(),
            png,
            HashMap::from([("degrees".to_string(), OptionValue::Float(-90.0))]),
        );
        let mut codec = decode(&out);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (20, 40)
        );
        let frame = codec.get_frame(0).unwrap();
        assert_pixel(&frame, 5, 10, Color::GREEN);
        assert_pixel(&frame, 15, 10, Color::YELLOW);
        assert_pixel(&frame, 5, 30, Color::RED);
        assert_pixel(&frame, 15, 30, Color::BLUE);

        let preview = meme.generate_preview(HashMap::new()).unwrap();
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
    fn test_image_rotate_gif_preserves_frames() {
        let decl = inventory::iter::<MemeDeclaration>
            .into_iter()
            .find(|d| d.name == "image_rotate")
            .expect("image_rotate should be registered");
        let meme = (decl.builder)();

        let colors = [Color::RED, Color::GREEN, Color::BLUE];
        let mut encoder = GifEncoder::new();
        for &color in &colors {
            let mut surface = new_surface((16, 8));
            surface.canvas().clear(color);
            encoder.add_frame(surface.image_snapshot(), 0.1).unwrap();
        }
        let gif = encoder.finish().unwrap();

        let out = generate(meme.as_ref(), gif, HashMap::new());
        let mut codec = decode(&out);
        assert_eq!(codec.get_frame_count(), 3);
        assert_eq!(
            (codec.dimensions().width, codec.dimensions().height),
            (8, 16)
        );
        for (i, &color) in colors.iter().enumerate() {
            let frame = codec.get_frame(i).unwrap();
            assert_pixel(&frame, 4, 8, color);
        }
    }
}
