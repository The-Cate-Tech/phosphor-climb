# Decisions

Chosen by Dennis on 2026-12-30: D1 to D5 and D19 to D21. The rest follow from them, and are his to change.

- **D1. Mixed proof.** Reading and courses are ticked off by you. Drills are checked. Passed exams pay the most.
- **D2. Rewards.** XP, ranks and badges, forgiving streaks, boss fights, and real rewards you set yourself.
- **D3. Private first, public later.** One RPM for now, built to the suite's rules so it can go public. *Replaced the same day by D19.*
- **D4. The name is Climb**, and the icon a mountain with a flag.
- **D5. Dates go to Phosphor Date.**
- **D6. Drills run on a separate VM, over SSH.** They change disks, users and boot settings. Climb compares machine IDs and refuses this PC. Nothing is installed on the VM: the checks go in as one script on standard input, and only read.
- **D7. A drill must fail before it starts.** Otherwise old work, or an un-rolled-back VM, would earn XP.
- **D8. Names and numbers change each time**, so a repeat trains the skill and not the answer.
- **D9. Bosses need a restart.** Red Hat says configurations must survive one. Climb compares the boot ID.
- **D10. 70% beats a boss.** Climb's own number, per drill: a drill with one wrong check counts as wrong.
- **D11. Weekly streaks, not daily.** A missed day shouldn't cost anything. A missed week uses up a rest week.
- **D12. Study XP stops at three hours a day.** Longer days are logged, but the game doesn't push for them.
- **D13. A failed exam pays 300 XP**, twice per exam at most. Showing up is the hard part.
- **D14. XP is the sum of the log**, never a stored number, so a step can be taken back exactly.
- **D15. Earned rewards and badges stay earned**, even when a step is taken back.
- **D16. No drills from real exams, ever.** Candidates sign a confidentiality agreement. Contributions that look like exam content are refused.
- **D17. Retired exams aren't listed** (EX229, EX260, EX480, EX221, EX240, EX482 on 2026-12-30).
- **D18. Rust, GTK 4 and libadwaita**, the suite's default. The theme is copied from the suite's tokens.

## 0.2.0

- **D19. Public, as a beta, in the Phosphor repository** (Dennis). The vision grows as the use cases do, and the documents say in detail why it's a beta: BETA.md.
- **D20. As fun to come back to as it can be, lively and animated.** Fitted to Dennis's own goals for now, with the door open for other people's (Dennis).
- **D21. Room for a small local model:** a GGUF of your own, or a model that's already running, for chat about your progress or anything else. Text only, no voice (Dennis).
- **D22. Flash rounds are 60 seconds, and the clock rests while an explanation is on screen.** Reading why you were wrong must never cost points.
- **D23. Flash rounds pay up to 200 XP a day.** Otherwise the fastest way up the mountain would be a quiz, not the work. Past the cap they still count for practice and quests.
- **D24. Three quests a day, each small.** They're worked out from the log, so they can't be cheated by restarting, and the same three stay all day.
- **D25. The summit cache holds 50 to 200 XP, and you only learn how much by opening it.** A surprise is more fun than a fixed bonus. It's fixed per day, so there's nothing to re-roll.
- **D26. Pull, not pressure.** No daily streak, nothing you lose by staying away, no notifications that nag. Rewards are for showing up; a day off costs nothing. If a mechanic makes studying feel like a debt, it goes.
- **D27. The coach only ever connects to this PC**, enforced in code for every request. A model Climb starts itself listens on 127.0.0.1 only and is stopped when Climb closes. No model is bundled.
- **D28. The model gets facts, not access.** Rank, XP, dates and the rest are computed by Climb and handed over as text. The model can't change anything, and is told never to invent exam content. Every answer is labelled as AI. Chats aren't saved.
- **D29. Phosphor Local AI's connector is read-only and off** until `phosphor-climb link on` is typed at a keyboard.
- **D30. Packs are data, never code.** Unknown keys are an error, links must be https, and XP is capped.
- **D31. You choose the summit** (RHCSA, RHCE or RHCA). Climb counts the steps to it and, with an exam date, the pace.
- **D32. Movement stops when the desktop asks for less of it.** Confetti, counting numbers and the breathing climber all follow GNOME's animation setting.
- **D33. A passed exam settles the study steps before it** for counting progress. Whoever holds the RHCSA isn't asked to tick off how they studied.
- **D34. The version reads "0.2.0 beta"** in the window. The package version is plain 0.2.0, so updates sort correctly.
- **D35. Check for updates asks PackageKit first** (2026-12-30). The suite's rule since 2026-12-30; the evidence and the options that were turned down are in SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages. Found with Phosphor Mic on Rocky 10.3: `dnf check-update` run by an ordinary account skips a signed repository (the key isn't in that account's dnf cache and `--assumeno` declines it) and still exits with 0, so the button said "the newest" with an update waiting. PackageKit, the service behind GNOME Software and KDE Discover, holds the key and answers correctly for any account, whichever repository the package came from. So: `pkcon -p get-updates` first; dnf only where that can't be asked, and a repository dnf skipped is reported as "couldn't check". Never `-y`, never a key accepted, nothing installed, no forced refresh (it can ask for a password). The answer is as fresh as PackageKit's cache. To install, the button opens Discover on KDE and GNOME Software elsewhere. Known gap: Fedora Workstation 44 and later, where GNOME Software no longer uses PackageKit; nothing was tested on Fedora.
- **D36. Check for updates reads the words, not the exit code** (2027-01-01). The suite's rule as first written believed PackageKit's exit code. Phosphor Local AI 0.21.0 measured both programs on Rocky 10.3 and Fedora 45: `pkcon` ends with 0 when its service is gone, and with 5 both for "no updates" and for a repository it couldn't read; `dnf -q` doesn't print "Ignoring repositories"; dnf 5 marks trouble with `>>>` and names no repository. So the words are read too, `-q` is gone, and anything that isn't a clear answer is "couldn't check". The recorded answers are in the tests.
