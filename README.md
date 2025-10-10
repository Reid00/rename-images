# Rename-images-cli
This is command line tool for renaming images in a folder.

```rust
ooooo
`888'
 888  ooo. .oo.  .oo.    .oooo.    .oooooooo  .ooooo.
 888  `888P"Y88bP"Y88b  `P  )88b  888' `88b  d88' `88b
 888   888   888   888   .oP"888  888   888  888ooo888
 888   888   888   888  d8(  888  `88bod8P'  888    .o
o888o o888o o888o o888o `Y888""8o `8oooooo.  `Y8bod8P'
                                  d"     YD
                                  "Y88888P'
                                  
```

# How to use
```rust
Rename images in a directory

Usage: rename-images.exe rename [OPTIONS] --directory <DIRECTORY>

Options:
  -d, --directory <DIRECTORY>  need to prcocess directory
  -p, --prefix <PREFIX>        prefix for new file name [default: image]
  -k, --keep-extension         keep original extension [default ture]
  -s, --sequential             use sequential number instead of random string [default false]
  -m, --max-depth <MAX_DEPTH>  max depth of directory to process [default: 1]
  -h, --help                   Print help
```

# Supported Extensions
["jpg", "jpeg", "png", "gif", "bmp", "webp", "tiff", "svg"];

# Example
## rename with `test` prefix
```sh
PS C:\Personal\Rust\rename-images> cargo run -- rename -d C:\Personal\images -p test
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.52s
     Running `target\debug\rename-images.exe rename -d C:\Personal\images -p test`

            ooooo
            `888'
             888  ooo. .oo.  .oo.    .oooo.    .oooooooo  .ooooo.
             888  `888P"Y88bP"Y88b  `P  )88b  888' `88b  d88' `88b
             888   888   888   888   .oP"888  888   888  888ooo888
             888   888   888   888  d8(  888  `88bod8P'  888    .o
            o888o o888o o888o o888o `Y888""8o `8oooooo.  `Y8bod8P'
                                              d"     YD
                                              "Y88888P'


start rename directory: C:\Personal\images
found 5 images
rename: "ex_f992d31b24d25bf3424e0ea1f6ab9cb1.png" -> "test_e9d2984534d85b5b52455716e69d8494.png"
rename: "ex_16b4854fdee585a3d76a4b463b469d9a.png" -> "test_6b7f483ce420b88f5096ba2091edf5a8.png"
rename: "ex_082508aca4ed732a06185ef1976bec40.png" -> "test_d84b425c57b20b794a9d1c1fb2879b95.png"
rename: "ex_f4ac2bdafaa805b3cf94aa526218aa49.jpg" -> "test_ea580e4d3becfb5a6e678964afc499d3.jpg"
rename: "ex_f4930e48a68aaeafde3f673d358c2c10.png" -> "test_5df0c5ca12e13d371bfce22881cb1619.png"
rename completed
```
## rename with sequential number
```sh
PS C:\Personal\Rust\rename-images> cargo run -- rename -d C:\Personal\images -p test -s
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.56s
     Running `target\debug\rename-images.exe rename -d C:\Personal\images -p test -s`

            ooooo
            `888'
             888  ooo. .oo.  .oo.    .oooo.    .oooooooo  .ooooo.
             888  `888P"Y88bP"Y88b  `P  )88b  888' `88b  d88' `88b
             888   888   888   888   .oP"888  888   888  888ooo888
             888   888   888   888  d8(  888  `88bod8P'  888    .o
            o888o o888o o888o o888o `Y888""8o `8oooooo.  `Y8bod8P'
                                              d"     YD
                                              "Y88888P'


start rename directory: C:\Personal\images
found 5 images
rename: "test_e9d2984534d85b5b52455716e69d8494.png" -> "test_1.png"
rename: "test_6b7f483ce420b88f5096ba2091edf5a8.png" -> "test_2.png"
rename: "test_d84b425c57b20b794a9d1c1fb2879b95.png" -> "test_3.png"
rename: "test_ea580e4d3becfb5a6e678964afc499d3.jpg" -> "test_4.jpg"
rename: "test_5df0c5ca12e13d371bfce22881cb1619.png" -> "test_5.png"
rename completed
```

## rename with subfolder
```sh
PS C:\Personal\Rust\rename-images> cargo run -- rename -d C:\Personal\images -m 2 -p test -s
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.56s
     Running `target\debug\rename-images.exe rename -d C:\Personal\images -m 2 -p test -s`

            ooooo
            `888'
             888  ooo. .oo.  .oo.    .oooo.    .oooooooo  .ooooo.
             888  `888P"Y88bP"Y88b  `P  )88b  888' `88b  d88' `88b
             888   888   888   888   .oP"888  888   888  888ooo888
             888   888   888   888  d8(  888  `88bod8P'  888    .o
            o888o o888o o888o o888o `Y888""8o `8oooooo.  `Y8bod8P'
                                              d"     YD
                                              "Y88888P'


start rename directory: C:\Personal\images
found 2 directories containing images

start directory: "C:\\Personal\\images\\2"
found 1 images in this directory
renaming: "test_1.png" -> "test_1.png"

start directory: "C:\\Personal\\images"
found 5 images in this directory
renaming: "test_1.png" -> "test_1.png"
renaming: "test_2.png" -> "test_2.png"
renaming: "test_3.png" -> "test_3.png"
renaming: "test_4.jpg" -> "test_4.jpg"
renaming: "test_5.png" -> "test_5.png"

all directories renamed
```