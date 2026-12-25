fn main() {
    cfg_select! {
        target_os = "wasi" => {}
        _ => {
            #[cfg(target_family = "wasm")]
            maui_platform::web_init();
            liquid_ui_example::configure(maui_platform::application())
                .with_quit_mode(maui::QuitMode::LastWindowClosed)
                .run(liquid_ui_example::launch);
        }
    }
}
