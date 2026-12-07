# VHS demo script for Wireman
# Run `vhs tape/demo.tape` with the simple server on port 50051
# and the streaming server on port 50052.
# Generates tape/demo.gif

Output "tape/demo.gif"
Set Margin 10
Set Padding 2
Set BorderRadius 10
Set FontSize 18
Set FontFamily "JetBrainsMono Nerd Font Mono"
Set Width 1200
Set Height 800
Set PlaybackSpeed 0.5
Set TypingSpeed 50ms

Hide
Type 'alias wireman="../target/debug/wireman"'
Enter
Type 'rm -rf history && cp -r tape/demo-history history'
Enter
Type 'rm -rf /tmp/wireman-demo && cp -r configs/default /tmp/wireman-demo && cat tape/demo-ai.toml >> /tmp/wireman-demo/wireman.toml'
Enter
Type 'clear'
Enter

# initialization
Type "export WIREMAN_CONFIG_DIR=/tmp/wireman-demo"
Enter
Sleep 0.3s
Type "clear && wireman"
Enter
Show

# the start screen
Sleep 2.6s

# show help
Type '?'
Sleep 1.0s
Type '?'
Sleep 0.3s

# select the greeter
Type 'j'
Sleep 0.3s
Enter
Sleep 0.3s
Tab
Sleep 0.3s

# address and token insertion
Type 'j'
Sleep 0.3s
Type 'j'
Sleep 0.3s
Type 'i'
Type '$(getToken.sh)'
Sleep 0.3s
Escape
Sleep 0.3s
Tab
Sleep 0.3s

# make the request
Type 'j'
Sleep 0.3s
Type 'wwww'
Sleep 0.3s
Type 'a'
Type 'John'
Sleep 0.3s
Escape
Sleep 0.3s
Enter
Sleep 0.6s

# show the response headers and trailers
Type 'J'
Sleep 0.3s
Type 'M'
Sleep 1.0s
Type 'M'
Sleep 0.3s
Type 'K'
Sleep 0.3s

# let the AI fill the request
Ctrl+G
Sleep 0.3s
Type 'someone famous'
Sleep 0.3s
Enter
Sleep 2.2s
Enter
Sleep 1.0s

# back to the methods
Escape
Sleep 0.3s
Escape
Sleep 0.3s
Type 'K'
Sleep 0.3s
Type 'j'
Sleep 0.3s
Type 'j'
Sleep 0.3s
Enter
Sleep 0.3s
Type 'j'
Sleep 0.3s
Type 'j'
Sleep 0.3s
Enter
Sleep 0.3s
Enter
Sleep 0.3s
Tab
Sleep 0.3s

# stream the response
Enter
Sleep 2.5s
