use knave_ui::UiImage;

const WELCOME_ICON_SVG: &str = include_str!("../data/icons/knave-welcome.svg");
const LOGO_DARK_SVG: &str = include_str!("../data/icons/knave-logo-dark.svg");
const LOGO_LIGHT_SVG: &str = include_str!("../data/icons/knave-logo-light.svg");

pub fn window_icon() -> Option<UiImage> {
    UiImage::from_svg(WELCOME_ICON_SVG, 64, 64)
}

pub fn logo_image(light: bool) -> Option<UiImage> {
    let svg = if light { LOGO_LIGHT_SVG } else { LOGO_DARK_SVG };
    UiImage::from_svg(svg, 160, 160)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_svgs_rasterize_cleanly() {
        let icon = window_icon().expect("window icon SVG must rasterize");
        assert_eq!((icon.width(), icon.height()), (64, 64));
        assert!(icon.pixels().as_chunks::<4>().0.iter().any(|px| px[3] > 0));

        for light in [false, true] {
            let logo = logo_image(light).expect("brand logo SVG must rasterize");
            assert_eq!((logo.width(), logo.height()), (160, 160));
            assert!(logo.pixels().as_chunks::<4>().0.iter().any(|px| px[3] > 0));
        }
    }
}
