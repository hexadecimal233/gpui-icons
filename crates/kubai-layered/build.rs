use gpui_icons_build::{Layout, VariantSpec};

fn main() {
    gpui_icons_build::generate_variants(VariantSpec {
        enum_name: "KubaiLayeredIcon",
        variant_enum_name: "KubaiLayeredVariant",
        wrapper_name: "KubaiLayered",
        set_id: "kubai-layered",
        icons_dir: "assets/icons",
        manifest: "assets/kubai-layered-names.txt",
        layout: Layout::Category,
        variants: &["color", "soft"],
        default_variant: "color",
        strip_variant_suffix: false,
        colorful_variants: &["color", "soft"],
    });
}
