# VHS script for the images on the website.
# Run `vhs tape/website.tape` with the website server (server/website) on port 50051.
# Writes the images to website/src/lib/assets.

Output "tape/website/website.gif"

Set Margin 10
Set Padding 2
Set BorderRadius 2
Set FontSize 16
Set FontFamily "JetBrainsMono Nerd Font Mono"
Set Width 1200
Set Height 620
Set TypingSpeed 1ms

Hide
Type 'alias wireman="../target/debug/wireman"'
Enter
Type "export WIREMAN_CONFIG_DIR=$PWD/configs/website"
Enter
Type 'rm -rf history && clear && wireman'
Enter
Sleep 3s
Show

# Help
Type "?"
Sleep 0.5s
Screenshot "../website/src/lib/assets/help.png"
Sleep 0.5s
Type "?"
Sleep 0.5s

# Services and methods
Screenshot "../website/src/lib/assets/services.png"
Sleep 0.5s
Enter
Sleep 0.3s
Type "j"
Sleep 0.5s
Screenshot "../website/src/lib/assets/method.png"
Sleep 0.5s
Enter
Sleep 0.5s

# Address and headers
Type "j"
Type "j"
Type "i$(getToken.sh)"
Escape
Sleep 0.5s
Screenshot "../website/src/lib/assets/headers.png"
Sleep 0.5s
Tab
Sleep 0.5s

# Request
Type "jwwwwa123"
Escape
Sleep 0.3s
Enter
Sleep 1s
Screenshot "../website/src/lib/assets/request.png"
Sleep 0.5s

# Open the request in the system editor
Ctrl+e
Sleep 1s
Screenshot "../website/src/lib/assets/editor.png"
Sleep 0.5s
Type ":q"
Enter
Sleep 1s

# Save the request
Ctrl+S
Sleep 0.5s
Screenshot "../website/src/lib/assets/history.png"
Sleep 2s

# Copy the response
Type "J"
Sleep 0.3s
Type "v%"
Sleep 0.5s
Screenshot "../website/src/lib/assets/copy.png"
Sleep 0.5s
Type "y"
Sleep 0.3s
Type "K"
Sleep 0.5s

# Fill the request with AI
Ctrl+g
Sleep 0.3s
Type "an order from last week"
Sleep 0.5s
Screenshot "../website/src/lib/assets/ai.png"
Sleep 0.5s
Enter
Sleep 2s

# Configuration
Escape
Sleep 0.5s
Escape
Sleep 0.5s
Ctrl+e
Sleep 0.5s
Screenshot "../website/src/lib/assets/config.png"
Sleep 0.5s
Escape
Sleep 0.5s

# Server reflection
Ctrl+r
Sleep 0.5s
Screenshot "../website/src/lib/assets/reflection.png"
Sleep 0.5s
Ctrl+r
Sleep 0.5s

# Split layout, set in a skin because vhs can't send Alt+s
Hide
Ctrl+c
Type `rm -rf /tmp/wireman-split && cp -r configs/website /tmp/wireman-split && printf "\n[ui]\nskin = \"$PWD/tape/website-split.toml\"\n" >> /tmp/wireman-split/wireman.toml`
Enter
Type "clear && WIREMAN_CONFIG_DIR=/tmp/wireman-split wireman"
Enter
Sleep 3s
Enter
Sleep 0.3s
Type "j"
Enter
Sleep 0.3s
Tab
Sleep 0.5s
Enter
Sleep 1s
Show
Screenshot "../website/src/lib/assets/split.png"
Sleep 0.5s
