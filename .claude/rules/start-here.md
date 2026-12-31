# For any AI working here (Claude, Grok or another)

1. Read `README.txt` in the main folder, all of it. It is the one source of truth: where it stands, "WHERE I STOPPED", what Flah
   decided, how to test, the traps, what is next.
2. Read `.claude/CLAUDE.md`: the working rules. They hold for every AI, not only Claude. It points to the words
   (`_docs/GLOSSARY.md`) and the code rules (`_docs/CODING_STANDARDS.md`): read those two as well.
3. One AI at a time in this folder. Check `git status` and `git log` first. Changes you didn't make: ask or save them on a branch of
   their own, never throw them away.
4. When you stop: rewrite "WHERE I STOPPED" in `README.txt` (date, which AI, branch, done, half done, next step, waiting on Flah,
   traps), add a changelog line that says which AI did it, and commit. Never push: only when Flah says so. Keep no notes anywhere else.

This file is here and not an `AGENTS.md` in the main folder because everything in the main folder is published on the website.
