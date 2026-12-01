use gpui_icons_build::{Layout, VariantSpec};

fn main() {
    gpui_icons_build::generate_variants(VariantSpec {
        enum_name: "PhosphorIcon",
        variant_enum_name: "Variant",
        wrapper_name: "Phosphor",
        set_id: "phosphor",
        icons_dir: "assets/icons",
        manifest: "assets/phosphor-names.txt",
        layout: Layout::Flat,
        variants: &["thin", "light", "regular", "bold", "fill", "duotone"],
        default_variant: "regular",
        strip_variant_suffix: true,
        colorful_variants: &[],
    });
}
