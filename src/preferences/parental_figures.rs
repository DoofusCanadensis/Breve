//! Renders of the Parental Controls mockup, light and dark, into `BREVE_FIGURE_DIR`.

use adw::prelude::*;

use super::parental_page::{advanced_group, resting_page, Lock};
use super::Preferences;

const WIDTH: i32 = 960;
const HEIGHT: i32 = 720;

fn window(lock: Lock) -> Preferences {
    let prefs = Preferences::default();
    prefs.set_default_size(WIDTH, HEIGHT);
    prefs.show_parental(lock);
    prefs
}

fn draw(prefs: &impl IsA<gtk::Window>, height: i32, path: &str) {
    draw_at(prefs, WIDTH, height, path);
}

fn draw_at(window: &impl IsA<gtk::Window>, width: i32, height: i32, path: &str) {
    window.set_default_size(width, height);
    let Some((node, _, _)) =
        crate::manual::figures::widget_node(window.as_ref().upcast_ref::<gtk::Widget>(), 1.0)
    else {
        panic!("{path}: the window drew nothing");
    };
    let renderer = gtk::gsk::CairoRenderer::new();
    renderer.realize(None).expect("an off-screen renderer");
    renderer
        .render_texture(&node, None)
        .save_to_png(path)
        .expect("the picture is written");
    renderer.unrealize();
}

fn unlock_dialog(prefs: &Preferences) {
    let dialog = crate::support::password_dialog::password_dialog(
        &gettextrs::gettext("Unlock Parental Controls"),
        &gettextrs::gettext("Enter the parent password."),
        &gettextrs::gettext("Unlock"),
        adw::ResponseAppearance::Suggested,
        |_| {},
    );
    dialog.present(Some(prefs));
}

#[test]
#[ignore = "writes PNG files"]
fn render_parental_mockups() {
    skip_without_gtk!();
    let directory = std::env::var("BREVE_FIGURE_DIR").unwrap_or_else(|_| ".".to_owned());
    let display = gtk::gdk::Display::default().expect("a display");
    gtk::IconTheme::for_display(&display).add_resource_path("/io/github/ceearrbee/Breve/icons");
    crate::home::figures::load_style();
    crate::settings::MOTION_ENABLED.set(false);
    let walks: Vec<String> = crate::onboarding::walks::ALL_WALKS
        .iter()
        .map(|walk| walk.as_key().to_owned())
        .collect();
    crate::settings::set_walks_seen(&walks);
    let manager = adw::StyleManager::default();
    for (scheme, suffix) in [
        (adw::ColorScheme::ForceLight, ""),
        (adw::ColorScheme::ForceDark, "-dark"),
    ] {
        manager.set_color_scheme(scheme);
        crate::appearance::apply();
        let at = |name: &str| format!("{directory}/{name}{suffix}.png");
        draw(&window(Lock::Unset), HEIGHT, &at("2-set-password"));
        draw(&window(Lock::Locked), HEIGHT, &at("3-locked"));
        let prefs = window(Lock::Locked);
        unlock_dialog(&prefs);
        draw(&prefs, HEIGHT, &at("4-unlock"));
        draw(&window(Lock::Unlocked), HEIGHT, &at("5-unlocked"));
        draw(&window(Lock::Unlocked), 2700, &at("5-unlocked-full"));
        let advanced = adw::Clamp::builder()
            .maximum_size(560)
            .child(&advanced_group(true))
            .margin_top(24)
            .margin_bottom(24)
            .build();
        crate::home::figures::render(&advanced, 640, 420, &at("6-advanced"));
        let resting = adw::ToolbarView::new();
        resting.add_top_bar(&adw::HeaderBar::new());
        resting.set_content(Some(&resting_page("07:00")));
        let window = adw::Window::builder().content(&resting).build();
        draw_at(&window, 400, HEIGHT, &at("9-resting"));
    }
}
