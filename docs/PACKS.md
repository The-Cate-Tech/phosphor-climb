# Packs: a camp of your own

A pack adds a camp to the Trail, for another certification or any other goal. It's one JSON file in:

```
~/.local/share/phosphor-climb/packs/
```

Restart Climb after adding one. The camp appears under **Bonus**, and its steps are ticked off by you.

```json
{
  "name": "AWS",
  "about": "Cloud certifications from Amazon",
  "steps": [
    {"title": "Finish the Cloud Practitioner course", "why": "The free one is enough.", "xp": 300, "kind": "course"},
    {"title": "Pass Cloud Practitioner", "xp": 700, "kind": "exam", "url": "https://aws.amazon.com/certification/"}
  ]
}
```

| Key | Meaning |
|---|---|
| `name` | The camp's name, up to 60 characters |
| `about` | One line under the name (optional) |
| `steps` | 1 to 200 steps |
| `title` | What to do |
| `why` | Shown when the step is opened (optional) |
| `xp` | 10 to 5000. A finished course is about 500 here, a passed exam 700 to 2500 |
| `kind` | `do` (the default), `course` or `exam`. An exam gets "I passed" and "Not this time" |
| `url` | A link, https only (optional) |

Rules:

- The file name is the pack's identity: letters, digits and dashes, ending in `.json`. If you rename it, Climb sees a new pack and the old progress no longer shows.
- Add new steps at the end. Progress is kept by position.
- A file with a mistake is left out, and Climb names it at start. Unknown keys count as mistakes, so a typo can't hide.
- Up to 20 packs.

A pack is only data. It can't run anything.

## Not yet

Packs can't carry flash questions or checked drills yet. That's the next step: see BETA.md.
