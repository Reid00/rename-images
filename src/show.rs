use colored::Colorize;

pub fn show_ascii() {
    println!(
        "{}",
        r#"
            ooooo
            `888'
             888  ooo. .oo.  .oo.    .oooo.    .oooooooo  .ooooo.
             888  `888P"Y88bP"Y88b  `P  )88b  888' `88b  d88' `88b
             888   888   888   888   .oP"888  888   888  888ooo888
             888   888   888   888  d8(  888  `88bod8P'  888    .o
            o888o o888o o888o o888o `Y888""8o `8oooooo.  `Y8bod8P'
                                              d"     YD
                                              "Y88888P'

        "#
        .bright_yellow()
    )
}
