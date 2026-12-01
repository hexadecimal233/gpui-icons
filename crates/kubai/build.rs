use gpui_icons_build::{Layout, SetSpec};

fn main() {
    gpui_icons_build::generate_set(SetSpec {
        enum_name: "KubaiIcon",
        set_id: "kubai",
        icons_dir: "assets/icons",
        manifest: "assets/kubai-names.txt",
        layout: Layout::Category,
        default_style: None,
        expected_count: 1438,
    });
}
