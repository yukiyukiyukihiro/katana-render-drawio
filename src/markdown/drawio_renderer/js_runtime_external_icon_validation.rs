use super::MAX_ICON_BYTES;

const MAX_ICON_DIMENSION: u32 = 4096;

pub(super) fn validate_png(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_ICON_BYTES || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Draw.io external icon is not a PNG".to_string());
    }
    let dimensions =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png)
            .into_dimensions()
            .map_err(|error| format!("Draw.io external icon dimensions failed: {error}"))?;
    if dimensions.0 == 0
        || dimensions.1 == 0
        || dimensions.0 > MAX_ICON_DIMENSION
        || dimensions.1 > MAX_ICON_DIMENSION
    {
        return Err("Draw.io external icon dimensions are invalid".to_string());
    }
    Ok(())
}
