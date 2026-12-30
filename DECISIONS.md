# Decisions

Chosen by Dennis on 2026-12-30: D1 to D5. The rest follow from them, and are his to change.

- **D1. Mixed proof.** Reading and courses are ticked off by you. Drills are checked. Passed exams pay the most.
- **D2. Rewards.** XP, ranks and badges, forgiving streaks, boss fights, and real rewards you set yourself.
- **D3. Private first, public later.** One RPM for now, built to the suite's rules so it can go public.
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
