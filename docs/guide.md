# Phosphor Climb

<!-- Read by people, and by Phosphor Local AI's manual (CH7). Same layout as its own:
     ## a section, ### a question, then the answer. Keep every answer able to stand alone. -->

## Phosphor Climb: getting certified as a game

### What is Phosphor Climb?
Phosphor Climb turns studying for Linux certifications into a climb up a mountain. Steps earn
XP, ranks and badges. It is built around Red Hat's ladder, from a first terminal to RHCSA, RHCE
and RHCA, with bonus XP for certifications from elsewhere. It is a beta. No account, no
telemetry. It isn't affiliated with Red Hat.

### How do I start with Phosphor Climb?
Open Phosphor Climb and choose your summit: RHCSA is the usual first one. The Climb page shows
your next step. Open it, do it, and press **Done**. If you're already past some steps, open them
on the **Trail** page and mark them done.

### What is a flash round in Phosphor Climb?
A flash round is sixty seconds of quick questions on Linux commands, with four answers each.
Press **Flash round** on the Climb page, or Ctrl+F. Keys 1 to 4 answer. Three right in a row
doubles the points and six triples them. Questions you miss come back sooner. Flash rounds pay
up to 200 XP a day.

### What are the daily quests in Phosphor Climb?
Phosphor Climb picks three small quests every day, such as "Log 25 minutes of study" or "Get 8
right in one flash round". Each pays 30 XP. Finish all three and the summit cache opens, with a
bonus that is different every day.

### How does Phosphor Climb check a drill?
A drill is a task you do by hand on a practice VM, for example creating a logical volume. Climb
then looks at the VM over SSH and shows what's right. It only reads. Set the VM up under
**Drills**, **Set up**. Use a VM you can throw away, with Rocky 10, 2 GB of memory and one empty
5 GB disk. Climb refuses to check the PC it runs on.

### What is a boss fight in Phosphor Climb?
A boss fight is a timed mock exam made of several drills, with no hints. Restart the VM before
you hand in: as in the real exam, only what survives a restart counts. 70% wins.

### How do streaks work in Phosphor Climb?
Streaks count weeks, not days. Reach your weekly goal (3 hours unless you change it) and the
streak grows. A missed week uses up a saved rest week instead of ending the streak, and every
fourth good week earns one back. You can also mark a week as off in **Settings**.

### How do I set a reward in Phosphor Climb?
Open **Rewards** and press **Add**. Name something real, such as a lens or a night out, and
choose what unlocks it: an exam, a boss, a rank or a streak. Climb keeps it locked until you've
earned it.

### How do I put an exam date in my calendar from Phosphor Climb?
Open the step on the **Trail**, open **Exam day** or **Due date**, choose the day and press
**Save and add to Phosphor Date**. Phosphor Date opens its editor and you press Save there.
Phosphor Date needs **Settings**, **Phosphor**, **Allow suggestions** switched on. If you move
the event in Phosphor Date later, Climb follows.

### How do I add my own steps to Phosphor Climb?
On the **Trail** page, find **Your own steps** and press **Add**. Say what you'll do and what
it's worth. For a whole trail of your own, for another certification or any other goal, write a
pack: a small JSON file in `~/.local/share/phosphor-climb/packs/`. The format is in docs/PACKS.md
of the project.

### What is the coach in Phosphor Climb?
The coach is a text chat with a language model that runs on your own PC. It is off until you
switch it on with the **Coach** button. Climb gives the model your rank, XP, streak, steps and
dates, and only ever connects to this PC. You can point it at a model that's already running,
such as llama-server or LM Studio, or choose a GGUF file for Climb to start. The model can be
wrong: check commands in their man pages. Chats aren't saved.

### Can Phosphor Local AI see my progress in Phosphor Climb?
Only if you allow it by typing `phosphor-climb link on` in a terminal. A model can then read
your rank, XP, streak, next step, dates and quests. It can't change anything. `phosphor-climb
link off` stops it.

### Why is Phosphor Climb a beta?
It is new and was built around one person's route to RHCSA. The drills and questions cover
RHCSA only, the questions were written with AI help and haven't all been checked by a certified
administrator, and the XP values are first guesses. Your progress is kept through updates. The
full list is in BETA.md of the project.

### Where does Phosphor Climb keep my progress?
In one file that only you can read: `~/.local/share/phosphor-climb/climb.json`. Copy it to back
it up or to move to another PC.
