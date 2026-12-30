#[test]
fn capture_watch_settings() {
    let (mut app, _folder) = preview();
    open(&mut app, Section::Voice);
    interact(&mut app, |ui| {
        let center = super::last(ui, "Encode streams with the GPU");
        let (w, h, pixels) = super::drawn(ui);
        let page = image::RgbaImage::from_raw(w, h, pixels).unwrap();
        let y = (center.y * 2.0) as u32 - 110;
        let crop = image::imageops::crop_imm(&page, 0, y, w, 480.min(h - y)).to_image();
        crop.save(std::env::var("WATCH_SCREENSHOT").unwrap())
            .unwrap();
    });
}
