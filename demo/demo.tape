Output demo/demo.gif
Output demo/demo.mp4

Require cargo

Set Shell "bash"
Set FontFamily "Fira Mono"
Set FontSize 22
Set Columns 64
Set Rows 8
Set Theme "Catppuccin Mocha"
Set TypingSpeed 40ms

# build off-camera
Hide
Type "cargo build --release --example demo && clear" Enter
Wait@5m
Show

Type "cargo run --quiet --release --example demo"
Sleep 400ms
Enter
Wait@1m
Sleep 5s
