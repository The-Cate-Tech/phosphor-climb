# Phosphor Climb

<img src="data/icons/hicolor/128x128/apps/io.github.the_cate_tech.PhosphorClimb.png" align="right" alt="">

**Getting certified, as a mountain.** From a first terminal at Base Camp to Red Hat Certified Architect at the summit. Steps earn XP, exams earn the most, and the skills in between are checked for real.

For Rocky and RHEL 10. Part of the Phosphor suite by Dennis Godowsky, a.k.a. Cate-Tech.

![The mountain, your rank and what's next](docs/screenshots/climb.png)

## What it does

**Trail.** All five Red Hat routes as they've been since May 2026, plus bonus certifications from elsewhere. RHCE and RHCA titles follow by themselves once you hold the exams.

**Drills.** 24 tasks across the ten RHCSA skill areas, with new names and numbers each time. You do the work on a practice VM; Climb looks over SSH and shows what's right.

![A drill, checked on the VM](docs/screenshots/drill.png)

**Boss fights.** Three timed mock exams. No hints, and only what survives a restart counts.

**Streaks.** A weekly goal, not a daily one. A missed week uses up a rest week first, and you can take a week off.

**Rewards.** Promise yourself something real and tie it to an exam, a boss, a rank or a streak.

**Dates.** Put a day on any step and add it to [Phosphor Date](https://github.com/The-Cate-Tech/phosphor-date), which asks before it saves. Move it there and it moves here.

## The practice VM

A VM you can throw away: Rocky 10, 2 GB of memory, a 20 GB disk and one empty 5 GB disk. Take a snapshot while it's clean, and send it your SSH key once:

```bash
ssh-copy-id root@192.168.122.50
```

Then choose Drills, Set up. Climb refuses to check the PC it runs on.

## What it doesn't do

- Replace a book or a course. It keeps you going; they teach you.
- Contain exam questions. The drills are original, written from Red Hat's public objectives.
- Check drills for exams beyond RHCSA. Those steps are ticked off by you.

## Build

```bash
sudo dnf install rust cargo gcc make gtk4-devel libadwaita-devel
make
sudo make install
```

## AI assistance

The code, texts, drills and icon of 0.1.0 were written with Claude Opus 5.6 (Anthropic), to Dennis Godowsky's design and decisions. What was tested, and what wasn't, is in [TESTING.md](TESTING.md). The app itself contains no AI. See [AI-POLICY.md](AI-POLICY.md).

## More

[DECISIONS.md](DECISIONS.md) · [ROADMAP.md](ROADMAP.md) · [PRIVACY.md](PRIVACY.md) · [TESTING.md](TESTING.md) · [LICENSING.md](LICENSING.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [CHANGELOG.md](CHANGELOG.md) · [TRADEMARKS.md](TRADEMARKS.md)

Not affiliated with or endorsed by Red Hat. GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky.
