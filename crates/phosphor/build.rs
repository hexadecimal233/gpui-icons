fn main() {
    gpui_icons_build::generate_weighted(
        "PhosphorIcon",
        "phosphor",
        "assets/icons",
        "assets/phosphor-names.txt",
        &["thin", "light", "regular", "bold", "fill", "duotone"],
        1512,
    );
}
