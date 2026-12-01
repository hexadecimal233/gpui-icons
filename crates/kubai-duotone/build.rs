use gpui_icons_build::{Layout, SetSpec};

fn main() {
    gpui_icons_build::generate_set(SetSpec {
        enum_name: "KubaiDuotoneIcon",
        set_id: "kubai-duotone",
        icons_dir: "assets/icons",
        manifest: "assets/kubai-duotone-names.txt",
        layout: Layout::Category,
        default_style: None,
        colorful: false,
    });
}
