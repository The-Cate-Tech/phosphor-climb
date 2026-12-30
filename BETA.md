# Why Phosphor Climb is a beta

Climb works, and its rules are tested. It's called a beta because of what hasn't been proven yet, and because what it's for is still growing. This page says both plainly.

## What "beta" means here

- **Your progress is safe.** The save file is kept through every update. If a version ever can't read it, the file is set aside, never deleted.
- **Things will change.** XP values, ranks, quests and wording can move between versions. Nothing you earned is taken away, but the numbers next to things may differ.
- **Expect rough edges**, and please report them: https://github.com/The-Cate-Tech/phosphor-climb/issues

## Why it isn't called finished

### 1. It was built around one person's route

Climb started on 2026-12-30 as Dennis Godowsky's own tool: a way to stay on a path from general Linux skills to RHCSA and up Red Hat's ladder, toward a career in it. The trail order, the "The Job" camp and the size of the rewards all come from that one use. It hasn't met a second user yet. What motivates one person can bore or pressure another, and only real use by more people will show which parts hold up.

### 2. Only RHCSA has real depth

| | RHCSA (EX200) | Everything above and beside it |
|---|---|---|
| Checked drills | 24 | none |
| Flash questions | 111 | none |
| Boss fights | 3 | none |
| Steps | ticked off and checked | ticked off by you |

RHCE, the specialist exams, the Ansible, OpenShift, cloud-native and AI routes and the outside certifications are on the trail, and passing them pays XP. But for now Climb takes your word for them and can't help you practise.

### 3. The questions haven't had enough eyes

The drills and the flash questions were written for Climb, with AI assistance, from Red Hat's public objectives and the man pages. Every drill was run on a real Rocky 10.3 VM. The 111 flash questions were not each verified on a live system, and no certified administrator has reviewed them. A wrong "right answer" would teach the wrong thing, which is the worst bug a learning tool can have. If an answer disagrees with the man page, the man page is right: please report it.

None of the content comes from a real exam, and none ever will (DECISIONS.md, D16).

### 4. The game's numbers are first guesses

How much a step pays, where the ranks sit, the 200 XP daily cap on flash rounds, the size of the summit cache, the three-hour weekly goal: all chosen by reasoning, none by watching someone use Climb for three months. A game that's too generous gets boring and one that's too stingy gets dropped. Tuning that takes time and feedback.

Climb is meant to pull you back because learning is going well, not because you're afraid to lose something. That's why streaks are weekly and forgiving, study XP stops at three hours a day, and the daily quests are small. If any part of it feels like pressure instead of pull, that's a bug to report.

### 5. It has been tested on little hardware

TESTING.md has the full record. In short: the rules have automated tests, the drills ran on one kind of VM, and the window was exercised on a virtual screen. A real GNOME session, Wayland, a screen reader, a high-DPI display and RHEL itself have not been tried yet.

### 6. The coach has only met a stand-in

The chat with a local model was tested against a program that imitates llama-server, not against real models. Small models can be confidently wrong about Linux. Climb labels every answer as AI, gives the model only facts it computed itself, and tells it never to invent exam content, but how well a 1 GB model actually coaches is unknown.

### 7. Red Hat's program moves

Red Hat reorganized its certifications in May 2026, and will again. The exam list in Climb carries the date it was last compared with redhat.com. Check there before you pay for an exam.

### 8. One language, one package

English only. An RPM for Rocky and RHEL 10 only; the other package types wait until the RPM is proven.

## Where it's going

The idea is bigger than Red Hat: **any long goal with steps, checked where it can be, made into something you want to come back to.** As more people use it, the use cases will show which of these matter:

- **Packs for other ladders.** Climb already reads add-on packs: a small JSON file becomes a camp of your own (docs/PACKS.md). Next come packs that can carry flash questions, then packs with checked drills, so that someone studying for LFCS, CompTIA, AWS, a trade licence or a language exam can have what RHCSA has here.
- **A trail you choose at the start.** Today the summit is RHCSA, RHCE or RHCA. Later: pick or build your whole route when you first open the app.
- **Depth above RHCSA.** Break-and-fix drills for EX342, Ansible drills for EX294.
- **A better coach.** Quizzes that feed back into what the flash rounds ask, and study plans built from your dates, with Phosphor Local AI.
- **Rolling the VM back** from inside Climb.
- **Your phone.** The week's goal and a flash round on the way somewhere.

These are directions, not promises. ROADMAP.md is the working list.

## When it stops being a beta

When several people have climbed with it for months, the questions have been reviewed by people who hold the certificates, it has run on real desktops including RHEL, and at least one ladder other than Red Hat's works through a pack. Not before.
