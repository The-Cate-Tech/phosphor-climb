# Privacy

- No account, no telemetry, no crash reports, and no internet connections of its own.
- Your progress is one file, readable only by you: `~/.local/share/phosphor-climb/climb.json`.
- Climb connects to one machine: the practice VM you enter, with your own `ssh` and your key, when you press a button that checks it. It never forwards your SSH agent.
- Phosphor Date is reached through a socket on this PC, and gets a step's title, its day, a tag and a one-line reason.
- "Open the web page" opens your browser, and that site then sees you as usual.
