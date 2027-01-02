# Testing

Every test here was run by Claude (Anthropic) in a cloud workspace on 2026-12-30. Dennis has not yet run Climb on his own PC.

## Done for 0.2.0

- **32 automated tests**: the rules, the drills, flash rounds, quests, the summit, own steps, packs, old save files, the save file, the Phosphor Date connection, the coach's address check and its whole conversation with a stand-in server (streamed in split chunks, unstreamed, and refusing), the update check and the connector.
- **In the window**, on a virtual X screen (Ubuntu 24.04, GTK 4.14, libadwaita 1.5), by keyboard and mouse:
  - whole flash rounds: right and wrong answers, the resting clock, time running out, a new record with its confetti and counting score
  - the coach with a model file: Climb started the stand-in `llama-server` from Phosphor Local AI's tests, waited for it, and streamed two answers
  - the welcome and settings windows, own steps on the Trail, and all pages at 380 pixels wide
- **The RPM**, built offline on clean Rocky 10.3 with the tests and the self-test in the build, then installed there. The installed app was opened with Rocky's own GTK 4.16 and libadwaita 1.6 on a virtual screen: the Climb page, a flash question, the Trail and Settings all drew correctly.
- **The suite's store audit** (`phosphor-packages audit`): everything passes except the three store pictures, which can't be fetched until the repository is public on GitHub.
- From 0.1.0, unchanged since: every drill on a real Rocky 10.3 VM with SELinux enforcing (fails before the work, passes after, survives a restart), one whole boss fight, and the real Phosphor Date 0.2.0 in both directions.

## Not tested

- **A real GNOME session, Wayland, RHEL itself, or a real graphics card.** Every window test ran on a virtual X screen with software drawing.
- **The coach with a real model or a real llama-server, LM Studio or Phosphor Local AI.** Only the stand-in.
- **The 111 flash questions on a live system**, one by one. They were written from the man pages and Red Hat's objectives.
- "Check for updates" against the real repository, and the Local AI connector from Local AI itself.
- A screen reader, a high-DPI screen, and the desktop's reduced-animation setting.
- The Gatekeeper and the Ridge Dragon as whole fights.
- Whether any of it is fun after a month. That's what the beta is for.

## By hand, on a real PC

1. Install, open from the menu, check the icon and that "beta" shows at the bottom left.
2. Play a flash round. Get one wrong on purpose and read the explanation.
3. Finish today's three quests and open the cache.
4. Switch the coach on with your own small GGUF and ask "How am I doing?". Then try a wrong address such as `http://192.168.1.1:8080`: Climb must refuse.
5. Add a step of your own, finish it, then remove it.
6. Drop docs/packs/example.json into `~/.local/share/phosphor-climb/packs/`, restart, and look under Bonus.
7. Set up the practice VM and do one drill wrong, then right.
8. Put a day on EX200 and add it to Phosphor Date. Check the pace line on the Climb page.

## 0.2.1: the update check (2027-01-01)

By Claude, in a Rocky 10.3 container. Dennis has not tested this version.

- Tested: all 35 unit tests and the lint on Rocky 10.3.
- The check is tested against what PackageKit and dnf really said on Rocky 10.3 and Fedora 45, recorded with Phosphor Local AI 0.21.0: an update waiting, nothing waiting, the service gone, the signing key missing, the repository out of reach.
- The RPM was built without internet, then tested on a clean Rocky 10.3 (2027-01-02): the public version installed from the live repository, updated to this one through PackageKit, started, and removed. The same check code, run there as an ordinary account, said newest, then named this version when it was offered, then newest again. With PackageKit missing it said it couldn't check.
- Not tested: the button clicked in Phosphor Climb's window, on GNOME or on KDE.
