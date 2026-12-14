# Game migration drafts (2026-11-21)

- `preview-sling/`, `preview-turn/`: what applying each draft would write, made from a clone with the old
  `CLAUDE.md`, `.claude/agents/{worker,reviewer,tester,librarian}.md` and `.claude/rules/{clean-code,verification}.md`
  removed (as the switch-over would). Workspace paths in the agent files show the clone's path; in the project they
  are the project's path.
- Drafts live in each project's `.ctxm/draft/`: templates `game-code`, `nix`; own `CLAUDE.md` Project section.
  The wiki values are still the template defaults (`ctxm/wiki`, 800 words), not the projects' `wiki/`, 600 words.
- The two comparison reports (old setup vs preview) are in this session's transcript; main relayed them.
