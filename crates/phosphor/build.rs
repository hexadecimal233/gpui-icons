fn main() {
    gpui_icons_build::generate_variants(
        "PhosphorIcon",
        "phosphor",
        "assets/icons",
        "assets/phosphor-names.txt",
        &["thin", "light", "regular", "bold", "fill", "duotone"],
    );
}
