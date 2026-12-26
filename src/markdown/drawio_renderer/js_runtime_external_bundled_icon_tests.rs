use super::super::icon_validation::validate_png;
use super::*;

#[test]
fn bundled_canonical_icon_does_not_require_the_remote_transport() -> Result<(), String> {
    let path = "data/icons/business-collection-2027/60/cart-9-128.png";
    let url = Url::parse(&format!("https://icons.diagrams.net/iconfinder/{path}"))
        .map_err(|error| error.to_string())?;
    let bundled = [super::super::super::drawio_resource(path.to_owned(), ICON)];
    let cache = Cache::new(MAX_TOTAL_BYTES as u64);
    let deadline = Instant::now() + TOTAL_TIMEOUT;
    let resources = load_urls(
        [url.clone()],
        &BundledIconTransport {
            resources: &bundled,
            remote: FailedTransport,
        },
        &cache,
        deadline,
    )?;
    assert_eq!(resources.len(), 1);
    assert!(resources[0].external);
    assert_eq!(resources[0].path, path);
    assert_eq!(resources[0].content, bundled[0].content);
    assert_remote_transport_unavailable(url, deadline);
    Ok(())
}

fn assert_remote_transport_unavailable(url: Url, deadline: Instant) {
    let uncached = Cache::new(MAX_TOTAL_BYTES as u64);
    assert_eq!(
        load_urls(
            [url],
            &BundledIconTransport {
                resources: &[],
                remote: FailedTransport,
            },
            &uncached,
            deadline,
        )
        .err()
        .as_deref(),
        Some("transport unavailable")
    );
}

#[test]
fn invalid_bundled_icon_cannot_be_replaced_by_the_remote_transport() -> Result<(), String> {
    let path = "data/icons/business-collection-2027/60/cart-9-128.png";
    let url = Url::parse(&format!("https://icons.diagrams.net/iconfinder/{path}"))
        .map_err(|error| error.to_string())?;
    let mut broken = super::super::super::drawio_resource(path.to_owned(), ICON);
    broken.content = "!".to_owned();
    let transport = BundledIconTransport {
        resources: &[broken],
        remote: FakeTransport,
    };
    let cache = Cache::new(MAX_TOTAL_BYTES as u64);
    let error = load_urls([url], &transport, &cache, Instant::now() + TOTAL_TIMEOUT)
        .err()
        .ok_or("invalid bundled icon must be rejected")?;
    assert!(error.starts_with("Bundled Draw.io icon could not be decoded:"));
    Ok(())
}

struct InvalidImageTransport;

impl IconTransport for InvalidImageTransport {
    fn fetch(&self, _url: &Url, _deadline: Instant) -> Result<Vec<u8>, String> {
        Ok(b"not a PNG".to_vec())
    }
}

#[test]
fn icon_fetch_rejects_invalid_image_without_caching() -> Result<(), String> {
    let url = Url::parse("https://icons.diagrams.net/iconfinder/data/icons/a/test.png")
        .map_err(|error| error.to_string())?;
    let cache = Cache::new(MAX_TOTAL_BYTES as u64);
    let error = cached_or_fetch(
        &url,
        &InvalidImageTransport,
        &cache,
        Instant::now() + TOTAL_TIMEOUT,
    )
    .err()
    .ok_or("invalid image must be rejected")?;
    assert!(error.contains("not a PNG"));
    let result = cached_or_fetch(&url, &FakeTransport, &cache, Instant::now() + TOTAL_TIMEOUT)?;
    assert_eq!(result.as_ref(), ICON);
    Ok(())
}

struct PanicTransport;

impl IconTransport for PanicTransport {
    fn fetch(&self, _url: &Url, _deadline: Instant) -> Result<Vec<u8>, String> {
        std::panic::resume_unwind(Box::new("worker failure"))
    }
}

struct LargeTransport;

impl IconTransport for LargeTransport {
    fn fetch(&self, _url: &Url, _deadline: Instant) -> Result<Vec<u8>, String> {
        let mut bytes = ICON.to_vec();
        bytes.resize(MAX_ICON_BYTES, 0);
        Ok(bytes)
    }
}

#[test]
fn aggregate_icon_budget_rejects_ninth_megabyte() -> Result<(), String> {
    let count = MAX_TOTAL_BYTES / MAX_ICON_BYTES + 1;
    let urls = (0..count)
        .map(|index| {
            Url::parse(&format!(
                "https://icons.diagrams.net/iconfinder/data/icons/a/{index}.png"
            ))
            .map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let error = load_urls(
        urls,
        &LargeTransport,
        &Cache::new(MAX_TOTAL_BYTES as u64),
        Instant::now() + TOTAL_TIMEOUT,
    )
    .err()
    .ok_or("aggregate budget must reject excessive resources")?;
    assert!(error.contains("icon budget exceeded"));
    Ok(())
}

#[test]
fn icon_fetch_rejects_expired_budget_and_transport_failure() -> Result<(), String> {
    let url = Url::parse("https://icons.diagrams.net/iconfinder/data/icons/a/test.png")
        .map_err(|error| error.to_string())?;
    let cache = Cache::new(MAX_TOTAL_BYTES as u64);
    let expired = cached_or_fetch(&url, &FakeTransport, &cache, Instant::now())
        .err()
        .ok_or("expired deadline must fail")?;
    assert!(expired.contains("budget timed out"));
    let error = cached_or_fetch(
        &url,
        &FailedTransport,
        &cache,
        Instant::now() + TOTAL_TIMEOUT,
    )
    .err()
    .ok_or("transport failure must propagate")?;
    assert!(error.contains("transport unavailable"));
    Ok(())
}

#[test]
fn icon_fetch_handles_empty_work_and_panicked_worker() -> Result<(), String> {
    let cache = Cache::new(MAX_TOTAL_BYTES as u64);
    assert!(
        parallel::fetch_icons_in_parallel(&[], &FakeTransport, &cache, Instant::now())?.is_empty()
    );
    let url = Url::parse("https://icons.diagrams.net/iconfinder/data/icons/a/test.png")
        .map_err(|error| error.to_string())?;
    let error = parallel::fetch_icons_in_parallel(
        &[url],
        &PanicTransport,
        &cache,
        Instant::now() + TOTAL_TIMEOUT,
    )
    .err()
    .ok_or("worker panic must propagate")?;
    assert!(error.contains("worker panicked"));
    Ok(())
}

#[test]
fn icon_validation_rejects_truncated_and_oversized_png() {
    let truncated = b"\x89PNG\r\n\x1a\n";
    assert!(validate_png(truncated).is_err_and(|error| error.contains("dimensions failed")));
    let mut oversized = vec![0; MAX_ICON_BYTES + 1];
    oversized[..truncated.len()].copy_from_slice(truncated);
    assert!(validate_png(&oversized).is_err_and(|error| error.contains("not a PNG")));
}

#[test]
fn icon_validation_rejects_decodable_png_with_excessive_dimensions() -> Result<(), String> {
    const EXCESSIVE_WIDTH: u32 = 4097;
    let image = image::RgbaImage::new(EXCESSIVE_WIDTH, 1);
    let mut output = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut output, image::ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    let error = validate_png(&output.into_inner())
        .err()
        .ok_or("wide PNG must be rejected")?;
    assert!(error.contains("dimensions are invalid"));
    Ok(())
}
