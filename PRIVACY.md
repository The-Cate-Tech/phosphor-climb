# Privacy

- No account, no telemetry, no crash reports.
- Your progress is one file, readable only by you: `~/.local/share/phosphor-climb/climb.json`.
- Climb makes four kinds of connection, each only when you ask:
  1. **Your practice VM**, with your own `ssh` and your key, when you press a button that checks it. It never forwards your SSH agent.
  2. **Phosphor Date**, through a socket on this PC. It gets a step's title, its day, a tag and a one-line reason.
  3. **The coach's model, on this PC only.** Off until you switch it on. Climb refuses any address that isn't this PC, for every request. The model gets your rank, XP, streak, study time, steps done, next step, dates, weak spots, today's quests and what you type. Chats aren't saved. What the model's own program does with them is up to that program.
  4. **The Phosphor repository**, through `dnf`, when you choose "Check for updates".
- A model used through Phosphor Local AI can read the same facts, and only after you type `phosphor-climb link on`.
- "Open the web page" opens your browser, and that site then sees you as usual.
