# Changelog

## Unreleased

- **Check for updates gives a real answer.** It asked `dnf`, which silently skips the signed Phosphor repository when an ordinary account runs it, and then said "the newest". It now asks the system's package service (PackageKit, the one behind GNOME Software and KDE Discover) first and dnf only where that isn't running, and it never calls a skipped repository "the newest". With an update waiting it opens Discover on KDE and GNOME Software elsewhere.

## 0.2.0 beta (2026-12-30)

The first public version, in the Phosphor repository. BETA.md says why it's a beta.

New:

- **Flash rounds.** Sixty seconds of quick questions on commands, 111 of them across the ten RHCSA skill areas. Combos multiply the points, and questions you miss come back sooner.
- **Daily quests** and a **summit cache** with a different bonus every day.
- **Your summit.** Choose RHCSA, RHCE or RHCA. Climb counts the steps left and, once the exam has a date, how often you need to finish one.
- **Steps of your own**, and **packs**: a JSON file becomes a camp for another certification or goal (docs/PACKS.md).
- **The Job**, a camp for what comes after the certificate.
- **Coach.** Text chat with a model on your own PC: one that's already running, or a GGUF file that Climb starts. Off by default.
- **Movement.** The climber walks to where you are, numbers count up, and big moments get confetti. All of it follows the desktop's animation setting.
- The last eight weeks as dots, three more badges, "Check for updates", and Phosphor Local AI's connector and guide.

Fixed:

- After a passed exam, the next step pointed back at study steps for that exam.
- The celebration windows couldn't be dismissed with the keyboard.

Save files from 0.1.0 open as they are. 0.1.0 can't open a file that 0.2.0 has written.

## 0.1.0 (2026-12-30)

First version, never published: the trail with all five Red Hat routes and eight bonus certifications, 24 checked drills, three boss fights, ranks, 16 badges, weekly streaks, your own rewards, and dates in Phosphor Date.
