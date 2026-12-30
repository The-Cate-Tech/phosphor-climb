# Testing

## Done for 0.1.0, on 2026-12-30, by Claude

- 20 automated tests of the rules, the drills, the save file and the Phosphor Date connection.
- **Every drill on a real Rocky 10.3 VM** with SELinux enforcing: fails before the work, passes after it, and still passes after a restart. This found two drills that didn't work on a stock image; both were changed.
- A whole boss fight in the window against that VM: handing in without a restart is refused, closing and reopening Climb keeps the fight going, and handing in after a restart wins.
- The real Phosphor Date 0.2.0: the proposal opens its editor, Save reports back, and a day moved in Date moves in Climb.
- The RPM built offline on clean Rocky 10.3, with the tests and the self-test in the build.
- Passing an exam through the window, and the celebrations with the keyboard only.

## Not tested

- A real GNOME session, Wayland, a screen reader, or RHEL itself. The window was run only on a virtual X screen on Ubuntu 24.04 (GTK 4.14, libadwaita 1.5). On Rocky 10.3 the RPM installs and its self-test passes, but the window has not been opened there yet.
- The Gatekeeper and the Ridge Dragon as whole fights. Their drills were tested one by one.
- Drills on a VM installed from the DVD image instead of the cloud image.
- Phosphor Date as a Flatpak.

## By hand, on Petra

1. Install, open from the menu, check the icon.
2. Add your practice VM under Drills. Enter this PC's own address once: Climb must refuse.
3. Do one drill wrong on purpose, then right.
4. Put a day on a step and add it to Phosphor Date. Move it there, then look at Dates.
5. Add a reward tied to a streak of 4 weeks.
