use gpui_icons_build::{Layout, SetSpec};

fn main() {
    gpui_icons_build::generate_set(SetSpec {
        enum_name: "RemixIcon",
        set_id: "remix",
        icons_dir: "assets/icons",
        manifest: "assets/remixicon-names.txt",
        layout: Layout::Category,
        default_style: None,
        expected_count: 3229,
    });
}
