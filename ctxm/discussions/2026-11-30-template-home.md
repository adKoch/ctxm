# 2026-11-30: where the planner and lane changes live

## The owner
> did we adjust planner to do less splits?

> I actually wanted it in template in general, we also made other changes in ctxm-templates, can you add it there

## main's check (read-only)
- `~/projects/ctxm-templates` holds both changes: the planner sizing (store 1bcca7b, released in agents-base 0.1.0)
  and the lanes and fix loop (88b29fd, agents-base 0.2.0); both are on origin.
- The other session's local commits build on them: a714a59 "Workflow: small and big item lanes with smallfixes,
  group inspection, planner assumes upfront and logs unsure decisions", released as agents-base 0.3.0 and the chain;
  23 commits ahead of origin, not pushed.
- `/home/adam/projects/ai-directives` has the sizing and lanes, but not 05eb0bd or a714a59: the two have diverged.

## The owner
> Leave it

ai-directives stays as it is; ctxm-templates is where the templates change.
