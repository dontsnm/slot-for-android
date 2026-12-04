// Interface > Info Bar > Pixel Bar: what Android reports becomes icons, the
// bottom bar lifts the shelf, and a real frame shows the bar where it is set.
use super::*;
use slot_ui::pixel_bar::Icon;

#[test]
fn what_android_reports_becomes_the_bars_icons_in_order() {
    assert!(pixel_icons(0).is_empty());
    // Wi-Fi with two rings, Bluetooth, a working SleepManager, a stopped BasicSync.
    let state = 1 | (2 << 1) | (1 << 3) | (1 << 4) | (1 << 5) | (1 << 6);
    assert_eq!(pixel_icons(state), [Icon::Moon(true), Icon::Sync(false), Icon::Wifi(2), Icon::Bluetooth]);
    let all = 1 | (3 << 1) | (1 << 3) | (1 << 4) | (1 << 6) | (1 << 7) | (1 << 8) | (1 << 9) | (1 << 10);
    assert_eq!(pixel_icons(all), [Icon::Trophy, Icon::Moon(false), Icon::Sync(true), Icon::Syncthing(true),
                                  Icon::Wifi(3), Icon::Bluetooth]);
}

#[test]
fn the_shelf_moves_up_by_the_bars_height_and_only_what_has_a_place_does() {
    let tex = slot_gfx::TexId::from_raw(1);
    let up = |d: Draw| lifted_by(d, 40.0);
    assert_eq!(up(Draw::Rect { x: 1.0, y: 100.0, w: 5.0, h: 6.0, colour: [0.0; 4] }),
               Draw::Rect { x: 1.0, y: 60.0, w: 5.0, h: 6.0, colour: [0.0; 4] });
    assert_eq!(up(Draw::Tex { x: 1.0, y: 100.0, w: 5.0, h: 6.0, tex, alpha: 0.5 }),
               Draw::Tex { x: 1.0, y: 60.0, w: 5.0, h: 6.0, tex, alpha: 0.5 });
    assert_eq!(up(Draw::Turned { x: 1.0, y: 100.0, w: 5.0, h: 6.0, tex, alpha: 1.0, turn: 0.1 }),
               Draw::Turned { x: 1.0, y: 60.0, w: 5.0, h: 6.0, tex, alpha: 1.0, turn: 0.1 });
    assert_eq!(up(Draw::Ink(None)), Draw::Ink(None));
    assert_eq!(up(Draw::Game), Draw::Game);
}

fn entries() -> Vec<RomEntry> {
    let json: Vec<String> = ["Pokemon Emerald", "Metroid Fusion"].iter().map(|n| format!(
        r#"{{"title":"{n}","platform":"GBA","uri":"content://roms/{n}.gba","code":"AXXE"}}"#)).collect();
    serde_json::from_str(&format!("[{}]", json.join(","))).unwrap()
}

/// The bright cyan of the Wi-Fi icon, counted in the top and the bottom
/// eighth of a rendered frame: (top, bottom).
fn wifi_pixels(engine: &mut Engine) -> (usize, usize) {
    for _ in 0..20 {
        engine.draw(0, || {});
        std::thread::sleep(std::time::Duration::from_millis(12));
    }
    let rgba = engine.gpu.read_frame();
    let (w, h) = panel_size();
    let (w, h) = (w as usize, h as usize);
    let cyan = |y0: usize, y1: usize| (y0..y1).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| {
        let at = (y * w + x) * 4;
        rgba[at + 2] > 200 && rgba[at + 1] > 150 && rgba[at] < 130
    }).count();
    (cyan(0, h / 8), cyan(h - h / 8, h))
}

#[test]
fn a_real_frame_shows_the_pixel_bar_at_the_top_or_bottom_and_none_otherwise() {
    let _surface = slot_gfx::TestEgl::new();
    menu_style::set_palette(None);
    let mut engine = Engine::new(1, Some(&entries())).unwrap();
    PIXEL_ICONS.store(1 | (3 << 1), Ordering::Release);
    // The Status Bar (the default): none of the bar's cyan.
    let (top, bottom) = wifi_pixels(&mut engine);
    assert_eq!((top, bottom), (0, 0), "Status Bar draws no LED icons here");
    // Pixel Bar at the top, then at the bottom, then OFF.
    engine.settings.info_bar = 1;
    let (top, bottom) = wifi_pixels(&mut engine);
    assert!(top > 30 && bottom == 0, "top: {top} {bottom}");
    engine.settings.pixel_bottom = true;
    let (top, bottom) = wifi_pixels(&mut engine);
    assert!(bottom > 30 && top == 0, "bottom: {top} {bottom}");
    engine.settings.info_bar = 2;
    assert_eq!(wifi_pixels(&mut engine), (0, 0), "OFF draws neither bar");
    assert!(!engine.pixel_bar.animating);
}

#[test]
fn touches_follow_the_shelf_up_only_with_the_bar_at_the_bottom() {
    let _surface = slot_gfx::TestEgl::new();
    let mut engine = Engine::new(1, Some(&entries())).unwrap();
    assert_eq!(engine.pixel_bar_lift(), 0.0, "Status Bar");
    engine.settings.info_bar = 1;
    assert_eq!(engine.pixel_bar_lift(), 0.0, "Pixel Bar at the top");
    engine.settings.pixel_bottom = true;
    assert_eq!(engine.pixel_bar_lift(), slot_ui::pixel_bar::BAR_H, "at the bottom");
    engine.settings.info_bar = 2;
    assert_eq!(engine.pixel_bar_lift(), 0.0, "OFF");
}

#[test]
fn no_status_bar_state_shows_over_the_open_cart_or_menus_unless_the_status_bar_is_on() {
    let _surface = slot_gfx::TestEgl::new();
    menu_style::set_palette(None);
    let mut engine = Engine::new(1, Some(&entries())).unwrap();
    *TASK_PILL.lock().unwrap() = "1\t0.5\tLABELS 4/8".to_string();
    TASK_PILL_REV.fetch_add(1, Ordering::AcqRel);
    let pill_draws = |engine: &mut Engine, overlay: ShelfOverlay| {
        engine.overlay = overlay;
        let mut out = Vec::new();
        engine.draw_menu_task_pill(&mut out);
        out.len()
    };
    for (name, overlay) in [("the open cart", ShelfOverlay::Core), ("Settings", ShelfOverlay::Settings { row: 0 }),
                            ("a menu", ShelfOverlay::Menu { row: 0 })] {
        engine.settings.info_bar = 0;
        assert!(pill_draws(&mut engine, overlay.clone()) > 0, "the Status Bar's sync state shows over {name}");
        engine.settings.info_bar = 1;
        assert_eq!(pill_draws(&mut engine, overlay.clone()), 0, "not with the Pixel Bar, over {name}");
        engine.settings.info_bar = 2;
        assert_eq!(pill_draws(&mut engine, overlay), 0, "nor with the bars OFF, over {name}");
    }
}
