use gpui_icons_build::{Layout, SetSpec};

fn main() {
    gpui_icons_build::generate_set(SetSpec {
        enum_name: "LucideIcon",
        set_id: "lucide",
        icons_dir: "assets/icons",
        manifest: "assets/lucide-names.txt",
        layout: Layout::Flat,
        default_style: None,
        expected_count: 2490,
    });
}
