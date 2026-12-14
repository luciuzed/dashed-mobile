use super::api;
use dashed_model::{Fault, MAX_IMAGE_SIZE, Reply, WidgetImage};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, File, HtmlCanvasElement, HtmlImageElement, Url};

pub(super) struct PreparedImage {
    pub image: WidgetImage,
    pub width: f64,
    pub height: f64,
}

fn unreadable() -> Fault {
    Fault::new("Dashed could not read that image. Try a PNG, JPEG, or WebP.")
}

pub(super) async fn prepare(file: File) -> Reply<PreparedImage> {
    if file.size() > 64.0 * 1024.0 * 1024.0 {
        return Err(Fault::new("Choose an image smaller than 64 MB."));
    }

    let image = HtmlImageElement::new().map_err(|_| unreadable())?;
    let url = Url::create_object_url_with_blob(&file).map_err(|_| unreadable())?;
    image.set_src(&url);
    let decoded = JsFuture::from(image.decode()).await;
    let result = decoded
        .map_err(|_| unreadable())
        .and_then(|_| prepare_decoded(&image, &file));
    let _ = Url::revoke_object_url(&url);
    result
}

fn prepare_decoded(image: &HtmlImageElement, file: &File) -> Reply<PreparedImage> {
    let width = f64::from(image.natural_width());
    let height = f64::from(image.natural_height());
    if width == 0.0 || height == 0.0 {
        return Err(unreadable());
    }
    let source = encode(image, width, height)
        .ok_or_else(|| Fault::new("Dashed could not prepare the image. Try a smaller file."))?;
    let filename = file.name();
    let name = match filename.trim() {
        "" => "Image".to_owned(),
        name => name.chars().take(255).collect(),
    };
    let image = WidgetImage {
        name,
        source: source.into(),
        cropped: false,
    };
    Ok(PreparedImage {
        image,
        width,
        height,
    })
}

fn encode(image: &HtmlImageElement, width: f64, height: f64) -> Option<String> {
    let canvas: HtmlCanvasElement = api::document()
        .create_element("canvas")
        .ok()?
        .dyn_into()
        .ok()?;
    let scale = (2048.0 / width.max(height)).min(1.0);
    canvas.set_width((width * scale).round().max(1.0) as u32);
    canvas.set_height((height * scale).round().max(1.0) as u32);
    let context: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    context
        .draw_image_with_html_image_element_and_dw_and_dh(
            image,
            0.0,
            0.0,
            f64::from(canvas.width()),
            f64::from(canvas.height()),
        )
        .ok()?;
    for (format, quality) in [
        ("image/webp", 0.88),
        ("image/webp", 0.72),
        ("image/jpeg", 0.84),
    ] {
        let source = canvas
            .to_data_url_with_type_and_encoder_options(format, &quality.into())
            .ok()?;
        if source.len() <= MAX_IMAGE_SIZE
            && [
                "data:image/webp;base64,",
                "data:image/png;base64,",
                "data:image/jpeg;base64,",
            ]
            .iter()
            .any(|prefix| source.starts_with(prefix))
        {
            return Some(source);
        }
    }
    None
}
