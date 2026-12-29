use super::*;
use base64::Engine as _;

const REMOTE: &str = "https://images.example.com/news/hero.png?w=600";

fn picture(format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(3, 2, image::Rgb([9, 80, 200])))
        .write_to(&mut std::io::Cursor::new(&mut bytes), format)
        .expect("drawn");
    bytes
}

fn data_url(mime: &str, bytes: &[u8]) -> String {
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{data}")
}

#[test]
fn only_a_picture_that_shows_has_a_menu() {
    let inside = data_url("image/png", &picture(image::ImageFormat::Png));
    assert_eq!(offered(Some(&inside), false), Some(inside.clone()));
    // A remote one only once the mail's images are loaded: held back, it is never fetched.
    assert_eq!(offered(Some(REMOTE), false), None);
    assert_eq!(offered(Some(REMOTE), true), Some(REMOTE.to_string()));
    for other in [
        "http://images.example.com/a.png",
        "file:///etc/passwd",
        "data:text/html;base64,AAAA",
        "blob:x",
        "",
        "é",
    ] {
        assert_eq!(offered(Some(other), true), None, "{other}");
    }
    assert_eq!(offered(None, true), None);
}

#[test]
fn a_picture_in_the_mail_keeps_its_bytes_and_format() {
    for (format, kind) in [
        (image::ImageFormat::Png, ImageKind::Png),
        (image::ImageFormat::Jpeg, ImageKind::Jpeg),
        (image::ImageFormat::Gif, ImageKind::Gif),
        (image::ImageFormat::WebP, ImageKind::Webp),
    ] {
        let bytes = picture(format);
        // Whatever type the mail says it is.
        let (found, loaded) = load(&data_url("image/png", &bytes), None).expect("read");
        assert_eq!((found, loaded), (kind, bytes));
    }
}

#[test]
fn what_is_no_picture_is_refused() {
    let svg = data_url("image/svg+xml", b"<svg><script>alert(1)</script></svg>");
    assert!(load(&svg, None).is_err());
    assert!(load(&data_url("image/png", b"MZ\x90\0"), None).is_err());
    assert!(load("data:image/png,plain", None).is_err());
    assert!(load("data:image/png;base64,***", None).is_err());
}

#[test]
fn a_copy_nimbra_has_is_used_without_the_network() {
    let bytes = picture(image::ImageFormat::Png);
    let (kind, loaded) = load(REMOTE, Some(bytes.clone())).expect("read");
    assert_eq!((kind, loaded), (ImageKind::Png, bytes));
}

#[test]
fn the_name_offered_ends_as_the_bytes_say() {
    let name = |src, alt, kind| file_name(src, alt, kind);
    assert_eq!(name(REMOTE, "Hero", ImageKind::Png), "hero.png");
    // Its own spelling of the ending stays when it is right, and gives way when it is not.
    let jpeg = "https://a.example/Photo%20one.JPEG";
    assert_eq!(name(jpeg, "", ImageKind::Jpeg), "Photo one.jpeg");
    assert_eq!(name(jpeg, "", ImageKind::Webp), "Photo one.webp");
    // An address with no file name in it, and a picture in the mail itself.
    let opaque = "https://a.example/open?id=1";
    assert_eq!(
        name(opaque, " Our \n team ", ImageKind::Gif),
        "Our team.gif"
    );
    assert_eq!(
        name("data:image/png;base64,AA", "", ImageKind::Png),
        "image.png"
    );
    // A description can't name a program or a place.
    let bad = name("data:image/png;base64,AA", "../../run.exe", ImageKind::Png);
    assert!(bad.ends_with(".png") && !bad.contains('/'), "{bad}");
    let long = name("data:,", &"a".repeat(500), ImageKind::Png);
    assert_eq!(long.len(), 84);
}

#[test]
fn a_copied_picture_is_a_png() {
    let png = picture(image::ImageFormat::Png);
    assert_eq!(
        for_clipboard(ImageKind::Png, png.clone())
            .expect("copied")
            .bytes,
        png
    );
    for (format, kind) in [
        (image::ImageFormat::Jpeg, ImageKind::Jpeg),
        (image::ImageFormat::Gif, ImageKind::Gif),
        (image::ImageFormat::WebP, ImageKind::Webp),
    ] {
        let copied = for_clipboard(kind, picture(format)).expect("copied");
        assert_eq!(copied.format, gpui::ImageFormat::Png);
        let shown = image::load_from_memory(&copied.bytes).expect("read");
        assert_eq!((shown.width(), shown.height()), (3, 2));
    }
    assert!(for_clipboard(ImageKind::Jpeg, b"\xff\xd8\xffbroken".to_vec()).is_none());
}

#[test]
fn a_long_moving_picture_kept_still_is_fetched_as_it_was_sent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = super::super::app_tests::open(&mut app);
    let gif = "https://images.example.com/party.gif?x=1";
    nimbra.update(cx, |n, _| {
        for src in [REMOTE, gif] {
            let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, vec![1]);
            n.images.insert(src.to_string(), Arc::new(image));
        }
        assert_eq!(n.image_kept(REMOTE), Some(vec![1]));
        assert_eq!(n.image_kept(gif), None);
        assert_eq!(n.image_kept("https://images.example.com/other.png"), None);
    });
}

#[test]
fn copy_image_puts_the_picture_on_the_clipboard() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = super::super::app_tests::open(&mut app);
    let bytes = picture(image::ImageFormat::Png);
    let window = cx.update(|window, _| window.window_handle());
    nimbra.update(cx, |n, cx| {
        let image = MailImage {
            src: data_url("image/png", &bytes),
            alt: String::new(),
            account: None,
            window,
        };
        n.image_picked(image, ImageAct::Copy, cx);
    });
    cx.run_until_parked();
    let copied = cx.update(|_, cx| cx.read_from_clipboard()).expect("copied");
    match copied.entries() {
        [gpui::ClipboardEntry::Image(image)] => assert_eq!(image.bytes, bytes),
        other => panic!("{other:?}"),
    }
}
