use gpui_icons_build::{Layout, VariantSpec};

fn main() {
    gpui_icons_build::generate_variants(VariantSpec {
        enum_name: "KubaiIcon",
        variant_enum_name: "KubaiVariant",
        wrapper_name: "KubaiLine",
        set_id: "kubai",
        icons_dir: "assets/icons",
        manifest: "assets/kubai-names.txt",
        layout: Layout::Category,
        variants: &["outline", "line-duo", "fill", "solid-tint"],
        default_variant: "outline",
        strip_variant_suffix: false,
        colorful_variants: &["line-duo", "solid-tint"],
    });
}
